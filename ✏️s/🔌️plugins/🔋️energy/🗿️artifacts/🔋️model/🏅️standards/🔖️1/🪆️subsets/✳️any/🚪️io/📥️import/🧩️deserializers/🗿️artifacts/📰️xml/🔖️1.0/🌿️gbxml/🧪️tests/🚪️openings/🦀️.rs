use semio_s_artifact_energy_model_import::gbxml::decode_model;
use semio_s_plugin_energy_engine_air_exchange::InfiltrationMethod;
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
        assert_eq!(door.vertices_m.len(), 4);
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
        close(row, "uValueWM2K", window.u_value_w_m2k, &window.name);
        close(row, "shgc", window.shgc, &window.name);
        close(row, "vlt", window.vlt, &window.name);
        assert_eq!(window.vertices_m.len(), 4);
        assert_eq!(row.get("surface").and_then(Value::as_str), Some(surface(window.surface_id).as_str()));
    }
    let about: Vec<(&str, &str)> = notices.iter().map(|notice| (notice.code.as_str(), semio_s_artifact_energy_model_export::report::object_of(notice).1)).collect();
    for wanted in [("gbxml.opening.skipped", "Hatch"), ("gbxml.door.from-u-value", "Front door"), ("gbxml.door.construction-assumed", "Shed door"), ("gbxml.opening.door-as-window", "Patio door")] {
        assert!(about.contains(&wanted), "{wanted:?} is missing from {about:?}");
    }
    assert!(notices.iter().all(|notice| !notice.text.en.is_empty() && !notice.text.de.is_empty()));
    assert!(model.validate().is_ok(), "{:?}", model.validate().err());
}

const IMPERIAL: &str = include_str!("../🧫️fixtures/imperial-two-rooms.xml");

fn expected() -> Value {
    parse(include_str!("../🧫️fixtures/expected.json"), JsonMemberPolicy::Reject).expect("expected.json")
}

#[test]
fn every_loss_is_noticed_with_type_and_name() {
    let (_, notices) = decode_model(IMPERIAL).expect("decode");
    let about: Vec<(String, String, String)> = notices.iter().map(|notice| (notice.code.as_str().to_string(), semio_s_artifact_energy_model_export::report::object_of(notice).0.to_string(), semio_s_artifact_energy_model_export::report::object_of(notice).1.to_string())).collect();
    for (code, kind, name) in [
        ("gbxml.door.construction-assumed", "Opening", "East door"),
        ("gbxml.surface.construction-assumed", "Surface", "a-roof"),
        ("gbxml.element.ignored", "gbXML", "document"),
        ("gbxml.name.changed", "Space", "Store; north"),
        ("gbxml.infiltration.assumed-natural", "Zone", "Office zone"),
        ("gbxml.infiltration.unset", "Zone", "Store zone"),
    ] {
        assert!(about.contains(&(code.to_string(), kind.to_string(), name.to_string())), "{code} {kind} {name} is missing from {about:?}");
    }
    assert!(notices.iter().all(|notice| !notice.text.en.is_empty() && !notice.text.de.is_empty()));
}

#[test]
fn air_change_rates_become_infiltration_weighted_by_space_volume() {
    let (model, notices) = decode_model(include_str!("../🧫️fixtures/air-changes.xml")).expect("decode");
    let expected = expected();
    let rates = expected.get("airChanges").and_then(|cases| cases.get("air-changes")).expect("rates");
    for zone in &model.zones {
        let infiltration = model.infiltrations.iter().find(|infiltration| infiltration.zone_id == zone.id);
        match rates.get(&zone.name).and_then(Value::as_f64) {
            Some(rate) => {
                let infiltration = infiltration.expect("a stated rate");
                assert_eq!(infiltration.method, InfiltrationMethod::ScheduledAch);
                assert!((infiltration.design_flow_ach - rate).abs() <= 1e-5 * rate.abs().max(1.0), "{}", zone.name);
            }
            None => assert!(infiltration.is_none(), "{}: unset stays unset", zone.name),
        }
    }
    let about: Vec<(&str, &str)> = notices.iter().map(|notice| (notice.code.as_str(), semio_s_artifact_energy_model_export::report::object_of(notice).1)).collect();
    for wanted in [("gbxml.infiltration.partly-stated", "z2"), ("gbxml.infiltration.unset", "z3"), ("gbxml.infiltration.blower-door", "e"), ("gbxml.infiltration.volume-missing", "z4"), ("gbxml.infiltration.assumed-natural", "z1")] {
        assert!(about.contains(&wanted), "{wanted:?} is missing from {about:?}");
    }
}


