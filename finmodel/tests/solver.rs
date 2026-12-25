use approx::assert_abs_diff_eq;
use finmodel::{c, prev, ref_, ItemId, ModelBuilder, ModelError, Period, Statement};

fn periods(count: usize) -> Vec<Period> {
    Period::annual(2024, 2023 + count as i32, 2023)
}

#[test]
fn two_item_acyclic_model_solves_in_one_pass() {
    let mut builder = ModelBuilder::new(periods(2));
    let revenue = builder.input("revenue", Statement::Income, vec![100.0, 110.0]);
    let ebitda = builder.formula("ebitda", Statement::Income, ref_(revenue).mul(c(0.2)));
    let solution = builder.build().solve().expect("model should solve");

    assert!(solution.converged);
    assert_eq!(solution.iterations, 1);
    assert_abs_diff_eq!(solution.at(ebitda, 0), 20.0, epsilon = 1e-12);
    assert_abs_diff_eq!(solution.at(ebitda, 1), 22.0, epsilon = 1e-12);
}

#[test]
fn unknown_item_reference_returns_typed_error() {
    let mut builder = ModelBuilder::new(periods(1));
    builder.formula(
        "bad_reference",
        Statement::Income,
        ref_(ItemId(99)).add(c(1.0)),
    );
    assert_eq!(
        builder.build().solve().unwrap_err(),
        ModelError::UnknownItem("ItemId(99)".to_owned())
    );
}

#[test]
fn prior_period_reference_at_start_returns_error() {
    let mut builder = ModelBuilder::new(periods(1));
    let revenue = builder.input("revenue", Statement::Income, vec![100.0]);
    builder.formula("prior_revenue", Statement::Income, prev(revenue));
    assert_eq!(
        builder.build().solve().unwrap_err(),
        ModelError::RefBeforeStart
    );
}

#[test]
fn hybrid_uses_actual_then_formula() {
    let mut builder = ModelBuilder::new(periods(2));
    let growth = builder.input("growth", Statement::Assumption, vec![0.1, 0.1]);
    let revenue = builder.hybrid(
        "revenue",
        Statement::Income,
        vec![Some(100.0), None],
        ref_(growth).mul(c(100.0)),
    );
    let solution = builder.build().solve().expect("hybrid should solve");

    assert_abs_diff_eq!(solution.at(revenue, 0), 100.0, epsilon = 1e-12);
    assert_abs_diff_eq!(solution.at(revenue, 1), 10.0, epsilon = 1e-12);
}

#[test]
fn division_by_zero_returns_zero_without_panicking() {
    let mut builder = ModelBuilder::new(periods(1));
    let ratio = builder.formula("ratio", Statement::Assumption, c(100.0).div(c(0.0)));
    let solution = builder.build().solve().expect("division is guarded");
    assert_abs_diff_eq!(solution.at(ratio, 0), 0.0, epsilon = 1e-12);
}

#[test]
fn circular_pair_converges_with_gauss_seidel() {
    let mut builder = ModelBuilder::new(periods(1));
    let a = builder.formula("a", Statement::Assumption, ref_(ItemId(1)).add(c(1.0)));
    let b = builder.formula("b", Statement::Assumption, ref_(a).mul(c(0.5)).add(c(1.0)));
    let solution = builder.build().solve().expect("cycle should converge");

    assert!(solution.converged);
    assert!(solution.iterations <= 100);
    assert_abs_diff_eq!(solution.at(a, 0), 4.0, epsilon = 1e-7);
    assert_abs_diff_eq!(solution.at(b, 0), 3.0, epsilon = 1e-7);
}

#[test]
fn divergent_cycle_returns_no_convergence() {
    let mut builder = ModelBuilder::new(periods(1));
    builder.formula(
        "divergent",
        Statement::Assumption,
        ref_(ItemId(0)).mul(c(2.0)).add(c(1.0)),
    );
    assert_eq!(
        builder.build().solve().unwrap_err(),
        ModelError::NoConvergence { iterations: 100 }
    );
}

#[test]
fn input_series_length_must_match_period_count() {
    let mut builder = ModelBuilder::new(periods(2));
    builder.input("short", Statement::Assumption, vec![1.0]);
    let error = builder.build().solve().unwrap_err();
    assert!(matches!(error, ModelError::InvalidAssumption(_)));
}

#[test]
fn forward_period_reference_is_rejected() {
    let mut builder = ModelBuilder::new(periods(2));
    let input = builder.input("input", Statement::Assumption, vec![1.0, 2.0]);
    builder.formula(
        "forward",
        Statement::Assumption,
        finmodel::Expr::Ref(input, 1),
    );
    assert!(matches!(
        builder.build().solve(),
        Err(ModelError::UnsupportedForwardReference { .. })
    ));
}

#[test]
fn min_max_and_conditional_expressions_evaluate() {
    let mut builder = ModelBuilder::new(periods(1));
    let value = builder.formula(
        "value",
        Statement::Assumption,
        c(-4.0)
            .max(c(3.0))
            .add(c(8.0).min(c(2.0)))
            .add(finmodel::Expr::IfThenElse {
                cond: Box::new(c(1.0)),
                then: Box::new(c(5.0)),
                otherwise: Box::new(c(9.0)),
            }),
    );
    let solution = builder.build().solve().expect("expression should evaluate");
    assert_abs_diff_eq!(solution.at(value, 0), 10.0, epsilon = 1e-12);
}

#[test]
fn non_finite_input_is_rejected() {
    let mut builder = ModelBuilder::new(periods(1));
    builder.input("bad_input", Statement::Assumption, vec![f64::NAN]);
    assert!(matches!(
        builder.build().solve(),
        Err(ModelError::NonFiniteValue { .. })
    ));
}
