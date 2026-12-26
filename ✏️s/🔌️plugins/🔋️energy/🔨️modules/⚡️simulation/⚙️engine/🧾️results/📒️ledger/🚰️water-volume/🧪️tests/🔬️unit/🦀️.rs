use super::*;

#[test]
fn water_volume_is_summed_in_the_open_month_and_leaves_energy_alone() {
    let plan = LedgerPlan { zones: Vec::new(), series: Vec::new(), ignored_outputs: Vec::new(), approximations: Vec::new(), location: String::new(), synthetic_weather: true, start: (2026, 1, 31), hours: 3, sizing: None, faces: 0 };
    let mut ledger = Ledger::admit(&plan).expect("ledger");
    for (month, volume_m3) in [(1, 0.25), (1, 0.5), (2, 0.125)] {
        ledger.begin_hour(month, 0.0);
        ledger.book_water(volume_m3);
        ledger.end_hour();
    }
    let months = water_monthly_m3(ledger.bytes());
    assert_eq!((months[0], months[1], months[2]), (0.75, 0.125, 0.0));
    assert_eq!(carrier_kwh(ledger.bytes(), Carrier::Electricity), 0.0);
    assert_eq!(water_monthly_m3(&[0; 8]), [0.0; 12]);
}
