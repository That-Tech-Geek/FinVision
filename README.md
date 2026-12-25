# FinVision

FinVision is a financial-market research terminal with a React/Vite frontend and a Python/FastAPI data backend. The repository is being extended with **finmodel**, a standalone Rust library for deterministic three-statement modeling and DCF valuation.

## Repository layout

- `src/` — existing React/Vite terminal UI.
- `server/` and `api/` — existing FastAPI and serverless API components.
- `finmodel/` — Rust crate under development; designed as a pure modeling engine with no dependency on the web stack.
- `docs/FINMODEL_IMPLEMENTATION_PLAN.md` — phased delivery plan and acceptance gates.
- `docs/FINMODEL_SOTA_CHECKLIST.md` — accounting, numerical, Rust, and release-readiness checklist.
- `docs/FINMODEL_SPEC_REVIEW.md` — specification ambiguities and correctness issues to resolve before they become API behavior.

## Direction

The existing FinVision terminal is preserved while the modeling engine is built and verified independently. The core crate will not depend on QuantLib, Polars, ndarray, or other quant/analytics libraries. Integration with the web application is a later, separate decision.

## Current status

The `feat/finmodel-rust-overhaul` branch now contains the initial Rust AST/model/solver, debt schedule, DCF/WACC/sensitivity modules, a seven-year example, regression tests, and a dedicated Rust CI workflow. The stable Rust CI gates passed on code commit `80f4c600` (format, tests, Clippy, docs, and example). The branch remains in draft review and the crate is not being represented as production-ready.

See [the implementation plan](docs/FINMODEL_IMPLEMENTATION_PLAN.md) before starting implementation.
