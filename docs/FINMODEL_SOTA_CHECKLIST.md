# FinModel SOTA and production-readiness checklist

This checklist is deliberately stricter than “it compiles.” It combines the supplied build specification with financial-model review practices and Rust library quality gates. The hosted CI gates marked below passed on code commit `80f4c60062bc8d3e8d69d2b49c9c4a4d6e7ea61f`. Other items remain unchecked until separately evidenced; a green Rust CI run is not a certification of accounting correctness.

## A. Financial-model integrity

### Structure and traceability
- [ ] Historical actuals and forecast periods are explicitly distinguished.
- [ ] Assumptions, inputs, formulas, and plugs are separately identifiable.
- [ ] Item names, units, currency, sign conventions, and period labels are documented.
- [ ] Every forecast line has a traceable driver or formula.
- [ ] Historical values are preserved exactly; forecast logic does not overwrite actuals.
- [ ] The model exposes a clear audit trail from a statement line to its drivers.

### Three-statement integration
- [ ] Income statement links correctly to retained earnings and cash flow.
- [ ] Cash flow is built from operating, investing, and financing movements.
- [ ] Working-capital changes use balance movements with correct cash-flow signs.
- [ ] Capex, depreciation, and PP&E roll forward consistently.
- [ ] Debt issuance, mandatory repayments, optional repayments, interest, and ending debt reconcile.
- [ ] Ending cash on the cash flow statement equals balance-sheet cash.
- [ ] Assets equal liabilities plus equity in every period and scenario.
- [ ] Balance checks are diagnostic; no unexplained cash or balance-sheet plug is used to conceal errors.
- [ ] Debt, cash, PP&E, working capital, retained earnings, and other constrained balances obey their sign/roll-forward rules.
- [ ] Historical statement values tie to source actuals or documented reclassifications.

### Debt and circularity
- [ ] Opening-balance interest is the default non-circular convention.
- [ ] Ending-balance interest is tested as an intentional circular case, not accidentally introduced.
- [ ] Same-period circular nodes are all evaluated on each Gauss-Seidel iteration.
- [ ] Solver residual and iteration count are observable.
- [ ] Cash sweep is capped at debt remaining after mandatory amortization.
- [ ] Mandatory amortization cannot exceed outstanding principal.
- [ ] Revolver draws occur only under the defined shortfall condition.
- [ ] Revolver repayments, facility limits, and residual cash treatment have explicit semantics.
- [ ] Debt cash availability reflects after-tax interest using the effective tax shield actually usable in the period.
- [ ] Configurable minimum-cash reserves and a typed facility-exhaustion / liquidity-shortfall diagnostic are implemented (not yet in v1).
- [ ] Non-convergence fails loudly with a useful error.

## B. Valuation integrity

- [ ] DCF cash flows are unlevered FCFF when discounted at WACC.
- [ ] FCFF treatment reconciles to EBIT × (1 − tax) + D&A − capex − change in NWC, or to net income plus after-tax interest and the other required adjustments.
- [ ] Terminal value uses the final explicit-period FCFF and Gordon growth assumptions.
- [ ] Terminal growth is strictly below WACC.
- [ ] Discount periods are valid, ordered, and aligned to cash-flow periods.
- [ ] Enterprise value, net-debt bridge, equity value, and per-share value reconcile.
- [ ] Shares outstanding are positive and in the same unit basis as equity value.
- [ ] WACC weights use a documented capital-structure basis and sensible input ranges.
- [ ] Sensitivity grids are reproducible and monotonic in the expected direction.
- [ ] Golden valuation fixtures are independently hand-calculated.

## C. Numerical and solver quality

- [ ] Topological dependencies are built from same-period references only.
- [ ] Dependency traversal and cycle fallback order are deterministic.
- [ ] Kahn's partial ordering never drops unresolved cyclic/downstream nodes.
- [ ] Prior-period references read finalized values.
- [ ] Unsupported forward-period references fail explicitly rather than reading zero-initialized values.
- [ ] Input series lengths are checked against the model horizon.
- [ ] NaN and infinity are rejected at model boundaries and after expression evaluation.
- [ ] Division-by-zero behavior is documented and unit-tested.
- [ ] Convergence uses a documented residual norm and tolerance.
- [ ] Iteration cap is enforced and convergence failure is typed.
- [ ] Floating-point comparisons use explicit absolute/relative tolerances where appropriate.
- [ ] No reliance on hash-map iteration order for numerical results.

