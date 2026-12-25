# finmodel

A stable-Rust library for deterministic three-statement financial modeling, debt circularity, and DCF valuation.

## 20-line quickstart

~~~rust
use finmodel::{c, ref_, ModelBuilder, ModelError, Period, Statement};

fn main() -> Result<(), ModelError> {
    let periods = Period::annual(2024, 2025, 2024);
    let mut builder = ModelBuilder::new(periods);
    let revenue = builder.input(
        "revenue",
        Statement::Income,
        vec![100.0, 120.0],
    );
    let margin = builder.input(
        "ebitda_margin",
        Statement::Assumption,
        vec![0.25, 0.25],
    );
    let _ebitda = builder.formula(
        "ebitda",
        Statement::Income,
        ref_(revenue).mul(ref_(margin)),
    );
    let model = builder.build();
    let solution = model.solve()?;
    assert!(solution.converged);
    println!("{}", solution.to_table());
    Ok(())
}
~~~

## Modules

- error: typed model, validation, and convergence errors.
- period: annual calendar periods with historical/forecast markers.
- statement: income, balance sheet, cash flow, and assumption classifications.
- expr: inspectable formula AST and arithmetic/conditional operators.
- item: item identifiers, inputs, formulas, hybrids, and plugs.
- model: immutable model structure and the builder API.
- solution: solved values, safe lookups, CSV output, and reconciliation checks.
- solve: chronological dependency ordering and Gauss-Seidel circularity resolution.
- debt: term-loan and revolver schedule wiring with caps and cash waterfall.
- valuation: DCF, WACC, and two-variable sensitivity analysis.

## Build and verify

Run the following from this directory:

~~~sh
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo doc --no-deps
cargo run --example three_statement
~~~

The example builds a seven-year model with three historical periods, solves the integrated statements, checks cash and balance-sheet reconciliation, values forecast FCFF, and prints a 5×5 per-share sensitivity table.
