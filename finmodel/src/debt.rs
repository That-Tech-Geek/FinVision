//! Term-loan and revolver schedule wiring.
//!
//! The default schedule calculates interest on opening balances, so it does not create
//! same-period circularity. A caller may deliberately use ending-balance formulas instead.

use crate::{
    error::ModelError,
    expr::{c, prev, ref_},
    item::ItemId,
    model::ModelBuilder,
    statement::Statement,
};

/// Number of model items registered by wire_debt.
pub const DEBT_ITEM_COUNT: usize = 17;

/// Inputs required to construct a term-loan and revolver schedule.
#[derive(Clone, Debug)]
pub struct DebtSchedule {
    /// Prefix applied to all generated item names.
    pub name_prefix: String,
    /// Opening term-debt actuals; use None for forecast periods rolled from prior ending debt.
    pub opening_term_debt: Vec<Option<f64>>,
    /// Opening revolver actuals; use None for forecast periods rolled from prior ending debt.
    pub opening_revolver: Vec<Option<f64>>,
    /// Annual term-loan interest rates by period.
    pub term_rate: Vec<f64>,
    /// Annual revolver interest rates by period.
    pub revolver_rate: Vec<f64>,
    /// Mandatory amortization as a fraction of original term debt by period.
    pub amortization_pct: Vec<f64>,
    /// Optional term-debt cash sweep as a fraction of cash available by period.
    pub sweep_pct: Vec<f64>,
    /// Effective marginal tax shield on interest expense by period, from zero to one.
    /// Set to zero when interest deductions cannot be used in the period.
    pub interest_tax_shield_rate: Vec<f64>,
    /// Original term-loan principal used to calculate scheduled amortization.
    pub original_term_debt: f64,
    /// Optional maximum revolver balance. None means no facility cap is applied.
    pub revolver_limit: Option<f64>,
    /// Item representing free cash flow before interest and debt principal service.
    pub fcf_pre_debt: ItemId,
}

/// Identifiers for all items registered by wire_debt.
#[derive(Clone, Copy, Debug)]
pub struct DebtItems {
    /// Opening term-debt balance.
    pub opening_term_debt: ItemId,
    /// Opening revolver balance.
    pub opening_revolver: ItemId,
    /// Term-loan interest-rate series.
    pub term_rate: ItemId,
    /// Revolver interest-rate series.
    pub revolver_rate: ItemId,
    /// Mandatory amortization percentage series.
    pub amortization_pct: ItemId,
    /// Cash sweep percentage series.
    pub sweep_pct: ItemId,
    /// Effective marginal tax shield applied to interest expense.
    pub interest_tax_shield_rate: ItemId,
    /// Interest expense on opening term debt.
    pub int_term: ItemId,
    /// Interest expense on opening revolver balance.
    pub int_revolver: ItemId,
    /// Mandatory principal amortization, capped at opening term debt.
    pub mandatory_amort: ItemId,
    /// Cash available after mandatory amortization and interest.
    pub cash_for_sweep: ItemId,
    /// Revolver repayment from positive cash before optional term-debt sweep.
    pub revolver_repayment: ItemId,
    /// Cash remaining after revolver repayment and available for term-debt sweep.
    pub cash_after_revolver_repayment: ItemId,
    /// Optional term-debt cash sweep, capped at remaining term debt.
    pub sweep: ItemId,
    /// Ending term-debt balance.
    pub term_debt_end: ItemId,
    /// Revolver draw, capped by remaining facility capacity when configured.
    pub revolver_draw: ItemId,
    /// Ending revolver balance after draws and repayments.
    pub revolver_end: ItemId,
}

