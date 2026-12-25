import logging
import os
import sys
import json
import asyncio
import time
from contextlib import asynccontextmanager
from datetime import datetime, timezone
from typing import List, Dict, Any, Optional

import httpx
from fastapi import FastAPI, HTTPException, BackgroundTasks
from fastapi.middleware.cors import CORSMiddleware
from pydantic import BaseModel
import yfinance as yf
import firebase_admin
from firebase_admin import credentials
from google.cloud.firestore import AsyncClient
from textblob import TextBlob
from vaderSentiment.vaderSentiment import SentimentIntensityAnalyzer

vader_analyzer = SentimentIntensityAnalyzer()

# Aggressive path resolution for Vercel
_current_dir = os.path.dirname(os.path.abspath(__file__))
if _current_dir not in sys.path:
    sys.path.insert(0, _current_dir)

from ingestion import IngestionEngine, SentimentProcessor, KeyRotator
from market_data import InvalidTicker, QuoteUnavailable, get_yfinance_quote, normalize_ticker
from stealth_utils import get_reddit_compliance_ua, get_stealth_headers

# --- Logging ---
logging.basicConfig(level=logging.INFO, format="%(asctime)s [%(levelname)s] %(message)s")
logger = logging.getLogger("finvision")

# --- Globals ---
db = None
ingestion_engine = None
sentiment_processor = None # Lazy loaded
rest_key_rotator = None # Global for quote cycling

SENTIMENT_CACHE = {
    "latest": {},
    "historical": {},
    "news": {}
}

# Short process-local cache: the dashboard polls more frequently than Yahoo
# should be queried. This is a best-effort cache, not a market-data store.
QUOTE_CACHE: Dict[str, tuple[float, Dict[str, Any]]] = {}
QUOTE_CACHE_TTL_SECONDS = 20.0

def get_processor():
    global sentiment_processor
    if sentiment_processor is None:
        sentiment_processor = SentimentProcessor()
    return sentiment_processor

# --- Firebase Init (Safe) ---
def init_firebase():
    global db
    if db: return db
    try:
        PROJECT_ID = os.getenv("GOOGLE_CLOUD_PROJECT", "finvision-68f62")
        sa_json = os.getenv("FIREBASE_SERVICE_ACCOUNT_JSON")
        if sa_json:
            try:
                info = json.loads(sa_json)
                if "private_key" in info:
                    info["private_key"] = info["private_key"].replace("\\n", "\n")
                cred = credentials.Certificate(info)
                if not firebase_admin._apps:
                    firebase_admin.initialize_app(cred)
                db = AsyncClient(project=info.get('project_id', PROJECT_ID))
                logger.info(f"✅ Firestore initialized via JSON (Project: {info.get('project_id')})")
                return db
            except Exception as j_err:
                logger.error(f"❌ JSON SA Parse Failed: {j_err}")
        
        sa_path = os.getenv("FIREBASE_SERVICE_ACCOUNT_PATH")
        if sa_path and os.path.exists(sa_path):
            cred = credentials.Certificate(sa_path)
            if not firebase_admin._apps:
                firebase_admin.initialize_app(cred)
            db = AsyncClient(project=PROJECT_ID)
            logger.info(f"✅ Firestore initialized via Path")
            return db
    except Exception as e:
        logger.error(f"Firebase init failed: {e}")
    return db

# --- Lifespan ---
@asynccontextmanager
async def lifespan(app: FastAPI):
    global ingestion_engine, rest_key_rotator
    init_firebase()
    
    TICKERS = ["AAPL", "MSFT", "GOOGL", "AMZN", "TSLA", "NVDA", "BTC", "ETH"]
    FINNHUB_KEYS = [os.getenv(f"FINNHUB_API_KEY_{i}") for i in range(1, 6)]
    FINNHUB_KEYS = [k for k in FINNHUB_KEYS if k] or [os.getenv("FINNHUB_API_KEY")]
    FINNHUB_KEYS = [k for k in FINNHUB_KEYS if k]
    
    rest_key_rotator = KeyRotator(FINNHUB_KEYS)

    if os.getenv("VERCEL") != "1":
        try:
            ingestion_engine = IngestionEngine(db, TICKERS, FINNHUB_KEYS)
            asyncio.create_task(ingestion_engine.start())
            logger.info("Ingestion Engine started")
        except Exception as e:
            logger.error(f"Ingestion start failed: {e}")
    else:
        logger.info("Skipping Ingestion Engine on Vercel")
        
    yield
    if ingestion_engine:
        try: ingestion_engine.stop()
        except: pass

