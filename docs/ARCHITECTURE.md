# Architecture

## Keep the runtime small

FinVision has one application deployment target: **Vercel**.

- **Frontend:** React + Vite static build.
- **Application API:** one FastAPI Python function in `server/main.py`.
- **Market data:** yfinance behind `server/market_data.py`.
- **Headline sentiment:** VADER only, behind `server/sentiment.py`.
- **Financial modelling package:** Rust engine in `finmodel/`, PyO3 bridge in `finmodel-python/`, Python package in `python/`.
- **Quality automation:** one GitHub Actions CI workflow, one tag-driven PyPI release workflow, and the local documentation crawler.

The Vite development server proxies `/api` to FastAPI on port 8086. Production serves the frontend and API from the same Vercel project and origin.

## Explicitly not part of the runtime

The application does not require a separate Node sentiment sidecar, OpenRun service, Docker backend, Finnhub stream, Reddit crawler, Firebase client SDK or Firestore database. Those were removed because the current frontend/API flow did not consume their persisted or streamed outputs. The implementation now keeps sentiment in the active API process.

The quote and sentiment caches are intentionally ephemeral. They are not a database and must not be treated as durable history. Add persistent storage only when a user-facing workflow actually requires it.

## Data flow

1. React calls the FastAPI routes through same-origin `/api/v1/*`.
2. FastAPI validates the ticker and delegates provider calls to `market_data.py`.
3. The yfinance adapter normalizes quotes, previous close, daily percentage change, currency and timestamps.
4. A 20-second in-process quote cache reduces duplicate upstream calls. Batch requests are limited to four concurrent upstream calls.
5. News headlines are scored locally by VADER. No remote model server or transformer download is required.
6. Rust remains the calculation authority for the standalone financial modelling library; the market-data API does not duplicate its calculations.

## Failure boundaries

- A failed symbol in a batch quote request returns an error for that symbol without discarding successful symbols.
- Upstream quote timeouts map to HTTP 504; unavailable data maps to HTTP 502; malformed tickers map to HTTP 422.
- Quote/source timestamps are returned explicitly. yfinance does not guarantee exchange-direct or real-time data.
- VADER is a general-purpose lexicon model, not a finance-trained model. Its score is an indicative headline signal, not a trading recommendation.
- The documentation crawler has no network dependency. It checks that API routes, Python public exports and Rust modules are documented, and that local Markdown links resolve.
