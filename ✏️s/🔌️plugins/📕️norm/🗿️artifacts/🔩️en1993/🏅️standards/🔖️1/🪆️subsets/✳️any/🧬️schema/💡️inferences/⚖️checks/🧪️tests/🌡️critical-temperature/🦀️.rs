//! 🌡️ The critical-temperature check compares absolute temperatures (K) of the °C results of EN 1993-1-2 4.2.4 and writes °C back into the fire exposure.

use crate::check_full_steel_structure;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_plugin_norm_compliance::{CheckStatus, QuantityKind};

#[test]
fn the_critical_temperature_check_compares_absolute_temperatures() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../📇️catalogue/🧪️tests/critical-temperature.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    for row in fixture["check"].as_array().unwrap() {
        let mut document = En1993Snapshot::compliant_heb240_frame();
        document.fire_exposures[0].mu0 = number(&row["mu0"]);
        document.fire_exposures[0].design_temperature = number(&row["designTemperature"]);
        let id = format!("en1993.1-2.theta.{}", document.fire_exposures[0].id);
        let report = check_full_steel_structure(&document);
        let check = report.checks.iter().find(|check| check.id == id).unwrap();
        assert_eq!(check.computed.kind, QuantityKind::Temperature);
        assert!((check.computed.value - number(&row["computed"])).abs() < 1e-8, "{id} computed {}", check.computed.value);
        assert!((check.limit.value - number(&row["limit"])).abs() < 1e-8, "{id} limit {}", check.limit.value);
        assert!((check.utilization - number(&row["utilisation"])).abs() < 1e-10, "{id} utilisation {}", check.utilization);
        assert_eq!(check.status == CheckStatus::Pass, row["status"].as_str() == Some("pass"), "{id}");
    }
}