app = FastAPI(title="FinVision Terminal API", lifespan=lifespan)
application = app

app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

# --- Logic ---
class TickerBatch(BaseModel):
    tickers: List[str]

async def process_ticker_logic(ticker: str):
    ticker = ticker.upper().strip()
    proc = get_processor()
    try:
        t = yf.Ticker(ticker)
        news = await asyncio.wait_for(asyncio.to_thread(lambda: t.news), timeout=10.0)
        titles = [n["title"] for n in news if n.get("title")]
        if not titles: return
        scores = [proc.analyze(title) for title in titles]
        avg_score = sum(scores) / len(scores)
        now = datetime.now(timezone.utc)
        SENTIMENT_CACHE["latest"][ticker] = {"ticker": ticker, "score": avg_score, "timestamp": now}
        if ticker not in SENTIMENT_CACHE["historical"]: SENTIMENT_CACHE["historical"][ticker] = []
        SENTIMENT_CACHE["historical"][ticker].append({"ticker": ticker, "score": avg_score, "timestamp": now, "volume": len(titles)})
        SENTIMENT_CACHE["historical"][ticker] = SENTIMENT_CACHE["historical"][ticker][-500:]
        if db:
            await db.collection("sentimentLatest").document(ticker).set({"ticker": ticker, "score": avg_score, "timestamp": now})
    except Exception as e:
        logger.error(f"Processing failed for {ticker}: {e}")

# --- API Endpoints ---
@app.get("/api/v1/sentiment/health")
def health():
    return {"status": "ok", "db": db is not None, "rotator": rest_key_rotator is not None}

async def _load_cached_quote(symbol: str) -> Dict[str, Any]:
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
            status_code=504, detail="Yahoo Finance quote request timed out."
        ) from exc
    except QuoteUnavailable as exc:
        logger.warning("Quote unavailable for %s: %s", symbol, exc)
        raise HTTPException(
            status_code=502, detail="Quote data is unavailable from Yahoo Finance."
        ) from exc

    QUOTE_CACHE[symbol] = (time.monotonic(), quote)
    return {**quote, "cached": False}


@app.get("/api/v1/sentiment/quote/{ticker}")
async def get_quote(ticker: str):
    try:
        symbol = normalize_ticker(ticker)
    except InvalidTicker as exc:
        raise HTTPException(status_code=422, detail=str(exc)) from exc
    return await _load_cached_quote(symbol)


@app.get("/api/v1/market/quotes")
async def get_market_quotes(tickers: str):
    requested = list(dict.fromkeys(
        ticker.strip() for ticker in tickers.split(",") if ticker.strip()
    ))
    if not requested:
        raise HTTPException(
            status_code=422, detail="Provide at least one comma-separated ticker."
        )
    if len(requested) > 20:
        raise HTTPException(
            status_code=422, detail="A maximum of 20 tickers is allowed per request."
        )

    try:
        symbols = [normalize_ticker(ticker) for ticker in requested]
    except InvalidTicker as exc:
        raise HTTPException(status_code=422, detail=str(exc)) from exc

    # Limit fan-out to avoid opening too many Yahoo Finance requests at once.
    semaphore = asyncio.Semaphore(4)

    async def fetch_one(symbol: str) -> Dict[str, Any]:
        async with semaphore:
            try:
                return await _load_cached_quote(symbol)
            except HTTPException as exc:
                return {"ticker": symbol, "error": exc.detail}

    results = await asyncio.gather(*(fetch_one(symbol) for symbol in symbols))
    return {"quotes": results, "count": len(results)}

