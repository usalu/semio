use super::{date_of, ledger_start};

#[test]
fn report_dates_match_the_shared_hourly_calendar_fixture() {
    for row in include_str!("dates.csv").lines().skip(1) {
        let fields: [u32; 7] = row.split(',').map(|value| value.parse().unwrap()).collect::<Vec<_>>().try_into().unwrap();
        let [year, month, day, hour, result_year, result_month, result_day] = fields;
        assert_eq!(date_of((year as u16, month as u8, day as u8), hour), (result_year as u16, result_month as u8, result_day as u8), "{row}");
    }
}

#[test]
fn packed_ledger_requires_a_representable_run_date_interval() {
    for row in include_str!("starts.csv").lines().skip(1) {
        let fields: [&str; 5] = row.split(',').collect::<Vec<_>>().try_into().unwrap();
        let [year, month, day, hours, valid] = fields;
        let start = ledger_start(year.parse().unwrap(), month.parse().unwrap(), day.parse().unwrap(), hours.parse().unwrap());
        assert_eq!(start.is_some(), valid.parse::<bool>().unwrap(), "{row}");
    }
}