#[test]
fn opaque_door_keeps_its_original_concave_ring() {
    let source = include_str!("../🧫️fixtures/openings.xml");
    let start = source.find("<Opening id=\"o1\"").unwrap();
    let begin = start + source[start..].find("<PolyLoop>").unwrap() + "<PolyLoop>".len();
    let end = begin + source[begin..].find("</PolyLoop>").unwrap();
    let vertices = [[0.5, 0.0, 0.0], [1.5, 0.0, 0.0], [1.5, 0.0, 2.1], [1.2, 0.0, 2.1], [1.2, 0.0, 1.8], [0.5, 0.0, 1.8]];
    let points: String = vertices.iter().map(|point| format!("<CartesianPoint><Coordinate>{}</Coordinate><Coordinate>{}</Coordinate><Coordinate>{}</Coordinate></CartesianPoint>", point[0], point[1], point[2])).collect();
    let xml = format!("{}{points}{}", &source[..begin], &source[end..]);
    let (model, _) = decode_model(&xml).unwrap();
    let door = model.doors.iter().find(|door| door.name == "Front door").unwrap();
    let mut reversed = vertices.to_vec();
    reversed.reverse();
    assert!(door.vertices_m == vertices || door.vertices_m == reversed);
}

fn number(value: &Value, key: &str) -> f64 { value.get(key).and_then(Value::as_f64).unwrap_or_else(|| panic!("{key} is missing")) }
fn close_value(actual: f64, expected: f64, what: &str) { assert!((actual - expected).abs() <= 1e-5 * expected.abs().max(1.0), "{what}: {actual} != {expected}"); }

#[test]
fn gbxml_keeps_an_original_concave_opening_through_snapshot_capture() {
    let law = parse(include_str!("../🧫️fixtures/concave-opening.json"), JsonMemberPolicy::Reject).expect("concave opening fixture");
    let opening = law.get("opening").and_then(Value::as_str).unwrap();
    let scale = number(&law, "feetToMeters");
    let points = law.get("pointsFeet").and_then(Value::as_array).unwrap();
    let mut xml = String::new();
    let expected: Vec<[f64; 3]> = points.iter().map(|point| {
        let point = point.as_array().unwrap();
        xml.push_str("<CartesianPoint>");
        let coordinates = std::array::from_fn(|axis| {
            let value = point[axis].as_f64().unwrap();
            xml.push_str(&format!("<Coordinate>{value}</Coordinate>"));
            value * scale
        });
        xml.push_str("</CartesianPoint>");
        coordinates
    }).collect();
    let begin = IMPERIAL.find(&format!("<Opening id=\"{opening}\"")).unwrap();
    let start = begin + IMPERIAL[begin..].find("<PolyLoop>").unwrap() + "<PolyLoop>".len();
    let end = start + IMPERIAL[start..].find("</PolyLoop>").unwrap();
    let text = format!("{}{xml}{}", &IMPERIAL[..start], &IMPERIAL[end..]);
    let imported = semio_s_artifact_energy_model_import::gbxml::deserialize_bytes(text.as_bytes()).expect("gbXML concave aperture");
    let model = imported.value.to_reference().unwrap().model;
    let [window] = model.fenestrations.as_slice() else { panic!("expected one aperture") };
    assert_eq!(window.vertices_m.len(), expected.len());
    for (actual, expected) in window.vertices_m.iter().zip(expected) {
        for axis in 0..3 {
            close_value(actual[axis], expected[axis], "concave opening vertex");
        }
    }
    close_value(window.area_m2, number(&law, "areaM2"), "concave opening area");
}
