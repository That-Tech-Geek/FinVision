//! Expression AST and safe recursive evaluation.

use crate::{error::ModelError, item::ItemId};

/// Binary arithmetic operation supported by Expr.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BinOp {
    /// Addition.
    Add,
    /// Subtraction.
    Sub,
    /// Multiplication.
    Mul,
    /// Division, returning zero when the denominator is near zero.
    Div,
}

/// A formula expression. References use zero-based period offsets.
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    /// A numeric constant.
    Const(f64),
    /// A reference to an item at a relative period offset.
    Ref(ItemId, i32),
    /// A binary arithmetic operation.
    BinOp(BinOp, Box<Expr>, Box<Expr>),
    /// Unary negation.
    Neg(Box<Expr>),
    /// Maximum of two expressions.
    Max(Box<Expr>, Box<Expr>),
    /// Minimum of two expressions.
    Min(Box<Expr>, Box<Expr>),
    /// Numeric conditional; a condition greater than zero selects then.
    IfThenElse {
        /// Condition expression.
        cond: Box<Expr>,
        /// Expression evaluated when the condition is positive.
        then: Box<Expr>,
        /// Expression evaluated otherwise.
        otherwise: Box<Expr>,
    },
}

impl Expr {
    // These fluent names are part of the requested AST builder API; operator traits
    // are intentionally not required for expression construction.
    #[allow(clippy::should_implement_trait)]
    /// Add another expression to this expression.
    pub fn add(self, rhs: Expr) -> Expr {
        Expr::BinOp(BinOp::Add, Box::new(self), Box::new(rhs))
    }

    /// Subtract another expression from this expression.
    pub fn sub(self, rhs: Expr) -> Expr {
        Expr::BinOp(BinOp::Sub, Box::new(self), Box::new(rhs))
    }

    /// Multiply this expression by another expression.
    pub fn mul(self, rhs: Expr) -> Expr {
        Expr::BinOp(BinOp::Mul, Box::new(self), Box::new(rhs))
    }

    /// Divide this expression by another expression.
    pub fn div(self, rhs: Expr) -> Expr {
        Expr::BinOp(BinOp::Div, Box::new(self), Box::new(rhs))
    }

    /// Return the maximum of this expression and another expression.
    pub fn max(self, rhs: Expr) -> Expr {
        Expr::Max(Box::new(self), Box::new(rhs))
    }

    /// Return the minimum of this expression and another expression.
    pub fn min(self, rhs: Expr) -> Expr {
        Expr::Min(Box::new(self), Box::new(rhs))
    }

    /// Negate this expression.
    pub fn neg(self) -> Expr {
        Expr::Neg(Box::new(self))
    }

    pub(crate) fn dependencies(&self, output: &mut Vec<(ItemId, i32)>) {
        match self {
            Expr::Const(_) => {}
            Expr::Ref(id, offset) => output.push((*id, *offset)),
            Expr::BinOp(_, lhs, rhs) | Expr::Max(lhs, rhs) | Expr::Min(lhs, rhs) => {
                lhs.dependencies(output);
                rhs.dependencies(output);
            }
            Expr::Neg(inner) => inner.dependencies(output),
            Expr::IfThenElse {
                cond,
                then,
                otherwise,
            } => {
                cond.dependencies(output);
                then.dependencies(output);
                otherwise.dependencies(output);
            }
        }
    }

    pub(crate) fn eval(
        &self,
        t: usize,
        values: &[Vec<f64>],
        item_names: &[String],
        period_count: usize,
        evaluating_item: &str,
    ) -> Result<f64, ModelError> {
        let value = match self {
            Expr::Const(value) => *value,
            Expr::Ref(id, offset) => {
                let referenced_name = item_names
                    .get(id.0)
                    .cloned()
                    .unwrap_or_else(|| format!("ItemId({})", id.0));
                if id.0 >= values.len() {
                    return Err(ModelError::UnknownItem(referenced_name));
                }
                let target = (t as i64) + i64::from(*offset);
                if target < 0 {
                    return Err(ModelError::RefBeforeStart);
                }
                if target >= period_count as i64 {
                    return Err(ModelError::RefPastEnd {
                        item: referenced_name,
                        period: target as usize,
                    });
                }
                if *offset > 0 {
                    return Err(ModelError::UnsupportedForwardReference {
                        item: referenced_name,
                        offset: *offset,
                        period: t,
                    });
                }
                values[id.0]
                    .get(target as usize)
                    .copied()
                    .ok_or_else(|| ModelError::UnknownItem(format!("ItemId({})", id.0)))?
            }
            Expr::BinOp(op, lhs, rhs) => {
                let a = lhs.eval(t, values, item_names, period_count, evaluating_item)?;
                let b = rhs.eval(t, values, item_names, period_count, evaluating_item)?;
                match op {
                    BinOp::Add => a + b,
                    BinOp::Sub => a - b,
                    BinOp::Mul => a * b,
                    BinOp::Div if b.abs() < 1e-12 => 0.0,
                    BinOp::Div => a / b,
                }
            }
            Expr::Neg(inner) => {
                -inner.eval(t, values, item_names, period_count, evaluating_item)?
            }
            Expr::Max(lhs, rhs) => lhs
                .eval(t, values, item_names, period_count, evaluating_item)?
                .max(rhs.eval(t, values, item_names, period_count, evaluating_item)?),
            Expr::Min(lhs, rhs) => lhs
                .eval(t, values, item_names, period_count, evaluating_item)?
                .min(rhs.eval(t, values, item_names, period_count, evaluating_item)?),
            Expr::IfThenElse {
                cond,
                then,
                otherwise,
            } => {
                if cond.eval(t, values, item_names, period_count, evaluating_item)? > 0.0 {
                    then.eval(t, values, item_names, period_count, evaluating_item)?
                } else {
                    otherwise.eval(t, values, item_names, period_count, evaluating_item)?
                }
            }
        };

        if !value.is_finite() {
            return Err(ModelError::NonFiniteValue {
                item: evaluating_item.to_owned(),
                period: t,
            });
        }
        Ok(value)
    }
}

/// Construct a constant expression.
pub fn c(value: f64) -> Expr {
    Expr::Const(value)
}

/// Construct a current-period item reference.
pub fn ref_(id: ItemId) -> Expr {
    Expr::Ref(id, 0)
}

/// Construct a prior-period item reference.
pub fn prev(id: ItemId) -> Expr {
    Expr::Ref(id, -1)
}
