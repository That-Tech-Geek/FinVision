# FinModel implementation plan

**Target:** `finmodel`, a stable-Rust library for integrated three-statement financial modeling, deterministic circularity resolution, debt schedules, DCF valuation, and sensitivity analysis.

**Status (25 December 2026):** The Rust engine and PyO3 bridge have been merged into the repository, and the Python distribution `finvision` v0.1.0 is published on PyPI. The stable-Rust checks run through the unified repository CI workflow. Green CI validates the current implementation, not a production-ready accounting product.

## Current implementation snapshot

| Area | State on branch | Remaining gate |
|---|---|---|
| Crate foundation / AST | Implemented | API/unit metadata ergonomics and broader edge-case review |
| Model builder / solution / solver | Implemented; CI tests pass | Additional deterministic/repeated-run and boundary tests |
| Debt schedule | Implemented with after-tax interest tax shield, facility cap, revolver repayment and cash sweep | Add minimum-cash and facility-exhaustion diagnostics; stress-test liquidity limits |
| DCF / WACC / sensitivity | Implemented; golden and monotonicity tests pass | Broader valuation domain and scenario review |
| Seven-year example | Executed successfully in CI; balance/cash checks and revenue-growth assertion pass | Review assumptions and historical-data provenance |
| CI workflow | Unified Rust, Python, backend, frontend and documentation gates | Keep CI green as changes continue |
| Terminal integration | Deferred | The independent `finvision` Python package is published; importing model workflows into the terminal remains a separate decision |

The status table describes code present on the branch, not a release claim. CI results are the source of truth for pass/fail gates.

## 1. Repository audit and transition decision

The existing `FinVision` repository is a React/Vite application with one FastAPI backend, deployed together through Vercel. Market data is accessed through a yfinance adapter. The modelling engine and Python package remain independently testable. The frontend occupies the root `src/` directory.

**Decision:** add the Rust crate at `finmodel/` rather than replacing root `src/` or deleting the existing terminal. This keeps the current product runnable while the financial engine remains independently testable. The PyO3 bridge exposes the engine to the published Python package; the web terminal does not import or duplicate the modelling formulas.

### Target crate layout

```text
finmodel/
  Cargo.toml
  README.md
  src/
    lib.rs
    error.rs
    period.rs
    statement.rs
    expr.rs
    item.rs
    model.rs
    solution.rs
    solve.rs
    debt.rs
    valuation/
      mod.rs
      dcf.rs
      wacc.rs
      sensitivity.rs
  examples/
    three_statement.rs
  tests/
    solver.rs
    three_statement.rs
    debt_circularity.rs
    dcf_golden.rs
```

## 2. Architecture contract

- Separate immutable model structure from solved values: `Model` is built once; `solve(&self)` returns a new `Solution`.
- Represent formulas as a typed expression AST, not closures or dynamically evaluated strings.
- Use `f64` for the core calculation surface; keep units and sign conventions documented.
- Keep the engine deterministic: stable item ordering, deterministic graph traversal, fixed tolerance and iteration limit, and no randomness or hidden network/data access.
- Keep the core dependency-light: `chrono` and `thiserror`; test dependencies are `approx` and `pretty_assertions`. Serde support is deferred until serialization contracts are defined.
- Never use `unsafe`; enforce `#![forbid(unsafe_code)]`.
- Return typed errors for invalid references, invalid inputs, and convergence failures. No library panics.

## 3. Delivery phases and gates

### Phase 0 — Specification closure

**Work**
- Resolve the issues in [SPEC_REVIEW](FINMODEL_SPEC_REVIEW.md).
- Lock period-offset semantics, dependency graph semantics, cycle iteration order, missing/invalid input behavior, debt waterfall, and FCFF definition.
- Confirm the public API and item naming convention before the crate implementation begins.

**Exit gate**
- [ ] All P0 specification decisions have an explicit resolution.
- [ ] Each decision is covered by a test or documented as a deliberate limitation.
- [ ] No unresolved accounting ambiguity is hidden inside an example formula.

### Phase 1 — Crate foundation and expression AST

**Work**
- Add the crate manifest, module layout, public exports, error type, annual periods, statements, item identifiers, item definitions, and AST.
- Implement expression constructors and recursive evaluation.
- Test arithmetic, negation, max/min, conditional expressions, reference offsets, division-by-zero behavior, and invalid references.

**Exit gate**
- [ ] `cargo check` succeeds on stable Rust.
- [ ] AST unit tests pass.
- [ ] `cargo doc` has no broken links.
- [ ] Public API documentation exists for every public item.

### Phase 2 — Immutable model, solution, and deterministic solver

**Work**
- Implement `ModelBuilder`, `Model`, `Solution`, name lookup, and CSV output.
- Validate period-series lengths and reject non-finite inputs/results.
- Build a deterministic Kahn ordering from same-period dependencies only.
- Feed unresolved cyclic nodes into the Gauss-Seidel pass in deterministic order; a partial topological order must never cause cyclic nodes to be skipped.
- Solve periods sequentially; prior-period references read finalized prior-period results.
- Record max iterations and convergence state; fail with `NoConvergence` after 100 iterations.

