//! 🌡️ Critical steel temperature: the report quantities are absolute temperatures (K) of the °C results of EN 1993-1-2 4.2.4 and 4.2.5.

use super::{En1993Cases, design_case};
use design_case::CaseCatalogue;
use semio_s_plugin_norm_compliance::{AnnexChoice, QuantityKind};

#[test]
fn critical_temperature_rows_compare_absolute_temperatures() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("critical-temperature.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    let catalogue = &fixture["catalogue"];
    let entry = En1993Cases::entries().into_iter().find(|row| Some(row.id) == catalogue["entry"].as_str()).unwrap();
    let mut case = design_case::seed::<En1993Cases>(&entry, "critical-temperature");
    for (key, value) in catalogue["inputs"].as_object().unwrap() {
        case.values.numbers.insert(key.clone(), number(value));
    }
    let result = &En1993Cases::evaluate(&entry, AnnexChoice::En, &case)[0];
    assert_eq!(result.computed.kind, QuantityKind::Temperature);
    assert!((result.computed.value - number(&catalogue["computed"])).abs() < 1e-8, "computed {}", result.computed.value);
    assert!((result.limit.value - number(&catalogue["limit"])).abs() < 1e-8, "limit {}", result.limit.value);
    assert!((result.utilization - number(&catalogue["utilisation"])).abs() < 1e-10, "utilisation {}", result.utilization);
}
