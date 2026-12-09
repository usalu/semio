use crate::balance_table::*;
use crate::{checks, diagrams, model};

#[test]
fn the_monthly_demands_equal_the_table_twin_of_the_monthly_balance_diagrams() {
    for document in [model::subjects::compliant_detached_house(), model::subjects::compliant_two_zone_house(), model::subjects::cooled_office_building()] {
        let report = checks::evaluate_document(&document);
        let shown = diagrams(&document, &report, None);
        let balances = zone_balances(&document);
        assert_eq!(balances.len(), document.zones.len());
        for balance in &balances {
            assert_eq!(balance.months.len(), 12);
            let diagram = shown.iter().find(|d| d.id == format!("monthly-balance:{}", balance.zone_id)).expect("diagram of the zone");
            let columns = &diagram.table_twin.columns;
            for (month, demand) in balance.months.iter().enumerate() {
                assert!((columns[3].values[month] - demand.q_h_kwh).abs() < 1e-9, "Q_h of month {month}");
                assert!((columns[4].values[month] - demand.q_c_kwh).abs() < 1e-9, "Q_c of month {month}");
            }
        }
    }
}

#[test]
fn the_primary_factor_of_electricity_exceeds_none_and_gas_is_finite() {
    assert!(primary_factor("electricity") > 0.0);
    assert!(primary_factor("natural_gas").is_finite());
}

#[test]
fn annual_sums_add_the_months() {
    let balance = ZoneBalance { zone_id: "z".into(), months: vec![MonthlyDemand { q_h_kwh: 2.0, q_c_kwh: 1.0 }, MonthlyDemand { q_h_kwh: 3.0, q_c_kwh: 0.5 }] };
    assert_eq!(balance.annual_heating_kwh(), 5.0);
    assert_eq!(balance.annual_cooling_kwh(), 1.5);
}
