use approx::assert_abs_diff_eq;
use finmodel::{c, prev, ref_, wire_debt, DebtSchedule, ModelBuilder, Period, Statement};

#[test]
fn three_statement_model_reconciles_and_forecast_revenue_grows() {
    let periods = Period::annual(2022, 2024, 2023);
    let mut builder = ModelBuilder::new(periods);
    let growth = builder.input("growth", Statement::Assumption, vec![0.1, 0.1, 0.1]);
    let tax_rate = builder.input("tax_rate", Statement::Assumption, vec![0.25; 3]);
    let capex_pct = builder.input("capex_pct", Statement::Assumption, vec![0.01; 3]);
    let da_pct = builder.input("da_pct", Statement::Assumption, vec![0.02; 3]);
    let gross_margin = builder.input("gross_margin", Statement::Assumption, vec![0.45; 3]);
    let opex_pct = builder.input("opex_pct", Statement::Assumption, vec![0.30; 3]);
    let nwc_pct = builder.input("nwc_pct", Statement::Assumption, vec![0.25; 3]);
    let revenue = builder.hybrid(
        "revenue",
        Statement::Income,
        vec![Some(100.0), Some(110.0), None],
        prev(finmodel::ItemId(7)).mul(c(1.0).add(ref_(growth))),
    );
    let cogs = builder.hybrid(
        "cogs",
        Statement::Income,
        vec![Some(55.0), Some(60.5), None],
        ref_(revenue).mul(c(1.0).sub(ref_(gross_margin))),
    );
    let gross_profit = builder.formula(
        "gross_profit",
        Statement::Income,
        ref_(revenue).sub(ref_(cogs)),
    );
    let opex = builder.hybrid(
        "opex",
        Statement::Income,
        vec![Some(30.0), Some(33.0), None],
        ref_(revenue).mul(ref_(opex_pct)),
    );
    let ebitda = builder.formula(
        "ebitda",
        Statement::Income,
        ref_(gross_profit).sub(ref_(opex)),
    );
    let da = builder.formula("da", Statement::Income, ref_(revenue).mul(ref_(da_pct)));
    let ebit = builder.formula("ebit", Statement::Income, ref_(ebitda).sub(ref_(da)));
    let capex = builder.formula(
        "capex",
        Statement::CashFlow,
        ref_(revenue).mul(ref_(capex_pct)),
    );
    let nwc = builder.hybrid(
        "nwc",
        Statement::Balance,
        vec![Some(25.0), Some(27.5), None],
        ref_(revenue).mul(ref_(nwc_pct)),
    );
    let delta_nwc = builder.hybrid(
        "delta_nwc",
        Statement::CashFlow,
        vec![Some(0.0), Some(2.5), None],
        ref_(nwc).sub(prev(nwc)),
    );
    let nopat = builder.formula(
        "nopat",
        Statement::Income,
        ref_(ebit).mul(c(1.0).sub(ref_(tax_rate))),
    );
    let fcf_pre_debt = builder.formula(
        "fcf_pre_debt",
        Statement::CashFlow,
        ref_(nopat)
            .add(ref_(da))
            .sub(ref_(capex))
            .sub(ref_(delta_nwc)),
    );
    let debt = wire_debt(
        &mut builder,
        &DebtSchedule {
            name_prefix: "debt".to_owned(),
            opening_term_debt: vec![Some(40.0), Some(35.0), None],
            opening_revolver: vec![Some(0.0), Some(0.0), None],
            term_rate: vec![0.06; 3],
            revolver_rate: vec![0.08; 3],
            amortization_pct: vec![0.125; 3],
            sweep_pct: vec![0.0; 3],
            interest_tax_shield_rate: vec![0.25; 3],
            original_term_debt: 40.0,
            revolver_limit: Some(25.0),
            fcf_pre_debt,
        },
    )
    .expect("debt schedule should be valid");
    let interest = builder.formula(
        "interest",
        Statement::Income,
        ref_(debt.int_term).add(ref_(debt.int_revolver)),
    );
    let ebt = builder.formula("ebt", Statement::Income, ref_(ebit).sub(ref_(interest)));
    let tax = builder.formula(
        "tax",
        Statement::Income,
        ref_(ebt).mul(ref_(tax_rate)).max(c(0.0)),
    );
    let net_income = builder.formula("net_income", Statement::Income, ref_(ebt).sub(ref_(tax)));
    let net_new_debt = builder.formula(
        "net_new_debt",
        Statement::CashFlow,
        ref_(debt.revolver_draw)
            .sub(ref_(debt.revolver_repayment))
            .sub(ref_(debt.mandatory_amort))
            .sub(ref_(debt.sweep)),
    );
    let net_cash_flow = builder.formula(
        "net_cash_flow",
        Statement::CashFlow,
        ref_(net_income)
            .add(ref_(da))
            .sub(ref_(delta_nwc))
            .sub(ref_(capex))
            .add(ref_(net_new_debt)),
    );
    let cash_id = finmodel::ItemId(builder.next_item_id().0 + 1);
    let cash_begin = builder.hybrid(
        "cash_begin",
        Statement::Balance,
        vec![Some(20.0), None, None],
        prev(cash_id),
    );
    let _cash = builder.formula(
        "cash",
        Statement::Balance,
        ref_(cash_begin).add(ref_(net_cash_flow)),
    );
    let ppe_id = finmodel::ItemId(builder.next_item_id().0 + 1);
    let ppe_begin = builder.hybrid(
        "ppe_begin",
        Statement::Balance,
        vec![Some(100.0), None, None],
        prev(ppe_id),
    );
    let _ppe = builder.formula(
        "ppe_net",
        Statement::Balance,
        ref_(ppe_begin).add(ref_(capex)).sub(ref_(da)),
    );
    let retained_earnings_id = finmodel::ItemId(builder.next_item_id().0 + 1);
    let retained_begin = builder.hybrid(
        "retained_begin",
        Statement::Balance,
        vec![Some(80.0), None, None],
        prev(retained_earnings_id),
    );
    let retained = builder.formula(
        "retained_earnings",
        Statement::Balance,
        ref_(retained_begin).add(ref_(net_income)),
    );
    let debt_balance =
        builder.formula("debt_balance", Statement::Balance, ref_(debt.term_debt_end));
    let revolver = builder.formula("revolver", Statement::Balance, ref_(debt.revolver_end));
    let share_capital = builder.input("share_capital", Statement::Balance, vec![25.0; 3]);

    let solution = builder.build().solve().expect("model should solve");
    assert_abs_diff_eq!(solution.at(revenue, 0), 100.0, epsilon = 1e-12);
    assert_abs_diff_eq!(solution.at(revenue, 1), 110.0, epsilon = 1e-12);
    assert_abs_diff_eq!(solution.at(revenue, 2), 121.0, epsilon = 1e-12);
    assert_abs_diff_eq!(solution.at(cogs, 0), 55.0, epsilon = 1e-12);
    assert_abs_diff_eq!(solution.at(opex, 1), 33.0, epsilon = 1e-12);
    assert!(solution.at(retained, 2).is_finite());
    assert!(solution.at(debt_balance, 2) >= 0.0);
    assert!(solution.at(revolver, 2) >= 0.0);
    assert!(solution.at(share_capital, 0) > 0.0);
    solution
        .check_balance(
            &["cash", "nwc", "ppe_net"],
            &[
                "debt_balance",
                "revolver",
                "retained_earnings",
                "share_capital",
            ],
            1e-6,
        )
        .expect("balance sheet should reconcile");
    solution
        .check_cash_reconciliation("cash_begin", "net_cash_flow", "cash", 1e-6)
        .expect("cash flow should reconcile");
}
