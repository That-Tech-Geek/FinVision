//! Discounted cash-flow valuation using unlevered free cash flow and WACC.

use crate::error::ModelError;

/// Inputs for an enterprise DCF valuation.
#[derive(Clone, Debug, PartialEq)]
pub struct DcfInput {
    /// Unlevered free cash flow for each explicit forecast period.
    pub fcff: Vec<f64>,
    /// Discount time in years for each explicit cash flow.
    pub discount_years: Vec<f64>,
    /// Weighted average cost of capital as a decimal.
    pub wacc: f64,
    /// Perpetual growth rate as a decimal.
    pub terminal_growth: f64,
    /// Net debt at the valuation date; negative values represent net cash.
    pub net_debt: f64,
    /// Diluted shares outstanding, in units consistent with the equity value.
    pub shares_outstanding: f64,
}

/// Output of a DCF valuation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DcfOutput {
    /// Present value of explicit forecast-period FCFF.
    pub pv_explicit: f64,
    /// Present value of the Gordon-growth terminal value.
    pub pv_terminal: f64,
    /// Enterprise value.
    pub enterprise_value: f64,
    /// Equity value after subtracting net debt.
    pub equity_value: f64,
    /// Equity value per diluted share.
    pub per_share: f64,
}

impl DcfInput {
    /// Validate cash flows, discount periods, capital costs and equity bridge inputs.
    pub fn validate(&self) -> Result<(), ModelError> {
        if self.fcff.is_empty() {
            return Err(ModelError::EmptyCashflows);
        }
        if self.fcff.len() != self.discount_years.len() {
            return Err(ModelError::InvalidAssumption(
                "FCFF and discount-year series must have equal length".to_owned(),
            ));
        }
        if !self.wacc.is_finite() || self.wacc <= -1.0 {
            return Err(ModelError::InvalidAssumption(
                "WACC must be finite and greater than -100%".to_owned(),
            ));
        }
        if !self.terminal_growth.is_finite() || self.terminal_growth >= self.wacc {
            return Err(ModelError::InvalidAssumption(
                "terminal growth must be finite and strictly below WACC".to_owned(),
            ));
        }
        if !self.net_debt.is_finite() {
            return Err(ModelError::InvalidAssumption(
                "net debt must be finite".to_owned(),
            ));
        }
        if !self.shares_outstanding.is_finite() || self.shares_outstanding <= 0.0 {
            return Err(ModelError::InvalidAssumption(
                "shares outstanding must be finite and positive".to_owned(),
            ));
        }
        if self.fcff.iter().any(|value| !value.is_finite()) {
            return Err(ModelError::InvalidAssumption(
                "FCFF values must all be finite".to_owned(),
            ));
        }
        if self
            .discount_years
            .iter()
            .any(|year| !year.is_finite() || *year < 0.0)
        {
            return Err(ModelError::InvalidAssumption(
                "discount years must be finite and non-negative".to_owned(),
            ));
        }
        if self
            .discount_years
            .windows(2)
            .any(|window| window[1] < window[0])
        {
            return Err(ModelError::InvalidAssumption(
                "discount years must be in non-decreasing order".to_owned(),
            ));
        }
        Ok(())
    }

    /// Calculate explicit-period and terminal value present values.
    pub fn run(&self) -> Result<DcfOutput, ModelError> {
        self.validate()?;
        let pv_explicit = self
            .fcff
            .iter()
            .zip(self.discount_years.iter())
            .map(|(cash_flow, year)| cash_flow / (1.0 + self.wacc).powf(*year))
            .sum::<f64>();

        let last_cash_flow = *self.fcff.last().ok_or(ModelError::EmptyCashflows)?;
        let last_discount_year = *self
            .discount_years
            .last()
            .ok_or(ModelError::EmptyCashflows)?;
        let terminal_value =
            last_cash_flow * (1.0 + self.terminal_growth) / (self.wacc - self.terminal_growth);
        let pv_terminal = terminal_value / (1.0 + self.wacc).powf(last_discount_year);
        let enterprise_value = pv_explicit + pv_terminal;
        let equity_value = enterprise_value - self.net_debt;
        let per_share = equity_value / self.shares_outstanding;

        if !pv_explicit.is_finite()
            || !pv_terminal.is_finite()
            || !enterprise_value.is_finite()
            || !equity_value.is_finite()
            || !per_share.is_finite()
        {
            return Err(ModelError::InvalidAssumption(
                "DCF calculation produced a non-finite output".to_owned(),
            ));
        }

        Ok(DcfOutput {
            pv_explicit,
            pv_terminal,
            enterprise_value,
            equity_value,
            per_share,
        })
    }
}
