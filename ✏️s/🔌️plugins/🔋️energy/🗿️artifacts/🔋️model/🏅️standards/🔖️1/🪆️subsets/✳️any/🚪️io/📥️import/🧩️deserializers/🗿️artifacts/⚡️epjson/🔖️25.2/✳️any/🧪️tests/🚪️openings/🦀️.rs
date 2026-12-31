use semio_s_artifact_energy_model_import::epjson::decode_model;
use semio_s_plugin_energy_engine_model::Model;
use semio_framework_pack_json::Value;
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
    let about_openings = import.diagnostics.iter().filter(|notice| semio_s_artifact_energy_model_export::report::object_of(notice).0 == "FenestrationSurface:Detailed").count();
    assert_eq!(about_openings, 0, "{:?}", import.diagnostics);
    matches_the_independent_reading(&import.model);
    let written = semio_s_artifact_energy_model_export::epjson::encode_model(&import.model);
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
    let snapshot = semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot::from_model(&model).expect("snapshot");
    let idf = semio_s_artifact_energy_model_export::idf::serialize(&snapshot).expect("IDF");
    let import = semio_s_artifact_energy_model_import::idf::import_bytes(idf.as_bytes()).expect("IDF import");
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
    assert_eq!(semio_s_artifact_energy_model_export::report::object_of(notice).1, "Front Door");
    assert!(!notice.text.en.is_empty() && !notice.text.de.is_empty());
}

#[test]
fn simple_glass_door_keeps_aggregate_optics_with_a_notice() {
    let Value::Object(mut root) = source() else { panic!("object") };
    let Some(Value::Object(group)) = root.get_mut("FenestrationSurface:Detailed") else { panic!("openings") };
    let Some(Value::Object(door)) = group.get_mut("Patio Door") else { panic!("door") };
    door.insert("construction_name", Value::from("Inner Window Glazing Construction"));
    let import = decode_model(&Value::Object(root)).unwrap();
    let window = import.model.fenestrations.iter().find(|window| window.name == "Patio Door").unwrap();
    assert_eq!((window.u_value_w_m2k, window.shgc, window.vlt), (2.8, 0.6, 0.7));
    assert!(import.diagnostics.iter().any(|notice| notice.code.as_str() == "epjson.fenestration.type-approximated" && semio_s_artifact_energy_model_export::report::object_of(notice).1 == "Patio Door"));
}

#[test]
fn a_nonreciprocal_link_and_a_different_opposite_ring_are_disclosed() {
    let Value::Object(mut root) = source() else { panic!("object") };
    let Some(Value::Object(group)) = root.get_mut("FenestrationSurface:Detailed") else { panic!("openings") };
    let Some(Value::Object(door)) = group.get_mut("Inner Door (other side)") else { panic!("door") };
    door.insert("vertex_1_y_coordinate", Value::from(1.5));
    let import = decode_model(&Value::Object(root.clone())).unwrap();
    assert!(import.diagnostics.iter().any(|notice| notice.code.as_str() == "epjson.fenestration.sides-differ"));
    let Some(Value::Object(group)) = root.get_mut("FenestrationSurface:Detailed") else { panic!("openings") };
    let Some(Value::Object(door)) = group.get_mut("Inner Door (other side)") else { panic!("door") };
    door.insert("outside_boundary_condition_object", Value::from("Missing"));
    let import = decode_model(&Value::Object(root)).unwrap();
    assert!(import.diagnostics.iter().any(|notice| notice.code.as_str() == "epjson.fenestration.boundary-object-ignored"));
}

#[test]
fn reciprocal_openings_keep_the_same_polygon_boundary() {
    let law = parse(include_str!("paired-lookup.json"), JsonMemberPolicy::Reject).unwrap();
    for row in law.as_array().unwrap() {
        let label = row.get("id").and_then(Value::as_str).unwrap();
        let Value::Object(mut root) = source() else { panic!("object") };
        let Some(Value::Object(group)) = root.get_mut("FenestrationSurface:Detailed") else { panic!("openings") };
        let Some(Value::Object(door)) = group.get_mut("Inner Door (other side)") else { panic!("door") };
        let original = door.clone();
        let vertices = row.get("vertices").and_then(Value::as_array).unwrap();
        for (index, vertex) in vertices.iter().enumerate() {
            let from = vertex.as_f64().unwrap() as usize;
            for axis in ["x", "y", "z"] {
                let key = format!("vertex_{from}_{axis}_coordinate");
                let written = format!("vertex_{}_{axis}_coordinate", index + 1);
                door.insert(written, original.get(&key).unwrap().clone());
            }
        }
        if row.get("mixedCase").and_then(Value::as_bool) == Some(true) {
            for field in ["building_surface_name", "outside_boundary_condition_object", "construction_name"] {
                let mixed = original.get(field).and_then(Value::as_str).unwrap().to_ascii_uppercase();
                door.insert(field.to_owned(), Value::from(mixed));
            }
        }
        let imported = decode_model(&Value::Object(root)).unwrap();
        matches_the_independent_reading(&imported.model);
        let differs = imported.diagnostics.iter().any(|notice| notice.code.as_str() == "epjson.fenestration.sides-differ");
        assert_eq!(Some(differs), row.get("differs").and_then(Value::as_bool), "{label}");
        assert!(!imported.diagnostics.iter().any(|notice| notice.code.as_str() == "epjson.fenestration.boundary-object-ignored"), "{label}");
    }
}

