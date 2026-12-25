"""FinVision market research API.

Deployment: Vercel serves the Vite frontend and this FastAPI application.
Market data is sourced through the isolated yfinance adapter.
"""

from __future__ import annotations

import asyncio
import logging
import math
import sys
import time
from pathlib import Path
from datetime import datetime, timezone
from typing import Any

_SERVER_DIR = str(Path(__file__).resolve().parent)
if _SERVER_DIR not in sys.path:
    sys.path.insert(0, _SERVER_DIR)

import yfinance as yf
from fastapi import BackgroundTasks, FastAPI, HTTPException

from market_data import (
    InvalidTicker,
    QuoteUnavailable,
    get_yfinance_quote,
    normalize_ticker,
)
from sentiment import SentimentProcessor

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(message)s",
)
logger = logging.getLogger("finvision")

app = FastAPI(title="FinVision Market API", version="1.0.0")
application = app

sentiment_processor = SentimentProcessor()
sentiment_cache: dict[str, dict[str, Any]] = {}

QUOTE_CACHE: dict[str, tuple[float, dict[str, Any]]] = {}
QUOTE_CACHE_TTL_SECONDS = 20.0


def _sanitize(value: Any) -> Any:
    """Convert non-finite floats to null so API responses remain valid JSON."""
    if isinstance(value, dict):
        return {key: _sanitize(item) for key, item in value.items()}
    if isinstance(value, list):
        return [_sanitize(item) for item in value]
    if isinstance(value, float) and not math.isfinite(value):
        return None
    return value


def _to_timestamp(value: Any) -> float:
    """Convert Yahoo's published timestamp to UTC epoch seconds."""
    if isinstance(value, (int, float)) and not isinstance(value, bool):
        return float(value)
    if isinstance(value, str):
        try:
            parsed = datetime.fromisoformat(value.replace("Z", "+00:00"))
            if parsed.tzinfo is None:
                parsed = parsed.replace(tzinfo=timezone.utc)
            return parsed.timestamp()
        except ValueError:
            pass
    return datetime.now(timezone.utc).timestamp()


async def _load_cached_quote(symbol: str) -> dict[str, Any]:
    now = time.monotonic()
    cached = QUOTE_CACHE.get(symbol)
    if cached and now - cached[0] < QUOTE_CACHE_TTL_SECONDS:
        return {**cached[1], "cached": True}

    try:
        quote = await asyncio.wait_for(
            asyncio.to_thread(get_yfinance_quote, symbol),
            timeout=12.0,
        )
    except asyncio.TimeoutError as exc:
        raise HTTPException(
            status_code=504,
            detail="Yahoo Finance quote request timed out.",
        ) from exc
    except QuoteUnavailable as exc:
        logger.warning("Quote unavailable for %s: %s", symbol, exc)
        raise HTTPException(
            status_code=502,
            detail="Quote data is unavailable from Yahoo Finance.",
        ) from exc

    QUOTE_CACHE[symbol] = (time.monotonic(), quote)
    return {**quote, "cached": False}


def _news_fields(item: dict[str, Any]) -> tuple[str, str, str, float] | None:
    """Normalize Yahoo's current and legacy news item shapes."""
    content = item.get("content", item)
    if not isinstance(content, dict):
        return None

    title = content.get("title") or content.get("summary")
    if not title:
        return None

    provider = content.get("provider", {})
    if isinstance(provider, dict):
        publisher = provider.get("displayName", "FINANCIAL NEWS")
    else:
        publisher = item.get("publisher", "FINANCIAL NEWS")

    canonical = content.get("canonicalUrl", {})
    link = canonical.get("url", "") if isinstance(canonical, dict) else ""
    link = link or item.get("link", "")
    published = content.get("pubDate", content.get("providerPublishTime"))
    return str(title), str(publisher), str(link), _to_timestamp(published)


async def _fetch_news(stock: Any) -> list[dict[str, Any]]:
    raw_news = await asyncio.wait_for(
        asyncio.to_thread(lambda: stock.news),
        timeout=15.0,
    )

    news: list[dict[str, Any]] = []
    for raw_item in raw_news or []:
        fields = _news_fields(raw_item)
        if fields is None:
            continue

        title, publisher, link, timestamp = fields
        score = sentiment_processor.analyze(title)
        news.append({
            "title": title,
            "publisher": publisher,
            "link": link,
            "timestamp": timestamp,
            "time": datetime.fromtimestamp(
                timestamp, tz=timezone.utc
            ).strftime("%Y-%m-%d %H:%M UTC"),
            "sentiment": {
                "score": score,
                "label": sentiment_processor.label(score),
            },
        })
    return news


