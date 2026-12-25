# Market data and quote API

## Provider boundary

The current market-data adapter is `server/market_data.py`. It uses yfinance to access Yahoo Finance data. Keep provider-specific code behind this adapter so a licensed market-data provider can be added without changing the frontend or API response contract.

The quotes are for research and development. Do not describe them as guaranteed real-time, exchange-direct, execution-grade, or suitable for redistribution. Check the Yahoo Finance and yfinance terms before using this source in a commercial product.

## Endpoints

### Single quote

`GET /api/v1/sentiment/quote/{ticker}`

Example:

```http
GET /api/v1/sentiment/quote/AAPL
```

The response includes:

- `ticker`, `price`, `previous_close`
- `change` and `change_percent` (percentage, retained for the existing UI)
- `change_amount`
- `currency`, `market_state`
- `market_timestamp` (provider timestamp, when supplied)
- `retrieved_at` (FinVision retrieval timestamp)
- `source` (`yfinance`) and `cached`

### Watchlist batch

`GET /api/v1/market/quotes?tickers=AAPL,MSFT,^GSPC,RELIANCE.NS`

The endpoint accepts up to 20 unique ticker symbols. It returns a `quotes` array and a count. Individual provider failures are represented as an `error` field on that ticker's item, so one failed symbol does not discard successful quotes.

## Caching and request limits

Quotes are cached in process memory for 20 seconds. The batch endpoint limits concurrent upstream requests to four. The frontend refreshes the watchlist once per minute and the selected ticker every 30 seconds.

This cache is per running backend instance. It is not shared between serverless instances, does not persist across restarts, and is not a guarantee of provider freshness. A future multi-instance deployment should move caching to a shared service such as Redis.

## Tests

Quote normalization is tested with an injected fake ticker. Tests do not call Yahoo Finance and therefore remain deterministic and suitable for CI.