def sanitize(obj):
    import math
    if isinstance(obj, dict):
        return {k: sanitize(v) for k, v in obj.items()}
    elif isinstance(obj, list):
        return [sanitize(x) for x in obj]
    elif isinstance(obj, float) and (math.isnan(obj) or math.isinf(obj)):
        return None
    return obj

@app.get("/api/v1/sentiment/ticker/{ticker}")
async def get_details(ticker: str, start: Optional[str] = None, end: Optional[str] = None):
    try:
        t_symbol = ticker.upper().strip()
        logger.info(f"Fetching details for {t_symbol} | Range: {start} to {end}")
        t = yf.Ticker(t_symbol)
        
        if start and end and start.strip() and end.strip():
            hist = await asyncio.to_thread(lambda: t.history(start=start, end=end))
        else:
            hist = await asyncio.to_thread(lambda: t.history(period="1mo"))
            
        history = []
        if not hist.empty:
            for idx, row in hist.iterrows():
                history.append({
                    "time": idx.strftime('%Y-%m-%d'),
                    "value": round(float(row["Close"]), 2),
                    "volume": int(row["Volume"])
                })
        
        logger.info(f"Retrieved {len(history)} data points for {t_symbol}")
        info = await asyncio.wait_for(asyncio.to_thread(lambda: t.info), timeout=15.0)
        res_data = {
            "ticker": ticker.upper(),
            "name": info.get("longName", ticker.upper()),
            "sector": info.get("sector", "N/A"),
            "industry": info.get("industry", "N/A"),
            "currency": (
                "INR" if ticker.upper().endswith(".NS") or ticker.upper().endswith(".BO") 
                else info.get("currency", "USD")
            ),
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
                "Recommendation": info.get("recommendationKey", "N/A").upper(),
                "Short Ratio": info.get("shortRatio"),
                "Debt/Equity": info.get("debtToEquity")
            },
            "history": history
        }
        return sanitize(res_data)
    except: raise HTTPException(status_code=502)

