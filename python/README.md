# finvision-model

Python interface to FinVision's Rust financial-modeling engine. Rust remains the calculation authority; Python provides model construction, NumPy/pandas data access, and Plotly visualization.

## Install from source

Requires a Rust stable toolchain and Python 3.10+.

```bash
python -m pip install maturin
cd python
maturin develop --release --extras all
```

## Quick start

```python
from datetime import date
from finvision_model import ModelBuilder, Period, dcf, wacc
from finvision_model.plotting import plot_statements

periods = [
    Period("FY2024", date(2024,1,1), date(2024,12,31), True),
    Period("FY2025", date(2025,1,1), date(2025,12,31), False),
]
model = (ModelBuilder(periods)
    .input("revenue_growth", "assumption", [0.08, 0.08])
    .input("revenue_actual", "assumption", [100.0, 0.0])
    .formula("revenue", "income", {"op":"if","condition":{"op":"const","value":1},
        "then":{"op":"const","value":100.0},"else":{"op":"const","value":0.0}})
    .build())
solution = model.solve()
frame = solution.to_pandas()  # pandas DataFrame
array = solution.to_numpy(["revenue"])  # NumPy array
fig = plot_statements(solution, ["revenue"])
fig.show()
value = dcf([10,12,14],[1,2,3],0.10,0.03,20,10)
print(value.enterprise_value, value.per_share)
```

## Expression DSL

Expressions are JSON-compatible dictionaries: `{"op":"const","value":5}`, `{"op":"ref","item":"revenue"}`, `{"op":"prev","item":"cash"}`, and binary `add/sub/mul/div/max/min` with `left` and `right`. Conditional expressions use `if` with `condition/then/else`.

## Optional dependencies

- `pip install finvision-model[data]`: NumPy and pandas adapters.
- `pip install finvision-model[plot]`: Plotly charts.
- `pip install finvision-model[all]`: all integrations.

The native extension is mandatory for model solving and valuation. NumPy, pandas and Plotly remain optional, so the core package stays light.
