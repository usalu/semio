use super::{annual_energy, HeatLedCogenerationEvidence};

#[test]
fn annual_plant_balance_matches_neutral_cases() {
    for case in include_str!("annual.cases.tsv").lines().skip(1) {
        let fields: Vec<_> = case.split('|').collect();
        let number = |index: usize| fields[index].parse::<f64>().unwrap();
        let result = annual_energy(HeatLedCogenerationEvidence {
            heat_led: fields[1] == "1",
            annual_delivered_heat_kwh: number(2),
            network_efficiency: number(3),
            cogeneration_heat_share: number(4),
            electricity_to_heat_ratio: number(5),
            cogeneration_total_efficiency: number(6),
            peak_heat_efficiency: number(7),
            reference: fields[8],
        });
        if fields[9].is_empty() {
            assert!(result.is_none(), "{}", fields[0]);
            continue;
        }
        let result = result.unwrap();
        for (index, actual) in [result.cogeneration_heat_kwh, result.peak_heat_kwh, result.net_electricity_kwh, result.cogeneration_fuel_kwh, result.peak_fuel_kwh].into_iter().enumerate() {
            let expected = number(9 + index);
            assert!((actual - expected).abs() <= 1e-10 * expected.abs().max(1.0), "{} output {}: {actual} != {expected}", fields[0], index);
        }
    }
}