## D. Rust library engineering

- [x] Stable Rust only; MSRV and edition are explicitly declared.
- [x] `#![forbid(unsafe_code)]` is active.
- [x] No core dependency on QuantLib, Polars, ndarray, or another quant library.
- [ ] Core dependencies stay minimal and features are justified.
- [ ] Public types and functions have useful rustdoc comments and examples where appropriate.
- [ ] Error types are typed, actionable, and implement standard error traits.
- [ ] Public API does not expose unnecessary implementation details.
- [x] `Model` remains immutable after build; solution values are separate.
- [ ] Library code avoids panic paths and unchecked indexing.
- [ ] CSV output correctly escapes names and produces stable ordering.
- [ ] Cargo metadata, license, README, and examples are complete.

## E. Test and verification matrix

- [x] AST operators and nested expressions.
- [ ] Current, prior, before-start, after-end, unknown, and forward references (common paths are tested; full boundary matrix remains open).
- [x] Input length mismatch and non-finite assumptions.
- [x] Historical and forecast Hybrid behavior.
- [x] One-pass acyclic model.
- [x] Stable cycle and divergent cycle.
- [ ] Deterministic repeated solve.
- [x] Balance sheet and cash reconciliation in every period of the example/test fixture.
- [x] Debt amortization and sweep caps (mandatory amortization floor/cap and optional sweep cap).
- [x] Revolver draw/repayment rules; facility exhaustion behavior still needs an explicit negative-liquidity test.
- [x] Beginning- and ending-balance interest cases.
- [x] DCF golden case and terminal-growth invalid-input case.
- [x] WACC edge cases.
- [x] Sensitivity monotonicity in both dimensions.
- [x] Example executable in CI.

## F. Security and supply-chain readiness

- [ ] Third-party GitHub Actions are pinned to immutable commit SHAs and their version comments are reviewed.
- [ ] Dependency vulnerabilities are checked with cargo audit or an equivalent RustSec workflow.
- [ ] Dependency policy and allowed licenses are reviewed before publishing.
- [ ] Release artifacts are reproducible from a clean checkout and the committed lockfile policy is documented.

## G. CI and release gate

- [x] Stable toolchain CI on pull requests and pushes.
- [x] `cargo fmt --all -- --check`.
- [x] `cargo test --all-targets`.
- [x] `cargo clippy --all-targets -- -D warnings`.
- [x] `cargo doc --no-deps`.
- [x] `cargo run --example three_statement`.
- [ ] Build artifacts and local environment files are gitignored.
- [ ] No credentials or API keys are introduced into the crate.
- [ ] Release notes list behavior changes and known modeling limitations.

## Review references

- [U.S. Department of Energy — Guidance on Developing Financial Models](https://infrastructure-exchange.energy.gov/FileContent.aspx?FileID=489331c9-44d4-4bf9-90d3-e3151f27334c): supports supporting schedules, balance-sheet/cash reconciliation, explicit circularity checks, and scenario/sensitivity review.
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/): baseline guidance for predictable, interoperable Rust library APIs and meaningful error types.
- [Corporate Finance Institute — Three-Statement Model](https://corporatefinanceinstitute.com/resources/financial-modeling/3-statement-model/): describes historical inputs, forecast drivers, working capital, capital assets, debt, and linked cash-flow construction.
- [J.P. Morgan M&A Reference Manual — Free Cash Flow](https://wsp-blog-images.s3.amazonaws.com/uploads/2022/09/16134156/J.P.-Morgan-MA-Reference-Manual.pdf): documents the after-tax interest add-back when deriving unlevered free cash flow from net income.

These references are review anchors, not a claim that the implementation is compliant with any accounting standard or regulatory regime. The engine is a calculation library; accounting policy, source-data quality, and model assumptions remain caller responsibilities.
