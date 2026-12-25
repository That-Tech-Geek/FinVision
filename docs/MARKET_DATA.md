# Market data and quote API

## Provider boundary

The adapter in `server/market_data.py` is the only module that calls yfinance for quotes. It normalizes Yahoo's available market price, previous close, percentage and absolute change, currency and provider timestamp. Keep provider-specific code behind this adapter so a licensed provider can replace it without changing the API contract.

Yahoo Finance data is not guaranteed to be real-time, exchange-direct, execution-grade or suitable for redistribution. Review the provider's terms before commercial use or redistribution. Use a licensed feed for a commercial product or execution workflow.

## Endpoints

### Single quote

`GET /api/v1/sentiment/quote/{ticker}`

### Watchlist batch

`GET /api/v1/market/quotes?tickers=AAPL,MSFT,^GSPC,RELIANCE.NS`

The batch endpoint accepts up to 20 unique symbols, caps concurrent provider requests at four and returns a per-symbol error without discarding successful quotes.

Common crypto aliases `BTC`, `ETH`, `SOL` and `DOGE` are normalized to Yahoo Finance's `-USD` pairs.

The response contract is documented in [API.md](API.md).

## Caching and failure behavior

Quotes are cached in process memory for 20 seconds. The dashboard refreshes the selected quote every 30 seconds and its watchlist every 60 seconds. Cache entries are per backend instance and disappear on a serverless cold start; this cache reduces duplicate calls, it is not durable storage or a freshness guarantee.

Invalid symbols return HTTP 422, upstream timeouts return HTTP 504, and unavailable provider data returns HTTP 502. If Yahoo does not supply a usable price in its metadata, the adapter falls back to recent daily history.

## Testing

Quote normalization and failure handling use injected fake ticker objects. CI does not call Yahoo Finance, so provider outages do not make unit tests flaky.
