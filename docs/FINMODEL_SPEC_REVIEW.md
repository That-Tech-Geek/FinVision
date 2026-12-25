# FinModel specification review and decision log

The supplied prompt is the functional baseline. This log identifies places where literal implementation could produce incorrect or misleading financial results. Resolve these before the affected API or example is treated as stable.

| ID | Priority | Prompt area | Issue | Recommended resolution | Status |
|---|---|---|---|---|---|
| SPEC-001 | P0 | Dependency graph | Collecting every `Ref(id, offset)` as a same-period edge creates false cycles for lagged references. | Only `offset == 0` creates a same-period dependency edge. Lagged references are already resolved by period-order evaluation. | Open |
| SPEC-002 | P0 | Kahn + cycles | Kahn's algorithm returns only an acyclic partial order. If only that order is evaluated, cyclic nodes are never updated. | Append all unresolved nodes to the evaluation order in stable item-index order; Gauss-Seidel updates them each iteration. | Open |
| SPEC-003 | P0 | DCF example | `net_income + D&A - capex - delta_nwc` omits the after-tax interest add-back when net income includes interest expense, so it is not unlevered FCFF. | Use `EBIT × (1 − tax_rate) + D&A − capex − ΔNWC`, or `net_income + interest_expense × (1 − tax_rate) + D&A − capex − ΔNWC` with consistent tax treatment. | Open |
| SPEC-004 | P0 | Debt schedule | Mandatory amortization is not explicitly capped at outstanding principal. Revolver draws are defined, but repayment, facility limits, minimum cash, and residual cash are not. | Cap mandatory amortization at opening principal; define the post-term-debt cash waterfall and revolver repayment / residual cash behavior. | Open |
| SPEC-005 | P1 | Reference offsets | Positive offsets are syntactically permitted but sequential period evaluation would read a future period before it is solved. | In v1, reject in-range forward-period references explicitly; retain `RefPastEnd` for offsets beyond the horizon. Revisit only with a separate dependency solver. | Open |
| SPEC-006 | P1 | Builder validation | `Input` and `Hybrid` series may be shorter or longer than the period vector. | Validate exact lengths before solving and return a typed error; never silently zero-fill or truncate. | Open |
| SPEC-007 | P1 | Numerical inputs | NaN/infinity assumptions or formula results can poison max-residual comparisons and appear to converge incorrectly. | Reject non-finite values on input and after each evaluation; surface the item and period. | Open |
| SPEC-008 | P1 | DCF validation | The prompt lists only some validation cases; invalid discount years, non-finite values, WACC domains, and non-positive shares also need defined behavior. | Validate finite values, aligned lengths, ordered non-negative discount years, valid WACC, and positive shares; document accepted negative cash flows and net cash. | Open |
| SPEC-009 | P1 | Balance checks | A generic balance check can pass a model that uses cash as an unexplained plug. | Keep checks caller-invoked as specified, but make the example derive cash from the cash-flow roll-forward and check balance separately. | Open |
| SPEC-010 | P2 | Public getters | Required signatures return slices/scalars without a way to report missing item IDs or names. | Add checked `try_*` lookup methods; legacy convenience getters must have explicitly documented non-panicking fallback behavior or be adjusted to return `Result`. | Open |
| SPEC-011 | P2 | WACC helper | `wacc(...)->f64` has no error channel for zero/negative capital or invalid inputs. | Preserve the requested helper signature only with documented preconditions; consider a checked alternative returning `Result`. | Open |

## Locked assumptions pending closure

- Annual periods use calendar years (January 1 through December 31); `historical_until` is inclusive.
- V1 period solving is chronological. Same-period cycles use Gauss-Seidel; prior-period references are direct reads from completed periods.
- Opening-balance debt interest is the default. Ending-balance interest is an explicit circularity test.
- The cash-flow statement's ending cash must reconcile to the balance-sheet cash line. Balance-sheet balance is a check, not a hidden plug.
- DCF discounts unlevered FCFF at WACC. The sample formula must be corrected before the golden/example model is accepted.

## Decision policy

Do not change a P0 item silently. Record the chosen behavior here, implement it, and add a regression test in the same pull request. If the prompt and accounting correctness conflict, preserve the intended financial meaning and document the deviation.
