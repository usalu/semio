use semio_s_artifact_energy_model_import::epjson::decode_model;
use semio_s_plugin_energy_engine_air_exchange::InfiltrationMethod;
use semio_framework_pack_json::{Object, Value};
use semio_s_artifact_energy_model_export::epjson::encode_model;

fn round_trip(case: &str) -> (String, String) {
    let model = semio_s_plugin_energy_engine_bestest::model(case).expect("bestest case");
    let first = semio_framework_pack_json::to_string_pretty(&encode_model(&model));
    let imported = decode_model(&semio_framework_pack_json::parse(&first, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("parse")).expect("decode");
    let second = semio_framework_pack_json::to_string_pretty(&encode_model(&imported.model));
    (first, second)
}

#[semio_framework_async_macros::async_test]
async fn round_trip_of_every_bestest_case_is_byte_identical() {
    for case in ["600", "600FF", "610", "620", "640", "900", "900FF", "910", "920", "940"] {
        let (first, second) = round_trip(case);
        assert_eq!(first, second, "case {case}: export -> import -> export must be byte-identical");
    }
}

#[semio_framework_async_macros::async_test]
async fn round_trip_preserves_the_counted_entities_of_case_600() {
    let model = semio_s_plugin_energy_engine_bestest::model("600").expect("case 600");
    let imported = decode_model(&encode_model(&model)).expect("decode").model;
    assert_eq!(imported.zones.len(), model.zones.len(), "zones");
    assert_eq!(imported.surfaces.len(), model.surfaces.len(), "surfaces");
    assert_eq!(imported.materials.len(), model.materials.len(), "materials");
    assert_eq!(imported.constructions.len(), model.constructions.len(), "constructions");
    assert_eq!(imported.fenestrations.len(), model.fenestrations.len(), "fenestrations");
    assert_eq!(imported.infiltrations.len(), model.infiltrations.len(), "infiltrations");
    assert_eq!(imported.equipment.len(), model.equipment.len(), "equipment");
    assert_eq!(imported.thermostats.len(), model.thermostats.len(), "thermostats");
    assert_eq!(imported.ideal_loads.len(), model.ideal_loads.len(), "ideal loads");
    assert_eq!(imported.schedules.constants.len(), model.schedules.constants.len(), "constant schedules");
    assert!(imported.validate().is_ok(), "a re-imported case 600 must still validate: {:?}", imported.validate().err());
}

#[semio_framework_async_macros::async_test]
async fn round_trip_preserves_the_ashrae_140_window_and_envelope_numbers() {
    let model = semio_s_plugin_energy_engine_bestest::model("600").expect("case 600");
    let imported = decode_model(&encode_model(&model)).expect("decode").model;
    let window = imported.fenestrations.first().expect("window");
    assert!((window.area_m2 - 6.0).abs() < 1e-9, "aperture area {}", window.area_m2);
    assert!((window.u_value_w_m2k - model.fenestrations[0].u_value_w_m2k).abs() < 1e-12, "u value");
    assert!((window.shgc - model.fenestrations[0].shgc).abs() < 1e-12, "shgc");
    assert!((window.height_m - 2.0).abs() < 1e-9, "aperture height {} (the ring starts at its upper-left corner)", window.height_m);
    assert!((window.sill_height_m - 0.2).abs() < 1e-9, "aperture sill {}", window.sill_height_m);
    let stack = window.glazing_construction_id.and_then(|id| imported.constructions.iter().find(|construction| construction.id == id)).expect("the window stays bound to its layered glazing");
    assert_eq!(stack.name, "Double Clear Glazing");
    let zone = imported.zones.first().expect("zone");
    assert!((zone.volume_m3 - 129.6).abs() < 1e-9, "zone volume {}", zone.volume_m3);
    let infiltration = imported.infiltrations.first().expect("infiltration");
    assert_eq!(infiltration.method, InfiltrationMethod::ScheduledAch);
    assert!((infiltration.design_flow_ach - 0.5).abs() < 1e-12, "ach {}", infiltration.design_flow_ach);
}

/// 💨️ A semio `ScheduledAch` infiltration is a constant design flow; an EnergyPlus document that scales its
/// design flow with temperature or wind says something the model cannot simulate, and the import says so.
#[semio_framework_async_macros::async_test]
async fn infiltration_coefficients_a_constant_design_flow_cannot_carry_are_reported() {
    let model = semio_s_plugin_energy_engine_bestest::model("600").expect("case 600");
    let Value::Object(mut root) = encode_model(&model) else { panic!("object") };
    assert!(!decode_model(&Value::Object(root.clone())).expect("decode").diagnostics.iter().any(|diagnostic| diagnostic.code.as_str() == "epjson.infiltration.coefficients-dropped"), "the codec's own constant design flow is carried whole");
    let Some(Value::Object(group)) = root.get_mut("ZoneInfiltration:DesignFlowRate") else { panic!("infiltration") };
    for (_, value) in group.iter_mut() {
        let Value::Object(entry) = value else { panic!("object") };
        entry.insert("temperature_term_coefficient", Value::from(0.03));
    }
    let import = decode_model(&Value::Object(root)).expect("decode");
    assert!(import.diagnostics.iter().any(|diagnostic| diagnostic.code.as_str() == "epjson.infiltration.coefficients-dropped"), "expected a coefficients-dropped diagnostic, got {:?}", import.diagnostics);
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_object_type_is_reported_not_merged() {
    let model = semio_s_plugin_energy_engine_bestest::model("600").expect("case 600");
    let Value::Object(mut root) = encode_model(&model) else { panic!("object") };
    root.insert("Boiler:HotWater", Value::Object(Object::from_iter([("Main Boiler".to_string(), Value::Object(Object::new()))])));
    let import = decode_model(&Value::Object(root)).expect("decode");
    assert!(import.diagnostics.iter().any(|diagnostic| diagnostic.code.as_str() == "epjson.object.unknown-type" && semio_s_artifact_energy_model_export::report::object_of(diagnostic) == ("Boiler:HotWater", "Main Boiler")), "expected an unknown-type diagnostic, got {:?}", import.diagnostics);
}

#[semio_framework_async_macros::async_test]
async fn a_document_without_a_building_is_refused() {
    assert!(decode_model(&Value::Object(Object::new())).is_err(), "EnergyPlus itself requires a Building object");
}

#[semio_framework_async_macros::async_test]
async fn reference_names_follow_energyplus_case_insensitive_identity() {
    let law = semio_framework_pack_json::parse(include_str!("reference-case.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let model = semio_s_plugin_energy_engine_bestest::model(law.get("case").unwrap().as_str().unwrap()).unwrap();
    let keys = law.get("referenceKeys").unwrap().as_array().unwrap();
    let prefixes = law.get("referencePrefixes").unwrap().as_array().unwrap();
    let mut document = encode_model(&model);
    let original = decode_model(&document).unwrap();
    let Value::Object(root) = &mut document else { unreachable!() };
    for (_, group) in root.iter_mut() {
        let Value::Object(objects) = group else { continue };
        for (_, object) in objects.iter_mut() {
            let Value::Object(fields) = object else { continue };
            for (key, value) in fields.iter_mut() {
                if keys.iter().any(|value| value.as_str() == Some(key)) || prefixes.iter().any(|value| key.starts_with(value.as_str().unwrap())) {
                    if let Value::String(name) = value { *name = name.to_ascii_uppercase(); }
                }
            }
        }
    }
    let imported = decode_model(&document).unwrap();
    for (key, count) in [("zones", imported.model.zones.len()), ("surfaces", imported.model.surfaces.len()), ("fenestrations", imported.model.fenestrations.len())] {
        assert_eq!(Some(count as u64), law.get("expected").unwrap().get(key).and_then(Value::as_u64));
    }
    assert_eq!(imported.diagnostics, original.diagnostics);
    assert_eq!(imported.model.surfaces, original.model.surfaces);
    assert_eq!(imported.model.fenestrations, original.model.fenestrations);
    assert_eq!(imported.model.constructions, original.model.constructions);
}

/// 🌍️ A document no semio codec wrote: clockwise relative geometry, a zone list, named schedules and zone totals.
#[semio_framework_async_macros::async_test]
async fn a_foreign_document_is_converted_and_every_loss_is_named() {
    let law = semio_framework_pack_json::parse(include_str!("foreign-document.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let import = decode_model(law.get("document").unwrap()).unwrap();
    let expected = law.get("expected").unwrap();
    let number = |key: &str| expected.get(key).and_then(Value::as_f64).unwrap();
    let first = import.model.surfaces[0].vertices_m[0];
    let xy = expected.get("firstFloorVertexXY").and_then(Value::as_array).unwrap();
    assert_eq!([Some(first[0]), Some(first[1])], [xy[0].as_f64(), xy[1].as_f64()], "the clockwise ring is reversed and moved to the zone origin");
    assert!((import.model.people[0].people_per_area - number("peoplePerAreaM2")).abs() < 1e-9);
    assert!((import.model.lighting[0].watts_per_area - number("lightingWattsPerM2")).abs() < 1e-9);
    let week = &import.model.schedules.weekly[0];
    assert_eq!(import.model.schedules.daily_value(week.daily_schedule_ids[1], 12), Some(number("workdayHour12")));
    assert_eq!(import.model.schedules.daily_value(week.daily_schedule_ids[0], 12), Some(number("weekendHour12")));
    assert_eq!(import.model.people[0].schedule_id, week.id, "references resolve by name without regard to case");
    let about: Vec<[&str; 3]> = import.diagnostics.iter().map(|notice| [notice.code.as_str(), semio_s_artifact_energy_model_export::report::object_of(notice).0, semio_s_artifact_energy_model_export::report::object_of(notice).1]).collect();
    for row in expected.get("notices").and_then(Value::as_array).unwrap() {
        let row = row.as_array().unwrap();
        let wanted = [row[0].as_str().unwrap(), row[1].as_str().unwrap(), row[2].as_str().unwrap()];
        assert!(about.contains(&wanted), "{wanted:?} is missing from {about:?}");
    }
}

#[test]
fn imported_skewed_window_uses_aperture_area() {
    let source = include_str!("../../../../../../../../../🧪️tests/🧫️fixtures/🏛️bestest-630/🔋️model.json");
    let encoded = semio_s_artifact_energy_model_export::epjson::epjson_from_model_json(source).expect("case 630 export");
    let mut document = semio_framework_pack_json::parse(&encoded, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("epJSON");
    let name = "East Window";
    let ring = [[8.0, 2.0, 2.2], [8.0, 1.0, 0.2], [8.0, 4.0, 0.2], [8.0, 3.0, 2.2]];
    assert_eq!(document.get("FenestrationSurface:Detailed").unwrap().get(name).unwrap().get("building_surface_name").and_then(Value::as_str), Some("East Wall"));
    let host = document.get("BuildingSurface:Detailed").unwrap().get("East Wall").unwrap().get("vertices").and_then(Value::as_array).unwrap();
    assert!(host.iter().all(|vertex| vertex.get("vertex_x_coordinate").and_then(Value::as_f64) == Some(8.0)) && ring.iter().all(|point| point[0] == 8.0));
    let opening = document.as_object_mut().unwrap().get_mut("FenestrationSurface:Detailed").unwrap().as_object_mut().unwrap().get_mut(name).unwrap().as_object_mut().unwrap();
    for (index, point) in ring.into_iter().enumerate() {
        for (axis, coordinate) in ["x", "y", "z"].into_iter().zip(point) {
            opening.insert(format!("vertex_{}_{axis}_coordinate", index + 1), Value::from(coordinate));
        }
    }
    let imported = decode_model(&document).expect("import");
    let window = imported.model.fenestrations.iter().find(|window| window.name == name).expect("window");
    assert!((window.area_m2 - 4.0).abs() < 1e-10);
}

#[semio_framework_async_macros::async_test]
async fn exterior_wall_infiltration_is_not_coerced_to_all_exterior_area() {
    let model = semio_s_plugin_energy_engine_bestest::model("600").expect("case 600");
    let Value::Object(mut root) = encode_model(&model) else { panic!("object") };
    let Some(Value::Object(group)) = root.get_mut("ZoneInfiltration:DesignFlowRate") else { panic!("infiltration") };
    for (_, value) in group.iter_mut() {
        let Value::Object(entry) = value else { panic!("object") };
        entry.insert("design_flow_rate_calculation_method", Value::from("Flow/ExteriorWallArea"));
        entry.insert("flow_rate_per_exterior_surface_area", Value::from(0.00018));
    }
    let wall = decode_model(&Value::Object(root.clone())).expect("decode");
    assert!(wall.model.infiltrations.is_empty(), "wall-only design must not become whole-exterior design");
    assert!(wall.diagnostics.iter().any(|diagnostic| diagnostic.code.as_str() == "epjson.infiltration.method-unsupported"), "missing explicit notice: {:?}", wall.diagnostics);
    let Some(Value::Object(group)) = root.get_mut("ZoneInfiltration:DesignFlowRate") else { panic!("infiltration") };
    for (_, value) in group.iter_mut() {
        let Value::Object(entry) = value else { panic!("object") };
        entry.insert("design_flow_rate_calculation_method", Value::from("Flow/ExteriorArea"));
    }
    let exterior = decode_model(&Value::Object(root)).expect("decode");
    assert_eq!(exterior.model.infiltrations.len(), 1);
    assert_eq!(exterior.model.infiltrations[0].method, InfiltrationMethod::PerExteriorArea);
    assert!((exterior.model.infiltrations[0].flow_per_exterior_area_m3_s_m2 - 0.00018).abs() < 1e-12);
    assert!(!exterior.diagnostics.iter().any(|diagnostic| diagnostic.code.as_str() == "epjson.infiltration.method-unsupported"));
}

#[semio_framework_async_macros::async_test]
async fn idf_exterior_wall_infiltration_reports_the_same_unsupported_basis() {
    let source = b"Building, B; Zone, Z; Schedule:Constant, On, , 1; ZoneInfiltration:DesignFlowRate, I, Z, On, Flow/ExteriorWallArea, , , 0.00018;";
    let import = semio_s_artifact_energy_model_import::idf::import_bytes(source).expect("IDF decode");
    assert!(import.model.infiltrations.is_empty());
    assert!(import.diagnostics.iter().any(|diagnostic| diagnostic.code.as_str() == "epjson.infiltration.method-unsupported"), "missing explicit notice: {:?}", import.diagnostics);
}
