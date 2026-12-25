# Contributing to FinVision

## Repository structure

- `src/`: React/Vite terminal.
- `server/`: the single FastAPI application, yfinance adapter and sentiment scorer.
- `finmodel/`: deterministic Rust financial-model engine.
- `finmodel-python/` and `python/`: PyO3 bridge and published `finvision` Python distribution.
- `.github/workflows/ci.yml`: repository quality gates.
- `.github/workflows/release.yml`: version-tagged PyPI publishing.
- `scripts/docs_crawler.py`: source/documentation coverage and local-link checks.

## Local setup (Windows)

Prerequisites: Git, Node.js 22+, Python 3.11 and the stable Rust toolchain.

Run once:

```powershell
./scripts/setup-dev.ps1
```

Then start the frontend and backend together:

```powershell
npm run dev
```

Vite serves the frontend on port 8081 and proxies `/api` requests to FastAPI on port 8086. The application uses one Python dependency file at the repository root: `requirements.txt`.

## Quality checks

```powershell
npm run lint
npm run build
cargo fmt --manifest-path finmodel/Cargo.toml --all -- --check
cargo test --manifest-path finmodel/Cargo.toml --all-targets
cargo clippy --manifest-path finmodel/Cargo.toml --all-targets -- -D warnings
server/.venv/Scripts/python.exe -m pytest server
python scripts/docs_crawler.py --check
```

For the Python package, activate `python/.venv` and run:

```powershell
python -m pytest python/tests
```

## Branch and release flow

1. Create a short-lived branch from `main` using `feat/`, `fix/` or `docs/`.
2. Keep pull requests focused and include test evidence.
3. Require the `CI required` check before merging.
4. Vercel automatically builds previews for pull requests and production deployments from the connected production branch. There is no second backend host to deploy.
5. For a Python package release, update all three version declarations, merge the release change and push a matching `vX.Y.Z` tag. The release workflow validates the tag, builds and checks distributions, then publishes through PyPI Trusted Publishing.

Do not create a tag for a version that is already on PyPI.

## Documentation rules

- Add a short docstring to every FastAPI route.
- Update `docs/API.md` whenever a route is added, removed or changes contract.
- Update `python/README.md` when `finvision_model.__all__` changes.
- Update `finmodel/README.md` when public Rust modules change.
- Keep local Markdown links valid.

The crawler checks these rules without network access:

```powershell
python scripts/docs_crawler.py --check
```

## Market-data boundary

The quote API uses yfinance and returns source and retrieval timestamps. Yahoo Finance data must not be described as guaranteed real-time or exchange-direct. Review the provider terms before commercial use or redistribution. See [market-data documentation](docs/MARKET_DATA.md).
