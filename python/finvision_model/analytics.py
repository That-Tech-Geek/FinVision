"""Optional NumPy/pandas analytics helpers."""
def growth(series):
    import pandas as pd
    values = series if isinstance(series, pd.Series) else pd.Series(series)
    return values.pct_change(fill_method=None)

def cagr(beginning: float, ending: float, years: float) -> float:
    if years <= 0 or beginning <= 0 or ending < 0: raise ValueError("CAGR requires positive beginning value, non-negative ending value, and positive years")
    return (ending / beginning) ** (1.0 / years) - 1.0

def rolling_volatility(returns, window: int = 20):
    import pandas as pd
    if window < 2: raise ValueError("window must be at least 2")
    values = returns if isinstance(returns, pd.Series) else pd.Series(returns)
    return values.rolling(window, min_periods=window).std(ddof=1)
