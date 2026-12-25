//! Solved values and explicit financial-model validation helpers.

use std::collections::HashMap;

use crate::{error::ModelError, item::ItemId, period::Period};

/// Values produced by solving a Model.
#[derive(Clone, Debug)]
pub struct Solution {
    /// Model periods.
    pub periods: Vec<Period>,
    /// Values indexed as values[item_index][period_index].
    pub values: Vec<Vec<f64>>,
    /// Item names in the same order as values.
    pub names: Vec<String>,
    /// Name-to-item-index lookup.
    pub by_name: HashMap<String, usize>,
    /// Maximum number of iterations used by any period.
    pub iterations: usize,
    /// Whether all modeled periods converged.
    pub converged: bool,
}

impl Solution {
    /// Return an item series, or an empty slice when the ID is invalid.
    ///
    /// Use try_get when invalid IDs must be distinguished from empty data.
    pub fn get(&self, id: ItemId) -> &[f64] {
        self.values.get(id.0).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Return an item series or a typed error for an invalid ID.
    pub fn try_get(&self, id: ItemId) -> Result<&[f64], ModelError> {
        self.values
            .get(id.0)
            .map(Vec::as_slice)
            .ok_or_else(|| ModelError::UnknownItem(format!("ItemId({})", id.0)))
    }

    /// Return one item value, or NaN when the item/period index is invalid.
    ///
    /// Use try_at when invalid indices must be handled explicitly.
    pub fn at(&self, id: ItemId, period_index: usize) -> f64 {
        self.try_at(id, period_index).unwrap_or(f64::NAN)
    }

    /// Return one item value or a typed error for an invalid item/period index.
    pub fn try_at(&self, id: ItemId, period_index: usize) -> Result<f64, ModelError> {
        self.try_get(id)?.get(period_index).copied().ok_or_else(|| {
            ModelError::InvalidAssumption(format!("period index {period_index} is out of range"))
        })
    }

    /// Return a named item series, or an empty slice when the name is unknown.
    ///
    /// Use try_by_name when missing names must be handled explicitly.
    pub fn by_name(&self, name: &str) -> &[f64] {
        self.try_by_name(name).unwrap_or(&[])
    }

    /// Return a named item series or a typed error when the name is unknown.
    pub fn try_by_name(&self, name: &str) -> Result<&[f64], ModelError> {
        let index = self
            .by_name
            .get(name)
            .copied()
            .ok_or_else(|| ModelError::UnknownItem(name.to_owned()))?;
        self.values
            .get(index)
            .map(Vec::as_slice)
            .ok_or_else(|| ModelError::UnknownItem(name.to_owned()))
    }

    /// Render values as CSV, with one row per item and one column per period.
    pub fn to_table(&self) -> String {
        let mut output = String::from("item");
        for period in &self.periods {
            output.push(',');
            output.push_str(&csv_escape(&period.label));
        }
        output.push('\n');

        for (index, row) in self.values.iter().enumerate() {
            output.push_str(&csv_escape(
                self.names.get(index).map(String::as_str).unwrap_or(""),
            ));
            for value in row {
                output.push(',');
                output.push_str(&value.to_string());
            }
            output.push('\n');
        }
        output
    }

    /// Check that the sum of asset lines equals the sum of liability/equity lines.
    ///
    /// The first failing period and the asset-minus-liabilities/equity delta are returned.
    pub fn check_balance(
        &self,
        assets: &[&str],
        liab_equity: &[&str],
        tol: f64,
    ) -> Result<(), String> {
        if !tol.is_finite() || tol < 0.0 {
            return Err("tolerance must be finite and non-negative".to_owned());
        }
        if assets.is_empty() || liab_equity.is_empty() {
            return Err(
                "balance checks require at least one asset and one liability/equity line"
                    .to_owned(),
            );
        }
        let asset_rows = self.named_rows(assets)?;
        let liability_rows = self.named_rows(liab_equity)?;
        for (period_index, period) in self.periods.iter().enumerate() {
            let asset_total = sum_at(&asset_rows, period_index);
            let liability_total = sum_at(&liability_rows, period_index);
            let delta = asset_total - liability_total;
            if !delta.is_finite() || delta.abs() > tol {
                return Err(format!("{}: balance delta {:.12}", period.label, delta));
            }
        }
        Ok(())
    }

    /// Check that beginning cash plus net cash flow equals ending cash in every period.
    pub fn check_cash_reconciliation(
        &self,
        beg: &str,
        cf_net: &str,
        end: &str,
        tol: f64,
    ) -> Result<(), String> {
        if !tol.is_finite() || tol < 0.0 {
            return Err("tolerance must be finite and non-negative".to_owned());
        }
        let beginning = self.try_by_name(beg).map_err(|err| err.to_string())?;
        let net_cash_flow = self.try_by_name(cf_net).map_err(|err| err.to_string())?;
        let ending = self.try_by_name(end).map_err(|err| err.to_string())?;
        for (period_index, period) in self.periods.iter().enumerate() {
            let beg_value = beginning.get(period_index).copied().unwrap_or(f64::NAN);
            let flow_value = net_cash_flow.get(period_index).copied().unwrap_or(f64::NAN);
            let end_value = ending.get(period_index).copied().unwrap_or(f64::NAN);
            let delta = beg_value + flow_value - end_value;
            if !delta.is_finite() || delta.abs() > tol {
                return Err(format!(
                    "{}: cash reconciliation delta {:.12}",
                    period.label, delta
                ));
            }
        }
        Ok(())
    }

    fn named_rows(&self, names: &[&str]) -> Result<Vec<&[f64]>, String> {
        names
            .iter()
            .map(|name| self.try_by_name(name).map_err(|error| error.to_string()))
            .collect()
    }
}

fn sum_at(rows: &[&[f64]], period_index: usize) -> f64 {
    rows.iter()
        .map(|row| row.get(period_index).copied().unwrap_or(f64::NAN))
        .sum()
}

fn csv_escape(value: &str) -> String {
    if value
        .chars()
        .any(|character| matches!(character, ',' | '"' | '\n' | '\r'))
    {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}