/// Register a deterministic term-debt and revolver schedule on a model builder.
///
/// Interest is calculated on current-period opening balances. These are equivalent to
/// prior-period ending balances after the first modeled period. The first period must
/// therefore supply opening debt actuals. Ending-balance interest can be introduced by
/// changing the interest formula to reference the same-period ending balance; that creates
/// a circular dependency for the Gauss-Seidel solver.
///
/// Cash is applied first to mandatory amortization and interest, then to revolver repayment,
/// then to the optional term-loan sweep. A negative cash balance draws the revolver, subject
/// to its optional facility limit. Excess cash not swept remains in cash.
pub fn wire_debt(
    builder: &mut ModelBuilder,
    schedule: &DebtSchedule,
) -> Result<DebtItems, ModelError> {
    let period_count = builder.period_count();
    validate_schedule(schedule, period_count)?;

    let base = builder.next_item_index();
    let ids = DebtItems {
        opening_term_debt: ItemId(base),
        opening_revolver: ItemId(base + 1),
        term_rate: ItemId(base + 2),
        revolver_rate: ItemId(base + 3),
        amortization_pct: ItemId(base + 4),
        sweep_pct: ItemId(base + 5),
        interest_tax_shield_rate: ItemId(base + 6),
        int_term: ItemId(base + 7),
        int_revolver: ItemId(base + 8),
        mandatory_amort: ItemId(base + 9),
        cash_for_sweep: ItemId(base + 10),
        revolver_repayment: ItemId(base + 11),
        cash_after_revolver_repayment: ItemId(base + 12),
        sweep: ItemId(base + 13),
        term_debt_end: ItemId(base + 14),
        revolver_draw: ItemId(base + 15),
        revolver_end: ItemId(base + 16),
    };

    builder.hybrid(
        format!("{}_term_debt_open", schedule.name_prefix),
        Statement::Balance,
        schedule.opening_term_debt.clone(),
        prev(ids.term_debt_end),
    );
    builder.hybrid(
        format!("{}_revolver_open", schedule.name_prefix),
        Statement::Balance,
        schedule.opening_revolver.clone(),
        prev(ids.revolver_end),
    );
    builder.input(
        format!("{}_term_rate", schedule.name_prefix),
        Statement::Assumption,
        schedule.term_rate.clone(),
    );
    builder.input(
        format!("{}_revolver_rate", schedule.name_prefix),
        Statement::Assumption,
        schedule.revolver_rate.clone(),
    );
    builder.input(
        format!("{}_amortization_pct", schedule.name_prefix),
        Statement::Assumption,
        schedule.amortization_pct.clone(),
    );
    builder.input(
        format!("{}_sweep_pct", schedule.name_prefix),
        Statement::Assumption,
        schedule.sweep_pct.clone(),
    );
    builder.input(
        format!("{}_interest_tax_shield_rate", schedule.name_prefix),
        Statement::Assumption,
        schedule.interest_tax_shield_rate.clone(),
    );

    // Beginning-balance interest avoids same-period debt circularity by default.
    builder.formula(
        format!("{}_int_term", schedule.name_prefix),
        Statement::Income,
        ref_(ids.opening_term_debt).mul(ref_(ids.term_rate)),
    );
    builder.formula(
        format!("{}_int_revolver", schedule.name_prefix),
        Statement::Income,
        ref_(ids.opening_revolver).mul(ref_(ids.revolver_rate)),
    );
    builder.formula(
        format!("{}_mandatory_amort", schedule.name_prefix),
        Statement::CashFlow,
        c(schedule.original_term_debt)
            .mul(ref_(ids.amortization_pct))
            .max(c(0.0))
            .min(ref_(ids.opening_term_debt)),
    );
    builder.formula(
        format!("{}_cash_for_sweep", schedule.name_prefix),
        Statement::CashFlow,
        ref_(schedule.fcf_pre_debt)
            .sub(ref_(ids.mandatory_amort))
            .sub(
                ref_(ids.int_term)
                    .add(ref_(ids.int_revolver))
                    .mul(c(1.0).sub(ref_(ids.interest_tax_shield_rate))),
            ),
    );
    builder.formula(
        format!("{}_revolver_repayment", schedule.name_prefix),
        Statement::CashFlow,
        ref_(ids.cash_for_sweep)
            .max(c(0.0))
            .min(ref_(ids.opening_revolver)),
    );
    builder.formula(
        format!("{}_cash_after_revolver_repayment", schedule.name_prefix),
        Statement::CashFlow,
        ref_(ids.cash_for_sweep).sub(ref_(ids.revolver_repayment)),
    );
    builder.formula(
        format!("{}_sweep", schedule.name_prefix),
        Statement::CashFlow,
        ref_(ids.sweep_pct)
            .mul(ref_(ids.cash_after_revolver_repayment))
            .max(c(0.0))
            .min(
                ref_(ids.opening_term_debt)
                    .sub(ref_(ids.mandatory_amort))
                    .max(c(0.0)),
            ),
    );
    builder.formula(
        format!("{}_term_debt_end", schedule.name_prefix),
        Statement::Balance,
        ref_(ids.opening_term_debt)
            .sub(ref_(ids.mandatory_amort))
            .sub(ref_(ids.sweep))
            .max(c(0.0)),
    );
    let facility_limit = schedule.revolver_limit.unwrap_or(f64::MAX);
    builder.formula(
        format!("{}_revolver_draw", schedule.name_prefix),
        Statement::Balance,
        c(0.0).sub(ref_(ids.cash_for_sweep)).max(c(0.0)).min(
            c(facility_limit)
                .sub(ref_(ids.opening_revolver))
                .max(c(0.0)),
        ),
    );
    builder.formula(
        format!("{}_revolver_end", schedule.name_prefix),
        Statement::Balance,
        ref_(ids.opening_revolver)
            .add(ref_(ids.revolver_draw))
            .sub(ref_(ids.revolver_repayment))
            .max(c(0.0)),
    );

    Ok(ids)
}

