use finmodel::{
    c, grid, prev, ref_, wire_debt, DebtSchedule, DcfInput, ModelBuilder, Period, Statement,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let periods = Period::annual(2022, 2028, 2024);
    assert_eq!(periods.len(), 7, "example must model seven annual periods");

    let mut builder = ModelBuilder::new(periods);
    let revenue_growth = builder.input(
        "revenue_growth",
        Statement::Assumption,
        vec![0.05, 0.06, 0.07, 0.07, 0.06, 0.05, 0.04],
    );
    let gross_margin = builder.input("gross_margin", Statement::Assumption, vec![0.45; 7]);
    let opex_pct_rev = builder.input("opex_pct_rev", Statement::Assumption, vec![0.30; 7]);
    let capex_pct_rev = builder.input("capex_pct_rev", Statement::Assumption, vec![0.01; 7]);
    let tax_rate = builder.input("tax_rate", Statement::Assumption, vec![0.25; 7]);
    let da_pct_rev = builder.input("da_pct_rev", Statement::Assumption, vec![0.02; 7]);
    let nwc_pct_rev = builder.input("nwc_pct_rev", Statement::Assumption, vec![0.25; 7]);

    // Debt schedule rate inputs are explicit assumptions; the revolver spread is 2%.
    let interest_rate = vec![0.06; 7];
    let revolver_rate: Vec<f64> = interest_rate.iter().map(|rate| rate + 0.02).collect();

    let revenue = builder.hybrid(
        "revenue",
        Statement::Income,
        vec![
            Some(100.0),
            Some(110.0),
            Some(120.0),
            None,
            None,
            None,
            None,
        ],
        prev(finmodel::ItemId(7)).mul(c(1.0).add(ref_(revenue_growth))),
    );
    let cogs = builder.hybrid(
        "cogs",
        Statement::Income,
        vec![
            Some(55.0),
            Some(60.5),
            Some(66.0),
            None,
            None,
            None,
            None,
        ],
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
        vec![
            Some(30.0),
            Some(33.0),
            Some(36.0),
            None,
            None,
            None,
            None,
        ],
        ref_(revenue).mul(ref_(opex_pct_rev)),
    );
    let ebitda = builder.formula(
        "ebitda",
        Statement::Income,
        ref_(gross_profit).sub(ref_(opex)),
    );
    let da = builder.formula(
        "da",
        Statement::Income,
        ref_(revenue).mul(ref_(da_pct_rev)),
    );
    let ebit = builder.formula("ebit", Statement::Income, ref_(ebitda).sub(ref_(da)));
    let capex = builder.formula(
        "capex",
        Statement::CashFlow,
        ref_(revenue).mul(ref_(capex_pct_rev)),
    );
    let nwc = builder.hybrid(
        "nwc",
        Statement::Balance,
        vec![
            Some(25.0),
            Some(27.5),
            Some(30.0),
            None,
            None,
            None,
            None,
        ],
        ref_(revenue).mul(ref_(nwc_pct_rev)),
    );
    let delta_nwc = builder.hybrid(
        "delta_nwc",
        Statement::CashFlow,
        vec![
            Some(0.0),
            Some(2.5),
            Some(2.5),
            None,
            None,
            None,
            None,
        ],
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
            opening_term_debt: vec![
                Some(40.0),
                Some(35.0),
                Some(30.0),
                None,
                None,
                None,
                None,
            ],
            opening_revolver: vec![
                Some(0.0),
                Some(0.0),
                Some(0.0),
                None,
                None,
                None,
                None,
            ],
            term_rate: interest_rate,
            revolver_rate,
            amortization_pct: vec![0.125, 0.125, 0.125, 0.05, 0.05, 0.05, 0.05],
            sweep_pct: vec![0.0, 0.0, 0.0, 0.50, 0.50, 0.50, 0.50],
            original_term_debt: 40.0,
            revolver_limit: Some(20.0),
            fcf_pre_debt,
        },
    )?;

    let interest_expense = builder.formula(
        "interest_expense",
        Statement::Income,
        ref_(debt.int_term).add(ref_(debt.int_revolver)),
    );
    let ebt = builder.formula(
        "ebt",
        Statement::Income,
        ref_(ebit).sub(ref_(interest_expense)),
    );
    let tax = builder.formula(
        "tax",
        Statement::Income,
        ref_(ebt).mul(ref_(tax_rate)).max(c(0.0)),
    );
    let net_income = builder.formula(
        "net_income",
        Statement::Income,
        ref_(ebt).sub(ref_(tax)),
    );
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
    let cash_begin = builder.hybrid(
        "cash_begin",
        Statement::Balance,
        vec![Some(20.0), None, None, None, None, None, None],
        prev(finmodel::ItemId(42)),
    );
    let cash = builder.formula(
        "cash",
        Statement::Balance,
        ref_(cash_begin).add(ref_(net_cash_flow)),
    );
    let ppe_begin = builder.hybrid(
        "ppe_begin",
        Statement::Balance,
        vec![Some(100.0), None, None, None, None, None, None],
        prev(finmodel::ItemId(44)),
    );
    let ppe_net = builder.formula(
        "ppe_net",
        Statement::Balance,
        ref_(ppe_begin).add(ref_(capex)).sub(ref_(da)),
    );
    let retained_begin = builder.hybrid(
        "retained_begin",
        Statement::Balance,
        vec![Some(80.0), None, None, None, None, None, None],
        prev(finmodel::ItemId(46)),
    );
    let retained_earnings = builder.formula(
        "retained_earnings",
        Statement::Balance,
        ref_(retained_begin).add(ref_(net_income)),
    );
    let debt_balance = builder.formula(
        "debt_balance",
        Statement::Balance,
        ref_(debt.term_debt_end),
    );
    let revolver = builder.formula(
        "revolver",
        Statement::Balance,
        ref_(debt.revolver_end),
    );
    let share_capital = builder.input(
        "share_capital",
        Statement::Balance,
        vec![25.0; 7],
    );

    let model = builder.build();
    let solution = model.solve()?;
    assert!(solution.converged);
    println!("converged in {} iterations", solution.iterations);
    println!("THREE-STATEMENT MODEL");
    println!("{}", solution.to_table());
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
        .map_err(std::io::Error::other)?;
    solution
        .check_cash_reconciliation("cash_begin", "net_cash_flow", "cash", 1e-6)
        .map_err(std::io::Error::other)?;

    let fcff = solution
        .by_name("nopat")
        .iter()
        .zip(solution.by_name("da"))
        .zip(solution.by_name("capex"))
        .zip(solution.by_name("delta_nwc"))
        .skip(3)
        .map(|(((nopat_value, da_value), capex_value), delta_nwc_value)| {
            nopat_value + da_value - capex_value - delta_nwc_value
        })
        .collect::<Vec<f64>>();
    let dcf_input = DcfInput {
        fcff,
        discount_years: vec![1.0, 2.0, 3.0, 4.0],
        wacc: 0.09,
        terminal_growth: 0.025,
        net_debt: solution.at(debt_balance, 2) + solution.at(revolver, 2)
            - solution.at(cash, 2),
        shares_outstanding: 10.0,
    };
    let dcf = dcf_input.run()?;
    println!(
        "DCF: EV {:.2} | Equity {:.2} | Per share {:.2}",
        dcf.enterprise_value, dcf.equity_value, dcf.per_share
    );

    let wacc_values = [0.07, 0.08, 0.09, 0.10, 0.11];
    let growth_values = [0.01, 0.02, 0.025, 0.03, 0.04];
    let sensitivity = grid(&wacc_values, &growth_values, |wacc_value, growth| {
        let mut input = dcf_input.clone();
        input.wacc = wacc_value;
        input.terminal_growth = growth;
        input
            .run()
            .map(|output| output.per_share)
            .unwrap_or(f64::NAN)
    });
    println!("PER-SHARE SENSITIVITY (WACC x TERMINAL GROWTH)");
    println!("{}", sensitivity.to_table());

    Ok(())
}
