use approx::assert_abs_diff_eq;
use finmodel::{c, ref_, wire_debt, DebtSchedule, ItemId, ModelBuilder, Period, Statement};

fn one_period_builder(fcf_value: f64) -> (ModelBuilder, ItemId) {
    let mut builder = ModelBuilder::new(Period::annual(2024, 2024, 2024));
    let fcf = builder.input("fcf_pre_debt", Statement::CashFlow, vec![fcf_value]);
    (builder, fcf)
}

fn schedule(
    fcf_pre_debt: ItemId,
    opening_term_debt: f64,
    opening_revolver: f64,
    sweep_pct: f64,
) -> DebtSchedule {
    DebtSchedule {
        name_prefix: "debt".to_owned(),
        opening_term_debt: vec![Some(opening_term_debt)],
        opening_revolver: vec![Some(opening_revolver)],
        term_rate: vec![0.05],
        revolver_rate: vec![0.08],
        amortization_pct: vec![0.0],
        sweep_pct: vec![sweep_pct],
        interest_tax_shield_rate: vec![0.25],
        original_term_debt: opening_term_debt,
        revolver_limit: Some(50.0),
        fcf_pre_debt,
    }
}

#[test]
fn beginning_balance_interest_uses_opening_debt() {
    let (mut builder, fcf) = one_period_builder(100.0);
    let items =
        wire_debt(&mut builder, &schedule(fcf, 100.0, 0.0, 0.0)).expect("schedule should be valid");
    let solution = builder.build().solve().expect("model should solve");
    assert_abs_diff_eq!(solution.at(items.int_term, 0), 5.0, epsilon = 1e-12);
}

#[test]
fn cash_available_after_interest_reflects_the_tax_shield() {
    let (mut builder, fcf) = one_period_builder(100.0);
    let items = wire_debt(&mut builder, &schedule(fcf, 100.0, 0.0, 0.0))
        .expect("schedule should be valid");
    let solution = builder.build().solve().expect("model should solve");
    assert_abs_diff_eq!(solution.at(items.int_term, 0), 5.0, epsilon = 1e-12);
    assert_abs_diff_eq!(solution.at(items.cash_for_sweep, 0), 96.25, epsilon = 1e-12);
}

#[test]
fn cash_sweep_is_capped_at_remaining_term_debt() {
    let (mut builder, fcf) = one_period_builder(100.0);
    let mut debt = schedule(fcf, 5.0, 0.0, 1.0);
    debt.term_rate[0] = 0.0;
    let items = wire_debt(&mut builder, &debt).expect("schedule should be valid");
    let solution = builder.build().solve().expect("model should solve");
    assert_abs_diff_eq!(solution.at(items.sweep, 0), 5.0, epsilon = 1e-12);
    assert_abs_diff_eq!(solution.at(items.term_debt_end, 0), 0.0, epsilon = 1e-12);
}

#[test]
fn revolver_draws_only_for_a_cash_shortfall_and_repays_from_surplus() {
    let (mut draw_builder, draw_fcf) = one_period_builder(-20.0);
    let mut draw_schedule = schedule(draw_fcf, 100.0, 0.0, 0.0);
    draw_schedule.term_rate[0] = 0.0;
    draw_schedule.revolver_rate[0] = 0.0;
    let draw_items =
        wire_debt(&mut draw_builder, &draw_schedule).expect("schedule should be valid");
    let draw_solution = draw_builder.build().solve().expect("model should solve");
    assert_abs_diff_eq!(
        draw_solution.at(draw_items.revolver_draw, 0),
        20.0,
        epsilon = 1e-12
    );

    let (mut repay_builder, repay_fcf) = one_period_builder(30.0);
    let mut repay_schedule = schedule(repay_fcf, 100.0, 10.0, 0.0);
    repay_schedule.term_rate[0] = 0.0;
    repay_schedule.revolver_rate[0] = 0.0;
    let repay_items =
        wire_debt(&mut repay_builder, &repay_schedule).expect("schedule should be valid");
    let repay_solution = repay_builder.build().solve().expect("model should solve");
    assert_abs_diff_eq!(
        repay_solution.at(repay_items.revolver_repayment, 0),
        10.0,
        epsilon = 1e-12
    );
    assert_abs_diff_eq!(
        repay_solution.at(repay_items.revolver_end, 0),
        0.0,
        epsilon = 1e-12
    );
}

#[test]
fn ending_balance_interest_variant_converges_within_twenty_iterations() {
    let mut beginning_builder = ModelBuilder::new(Period::annual(2024, 2024, 2024));
    let opening = beginning_builder.input("opening_debt", Statement::Balance, vec![100.0]);
    let fcf = beginning_builder.input("fcf", Statement::CashFlow, vec![10.0]);
    let rate = beginning_builder.input("rate", Statement::Assumption, vec![0.0005]);
    let beginning_interest =
        beginning_builder.formula("interest", Statement::Income, ref_(opening).mul(ref_(rate)));
    let beginning_cash = beginning_builder.formula(
        "cash_after_interest",
        Statement::CashFlow,
        ref_(fcf).sub(ref_(beginning_interest)),
    );
    let beginning_sweep = beginning_builder.formula(
        "sweep",
        Statement::CashFlow,
        ref_(beginning_cash).max(c(0.0)),
    );
    let beginning_end = beginning_builder.formula(
        "debt_end",
        Statement::Balance,
        ref_(opening).sub(ref_(beginning_sweep)),
    );
    let beginning_solution = beginning_builder
        .build()
        .solve()
        .expect("beginning basis should solve");

    let mut ending_builder = ModelBuilder::new(Period::annual(2024, 2024, 2024));
    let ending_opening = ending_builder.input("opening_debt", Statement::Balance, vec![100.0]);
    let ending_fcf = ending_builder.input("fcf", Statement::CashFlow, vec![10.0]);
    let ending_rate = ending_builder.input("rate", Statement::Assumption, vec![0.0005]);
    // These reserved IDs create an intentional same-period circular pair.
    let ending_interest_id = ItemId(3);
    let ending_debt_id = ItemId(4);
    ending_builder.formula(
        "interest",
        Statement::Income,
        ref_(ending_debt_id).mul(ref_(ending_rate)),
    );
    ending_builder.formula(
        "debt_end",
        Statement::Balance,
        ref_(ending_opening).sub(ref_(ending_fcf).sub(ref_(ending_interest_id)).max(c(0.0))),
    );
    let ending_solution = ending_builder
        .build()
        .solve()
        .expect("ending basis should converge");

    assert!(ending_solution.iterations <= 20);
    assert_abs_diff_eq!(
        beginning_solution.at(beginning_end, 0),
        ending_solution.at(ending_debt_id, 0),
        epsilon = 0.01
    );
}
