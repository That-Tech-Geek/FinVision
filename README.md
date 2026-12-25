# FinVision

FinVision is a financial-market research terminal and a standalone financial-modelling library.

## Stack

- **Application:** React + Vite frontend and one FastAPI API, deployed together on Vercel.
- **Market data:** yfinance through the isolated adapter in `server/market_data.py`.
- **Headline sentiment:** local VADER scoring in `server/sentiment.py`.
- **Modelling:** Rust engine in `finmodel/`, PyO3 bridge in `finmodel-python/`, and the published Python package `finvision` in `python/`.
- **Automation:** one unified GitHub Actions CI workflow, one PyPI tag-release workflow, and a dependency-free documentation crawler.

## Repository map

- `src/` — React/Vite terminal and charts.
- `server/main.py` — FastAPI routes for quotes, company data, news and sentiment.
- `server/market_data.py` — normalized yfinance quote adapter and provider boundary.
- `server/sentiment.py` — lightweight VADER headline scoring.
- `finmodel/` — Rust calculation engine for three-statement models, debt schedules, DCF, WACC and sensitivity.
- `finmodel-python/` and `python/` — PyO3 bridge and Python package.
- `docs/ARCHITECTURE.md` — runtime, data flow and failure boundaries.
- `docs/API.md` — HTTP API contract.
- `scripts/docs_crawler.py` — checks source-to-doc coverage and local Markdown links.

## Local development

On Windows, run `./scripts/setup-dev.ps1` once, then `npm run dev`. The frontend runs on port 8081 and Vite proxies API requests to FastAPI on port 8086.

See [CONTRIBUTING.md](CONTRIBUTING.md) for local checks and release conventions.

## Quality and releases

Pull requests run frontend lint/build, Rust format/tests/Clippy/docs, Python library tests across supported Python versions, backend tests and the documentation crawler through [FinVision CI](.github/workflows/ci.yml). The aggregate status check is named `CI required`.

The Python package release pipeline is separate and triggered by a matching `vX.Y.Z` tag or an explicit manual dispatch. The current PyPI package is [finvision](https://pypi.org/project/finvision/), imported as `finvision_model`.

## Data limitations

yfinance data is not guaranteed real-time or exchange-direct, and its terms must be reviewed before commercial use or redistribution. Sentiment is a lightweight general-purpose headline signal, not a finance-trained model. Application quote and sentiment caches are process-local and ephemeral.

See [market-data documentation](docs/MARKET_DATA.md) and [architecture notes](docs/ARCHITECTURE.md).
