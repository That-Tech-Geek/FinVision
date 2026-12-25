# finmodel

A stable-Rust library for deterministic integrated three-statement modeling and DCF valuation.

## Quickstart

~~~rust
use finmodel::{c, ref_, ModelBuilder, Period, Statement};

let periods = Period::annual(2024, 2025, 2024);
let mut builder = ModelBuilder::new(periods);
let revenue = builder.input("revenue", Statement::Income, vec![100.0, 120.0]);
let _ebitda = builder.formula(
    "ebitda",
    Statement::Income,
    ref_(revenue).mul(c(0.25)),
);
let model = builder.build();
let solution = model.solve()?;
assert!(solution.converged);
~~~

## Modules

- error: typed model and solver errors.
- period: annual period definitions.
- statement: statement classifications.
- expr: inspectable formula expression AST.
- item: item identity and input/formula variants.
- model: immutable model and builder.
- solution: solved series, lookup, CSV and reconciliation checks.
- solve: chronological deterministic solver.
- debt: planned debt schedule module.
- valuation: planned DCF, WACC and sensitivity module.

## Build

Run cargo test --all-targets from this directory. The debt and valuation modules are added in later implementation phases.
