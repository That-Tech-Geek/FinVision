"""FinVision financial modeling: Rust calculation core, Python analytics adapters."""
from .model import Model, ModelBuilder, Solution
from .valuation import DCFResult, dcf, wacc
__all__ = ["Model", "ModelBuilder", "Solution", "DCFResult", "dcf", "wacc"]
__version__ = "0.1.0"
