#![forbid(unsafe_code)]
//! Deterministic financial modeling primitives for integrated statements and valuation.
//!
//! The crate separates immutable model structure from solved values. Formulas are
//! represented as an expression AST so models can be inspected and evaluated without
//! closure capture or dynamic code execution.

pub mod error;
pub mod expr;
pub mod item;
pub mod model;
pub mod period;
pub mod solution;
pub mod solve;
pub mod statement;

pub use error::ModelError;
pub use expr::{c, prev, ref_, BinOp, Expr};
pub use item::{ItemDef, ItemId, ItemKind};
pub use model::{Model, ModelBuilder};
pub use period::Period;
pub use solution::Solution;
pub use statement::Statement;
