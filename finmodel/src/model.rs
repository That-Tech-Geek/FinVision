//! Immutable model structure and its builder.

use std::collections::HashMap;

use crate::{
    expr::Expr,
    item::{ItemDef, ItemId, ItemKind},
    period::Period,
    statement::Statement,
};

/// Immutable model structure. Solved values are stored separately in Solution.
#[derive(Clone, Debug)]
pub struct Model {
    /// Ordered model periods.
    pub(crate) periods: Vec<Period>,
    /// Ordered model item definitions.
    pub(crate) items: Vec<ItemDef>,
    /// Lookup from item name to item identifier.
    pub(crate) by_name: HashMap<String, ItemId>,
}

/// Mutable builder used only before a model is built.
#[derive(Clone, Debug)]
pub struct ModelBuilder {
    periods: Vec<Period>,
    items: Vec<ItemDef>,
    by_name: HashMap<String, ItemId>,
}

impl ModelBuilder {
    /// Create a builder for an ordered set of periods.
    pub fn new(periods: Vec<Period>) -> ModelBuilder {
        ModelBuilder {
            periods,
            items: Vec::new(),
            by_name: HashMap::new(),
        }
    }

    fn push(&mut self, name: impl Into<String>, statement: Statement, kind: ItemKind) -> ItemId {
        let name = name.into();
        let id = ItemId(self.items.len());
        self.by_name.entry(name.clone()).or_insert(id);
        self.items
            .push(ItemDef::new(name, statement, kind, "unspecified"));
        id
    }

    /// Register an explicit input series.
    pub fn input(
        &mut self,
        name: impl Into<String>,
        statement: Statement,
        values: Vec<f64>,
    ) -> ItemId {
        self.push(name, statement, ItemKind::Input(values))
    }

    /// Register a formula line.
    pub fn formula(
        &mut self,
        name: impl Into<String>,
        statement: Statement,
        expression: Expr,
    ) -> ItemId {
        self.push(name, statement, ItemKind::Formula(expression))
    }

    /// Register a line with historical actuals and a forecast formula.
    pub fn hybrid(
        &mut self,
        name: impl Into<String>,
        statement: Statement,
        historical: Vec<Option<f64>>,
        formula: Expr,
    ) -> ItemId {
        self.push(
            name,
            statement,
            ItemKind::Hybrid {
                historical,
                formula,
            },
        )
    }

    /// Register a deliberate formula plug, such as a revolver draw.
    pub fn plug(
        &mut self,
        name: impl Into<String>,
        statement: Statement,
        expression: Expr,
    ) -> ItemId {
        self.push(name, statement, ItemKind::Plug(expression))
    }

    /// Return an item ID by name, or the invalid sentinel if the name is unknown.
    ///
    /// Prefer try_id when absence must be handled explicitly.
    pub fn id(&self, name: &str) -> ItemId {
        self.try_id(name).unwrap_or(ItemId(usize::MAX))
    }

    /// Return an item ID by name when it has already been registered.
    pub fn try_id(&self, name: &str) -> Option<ItemId> {
        self.by_name.get(name).copied()
    }

    /// Return the identifier that will be assigned to the next registered item.
    ///
    /// This is useful when building a lagged self-reference, such as a forecast
    /// balance that depends on its own prior-period ending balance.
    pub fn next_item_id(&self) -> ItemId {
        ItemId(self.items.len())
    }

    pub(crate) fn next_item_index(&self) -> usize {
        self.items.len()
    }

    pub(crate) fn period_count(&self) -> usize {
        self.periods.len()
    }

    /// Build an immutable model. Structural validation occurs when solving.
    pub fn build(self) -> Model {
        Model {
            periods: self.periods,
            items: self.items,
            by_name: self.by_name,
        }
    }
}

impl Model {
    /// Borrow the ordered model periods without allowing structural mutation.
    pub fn periods(&self) -> &[Period] {
        &self.periods
    }

    /// Borrow the ordered item definitions without allowing structural mutation.
    pub fn items(&self) -> &[ItemDef] {
        &self.items
    }

    /// Return the identifier for a registered item name.
    pub fn item_id(&self, name: &str) -> Option<ItemId> {
        self.by_name.get(name).copied()
    }

    /// Return the number of modeled periods.
    pub fn period_count(&self) -> usize {
        self.periods.len()
    }
}
