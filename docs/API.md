# HTTP API

The browser frontend and FastAPI application are deployed together on Vercel. All API responses are JSON. Paths below are mounted under the same origin as the frontend.

| Route | Purpose |
|---|---|
| GET /api/v1/sentiment/health | Lightweight API readiness check. |
| GET /api/v1/sentiment/quote/{ticker} | One normalized Yahoo Finance quote. |
| GET /api/v1/market/quotes | Batch quote lookup for up to 20 symbols. |
| GET /api/v1/sentiment/ticker/{ticker} | Company metadata, valuation statistics and daily price history. |
| GET /api/v1/sentiment/news/{ticker} | Yahoo Finance headlines, VADER scores and sentiment/price correlation. |
| GET /api/v1/sentiment/fallback/sentiment/{ticker} | Latest sentiment held by the current backend instance. |
| POST /api/v1/sentiment/process/{ticker} | Queue a best-effort sentiment refresh. |

## Quote response

The single quote and batch quote endpoints use the same quote fields:

- `ticker`, `price`, `previous_close`
- `change`, `change_amount`, `change_percent`
- `currency`, `market_state`, `market_timestamp`
- `retrieved_at`, `source`, `cached`

The `change` field is a percentage for compatibility with the existing terminal UI. See [market-data boundaries and caching](MARKET_DATA.md).

## Operational semantics

- Quote caching is process-local and lasts 20 seconds. It is a rate-control measure, not durable storage.
- Sentiment cache data is also process-local. A serverless cold start can clear it.
- Yahoo Finance fields may be missing for some symbols; the API returns HTTP 502 when no usable quote is available.
- The API does not provide an order book, exchange-direct feed, trading execution or guaranteed real-time prices.
