"""FinVision financial modeling: Rust calculation core, Python analytics adapters."""
from .model import Model, ModelBuilder, Period, Solution
from .valuation import DCFResult, dcf, wacc
__all__ = ["Model", "ModelBuilder", "Period", "Solution", "DCFResult", "dcf", "wacc"]
__version__ = "0.1.0"
