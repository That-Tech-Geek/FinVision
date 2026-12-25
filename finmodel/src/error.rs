//! Typed errors returned by model construction, evaluation, and valuation.

use thiserror::Error;

/// Errors raised while validating or solving a financial model.
#[derive(Debug, Error, PartialEq)]
pub enum ModelError {
    /// A period reference points before the beginning of the model horizon.
    #[error("period reference before start of model")]
    RefBeforeStart,
    /// A period reference points beyond the model horizon.
    #[error("reference to {item} at period index {period} is past the model end")]
    RefPastEnd { item: String, period: usize },
    /// A reference points to an item that is not registered in the model.
    #[error("unknown model item: {0}")]
    UnknownItem(String),
    /// The iterative solver did not reach its residual tolerance.
    #[error("model did not converge after {iterations} iterations")]
    NoConvergence { iterations: usize },
    /// An assumption, model shape, or unsupported reference is invalid.
    #[error("invalid assumption or model: {0}")]
    InvalidAssumption(String),
    /// An input or formula produced a non-finite numeric value.
    #[error("non-finite value for {item} at period index {period}")]
    NonFiniteValue { item: String, period: usize },
    /// The chronological solver cannot evaluate an in-range forward-period reference.
    #[error("forward-period reference from {item} with offset {offset} at period {period} is unsupported")]
    UnsupportedForwardReference {
        item: String,
        offset: i32,
        period: usize,
    },
    /// A DCF was supplied without explicit cash flows.
    #[error("cash-flow series is empty")]
    EmptyCashflows,
}
