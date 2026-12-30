//! 🌉️ The advice to reduce ψ: the offered ψ clears the comparison, a greater one does not, and nothing is offered when even ψ = 0 of a single bridge does not clear it.

use crate::evaluate;
use semio_s_artifact_norm_din4108_model::{Din4108Snapshot, ThermalBridge};
use semio_s_plugin_norm_compliance::CheckResult;

fn check(document: &Din4108Snapshot, id: &str) -> CheckResult {
    evaluate(document).checks.into_iter().find(|check| check.id == id).unwrap_or_else(|| panic!("{id} is missing"))
}

fn clears(document: &Din4108Snapshot, id: &str, bridge: &str, psi: f64) -> bool {
    let mut changed = document.clone();
    changed.thermal_bridges.iter_mut().find(|row| row.id == bridge).unwrap().psi = psi;
    let check = check(&changed, id);
    check.computed.value <= check.limit.value
}

#[test]
fn a_reduced_psi_is_offered_only_when_it_clears() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut document = Din4108Snapshot::compliant_etics_dwelling();
        document.thermal_bridges = case["bridges"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| ThermalBridge { id: row[0].as_str().unwrap().into(), psi: row[1].as_f64().unwrap(), length_m: row[2].as_f64().unwrap(), bb2_type: "categoryA".into() })
            .collect();
        if let Some(thickness) = case["insulationM"].as_f64() {
            document.elements.iter_mut().find(|element| element.id == "wall-north").unwrap().layers.iter_mut().find(|layer| layer.id == "eps").unwrap().thickness_m = thickness;
        }
        for (id, expected) in case["reduce"].as_object().unwrap() {
            let check = check(&document, id);
            assert!(check.computed.value > check.limit.value, "{}: {id} is not exceeded", case["id"]);
            let offered: Vec<_> = check.remedies.iter().filter(|remedy| remedy.target.path.ends_with(".psi")).collect();
            let Some(bridge) = expected.as_str() else {
                assert!(offered.is_empty(), "{}: {id} offers {}", case["id"], offered[0].action.en);
                for row in &document.thermal_bridges {
                    assert!(!clears(&document, id, &row.id, 0.0), "{}: {id} would clear without {}", case["id"], row.id);
                }
                continue;
            };
            assert_eq!(offered.len(), 1, "{}: {id}", case["id"]);
            assert_eq!(offered[0].target.path, format!("thermalBridges[id={bridge}].psi"), "{}: {id}", case["id"]);
            let psi = offered[0].required.value;
            assert!(psi >= 0.0 && clears(&document, id, bridge, psi), "{}: {id} does not clear at {psi}", case["id"]);
            assert!(!clears(&document, id, bridge, psi * 1.001 + 1e-9), "{}: {id} clears above {psi}", case["id"]);
        }
    }
}
