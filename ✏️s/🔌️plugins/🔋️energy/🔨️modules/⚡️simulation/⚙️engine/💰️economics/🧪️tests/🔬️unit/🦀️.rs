use super::*;

#[test]
fn present_value_positive() {
    let pv = present_value(1000.0, 0.05, 10);
    assert!(pv > 0.0 && pv < 10_000.0);
}

#[test]
fn lcca_computes_payback() {
    let params = LccaParameters { study_period_years: 20, discount_rate: 0.03, inflation_rate: 0.02, initial_cost: 10_000.0, annual_maintenance: 500.0, replacement_cost: 0.0, replacement_interval_years: 0 };
    let lcca = compute_lcca(2000.0, &params);
    assert!((lcca.simple_payback_years - 5.0).abs() < 1e-6);
}

#[test]
fn a_bill_matches_the_sqlite_recomputation() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("tariff fixture");
    let number = |value: &serde_json::Value| value.as_f64().expect("fixture number");
    let tariff = &law["tariff"];
    let periods = tariff["periods"]
        .as_array()
        .expect("periods")
        .iter()
        .map(|period| TouPeriod { name: String::new(), start_hour: number(&period["startHour"]) as u8, end_hour: number(&period["endHour"]) as u8, months: period["months"].as_array().expect("months").iter().map(|month| number(month) as u8).collect(), energy_rate_per_kwh: number(&period["energyRatePerKwh"]), demand_rate_per_kw: number(&period["demandRatePerKw"]) })
        .collect();
    let tariff = UtilityTariff { name: String::new(), fuel: FuelType::Electricity, periods, fixed_monthly_charge: number(&tariff["fixedMonthlyCharge"]), ratchet_percent: number(&tariff["ratchetPercent"]) };
    let bill = tariff.bill(law["hours"].as_array().expect("hours").iter().map(|row| (number(&row[0]) as u8, number(&row[1]) as u8, number(&row[2]))));
    for (actual, key) in [(bill.energy, "energy"), (bill.demand, "demand"), (bill.fixed, "fixed")] {
        assert!((actual - number(&law["expected"][key])).abs() < 1e-9, "{key}: {actual}");
    }
}
