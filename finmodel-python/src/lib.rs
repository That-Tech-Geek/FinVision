use chrono::NaiveDate;
use finmodel::{c, prev, ref_, DcfInput, Expr, ItemId, ModelBuilder, Period, Statement};
use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
struct PeriodSpec { label: String, start: String, end: String, is_historical: bool }
#[derive(Deserialize)]
struct ItemSpec { name: String, statement: String, kind: String, values: Option<Vec<f64>>, historical: Option<Vec<Option<f64>>>, formula: Option<Value> }

fn statement(s: &str) -> PyResult<Statement> {
    match s.to_lowercase().as_str() {
        "income" => Ok(Statement::Income), "balance" => Ok(Statement::Balance),
        "cashflow" | "cash_flow" => Ok(Statement::CashFlow), "assumption" => Ok(Statement::Assumption),
        _ => Err(PyValueError::new_err(format!("unknown statement: {s}"))),
    }
}
fn expression(v: &Value, names: &[String]) -> PyResult<Expr> {
    let op = v.get("op").and_then(Value::as_str).ok_or_else(|| PyValueError::new_err("expression requires op"))?;
    let arg = |key: &str| v.get(key).ok_or_else(|| PyValueError::new_err(format!("expression requires {key}")));
    let child = |key: &str| expression(arg(key)?, names);
    match op {
        "const" => Ok(c(arg("value")?.as_f64().ok_or_else(|| PyValueError::new_err("const.value must be numeric"))?)),
        "ref" | "prev" => {
            let name = arg("item")?.as_str().ok_or_else(|| PyValueError::new_err("ref.item must be a name"))?;
            let id = names.iter().position(|n| n == name).ok_or_else(|| PyValueError::new_err(format!("unknown referenced item: {name}")))?;
            let offset = if op == "prev" { -1 } else { v.get("offset").and_then(Value::as_i64).unwrap_or(0) as i32 };
            Ok(Expr::Ref(ItemId(id), offset))
        }
        "add" => Ok(child("left")?.add(child("right")?)),
        "sub" => Ok(child("left")?.sub(child("right")?)),
        "mul" => Ok(child("left")?.mul(child("right")?)),
        "div" => Ok(child("left")?.div(child("right")?)),
        "max" => Ok(child("left")?.max(child("right")?)),
        "min" => Ok(child("left")?.min(child("right")?)),
        "neg" => Ok(child("value")?.neg()),
        "if" => Ok(Expr::IfThenElse { cond: Box::new(child("condition")?), then: Box::new(child("then")?), otherwise: Box::new(child("else")?) }),
        _ => Err(PyValueError::new_err(format!("unsupported expression op: {op}"))),
    }
}

#[pyfunction]
fn solve_model(spec_json: &str) -> PyResult<String> {
    let root: Value = serde_json::from_str(spec_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
    let periods: Vec<PeriodSpec> = serde_json::from_value(root.get("periods").cloned().ok_or_else(|| PyValueError::new_err("periods are required"))?).map_err(|e| PyValueError::new_err(e.to_string()))?;
    let items: Vec<ItemSpec> = serde_json::from_value(root.get("items").cloned().ok_or_else(|| PyValueError::new_err("items are required"))?).map_err(|e| PyValueError::new_err(e.to_string()))?;
    let rust_periods = periods.into_iter().map(|p| {
        let start = NaiveDate::parse_from_str(&p.start, "%Y-%m-%d").map_err(|e| PyValueError::new_err(e.to_string()))?;
        let end = NaiveDate::parse_from_str(&p.end, "%Y-%m-%d").map_err(|e| PyValueError::new_err(e.to_string()))?;
        Ok(Period { label:p.label, start, end, is_historical:p.is_historical })
    }).collect::<PyResult<Vec<_>>>()?;
    let names: Vec<String> = items.iter().map(|i| i.name.clone()).collect();
    let mut builder = ModelBuilder::new(rust_periods);
    for item in items {
        let st = statement(&item.statement)?;
        match item.kind.as_str() {
            "input" => { builder.input(item.name, st, item.values.ok_or_else(|| PyValueError::new_err("input requires values"))?); }
            "formula" => { builder.formula(item.name, st, expression(item.formula.as_ref().ok_or_else(|| PyValueError::new_err("formula requires formula"))?, &names)?); }
            "plug" => { builder.plug(item.name, st, expression(item.formula.as_ref().ok_or_else(|| PyValueError::new_err("plug requires formula"))?, &names)?); }
            "hybrid" => { builder.hybrid(item.name, st, item.historical.ok_or_else(|| PyValueError::new_err("hybrid requires historical slots"))?, expression(item.formula.as_ref().ok_or_else(|| PyValueError::new_err("hybrid requires formula"))?, &names)?); }
            other => return Err(PyValueError::new_err(format!("unsupported item kind: {other}"))),
        }
    }
    let solution = builder.build().solve().map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
    let values: serde_json::Map<String, Value> = solution.names.iter().enumerate().map(|(i,n)| (n.clone(), json!(solution.values[i]))).collect();
    serde_json::to_string(&json!({"periods": solution.periods.iter().map(|p| &p.label).collect::<Vec<_>>(), "values": values, "iterations":solution.iterations, "converged":solution.converged})).map_err(|e| PyRuntimeError::new_err(e.to_string()))
}

#[pyfunction]
fn dcf(fcffs: Vec<f64>, discount_years: Vec<f64>, wacc: f64, terminal_growth: f64, net_debt: f64, shares_outstanding: f64) -> PyResult<String> {
    let input = DcfInput { fcff:fcffs, discount_years, wacc, terminal_growth, net_debt, shares_outstanding };
    let output = input.run().map_err(|e| PyValueError::new_err(e.to_string()))?;
    serde_json::to_string(&json!({"pv_explicit":output.pv_explicit,"pv_terminal":output.pv_terminal,"enterprise_value":output.enterprise_value,"equity_value":output.equity_value,"per_share":output.per_share})).map_err(|e| PyRuntimeError::new_err(e.to_string()))
}

#[pyfunction]
fn wacc(equity: f64, debt: f64, cost_equity: f64, cost_debt: f64, tax_rate: f64) -> PyResult<f64> {
    finmodel::valuation::wacc::try_wacc(equity, debt, cost_equity, cost_debt, tax_rate).map_err(|e| PyValueError::new_err(e.to_string()))
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(solve_model, m)?)?;
    m.add_function(wrap_pyfunction!(dcf, m)?)?;
    m.add_function(wrap_pyfunction!(wacc, m)?)?;
    Ok(())
}