def _correlation(
    sentiment_by_day: dict[str, float],
    price_returns: dict[str, float],
) -> tuple[float, int]:
    pairs = [
        (sentiment, price_returns[day])
        for day, sentiment in sentiment_by_day.items()
        if day in price_returns
    ]
    if len(pairs) < 3:
        return 0.0, len(pairs)

    sentiment_values = [pair[0] for pair in pairs]
    price_values = [pair[1] for pair in pairs]
    sentiment_mean = sum(sentiment_values) / len(pairs)
    price_mean = sum(price_values) / len(pairs)
    numerator = sum(
        (sentiment - sentiment_mean) * (price - price_mean)
        for sentiment, price in pairs
    )
    sentiment_ss = sum((value - sentiment_mean) ** 2 for value in sentiment_values)
    price_ss = sum((value - price_mean) ** 2 for value in price_values)
    denominator = math.sqrt(sentiment_ss * price_ss)
    return (numerator / denominator if denominator else 0.0), len(pairs)


@app.get("/api/v1/sentiment/health")
def health() -> dict[str, str]:
    """Return API and provider readiness without making an upstream request."""
    return {"status": "ok", "quote_provider": "yfinance"}


@app.get("/api/v1/sentiment/quote/{ticker}")
async def get_quote(ticker: str) -> dict[str, Any]:
    """Return one normalized quote, cached briefly to reduce upstream requests."""
    try:
        symbol = normalize_ticker(ticker)
    except InvalidTicker as exc:
        raise HTTPException(status_code=422, detail=str(exc)) from exc
    return await _load_cached_quote(symbol)


@app.get("/api/v1/market/quotes")
async def get_market_quotes(tickers: str) -> dict[str, Any]:
    """Return up to 20 quotes; report per-symbol failures without losing the batch."""
    requested = list(dict.fromkeys(
        ticker.strip() for ticker in tickers.split(",") if ticker.strip()
    ))
    if not requested:
        raise HTTPException(
            status_code=422,
            detail="Provide at least one comma-separated ticker.",
        )
    if len(requested) > 20:
        raise HTTPException(
            status_code=422,
            detail="A maximum of 20 tickers is allowed per request.",
        )

    try:
        symbols = [normalize_ticker(ticker) for ticker in requested]
    except InvalidTicker as exc:
        raise HTTPException(status_code=422, detail=str(exc)) from exc

    semaphore = asyncio.Semaphore(4)

    async def fetch_one(symbol: str) -> dict[str, Any]:
        async with semaphore:
            try:
                return await _load_cached_quote(symbol)
            except HTTPException as exc:
                return {"ticker": symbol, "error": exc.detail}

    results = await asyncio.gather(*(fetch_one(symbol) for symbol in symbols))
    return {"quotes": results, "count": len(results)}


@app.get("/api/v1/sentiment/ticker/{ticker}")
async def get_details(
    ticker: str,
    start: str | None = None,
    end: str | None = None,
) -> dict[str, Any]:
    """Return company metadata, valuation ratios and daily historical prices."""
    try:
        symbol = normalize_ticker(ticker)
    except InvalidTicker as exc:
        raise HTTPException(status_code=422, detail=str(exc)) from exc

    if bool(start) != bool(end):
        raise HTTPException(
            status_code=422,
            detail="Both start and end dates are required for a custom range.",
        )

    try:
        stock = yf.Ticker(symbol)
        if start and end:
            history = await asyncio.wait_for(
                asyncio.to_thread(
                    lambda: stock.history(
                        start=start, end=end, interval="1d", auto_adjust=False
                    )
                ),
                timeout=15.0,
            )
        else:
            history = await asyncio.wait_for(
                asyncio.to_thread(
                    lambda: stock.history(
                        period="1mo", interval="1d", auto_adjust=False
                    )
                ),
                timeout=15.0,
            )

        history_rows: list[dict[str, Any]] = []
        if history is not None and not history.empty:
            for index, row in history.iterrows():
                close = float(row["Close"])
                try:
                    raw_volume = float(row.get("Volume", 0) or 0)
                    volume = int(raw_volume) if math.isfinite(raw_volume) else 0
                except (TypeError, ValueError, OverflowError):
                    volume = 0
                history_rows.append({
                    "time": index.strftime("%Y-%m-%d"),
                    "value": round(close, 6),
                    "volume": volume,
                })

        try:
            info = await asyncio.wait_for(
                asyncio.to_thread(lambda: stock.info),
                timeout=12.0,
            )
            info = info or {}
        except Exception as exc:
            logger.info("Company metadata unavailable for %s: %s", symbol, exc)
            info = {}

        currency = info.get("currency")
        if not currency:
            currency = "INR" if symbol.endswith((".NS", ".BO")) else "USD"

        return _sanitize({
            "ticker": symbol,
            "name": info.get("longName", symbol),
            "sector": info.get("sector", "N/A"),
            "industry": info.get("industry", "N/A"),
            "currency": currency,
            "summary": info.get("longBusinessSummary", "N/A"),
            "stats": {
                "Market Cap": info.get("marketCap"),
                "P/E Ratio": info.get("trailingPE"),
                "Forward P/E": info.get("forwardPE"),
                "Dividend Yield": info.get("dividendYield"),
                "Beta": info.get("beta"),
                "52W High": info.get("fiftyTwoWeekHigh"),
                "52W Low": info.get("fiftyTwoWeekLow"),
                "Analyst Target": info.get("targetMeanPrice"),
                "Recommendation": str(
                    info.get("recommendationKey", "N/A")
                ).upper(),
                "Short Ratio": info.get("shortRatio"),
                "Debt/Equity": info.get("debtToEquity"),
            },
            "history": history_rows,
        })
    except HTTPException:
        raise
    except Exception as exc:
        logger.exception("Company data fetch failed for %s", symbol)
        raise HTTPException(
            status_code=502,
            detail="Company data is unavailable from Yahoo Finance.",
        ) from exc


