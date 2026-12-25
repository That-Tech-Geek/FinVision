# Contributing to FinVision

## Repository structure

- `src/`: React/Vite terminal.
- `server/`: FastAPI backend, ingestion and market-data adapters.
- `finmodel/`: deterministic Rust financial-model engine.
- `finmodel-python/` and `python/`: PyO3 bridge and the published `finvision` Python distribution.
- `.github/workflows/ci.yml`: required continuous-integration gates.
- `.github/workflows/release.yml`: version-tagged PyPI release pipeline.

## Local setup (Windows)

Prerequisites: Git, Node.js 22+, Python 3.11, and the stable Rust toolchain.

From the repository root, run:

```powershell
./scripts/setup-dev.ps1
```

Then start the React app and FastAPI backend together:

```powershell
npm run dev
```

Vite serves the frontend on port 8081 and proxies `/api` requests to FastAPI on port 8086.

## Quality checks

Run the checks relevant to your change before opening a pull request:

```powershell
npm run lint
npm run build
cargo fmt --manifest-path finmodel/Cargo.toml --all -- --check
cargo test --manifest-path finmodel/Cargo.toml --all-targets
cargo clippy --manifest-path finmodel/Cargo.toml --all-targets -- -D warnings
server/.venv/Scripts/python.exe -m pytest server
```

For the Python package, activate `python/.venv` and run:

```powershell
python -m pytest python/tests
```

## Branch and release flow

1. Create a short-lived branch from `main` using `feat/`, `fix/`, or `docs/`.
2. Keep pull requests focused and include test evidence.
3. The `CI required` check must pass before merge.
4. Merge to `main` only after `CI required` passes. Vercel handles its connected frontend deployment; the OpenRun backend reload runs after CI only when backend files change and `OPENRUN_HOST` plus `OPENRUN_ADMIN_TOKEN` are configured as repository Actions secrets.
5. For a Python package release, update all three version declarations, merge the release change, and push a matching `vX.Y.Z` tag. The release workflow validates the tag, builds and checks distributions, then publishes through PyPI Trusted Publishing.

Do not create a tag for a version that is already on PyPI.

## Market-data boundary

The backend quote endpoint uses yfinance and exposes the provider and retrieval timestamps in every response. Yahoo Finance/yfinance data must not be represented as guaranteed real-time data. The yfinance project states that the Yahoo Finance API is intended for personal use; review Yahoo's terms and obtain suitable licensed data before using quotes in a commercial product, redistributing them, or making trading/execution decisions. See the [yfinance project notice](https://pypi.org/project/yfinance/).

The quote adapter is isolated in `server/market_data.py`. Keep provider-specific calls there and keep route handlers focused on HTTP, caching and error mapping.
