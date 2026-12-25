//! Chronological deterministic model solver.

use std::collections::{HashSet, VecDeque};

use crate::{
    error::ModelError,
    expr::Expr,
    item::ItemKind,
    model::Model,
    solution::Solution,
};

const MAX_ITERATIONS: usize = 100;
const CONVERGENCE_TOLERANCE: f64 = 1e-8;

impl Model {
    /// Solve the model chronologically and return a separate immutable solution.
    pub fn solve(&self) -> Result<Solution, ModelError> {
        self.validate()?;
        let period_count = self.periods.len();
        let item_count = self.items.len();
        let names: Vec<String> = self.items.iter().map(|item| item.name.clone()).collect();
        let (order, has_cycle) = self.evaluation_order();

        let mut values = vec![vec![0.0; period_count]; item_count];
        let mut max_iterations = 0;

        for t in 0..period_count {
            for (index, item) in self.items.iter().enumerate() {
                match &item.kind {
                    ItemKind::Input(series) => values[index][t] = series[t],
                    ItemKind::Hybrid { historical, .. } => {
                        if let Some(value) = historical[t] {
                            values[index][t] = value;
                        }
                    }
                    ItemKind::Formula(_) | ItemKind::Plug(_) => {}
                }
            }

            let period_iterations = if has_cycle {
                self.solve_period_iteratively(t, &order, &names, &mut values)?
            } else {
                self.evaluate_pass(t, &order, &names, &mut values)?;
                1
            };
            max_iterations = max_iterations.max(period_iterations);
        }

        let by_name = self
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| (item.name.clone(), index))
            .collect();

        Ok(Solution {
            periods: self.periods.clone(),
            values,
            names,
            by_name,
            iterations: max_iterations,
            converged: true,
        })
    }

    fn validate(&self) -> Result<(), ModelError> {
        if self.periods.is_empty() {
            return Err(ModelError::InvalidAssumption(
                "model must contain at least one period".to_owned(),
            ));
        }

        let expected = self.periods.len();
        let mut seen = HashSet::new();
        for item in &self.items {
            if item.name.trim().is_empty() {
                return Err(ModelError::InvalidAssumption(
                    "item names must not be empty".to_owned(),
                ));
            }
            if !seen.insert(item.name.as_str()) {
                return Err(ModelError::InvalidAssumption(format!(
                    "duplicate item name: {}",
                    item.name
                )));
            }

            let series: Option<&[f64]> = match &item.kind {
                ItemKind::Input(values) => {
                    if values.len() != expected {
                        return Err(ModelError::InvalidAssumption(format!(
                            "input {} has {} values; expected {expected}",
                            item.name,
                            values.len()
                        )));
                    }
                    Some(values)
                }
                ItemKind::Hybrid { historical, .. } => {
                    if historical.len() != expected {
                        return Err(ModelError::InvalidAssumption(format!(
                            "hybrid {} has {} historical slots; expected {expected}",
                            item.name,
                            historical.len()
                        )));
                    }
                    None
                }
                ItemKind::Formula(_) | ItemKind::Plug(_) => None,
            };

            if let Some(values) = series {
                for (period, value) in values.iter().enumerate() {
                    if !value.is_finite() {
                        return Err(ModelError::NonFiniteValue {
                            item: item.name.clone(),
                            period,
                        });
                    }
                }
            }

            if let ItemKind::Hybrid { historical, .. } = &item.kind {
                for (period, value) in historical.iter().enumerate() {
                    if value.is_some_and(|value| !value.is_finite()) {
                        return Err(ModelError::NonFiniteValue {
                            item: item.name.clone(),
                            period,
                        });
                    }
                }
            }
        }
        Ok(())
    }

    fn expression(item_kind: &ItemKind) -> Option<&Expr> {
        match item_kind {
            ItemKind::Formula(expression) | ItemKind::Plug(expression) => Some(expression),
            ItemKind::Hybrid { formula, .. } => Some(formula),
            ItemKind::Input(_) => None,
        }
    }

    fn evaluation_order(&self) -> (Vec<usize>, bool) {
        let count = self.items.len();
        let mut edges = vec![Vec::<usize>::new(); count];
        let mut indegree = vec![0usize; count];

        for (dependent, item) in self.items.iter().enumerate() {
            let Some(expression) = Self::expression(&item.kind) else {
                continue;
            };
            let mut dependencies = Vec::new();
            expression.dependencies(&mut dependencies);
            for (dependency, offset) in dependencies {
                if offset == 0 && dependency.0 < count {
                    let outgoing = &mut edges[dependency.0];
                    if !outgoing.contains(&dependent) {
                        outgoing.push(dependent);
                        indegree[dependent] += 1;
                    }
                }
            }
        }

        let mut ready = VecDeque::new();
        for (index, degree) in indegree.iter().enumerate() {
            if *degree == 0 {
                ready.push_back(index);
            }
        }

        let mut order = Vec::with_capacity(count);
        let mut included = vec![false; count];
        while let Some(index) = ready.pop_front() {
            if included[index] {
                continue;
            }
            included[index] = true;
            order.push(index);
            for dependent in &edges[index] {
                indegree[*dependent] -= 1;
                if indegree[*dependent] == 0 {
                    ready.push_back(*dependent);
                }
            }
        }

        let has_cycle = order.len() != count;
        if has_cycle {
            // Kahn returns only the acyclic prefix. Keep every remaining node in a
            // deterministic order so Gauss-Seidel actually evaluates cycle members.
            for (index, was_included) in included.iter().enumerate() {
                if !was_included {
                    order.push(index);
                }
            }
        }
        (order, has_cycle)
    }

    fn solve_period_iteratively(
        &self,
        t: usize,
        order: &[usize],
        names: &[String],
        values: &mut [Vec<f64>],
    ) -> Result<usize, ModelError> {
        for iteration in 1..=MAX_ITERATIONS {
            let snapshot: Vec<f64> = values.iter().map(|row| row[t]).collect();
            self.evaluate_pass(t, order, names, values)?;
            let mut max_delta: f64 = 0.0;
            for (index, row) in values.iter().enumerate() {
                let delta = (row[t] - snapshot[index]).abs();
                if !delta.is_finite() {
                    return Err(ModelError::NonFiniteValue {
                        item: names[index].clone(),
                        period: t,
                    });
                }
                max_delta = max_delta.max(delta);
            }
            if max_delta < CONVERGENCE_TOLERANCE {
                return Ok(iteration);
            }
        }
        Err(ModelError::NoConvergence {
            iterations: MAX_ITERATIONS,
        })
    }

    fn evaluate_pass(
        &self,
        t: usize,
        order: &[usize],
        names: &[String],
        values: &mut [Vec<f64>],
    ) -> Result<(), ModelError> {
        for index in order {
            let item = &self.items[*index];
            let expression = match &item.kind {
                ItemKind::Input(_) => continue,
                ItemKind::Formula(expression) | ItemKind::Plug(expression) => expression,
                ItemKind::Hybrid { historical, formula } => {
                    if historical[t].is_some() {
                        continue;
                    }
                    formula
                }
            };
            let value = expression.eval(
                t,
                values,
                names,
                self.periods.len(),
                &item.name,
            )?;
            values[*index][t] = value;
        }
        Ok(())
    }
}
