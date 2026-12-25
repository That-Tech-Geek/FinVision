//! Weighted average cost of capital helpers.

use crate::error::ModelError;

/// Calculate WACC from market-value equity/debt weights and an after-tax cost of debt.
///
/// This convenience function returns NaN when total capital is non-positive or any input
/// is non-finite. Use try_wacc when invalid inputs must return a typed error.
pub fn wacc(equity: f64, debt: f64, cost_equity: f64, cost_debt: f64, tax_rate: f64) -> f64 {
    try_wacc(equity, debt, cost_equity, cost_debt, tax_rate).unwrap_or(f64::NAN)
}

/// Calculate WACC with validated capital structure and rate inputs.
pub fn try_wacc(
    equity: f64,
    debt: f64,
    cost_equity: f64,
    cost_debt: f64,
    tax_rate: f64,
) -> Result<f64, ModelError> {
    let inputs = [equity, debt, cost_equity, cost_debt, tax_rate];
    let total_capital = equity + debt;
    if inputs.iter().any(|value| !value.is_finite())
        || !total_capital.is_finite()
        || equity < 0.0
        || debt < 0.0
        || total_capital <= 0.0
        || cost_equity < 0.0
        || cost_debt < 0.0
        || !(0.0..=1.0).contains(&tax_rate)
    {
        return Err(ModelError::InvalidAssumption(
            "WACC requires finite non-negative capital/cost inputs, positive total capital, and a tax rate between zero and one".to_owned(),
        ));
    }
    let equity_weight = equity / total_capital;
    let debt_weight = debt / total_capital;
    Ok(equity_weight * cost_equity + debt_weight * cost_debt * (1.0 - tax_rate))
}
