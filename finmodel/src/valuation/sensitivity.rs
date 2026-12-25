//! Deterministic two-variable sensitivity grids.

/// A two-dimensional grid with rows indexed by y and columns indexed by x.
#[derive(Clone, Debug, PartialEq)]
pub struct SensitivityTable {
    /// Values tested along the horizontal axis.
    pub x_values: Vec<f64>,
    /// Values tested along the vertical axis.
    pub y_values: Vec<f64>,
    /// Output cells indexed as cells[y_index][x_index].
    pub cells: Vec<Vec<f64>>,
}

impl SensitivityTable {
    /// Render the sensitivity grid as CSV, with x values in the header.
    pub fn to_table(&self) -> String {
        let mut output = String::from("y/x");
        for x_value in &self.x_values {
            output.push(',');
            output.push_str(&csv_number(*x_value));
        }
        output.push('\n');

        for (y_index, y_value) in self.y_values.iter().enumerate() {
            output.push_str(&csv_number(*y_value));
            if let Some(row) = self.cells.get(y_index) {
                for cell in row {
                    output.push(',');
                    output.push_str(&csv_number(*cell));
                }
            }
            output.push('\n');
        }
        output
    }
}

/// Evaluate f for every x/y combination and return a reproducible grid.
///
/// Each row corresponds to one y value; each column corresponds to one x value.
pub fn grid<F>(x: &[f64], y: &[f64], mut f: F) -> SensitivityTable
where
    F: FnMut(f64, f64) -> f64,
{
    let cells = y
        .iter()
        .map(|y_value| x.iter().map(|x_value| f(*x_value, *y_value)).collect())
        .collect();
    SensitivityTable {
        x_values: x.to_vec(),
        y_values: y.to_vec(),
        cells,
    }
}

fn csv_number(value: f64) -> String {
    value.to_string()
}
