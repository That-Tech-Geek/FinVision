# FinVision

FinVision is a financial-market research terminal with a React/Vite frontend and a Python/FastAPI data backend. The repository is being extended with **finmodel**, a standalone Rust library for deterministic three-statement modeling and DCF valuation.

## Repository layout

- `src/` — existing React/Vite terminal UI.
- `server/` and `api/` — existing FastAPI and serverless API components.
- `finmodel/` — Rust calculation engine for the model solver, debt schedule, and valuation.
- `finmodel-python/` — PyO3 native bridge exposing the Rust engine to Python.
- `python/` — `finvision` Python distribution (import namespace `finvision_model`) with NumPy, pandas, and Plotly integrations.
- `docs/FINMODEL_IMPLEMENTATION_PLAN.md` — phased delivery plan and acceptance gates.
- `docs/FINMODEL_SOTA_CHECKLIST.md` — accounting, numerical, Rust, and release-readiness checklist.
- `docs/FINMODEL_SPEC_REVIEW.md` — specification ambiguities and correctness issues to resolve before they become API behavior.

## Direction

The existing FinVision terminal is preserved while the modeling engine is built and verified independently. The core crate will not depend on QuantLib, Polars, ndarray, or other quant/analytics libraries. Integration with the web application is a later, separate decision.

## Current status

- The Rust modelling engine and PyO3 bridge are built and tested through the repository CI workflow.
- The Python distribution `finvision` is published on PyPI; the import namespace is `finvision_model`.
- The FastAPI single-quote and watchlist batch endpoints use an isolated yfinance adapter at `server/market_data.py`. Quote responses include source/retrieval timestamps; the watchlist refreshes from Yahoo Finance instead of displaying synthetic prices. See [market-data API notes](docs/MARKET_DATA.md).
- Pull requests run frontend, Rust, Python and backend checks through [FinVision CI](.github/workflows/ci.yml). The stable aggregate check is named `CI required`. OpenRun backend reloads run only after that gate passes and only when backend files change; they require `OPENRUN_HOST` and `OPENRUN_ADMIN_TOKEN` repository secrets.
- PyPI publishing is separate and triggered by a matching `vX.Y.Z` tag or an explicit manual dispatch.

For local setup and contribution rules, see [CONTRIBUTING.md](CONTRIBUTING.md). Python library documentation: [python/README.md](python/README.md). Python integration plan: [docs/PYTHON_LIBRARY_PLAN.md](docs/PYTHON_LIBRARY_PLAN.md). See [the Rust implementation plan](docs/FINMODEL_IMPLEMENTATION_PLAN.md) for the underlying engine.

Market-data note: yfinance accesses Yahoo Finance's publicly available interfaces. It is not a licensed real-time data feed; review the provider's terms before commercial use or redistribution.
