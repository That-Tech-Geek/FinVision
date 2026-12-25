# FinVision Python Library: Implementation Plan

## Architecture

- `finmodel/`: authoritative Rust model solver and valuation calculations.
- `finmodel-python/`: PyO3 native extension; accepts a declarative JSON-compatible model specification and calls the Rust crate directly.
- `python/finvision_model/`: ergonomic Python API, typed period/solution objects, optional NumPy/pandas adapters, Plotly charting and analytics.
- No duplicate Python financial calculation engine. Python handles orchestration, tabular data and visualization; Rust owns deterministic model evaluation and DCF/WACC math.

## Delivered in the initial integration

- Maturin build configuration and Python package metadata.
- PyO3 bridge for formula/input/hybrid/plug model lines, Rust solve, DCF and checked WACC.
- Declarative expression DSL; no eval, exec or arbitrary code execution.
- Immutable Python Period, Model and Solution result objects.
- Optional pandas DataFrame and NumPy array exports.
- Plotly statement time-series and sensitivity heatmap functions.
- Optional dependency groups: data, plot, all, dev.
- Python tests and unified repository CI workflow.

## Delivery phases and acceptance gates

### Phase 1 — Native boundary
- [x] Build PyO3 extension against existing Rust crate.
- [x] Parse named references and expression trees.
- [x] Surface Rust errors as Python exceptions.
- [ ] Add PyO3 ABI / manylinux wheel matrix and publishable artifacts.
- [ ] Add property-based cross-language parity tests.

### Phase 2 — Python API
- [x] Period, ModelBuilder, Model and Solution.
- [x] Input, formula, hybrid and plug item support.
- [x] Declarative expression helpers.
- [ ] Typed builder signatures, richer units and currency metadata.
- [ ] Serialization/versioned model schema.

### Phase 3 — Data and visualization
- [x] pandas export and NumPy export.
- [x] Plotly statement line chart and sensitivity heatmap.
- [x] Optional dependency extras.
- [ ] Plotly statement grouping, historical/forecast shading and model audit annotations.
- [ ] Large-model benchmarks and memory-copy profiling.

### Phase 4 — Financial functionality
- [x] Rust-backed DCF and WACC.
- [ ] Expose debt schedule and sensitivity grid through the native boundary.
- [ ] Add three-statement Python example and financial statement templates.
- [ ] Scenario manager, assumption sets and model comparison.

### Phase 5 — Release hardening
- [x] Python library tests in the unified repository CI workflow.
- [ ] Linux/macOS/Windows wheel builds and Python 3.10–3.13 matrix.
- [ ] Ruff, mypy, coverage and security scanning.
- [ ] Versioned API guarantees, changelog and release process.

## SOTA quality gates

- Rust remains the only calculation authority for model solving and valuation.
- No dynamic Python formula execution.
- No implicit coercion of missing values to zero.
- All model line names are unique and references resolve.
- NumPy/pandas/Plotly remain optional extras.
- Stable deterministic outputs and explicit exceptions for invalid assumptions.
- Documented array orientation: NumPy output is periods × selected items; pandas rows are periods.
- Benchmarks distinguish native compute time from Python serialization and DataFrame construction.
- Wheels must be built and tested on supported operating systems before release.
