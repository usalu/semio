use super::*;
use semio_framework_pack_json::{parse, JsonMemberPolicy};

const DOCUMENT: &str = include_str!("openings.epJSON");

fn matches_the_independent_reading(model: &Model) {
    let expected = parse(include_str!("openings.json"), JsonMemberPolicy::Reject).expect("openings.json");
    let rows = |kind: &str| expected.get(kind).and_then(Value::as_object).expect("rows");
    assert_eq!((model.doors.len(), model.fenestrations.len()), (rows("doors").len(), rows("windows").len()));
    let surface = |id| model.surfaces.iter().find(|surface| surface.id == id).expect("surface").name.as_str();
    let close = |row: &Value, key: &str, actual: f64| assert!((row.get(key).and_then(Value::as_f64).expect("number") - actual).abs() <= 1e-6, "{key}: {actual}");
    for door in &model.doors {
        let row = rows("doors").get(&door.name).expect("expected door");
        close(row, "areaM2", door.area_m2);
        close(row, "heightM", door.height_m);
        close(row, "sillM", door.sill_height_m);
        assert_eq!(row.get("surface").and_then(Value::as_str), Some(surface(door.surface_id)));
        let construction = model.constructions.iter().find(|construction| construction.id == door.construction_id).expect("construction");
        assert_eq!(row.get("construction").and_then(Value::as_str), Some(construction.name.as_str()));
        assert_eq!(row.get("glazed").and_then(Value::as_bool), Some(model.door_is_glazed(door)));
    }
    for window in &model.fenestrations {
        let row = rows("windows").get(&window.name).expect("expected window");
        close(row, "areaM2", window.area_m2);
        close(row, "sillM", window.sill_height_m);
        assert_eq!(row.get("surface").and_then(Value::as_str), Some(surface(window.surface_id)));
    }
    assert!(model.validate().is_ok(), "{:?}", model.validate().err());
}

fn source() -> Value {
    parse(DOCUMENT, JsonMemberPolicy::Reject).expect("epJSON")
}

#[test]
fn doors_and_paired_openings_are_read_once_and_written_twice() {
    let import = decode_model(&source()).expect("decode");
    let about_openings = import.diagnostics.iter().filter(|notice| crate::export::report::object_of(notice).0 == "FenestrationSurface:Detailed").count();
    assert_eq!(about_openings, 0, "{:?}", import.diagnostics);
    matches_the_independent_reading(&import.model);
    let written = crate::export::epjson::encode_model(&import.model);
    let original = source();
    let openings = |document: &Value| document.get("FenestrationSurface:Detailed").and_then(Value::as_object).expect("openings").clone();
    let (written, original) = (openings(&written), openings(&original));
    assert_eq!(written.len(), original.len());
    for (name, fields) in original.iter() {
        let got = written.get(name).and_then(Value::as_object).unwrap_or_else(|| panic!("{name} is not written"));
        for (key, value) in fields.as_object().expect("fields").iter() {
            match value.as_f64() {
                Some(number) => assert!((got.get(key).and_then(Value::as_f64).expect("number") - number).abs() < 1e-9, "{name} {key}"),
                None => assert_eq!(got.get(key).and_then(Value::as_str), value.as_str(), "{name} {key}"),
            }
        }
    }
}

#[test]
fn doors_survive_an_idf_round_trip() {
    let model = decode_model(&source()).expect("decode").model;
    let snapshot = crate::snapshot::EnergyModelSnapshot::from_model(&model).expect("snapshot");
    let idf = crate::export::idf::serialize(&snapshot).expect("IDF");
    let import = crate::idf::import_bytes(idf.as_bytes()).expect("IDF import");
    matches_the_independent_reading(&import.model);
}

#[test]
fn a_door_without_a_layered_construction_is_named_in_both_languages() {
    let Value::Object(mut root) = source() else { panic!("object") };
    let Some(Value::Object(group)) = root.get_mut("FenestrationSurface:Detailed") else { panic!("openings") };
    let Some(Value::Object(door)) = group.get_mut("Front Door") else { panic!("door") };
    door.insert("construction_name", Value::from("Missing"));
    let import = decode_model(&Value::Object(root)).expect("decode");
    let notice = import.diagnostics.iter().find(|notice| notice.code.as_str() == "epjson.door.unknown-construction").expect("notice");
    assert_eq!(crate::export::report::object_of(notice).1, "Front Door");
    assert!(!notice.text.en.is_empty() && !notice.text.de.is_empty());
}