fn validate_schedule(schedule: &DebtSchedule, period_count: usize) -> Result<(), ModelError> {
    if schedule.name_prefix.trim().is_empty() {
        return Err(ModelError::InvalidAssumption(
            "debt schedule name prefix must not be empty".to_owned(),
        ));
    }
    if !schedule.original_term_debt.is_finite() || schedule.original_term_debt < 0.0 {
        return Err(ModelError::InvalidAssumption(
            "original term debt must be finite and non-negative".to_owned(),
        ));
    }
    if schedule.opening_term_debt.len() != period_count
        || schedule.opening_revolver.len() != period_count
        || schedule.term_rate.len() != period_count
        || schedule.revolver_rate.len() != period_count
        || schedule.amortization_pct.len() != period_count
        || schedule.sweep_pct.len() != period_count
        || schedule.interest_tax_shield_rate.len() != period_count
    {
        return Err(ModelError::InvalidAssumption(
            "debt schedule series must match the model period count".to_owned(),
        ));
    }
    if schedule
        .opening_term_debt
        .first()
        .and_then(|value| *value)
        .is_none()
        || schedule
            .opening_revolver
            .first()
            .and_then(|value| *value)
            .is_none()
    {
        return Err(ModelError::InvalidAssumption(
            "first-period opening term debt and revolver balances are required".to_owned(),
        ));
    }
    for balance in schedule
        .opening_term_debt
        .iter()
        .chain(schedule.opening_revolver.iter())
        .flatten()
    {
        if !balance.is_finite() || *balance < 0.0 {
            return Err(ModelError::InvalidAssumption(
                "opening debt balances must be finite and non-negative".to_owned(),
            ));
        }
    }
    for rate in schedule
        .term_rate
        .iter()
        .chain(schedule.revolver_rate.iter())
    {
        if !rate.is_finite() || *rate < 0.0 {
            return Err(ModelError::InvalidAssumption(
                "debt interest rates must be finite and non-negative".to_owned(),
            ));
        }
    }
    for percentage in schedule
        .amortization_pct
        .iter()
        .chain(schedule.sweep_pct.iter())
        .chain(schedule.interest_tax_shield_rate.iter())
    {
        if !percentage.is_finite() || !(0.0..=1.0).contains(percentage) {
            return Err(ModelError::InvalidAssumption(
                "amortization, sweep and interest tax-shield percentages must be between zero and one".to_owned(),
            ));
        }
    }
    if schedule
        .revolver_limit
        .is_some_and(|limit| !limit.is_finite() || limit < 0.0)
    {
        return Err(ModelError::InvalidAssumption(
            "revolver limit must be finite and non-negative".to_owned(),
        ));
    }
    if let Some(limit) = schedule.revolver_limit {
        if schedule
            .opening_revolver
            .iter()
            .flatten()
            .any(|balance| *balance > limit)
        {
            return Err(ModelError::InvalidAssumption(
                "opening revolver balance cannot exceed the configured facility limit".to_owned(),
            ));
        }
    }
    Ok(())
}
