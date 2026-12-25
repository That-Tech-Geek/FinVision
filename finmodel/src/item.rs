//! Item identifiers, formula kinds, and item definitions.

use crate::{expr::Expr, statement::Statement};

/// Stable index into a model's item vector.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ItemId(pub usize);

/// The source of values for a model item.
#[derive(Clone, Debug, PartialEq)]
pub enum ItemKind {
    /// Explicit historical actuals or assumption values for every period.
    Input(Vec<f64>),
    /// Formula evaluated in every period.
    Formula(Expr),
    /// Historical actuals where present and a formula for remaining periods.
    Hybrid {
        /// Historical value by period; None means evaluate the formula.
        historical: Vec<Option<f64>>,
        /// Formula used where no historical value is supplied.
        formula: Expr,
    },
    /// Formula representing a deliberate model plug, such as a revolver draw.
    Plug(Expr),
}

/// A named model line and its statement classification.
#[derive(Clone, Debug, PartialEq)]
pub struct ItemDef {
    /// Unique model item name.
    pub name: String,
    /// Statement or model section.
    pub statement: Statement,
    /// Input or formula behavior.
    pub kind: ItemKind,
    /// Unit label, such as USD mm, shares mm, or percent.
    pub units: &'static str,
}

impl ItemDef {
    /// Create an item definition with an explicit unit label.
    pub fn new(
        name: impl Into<String>,
        statement: Statement,
        kind: ItemKind,
        units: &'static str,
    ) -> ItemDef {
        ItemDef {
            name: name.into(),
            statement,
            kind,
            units,
        }
    }
}