**Exit gate**
- [ ] The 2-item input/formula model solves in one iteration.
- [ ] Historical `Hybrid` values are preserved exactly and forecast values evaluate correctly.
- [ ] Forward and backward references follow the documented policy.
- [ ] A stable circular pair converges within tolerance.
- [ ] A divergent circular system returns `NoConvergence`, never a panic.
- [ ] Results are deterministic across repeated runs.

### Phase 3 — Debt schedule and integrated three statements

**Work**
- Implement term debt and revolver schedule wiring.
- Separate opening-balance interest (the default, non-circular convention) from the ending-balance circularity test.
- Add mandatory amortization caps, cash sweep caps, revolver draws, revolver repayments, optional facility limits, and residual cash treatment.
- Build historical-through-2024 / forecast-2025–2028 example periods.
- Link income statement, cash flow, debt, cash, and retained earnings.
- Add explicit balance sheet and cash reconciliation checks. Do not use an unexplained cash plug to hide a broken model.

**Exit gate**
- [ ] Debt does not become negative.
- [ ] Revolver draws only under the documented liquidity shortfall rule and never exceed an explicit facility limit, if a limit is configured.
- [ ] V2: surface facility exhaustion and unmet minimum-cash requirements as typed liquidity exceptions; v1 caps revolver draws but does not provide this diagnostic.
- [ ] Cash sweep cannot exceed post-amortization debt.
- [ ] Balance sheet check is zero within tolerance in every modeled period.
- [ ] Cash flow ending cash equals balance sheet cash in every modeled period.
- [ ] Historical values match provided inputs exactly.

### Phase 4 — DCF, WACC, sensitivity

**Work**
- Implement DCF input validation, explicit-period discounting, Gordon-growth terminal value, enterprise-to-equity bridge, and per-share value.
- Implement WACC helper and its capital-structure assumptions.
- Implement deterministic sensitivity grid and CSV rendering.
- Use a hand-calculated golden DCF fixture.
- Ensure the example supplies genuinely unlevered FCFF.

**Exit gate**
- [ ] Golden DCF outputs match independent hand calculations to the required tolerance.
- [ ] Invalid terminal-growth/WACC combinations return typed errors.
- [ ] Sensitivity declines as WACC rises and increases as terminal growth rises, holding other inputs constant.
- [ ] Example produces a DCF and 5×5 sensitivity table without panicking.

### Phase 5 — Quality, CI, and release hardening

**Work**
- Run Rust formatting, tests, Clippy with warnings denied, docs, and example execution in the unified repository CI workflow.
- Run the Python binding and package tests as part of the same CI workflow.
- Verify package metadata, README quickstart, API docs, and tagged PyPI releases.
- Keep the Vercel application deployment separate from the PyPI library release.

**Exit gate**
- [x] `cargo fmt --all -- --check` passes on code commit `80f4c600`.
- [x] `cargo test --all-targets` passes on code commit `80f4c600`.
- [x] `cargo clippy --all-targets -- -D warnings` passes on code commit `80f4c600`.
- [x] `cargo doc --no-deps` passes on code commit `80f4c600`.
- [x] `cargo run --example three_statement` executes successfully in CI on code commit `80f4c600`.
- [x] CI runs on pushes and pull requests.
- [ ] No secrets, credentials, generated data, or build artifacts are committed.

### Phase 6 — FinVision integration (partially delivered)

Do not couple the core crate to React, FastAPI, or market-data vendors. The PyO3 bridge and published Python package are already delivered; any future WASM module or versioned service API must be separately scoped. Every adapter must treat the Rust engine as the sole calculation authority and must not duplicate finance formulas in the UI.

**Exit gate**
- [ ] Integration is separately scoped and reviewed.
- [ ] Serialization/API contracts are versioned.
- [ ] Cross-language tests compare adapter output with native Rust output.
- [ ] The pure Rust crate remains buildable and testable without the FinVision app.

## 4. Pull-request sequence

1. **PR 1 — Specification closure and crate foundation.**
2. **PR 2 — AST, model builder, solution and reference validation.**
3. **PR 3 — Deterministic dependency ordering and Gauss-Seidel solver.**
4. **PR 4 — Debt schedule and integrated three-statement example.**
5. **PR 5 — DCF, WACC, sensitivity, and golden tests.**
6. **PR 6 — CI, documentation, and release hardening.**

Keep PRs small enough to review. Each PR must include the tests for its behavior; do not merge a phase based only on compilation.

## 5. Definition of done

The crate is complete only when the six deliverables and all acceptance gates in the source prompt pass, plus the P0 correctness decisions in [SPEC_REVIEW](FINMODEL_SPEC_REVIEW.md) are closed. A green compile alone is not sufficient: the accounting invariants and circularity behavior are the product.
