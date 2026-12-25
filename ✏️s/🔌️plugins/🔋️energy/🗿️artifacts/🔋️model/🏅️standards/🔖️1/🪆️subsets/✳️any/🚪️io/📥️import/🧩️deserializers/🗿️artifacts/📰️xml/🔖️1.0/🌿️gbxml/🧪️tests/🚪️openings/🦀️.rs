use super::*;
use semio_framework_pack_json::{parse, JsonMemberPolicy, Value};

fn close(row: &Value, key: &str, actual: f64, name: &str) {
    let expected = row.get(key).and_then(Value::as_f64).unwrap_or_else(|| panic!("{name}: {key} is missing"));
    assert!((actual - expected).abs() <= 1e-6, "{name} {key}: {actual} != {expected}");
}

#[test]
fn doors_and_interior_openings_match_the_independent_reading() {
    let (model, notices) = decode_model(include_str!("../🧫️fixtures/openings.xml")).expect("decode");
    let expected = parse(include_str!("../🧫️fixtures/openings.json"), JsonMemberPolicy::Reject).expect("openings.json");
    let surface = |id| model.surfaces.iter().find(|surface| surface.id == id).expect("surface").name.clone();
    let doors = expected.get("doors").and_then(Value::as_object).expect("doors");
    let windows = expected.get("windows").and_then(Value::as_object).expect("windows");
    assert_eq!((model.doors.len(), model.fenestrations.len()), (doors.len(), windows.len()));
    for door in &model.doors {
        let row = expected.get("doors").and_then(|rows| rows.get(&door.name)).expect("expected door");
        close(row, "areaM2", door.area_m2, &door.name);
        close(row, "heightM", door.height_m, &door.name);
        close(row, "sillM", door.sill_height_m, &door.name);
        assert_eq!(row.get("surface").and_then(Value::as_str), Some(surface(door.surface_id).as_str()));
        let construction = model.constructions.iter().find(|construction| construction.id == door.construction_id).expect("construction");
        assert_eq!(row.get("construction").and_then(Value::as_str), Some(construction.name.as_str()));
        if let Some(resistance) = row.get("resistanceM2KW").and_then(Value::as_f64) {
            let layer = model.materials.iter().find(|material| material.id == construction.layer_material_ids[0]).expect("layer");
            assert!((layer.thickness_m / layer.conductivity_w_m_k - resistance).abs() < 1e-6);
        }
    }
    for window in &model.fenestrations {
        let row = expected.get("windows").and_then(|rows| rows.get(&window.name)).expect("expected window");
        close(row, "areaM2", window.area_m2, &window.name);
        close(row, "sillM", window.sill_height_m, &window.name);
        assert_eq!(row.get("surface").and_then(Value::as_str), Some(surface(window.surface_id).as_str()));
    }
    let about: Vec<(&str, &str)> = notices.iter().map(|notice| (notice.code.as_str(), crate::export::report::object_of(notice).1)).collect();
    for wanted in [("gbxml.opening.skipped", "Hatch"), ("gbxml.door.from-u-value", "Front door"), ("gbxml.door.construction-assumed", "Shed door"), ("gbxml.door.read-as-window", "Patio door")] {
        assert!(about.contains(&wanted), "{wanted:?} is missing from {about:?}");
    }
    assert!(notices.iter().all(|notice| !notice.text.en.is_empty() && !notice.text.de.is_empty()));
    assert!(model.validate().is_ok(), "{:?}", model.validate().err());
}
