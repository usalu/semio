//! 🌡️ Critical steel temperature: the report quantities are absolute temperatures (K) of the °C results of EN 1993-1-2 4.2.4 and 4.2.5; the utilisation is the ratio of the °C values, because a ratio of kelvin values draws every result towards 1.
//!
//! The expected numbers by hand, with the inputs of the case: μ₀ = 200 000 / 600 000 = 1/3 gives θ_cr = 39.19 ln(1 / (0.9674 μ₀^3.833) − 1) + 482 = 647.7608 °C (4.22). The bare section (k_sh = 1, A_m/V = 200 1/m, ε_m = 0.7, ε_f = 1, α_c = 25 W/m²K, ρ = 7850 kg/m³, c_a by 3.4.1.2) from 20 °C in steps of 5 s under ISO 834 reaches θ_a = 828.2548 °C after 30 min (4.25). So the utilisation is 828.2548 / 647.7608 = 1.27864.

use super::{En1993Cases, design_case};
use design_case::CaseCatalogue;
use semio_s_plugin_norm_compliance::{AnnexChoice, QuantityKind};

#[test]
fn critical_temperature_rows_hold_kelvin_and_rate_in_celsius() {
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