@app.get("/api/v1/sentiment/news/{ticker}")
async def get_news(ticker: str) -> dict[str, Any]:
    """Return normalized Yahoo headlines with VADER sentiment and price correlation."""
    try:
        symbol = normalize_ticker(ticker)
        stock = yf.Ticker(symbol)
        news = await _fetch_news(stock)

        if not news:
            return {
                "news": [],
                "time_series": [],
                "correlation": 0.0,
                "sample_size": 0,
            }

        groups: dict[str, list[float]] = {}
        for item in news:
            day = datetime.fromtimestamp(
                item["timestamp"], tz=timezone.utc
            ).strftime("%Y-%m-%d")
            groups.setdefault(day, []).append(item["sentiment"]["score"])

        sentiment_by_day = {
            day: sum(scores) / len(scores)
            for day, scores in groups.items()
        }
        time_series = [
            {"time": day, "value": round(score, 4)}
            for day, score in sorted(sentiment_by_day.items())
        ]

        price_returns: dict[str, float] = {}
        try:
            history = await asyncio.wait_for(
                asyncio.to_thread(
                    lambda: stock.history(
                        period="1mo", interval="1d", auto_adjust=False
                    )
                ),
                timeout=15.0,
            )
            if history is not None and not history.empty and "Close" in history:
                closes = history["Close"].dropna()
                for index in range(1, len(closes)):
                    previous = float(closes.iloc[index - 1])
                    current = float(closes.iloc[index])
                    if previous:
                        day = closes.index[index].strftime("%Y-%m-%d")
                        price_returns[day] = (current / previous) - 1.0
        except Exception as exc:
            logger.info("Price correlation unavailable for %s: %s", symbol, exc)

        correlation, sample_size = _correlation(
            sentiment_by_day, price_returns
        )
        average_score = sum(
            item["sentiment"]["score"] for item in news
        ) / len(news)
        now = datetime.now(timezone.utc)
        sentiment_cache[symbol] = {
            "latest": {
                "ticker": symbol,
                "score": average_score,
                "timestamp": now.isoformat(),
            },
            "historical": [{
                "ticker": symbol,
                "score": average_score,
                "timestamp": now.isoformat(),
                "volume": len(news),
            }],
        }

        return _sanitize({
            "news": news,
            "time_series": time_series,
            "correlation": correlation,
            "sample_size": sample_size,
        })
    except InvalidTicker as exc:
        raise HTTPException(status_code=422, detail=str(exc)) from exc
    except HTTPException:
        raise
    except Exception as exc:
        logger.exception("News fetch failed for %s", ticker)
        raise HTTPException(
            status_code=502,
            detail="News or price history is unavailable from Yahoo Finance.",
        ) from exc


@app.get("/api/v1/sentiment/fallback/sentiment/{ticker}")
async def get_fallback(ticker: str) -> dict[str, Any]:
    """Return the latest sentiment cached by this backend instance."""
    try:
        symbol = normalize_ticker(ticker)
    except InvalidTicker as exc:
        raise HTTPException(status_code=422, detail=str(exc)) from exc
    cached = sentiment_cache.get(symbol, {})
    return {
        "latest": cached.get("latest"),
        "historical": cached.get("historical", []),
    }


async def process_ticker_logic(ticker: str) -> None:
    """Refresh the instance-local sentiment cache for a symbol."""
    await get_news(ticker)


@app.post("/api/v1/sentiment/process/{ticker}")
async def process_ticker(
    ticker: str,
    background_tasks: BackgroundTasks,
) -> dict[str, str]:
    """Queue a sentiment refresh for a ticker and return immediately."""
    try:
        symbol = normalize_ticker(ticker)
    except InvalidTicker as exc:
        raise HTTPException(status_code=422, detail=str(exc)) from exc
    background_tasks.add_task(process_ticker_logic, symbol)
    return {"message": "Processing"}
