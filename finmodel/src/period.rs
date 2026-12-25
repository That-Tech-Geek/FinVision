//! Model period definitions and annual calendar-period construction.

use chrono::NaiveDate;

/// A single model period with an explicit label and historical/forecast marker.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Period {
    /// Human-readable period label, such as FY2024.
    pub label: String,
    /// First calendar date included in this period.
    pub start: NaiveDate,
    /// Last calendar date included in this period.
    pub end: NaiveDate,
    /// Whether this period contains historical actuals rather than forecast values.
    pub is_historical: bool,
}

impl Period {
    /// Construct annual calendar periods from start_year through end_year.
    ///
    /// historical_until is inclusive. Years outside Chrono's supported date range
    /// are skipped rather than causing a panic.
    pub fn annual(
        start_year: i32,
        end_year: i32,
        historical_until: i32,
    ) -> Vec<Period> {
        let mut periods = Vec::new();
        if start_year > end_year {
            return periods;
        }

        let mut year = start_year;
        loop {
            if let (Some(start), Some(end)) = (
                NaiveDate::from_ymd_opt(year, 1, 1),
                NaiveDate::from_ymd_opt(year, 12, 31),
            ) {
                periods.push(Period {
                    label: format!("FY{year}"),
                    start,
                    end,
                    is_historical: year <= historical_until,
                });
            }

            if year == end_year {
                break;
            }
            match year.checked_add(1) {
                Some(next) => year = next,
                None => break,
            }
        }

        periods
    }
}