@app.get("/api/v1/sentiment/news/{ticker}")
async def get_news(ticker: str):
    ticker = ticker.upper().strip()
    try:
        t = yf.Ticker(ticker)
        news_data = await asyncio.wait_for(asyncio.to_thread(lambda: t.news), timeout=10.0)
        
        if not news_data:
            return {"news": [], "time_series": []}

        # Prepare items for bulk analysis
        news_items = []
        headlines = []
        for n in news_data:
            content = n.get('content', n)
            title = content.get('title', content.get('summary', ''))
            if not title: continue
            
            pub_date = content.get('pubDate', content.get('providerPublishTime'))
            ts = 0
            if isinstance(pub_date, int): ts = pub_date
            elif isinstance(pub_date, str):
                try: ts = datetime.fromisoformat(pub_date.replace('Z', '+00:00')).timestamp()
                except: ts = datetime.now().timestamp()
            else: ts = datetime.now().timestamp()

            item = {
                "title": title,
                "publisher": content.get('provider', {}).get('displayName', n.get('publisher', 'FINANCIAL NEWS')),
                "link": content.get('canonicalUrl', {}).get('url', n.get('link', '')),
                "timestamp": ts,
                "time": datetime.fromtimestamp(ts).strftime('%Y-%m-%d %H:%M')
            }
            news_items.append(item)
            headlines.append(title)

        # Bulk analyze via sidecar
        analyzed_results = []
        try:
            # Optimize for Vercel: use VERCEL_URL if available, otherwise local sidecar
            vercel_url = os.getenv("VERCEL_URL")
            sidecar_base = f"https://{vercel_url}" if vercel_url else "http://localhost:3001"
            # On Vercel, the endpoint is /api/analyze (from api/analyze.js)
            # Locally, it's /analyze (from server.mjs)
            sidecar_endpoint = f"{sidecar_base}/api/analyze" if vercel_url else f"{sidecar_base}/analyze"
            
            async with httpx.AsyncClient() as client:
                # Use bulk endpoint with 'headlines'
                resp = await client.post(sidecar_endpoint, json={"headlines": headlines}, timeout=30.0)
                if resp.status_code == 200:
                    analyzed_results = resp.json()
                else:
                    logger.error(f"Sidecar returned {resp.status_code}: {resp.text}")
                    analyzed_results = [{"sentiment": "neutral", "score": 0.5} for _ in headlines]
        except Exception as e:
            logger.error(f"Sidecar analysis failed: {e}")
            # Fallback
            analyzed_results = [{"sentiment": "neutral", "score": 0.5} for _ in headlines]

        # Combine results and group by date
        final_news = []
        date_groups = {}
        
        # Fetch historical prices for correlation
        hist = ticker_obj.history(period="1mo")
        price_changes = hist['Close'].pct_change().dropna().to_dict()

        for i, item in enumerate(news_items):
            analysis = analyzed_results[i] if i < len(analyzed_results) else {"sentiment": "neutral", "score": 0.0}
            score = float(analysis.get('score', 0.0))
            label = analysis.get('sentiment', 'neutral').lower()

            if label == 'neutral' or abs(score) < 0.01:
                v_score = vader_analyzer.polarity_scores(item['title'])['compound']
                b_score = TextBlob(item['title']).sentiment.polarity
                score = (v_score * 0.7) + (b_score * 0.3)
                label = 'positive' if score > 0.05 else ('negative' if score < -0.05 else 'neutral')

            sentiment_obj = {"score": score, "label": label}
            item["sentiment"] = sentiment_obj
            final_news.append(item)

            dt_str = datetime.fromtimestamp(item['timestamp']).strftime('%Y-%m-%d')
            if dt_str not in date_groups:
                date_groups[dt_str] = {"sum": 0, "count": 0}
            date_groups[dt_str]["sum"] += score
            date_groups[dt_str]["count"] += 1

        # Generate time series and Correlation
        time_series = []
        s_vals = []
        p_vals = []
        for d in sorted(date_groups.keys()):
            avg_s = date_groups[d]["sum"] / date_groups[d]["count"]
            time_series.append({"time": d, "value": round(avg_s, 4)})
            for p_date, p_change in price_changes.items():
                if p_date.strftime('%Y-%m-%d') == d:
                    s_vals.append(avg_s)
                    p_vals.append(p_change)
                    break

        correlation = 0.0
        if len(s_vals) > 2:
            try:
                mean_s = sum(s_vals)/len(s_vals)
                mean_p = sum(p_vals)/len(p_vals)
                num = sum((s - mean_s) * (p - mean_p) for s, p in zip(s_vals, p_vals))
                den = (sum((s - mean_s)**2 for s in s_vals) * sum((p - mean_p)**2 for p in p_vals))**0.5
                correlation = num / den if den != 0 else 0.0
            except: correlation = 0.0

        # Update global cache for aggregate display
        if final_news:
            total_score = sum(n["sentiment"]["score"] for n in final_news)
            avg_score = total_score / len(final_news)
            now = datetime.now(timezone.utc)
            SENTIMENT_CACHE["latest"][ticker] = {"ticker": ticker, "score": avg_score, "timestamp": now}
            if ticker not in SENTIMENT_CACHE["historical"]: SENTIMENT_CACHE["historical"][ticker] = []
            SENTIMENT_CACHE["historical"][ticker].append({"ticker": ticker, "score": avg_score, "timestamp": now, "volume": len(final_news)})
            SENTIMENT_CACHE["historical"][ticker] = SENTIMENT_CACHE["historical"][ticker][-500:]

        return sanitize({
            "news": final_news,
            "time_series": time_series,
            "correlation": correlation,
            "sample_size": len(s_vals)
        })
    except Exception as e:
        logger.error(f"get_news failed for {ticker}: {e}")
        return {"news": [], "time_series": [], "correlation": 0.0, "sample_size": 0}

@app.get("/api/v1/sentiment/fallback/sentiment/{ticker}")
async def get_fallback(ticker: str):
    t = ticker.upper()
    return {"latest": SENTIMENT_CACHE["latest"].get(t), "historical": SENTIMENT_CACHE["historical"].get(t, [])}

@app.post("/api/v1/sentiment/process/{ticker}")
async def process_ticker(ticker: str, background_tasks: BackgroundTasks):
    background_tasks.add_task(process_ticker_logic, ticker)
    return {"message": "Processing"}

if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8086)
