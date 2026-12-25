# Changelog

## 0.1.0 — 2026-12-25

Initial public release of the FinVision Python modeling library, distributed on PyPI as `finvision`.

### Included

- Rust-backed deterministic financial model solver through the PyO3 extension.
- Python `Period`, `ModelBuilder`, `Model` and `Solution` APIs.
- Declarative expression helpers for inputs, formulas, hybrids and plugs.
- Rust-backed DCF and checked WACC helpers.
- Optional NumPy and pandas adapters.
- Optional Plotly statement charts and sensitivity heatmaps.
- Source distribution and platform wheel publishing through GitHub Actions.

### Current scope notes

- Rust remains the calculation authority.
- Debt schedule and sensitivity-grid functionality are not yet exposed through the Python binding.
- Serialization, scenario management, richer typed units/currency and extensive cross-language property tests remain follow-up work.
