# FinVision Python library

Python interface to FinVision's Rust financial-modeling engine. Rust remains the calculation authority; Python provides model construction, NumPy/pandas data access, valuation helpers and Plotly visualization.

The PyPI distribution is named `finvision`. The Python import namespace remains `finvision_model`.

## Install from PyPI

```bash
python -m pip install "finvision[all]"
```

## Install from source

Requires Python 3.10+ and a stable Rust toolchain.

```bash
python -m pip install maturin
cd python
maturin develop --release --extras all
```

## Build a model

```python
from datetime import date
from finvision_model import ModelBuilder, Period
from finvision_model.expressions import const, ref, add, mul
from finvision_model.plotting import plot_statements

periods = [
    Period("FY2024", date(2024,1,1), date(2024,12,31), True),
    Period("FY2025", date(2025,1,1), date(2025,12,31), False),
]
model = (ModelBuilder(periods)
    .input("growth", "assumption", [0.0, 0.08])
    .hybrid("revenue", "income", [100.0, None],
            mul(ref("revenue", -1), add(const(1), ref("growth"))))
    .build())
solution = model.solve()               # Rust solver
frame = solution.to_pandas()            # pandas DataFrame
array = solution.to_numpy(["revenue"])  # NumPy ndarray
fig = plot_statements(solution, ["revenue"])
fig.show()
```

## Valuation

```python
from finvision_model import dcf, wacc
capital_cost = wacc(600, 400, 0.12, 0.06, 0.25)
result = dcf([10,12,14], [1,2,3], capital_cost, 0.03, 20, 10)
print(result.enterprise_value, result.per_share)
```


## Public API

The top-level `finvision_model` namespace exports `Model`, `ModelBuilder`, `Period`, `Solution`, `DCFResult`, `dcf` and `wacc`. Lower-level expression builders and visualization helpers live in `finvision_model.expressions` and `finvision_model.plotting`.

## Expression helpers

`const`, `ref`, `prev`, `add`, `sub`, `mul`, `div`, `maximum`, `minimum`, `negate`, and `where` create safe declarative expression trees. No Python eval or dynamically executed formulas are used.

## Optional dependencies

- `pip install .[data]`: NumPy and pandas adapters.
- `pip install .[plot]`: Plotly charts.
- `pip install .[all]`: all integrations.
