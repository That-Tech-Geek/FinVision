use approx::assert_relative_eq;
use finmodel::valuation::wacc::{try_wacc, wacc};
use finmodel::{grid, DcfInput, ModelError};

fn golden_input() -> DcfInput {
    DcfInput {
        fcff: vec![100.0, 110.0, 121.0],
        discount_years: vec![1.0, 2.0, 3.0],
        wacc: 0.10,
        terminal_growth: 0.02,
        net_debt: 50.0,
        shares_outstanding: 10.0,
    }
}

#[test]
fn hand_calculated_three_year_dcf_matches_golden_values() {
    let output = golden_input().run().expect("DCF should be valid");
    assert_relative_eq!(output.pv_explicit, 272.7272727272727, epsilon = 1e-9);
    assert_relative_eq!(output.pv_terminal, 1159.0909090909088, epsilon = 1e-9);
    assert_relative_eq!(output.enterprise_value, 1431.8181818181815, epsilon = 1e-9);
    assert_relative_eq!(output.equity_value, 1381.8181818181815, epsilon = 1e-9);
    assert_relative_eq!(output.per_share, 138.18181818181816, epsilon = 1e-9);
}

#[test]
fn terminal_growth_at_or_above_wacc_is_rejected() {
    let mut input = golden_input();
    input.terminal_growth = input.wacc;
    assert!(matches!(input.run(), Err(ModelError::InvalidAssumption(_))));
}

#[test]
fn sensitivity_is_monotonic_in_wacc_and_terminal_growth() {
    let wacc_values = [0.07, 0.08, 0.09, 0.10, 0.11];
    let growth_values = [0.01, 0.02, 0.03, 0.04];
    let table = grid(&wacc_values, &growth_values, |wacc_value, growth| {
        let mut input = golden_input();
        input.wacc = wacc_value;
        input.terminal_growth = growth;
        input
            .run()
            .map(|output| output.per_share)
            .unwrap_or(f64::NAN)
    });

    for row in &table.cells {
        assert!(row.windows(2).all(|window| window[1] < window[0]));
    }
    for column in 0..table.x_values.len() {
        assert!(table
            .cells
            .windows(2)
            .all(|rows| rows[1][column] > rows[0][column]));
    }
}

#[test]
fn wacc_helper_calculates_and_validates() {
    assert_relative_eq!(
        wacc(60.0, 40.0, 0.12, 0.08, 0.25),
        0.09,
        epsilon = 1e-12
    );
    assert!(try_wacc(0.0, 0.0, 0.1, 0.05, 0.25).is_err());
}
