from __future__ import annotations
import json
from dataclasses import dataclass
from datetime import date
from typing import Any
from . import _native

@dataclass(frozen=True)
class Period:
    label: str
    start: date
    end: date
    is_historical: bool = False
    def to_dict(self) -> dict[str, Any]:
        return {"label": self.label, "start": self.start.isoformat(), "end": self.end.isoformat(), "is_historical": self.is_historical}

@dataclass(frozen=True)
class Solution:
    periods: tuple[str, ...]
    values: dict[str, tuple[float, ...]]
    iterations: int
    converged: bool
    def series(self, name: str):
        try: return self.values[name]
        except KeyError as exc: raise KeyError(f"unknown model item: {name}") from exc
    def to_pandas(self):
        try: import pandas as pd
        except ImportError as exc: raise ImportError("Install finvision-model[data] for pandas support") from exc
        return pd.DataFrame(self.values, index=self.periods).rename_axis("period")
    def to_numpy(self, names: list[str] | None = None):
        try: import numpy as np
        except ImportError as exc: raise ImportError("Install finvision-model[data] for NumPy support") from exc
        selected = names or list(self.values)
        return np.asarray([self.series(name) for name in selected], dtype=float).T
    def to_dict(self): return {"periods": list(self.periods), "values": {k:list(v) for k,v in self.values.items()}, "iterations":self.iterations, "converged":self.converged}

class ModelBuilder:
    def __init__(self, periods: list[Period]):
        if not periods: raise ValueError("at least one period is required")
        self.periods = list(periods); self.items: list[dict[str, Any]] = []; self._names=set()
    def _add(self, name, statement, kind, **kwargs):
        if not name or name in self._names: raise ValueError(f"item name must be non-empty and unique: {name!r}")
        if statement not in {"income","balance","cashflow","assumption"}: raise ValueError(f"invalid statement: {statement}")
        self._names.add(name); self.items.append({"name":name,"statement":statement,"kind":kind,**kwargs}); return self
    def input(self, name, statement, values): return self._add(name,statement,"input",values=list(map(float,values)))
    def formula(self, name, statement, expression): return self._add(name,statement,"formula",formula=expression)
    def hybrid(self, name, statement, historical, expression): return self._add(name,statement,"hybrid",historical=historical,formula=expression)
    def plug(self, name, statement, expression): return self._add(name,statement,"plug",formula=expression)
    def build(self): return Model(self.periods,self.items)

class Model:
    def __init__(self, periods, items): self.periods=tuple(periods); self.items=tuple(items)
    def solve(self) -> Solution:
        payload={"periods":[p.to_dict() for p in self.periods],"items":list(self.items)}
        raw=json.loads(_native.solve_model(json.dumps(payload,allow_nan=False)))
        return Solution(tuple(raw["periods"]),{k:tuple(map(float,v)) for k,v in raw["values"].items()},raw["iterations"],raw["converged"])
