use super::*;
use crate::model::EntityId;
use crate::SizingManager;

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("sizing fixture")
}

fn number(value: &serde_json::Value) -> f64 {
    value.as_f64().expect("fixture number")
}

fn close(actual: f64, expected: &serde_json::Value) {
    let expected = number(expected);
    assert!((actual - expected).abs() <= 1e-9 * expected.abs().max(1.0), "{actual} != {expected}");
}

#[test]
fn published_zone_loads_match_the_independent_estimate() {
    let law = law();
    let mut model = crate::model::test_model_single_zone();
    let (zone, surface) = (model.zones.remove(0), model.surfaces.remove(0));
    for (index, row) in law["zones"].as_array().expect("zones").iter().enumerate() {
        let id = EntityId(index as u32 + 1);
        let mut added = zone.clone();
        added.id = id;
        added.volume_m3 = number(&row["volumeM3"]);
        model.zones.push(added);
        for vertices in row["surfaces"].as_array().expect("surfaces") {
            let mut face = surface.clone();
            face.zone_id = id;
            face.vertices_m = vertices.as_array().expect("vertices").iter().map(|point| [number(&point[0]), number(&point[1]), number(&point[2])]).collect();
            model.surfaces.push(face);
        }
    }
    let tables = SizingManager::size(&model, &SizingConfig::default());
    for (index, row) in law["zones"].as_array().expect("zones").iter().enumerate() {
        let sizing = zone_sizing(&tables, index).expect("sized zone");
        close(sizing.heating.load_w, &row["heating"]["loadW"]);
        close(sizing.heating.flow_m3_s, &row["heating"]["flowM3S"]);
        close(sizing.cooling.load_w, &row["cooling"]["loadW"]);
        close(sizing.cooling.flow_m3_s, &row["cooling"]["flowM3S"]);
    }
    assert_eq!(zone_sizing(&tables, model.zones.len()), None);
}

#[test]
fn the_default_configuration_says_so() {
    let law = law();
    let basis = sizing_basis(&SizingConfig::default());
    assert!(basis.default_conditions);
    close(basis.heating.dry_bulb_max_c, &law["basis"]["heatingDryBulbMaxC"]);
    close(basis.cooling.dry_bulb_max_c, &law["basis"]["coolingDryBulbMaxC"]);
    close(basis.safety_factor, &law["basis"]["safetyFactor"]);
    let config = SizingConfig { safety_factor: 1.0, ..SizingConfig::default() };
    assert!(!sizing_basis(&config).default_conditions);
}
