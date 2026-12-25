from __future__ import annotations
import json
from dataclasses import dataclass
from . import _native

@dataclass(frozen=True)
class DCFResult:
    pv_explicit: float
    pv_terminal: float
    enterprise_value: float
    equity_value: float
    per_share: float

def dcf(fcff, discount_years, wacc, terminal_growth, net_debt, shares_outstanding) -> DCFResult:
    raw=json.loads(_native.dcf(list(map(float,fcff)),list(map(float,discount_years)),float(wacc),float(terminal_growth),float(net_debt),float(shares_outstanding)))
    return DCFResult(**raw)

def wacc(equity, debt, cost_equity, cost_debt, tax_rate) -> float:
    return float(_native.wacc(float(equity),float(debt),float(cost_equity),float(cost_debt),float(tax_rate)))
