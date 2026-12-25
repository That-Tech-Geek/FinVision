"""Yahoo Finance quote adapter.

This module isolates yfinance from the rest of the API so the provider can be
replaced without changing the response contract.
"""

from __future__ import annotations

import math
import re
from datetime import datetime, timezone
from typing import Any, Callable

_SYMBOL_RE = re.compile(r"^[A-Z0-9^=.-]{1,32}$")

_CRYPTO_ALIASES = {
    "BTC": "BTC-USD",
    "ETH": "ETH-USD",
    "SOL": "SOL-USD",
    "DOGE": "DOGE-USD",
}


class InvalidTicker(ValueError):
    """Raised when a symbol is not a supported Yahoo Finance ticker."""


class QuoteUnavailable(RuntimeError):
    """Raised when the provider cannot produce a usable quote."""


def normalize_ticker(symbol: str) -> str:
    normalized = symbol.strip().upper()
    normalized = _CRYPTO_ALIASES.get(normalized, normalized)
    if not normalized or not _SYMBOL_RE.fullmatch(normalized):
        raise InvalidTicker(
            "Ticker must contain only letters, digits, '.', '^', '=' or '-'."
        )
    return normalized


def _finite_number(value: Any) -> float | None:
    if value is None or isinstance(value, bool):
        return None
    try:
        number = float(value)
    except (TypeError, ValueError, OverflowError):
        return None
    return number if math.isfinite(number) else None


def _first_number(data: dict[str, Any], *keys: str) -> float | None:
    for key in keys:
        value = _finite_number(data.get(key))
        if value is not None:
            return value
    return None


def _iso_market_timestamp(value: Any) -> str | None:
    timestamp = _finite_number(value)
    if timestamp is None or timestamp <= 0:
        return None
    try:
        return datetime.fromtimestamp(timestamp, tz=timezone.utc).isoformat()
    except (OverflowError, OSError, ValueError):
        return None


def get_yfinance_quote(
    symbol: str,
    ticker_factory: Callable[[str], Any] | None = None,
) -> dict[str, Any]:
    """Return a normalized quote without assuming it is real-time or delayed.

    ticker_factory is injectable so tests never need a network connection.
    """
    ticker_symbol = normalize_ticker(symbol)

    if ticker_factory is None:
        try:
            import yfinance as yf
        except ImportError as exc:
            raise QuoteUnavailable(
                "yfinance is not installed; install server/requirements.txt"
            ) from exc
        ticker_factory = yf.Ticker

    try:
        ticker = ticker_factory(ticker_symbol)
    except Exception as exc:
        raise QuoteUnavailable(
            "Yahoo Finance could not initialize this ticker."
        ) from exc

    try:
        info = ticker.info or {}
    except Exception:
        info = {}
    if not isinstance(info, dict):
        info = {}

    price = _first_number(info, "regularMarketPrice", "currentPrice", "navPrice")
    previous_close = _first_number(
        info, "regularMarketPreviousClose", "previousClose"
    )

    # info can be incomplete for indices, funds and some international symbols.
    # Daily history is a fallback, not a second mandatory request.
    if price is None or previous_close is None:
        try:
            history = ticker.history(
                period="5d",
                interval="1d",
                auto_adjust=False,
                timeout=10,
            )
            closes = []
            if history is not None and not history.empty and "Close" in history:
                closes = [
                    number
                    for value in history["Close"].dropna().tolist()
                    if (number := _finite_number(value)) is not None
                ]
            if price is None and closes:
                price = closes[-1]
            if previous_close is None and len(closes) >= 2:
                previous_close = closes[-2]
        except Exception:
            pass

    if price is None:
        raise QuoteUnavailable(
            f"No usable quote data was returned for {ticker_symbol}."
        )

    change_amount = (
        price - previous_close if previous_close is not None else None
    )
    change_percent = (
        (change_amount / previous_close) * 100
        if change_amount is not None and previous_close not in (None, 0)
        else None
    )

    currency = info.get("currency")
    if not currency:
        currency = "INR" if ticker_symbol.endswith((".NS", ".BO")) else "USD"

    now = datetime.now(timezone.utc)
    return {
        "ticker": ticker_symbol,
        "price": round(price, 6),
        "previous_close": (
            round(previous_close, 6) if previous_close is not None else None
        ),
        # Keep change as a percentage for compatibility with the existing UI.
        "change": round(change_percent, 6) if change_percent is not None else None,
        "change_amount": (
            round(change_amount, 6) if change_amount is not None else None
        ),
        "change_percent": (
            round(change_percent, 6) if change_percent is not None else None
        ),
        "currency": str(currency),
        "market_state": info.get("marketState"),
        "market_timestamp": _iso_market_timestamp(info.get("regularMarketTime")),
        "retrieved_at": now.isoformat(),
        "source": "yfinance",
    }