#[test]
fn an_unreadable_opening_does_not_reserve_its_interzone_host() {
    let Value::Object(mut root) = source() else { panic!("object") };
    let Some(Value::Object(group)) = root.get_mut("FenestrationSurface:Detailed") else { panic!("openings") };
    group.remove("Inner Window");
    group.remove("Inner Window (other side)");
    let Some(Value::Object(first)) = group.get_mut("Inner Door") else { panic!("door") };
    first.remove("outside_boundary_condition_object");
    first.insert("construction_name", Value::from("Missing"));
    let Some(Value::Object(second)) = group.get_mut("Inner Door (other side)") else { panic!("door") };
    second.remove("outside_boundary_condition_object");
    let imported = decode_model(&Value::Object(root)).unwrap();
    assert!(imported.model.doors.iter().any(|door| door.name == "Inner Door (other side)"));
    assert!(!imported.model.doors.iter().any(|door| door.name == "Inner Door"));
    assert!(!imported.diagnostics.iter().any(|notice| notice.code.as_str() == "epjson.fenestration.other-side"));
}

#[test]
fn resolves_repeated_geometry_references_to_the_first_matching_owner() {
    use semio_s_plugin_energy_engine_model::OutsideBoundary;
    let law = parse(include_str!("reference-index.json"), JsonMemberPolicy::Reject).unwrap();
    let expected = law.get("expected").unwrap();
    let name = |key| expected.get(key).and_then(Value::as_str).unwrap();
    let numeric = |key| expected.get(key).and_then(Value::as_f64).unwrap();
    let imported = decode_model(law.get("epjson").unwrap()).unwrap();
    let model = &imported.model;
    let surface = |name| model.surfaces.iter().find(|row| row.name == name).unwrap();
    let host = surface(name("windowHost"));
    let zone = model.zones.iter().find(|row| row.id == host.zone_id).unwrap();
    let wall = model.constructions.iter().find(|row| row.id == host.construction_id).unwrap();
    let layer = model.materials.iter().find(|row| row.id == wall.layer_material_ids[0]).unwrap();
    let window = model.fenestrations.iter().find(|row| row.name == "WINDOW").unwrap();
    assert_eq!(zone.name, name("zone"));
    assert_eq!(wall.name, name("wallConstruction"));
    assert_eq!(layer.name, name("material"));
    assert_eq!(window.surface_id, host.id);
    assert_eq!(surface("EAST").outside_boundary_condition, OutsideBoundary::Interzone(surface(name("eastPeer")).id));
    assert_eq!((window.u_value_w_m2k, window.area_m2, window.overhang_depth_m), (numeric("uFactor"), numeric("windowArea"), numeric("overhangDepth")));
    for row in expected.get("missing").and_then(Value::as_array).unwrap() {
        let row = row.as_array().unwrap();
        assert!(imported.diagnostics.iter().any(|entry| entry.code.as_str() == row[0].as_str().unwrap() &&
            semio_s_artifact_energy_model_export::report::object_of(entry).1 == row[1].as_str().unwrap()), "{row:?}");
    }
}

#[test]
fn zone_geometry_and_target_indexes_preserve_gain_and_system_values() {
    let law = parse(include_str!("zone-geometry.json"), JsonMemberPolicy::Reject).unwrap();
    let expected = law.get("expected").unwrap();
    let imported = decode_model(law.get("epjson").unwrap()).unwrap();
    let model = &imported.model;
    let zone = |id| model.zones.iter().find(|zone| zone.id == id).unwrap().name.as_str();
    let close = |table: &str, name: &str, actual: f64| {
        let wanted = expected.get(table).unwrap().get(name).unwrap().as_f64().unwrap();
        assert!((wanted - actual).abs() <= 1e-12, "{table} {name}: {actual} != {wanted}");
    };
    assert_eq!(model.zones.len(), expected.get("zoneVolumes").and_then(Value::as_object).unwrap().len());
    assert_eq!(model.spaces.len(), expected.get("spaceAreas").and_then(Value::as_object).unwrap().len());
    for row in &model.zones { close("zoneVolumes", &row.name, row.volume_m3); }
    for row in &model.spaces { close("spaceAreas", &row.name, row.floor_area_m2); }
    assert_eq!(model.people.len(), 2);
    for row in &model.people { assert_eq!(zone(row.zone_id), "Base"); }
    close("peopleDensity", "Base", model.people.iter().map(|row| row.people_per_area).sum());
    assert_eq!(model.lighting.len(), 1);
    for row in &model.lighting { close("lightingByZone", zone(row.zone_id), row.watts_per_area); }
    assert_eq!(model.equipment.len(), 2);
    for row in &model.equipment { close("equipmentByZone", zone(row.zone_id), row.watts_per_area); }
    assert_eq!(model.thermostats.len(), 1);
    assert_eq!(Some(zone(model.thermostats[0].zone_id)), expected.get("thermostatZone").and_then(Value::as_str));
    assert_eq!(model.ideal_loads.len(), 1);
    assert_eq!(Some(zone(model.ideal_loads[0].zone_id)), expected.get("idealLoadsZone").and_then(Value::as_str));
    assert_eq!(model.ideal_loads[0].max_heating_capacity_w, expected.get("heatingCapacityW").and_then(Value::as_f64));
    assert!(imported.diagnostics.iter().any(|entry| entry.code.as_str() == "epjson.gain.method-unsupported" &&
        semio_s_artifact_energy_model_export::report::object_of(entry).1 == "Missing floor"));
}
