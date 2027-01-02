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
    assert_eq!(wall.model.infiltrations.len(), 1);
    assert_eq!(wall.model.infiltrations[0].method, InfiltrationMethod::PerExteriorWallArea);
    assert!((wall.model.infiltrations[0].flow_per_exterior_area_m3_s_m2 - 0.00018).abs() < 1e-12);
    let epjson = encode_model(&wall.model);
    let reopened = decode_model(&epjson).expect("wall export is accepted again");
    assert_eq!(reopened.model.infiltrations[0].method, InfiltrationMethod::PerExteriorWallArea);
    let snapshot = semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot::from_model(&wall.model).unwrap();
    let idf = semio_s_artifact_energy_model_export::idf::serialize(&snapshot).unwrap();
    let idf_import = semio_s_artifact_energy_model_import::idf::import_bytes(idf.as_bytes()).unwrap();
    assert_eq!(idf_import.model.infiltrations[0].method, InfiltrationMethod::PerExteriorWallArea);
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
async fn idf_wall_infiltration_without_geometry_reports_unsupported_basis() {
    let source = b"Building, B; Zone, Z; Schedule:Constant, On, , 1; ZoneInfiltration:DesignFlowRate, I, Z, On, Flow/ExteriorWallArea, , , 0.00018;";
    let import = semio_s_artifact_energy_model_import::idf::import_bytes(source).expect("IDF decode");
    assert!(import.model.infiltrations.is_empty());
    assert!(import.diagnostics.iter().any(|diagnostic| diagnostic.code.as_str() == "epjson.infiltration.method-unsupported"), "missing explicit notice: {:?}", import.diagnostics);
}

#[test]
fn wall_basis_requires_complete_zone_targets_and_exact_exchange_geometry() {
    let model = semio_s_plugin_energy_engine_bestest::model("600").expect("case 600");
    let Value::Object(base) = encode_model(&model) else { panic!("object") };
    let loads = "ZoneInfiltration:DesignFlowRate";
    let target_key = "zone_or_zonelist_or_space_or_spacelist_name";
    for case in ["list", "partial list", "space", "modeled boundary", "standard density", "collapsed relative wall"] {
        let mut root = base.clone();
        let zone = {
            let Some(Value::Object(group)) = root.get_mut(loads) else { panic!("infiltration") };
            let (_, Value::Object(entry)) = group.iter_mut().next().unwrap() else { panic!("entry") };
            let zone = entry.get(target_key).unwrap().as_str().unwrap().to_string();
            entry.insert("design_flow_rate_calculation_method", Value::from("Flow/ExteriorWallArea"));
            entry.insert("flow_rate_per_exterior_surface_area", Value::from(0.00018));
            match case {
                "list" | "partial list" => { entry.insert(target_key, Value::from("Wall zone list")); }
                "space" => { entry.insert(target_key, Value::from("Wall target space")); }
                "standard density" => { entry.insert("density_basis", Value::from("Standard")); }
                _ => {}
            }
            zone
        };
        match case {
            "list" | "partial list" => {
                let member = |name| Value::Object(Object::from_iter([("zone_name".into(), Value::from(name))]));
                let mut members = vec![member(zone.clone())];
                if case == "partial list" { members.push(member("Unknown zone".to_string())); }
                let list = Value::Object(Object::from_iter([("zones".into(), Value::Array(members))]));
                root.insert("ZoneList", Value::Object(Object::from_iter([("Wall zone list".into(), list)])));
            }
            "space" => {
                let space = Value::Object(Object::from_iter([("zone_name".into(), Value::from(zone))]));
                root.insert("Space", Value::Object(Object::from_iter([("Wall target space".into(), space)])));
            }
            "collapsed relative wall" => {
                let Some(Value::Object(rules)) = root.get_mut("GlobalGeometryRules") else { panic!("geometry rules") };
                let (_, Value::Object(rule)) = rules.iter_mut().next().unwrap() else { panic!("rule") };
                rule.insert("coordinate_system", Value::from("Relative"));
                let Some(Value::Object(zones)) = root.get_mut("Zone") else { panic!("zones") };
                let Some(Value::Object(fields)) = zones.get_mut(&zone) else { panic!("zone") };
                fields.insert("x_origin", Value::from(1e30));
                fields.insert("y_origin", Value::from(1e30));
            }
            "modeled boundary" => {
                let Some(Value::Object(surfaces)) = root.get_mut("BuildingSurface:Detailed") else { panic!("surfaces") };
                let wall = surfaces.iter_mut().filter_map(|(_, value)| value.as_object_mut())
                    .find(|fields| fields.get("surface_type").and_then(Value::as_str) == Some("Wall")).expect("wall");
                wall.insert("outside_boundary_condition", Value::from("OtherSideConditionsModel"));
            }
            _ => {}
        }
        let imported = decode_model(&Value::Object(root)).expect("decode");
        if case == "list" {
            assert_eq!(imported.model.infiltrations.len(), 1);
            assert_eq!(imported.model.infiltrations[0].method, InfiltrationMethod::PerExteriorWallArea);
        } else {
            assert!(imported.model.infiltrations.is_empty(), "{case}");
            assert!(imported.diagnostics.iter().any(|diagnostic| diagnostic.code.as_str() == "epjson.infiltration.method-unsupported"), "{case}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn infiltration_selected_rate_requires_finite_nonnegative_number_when_present() {
    let model = semio_s_plugin_energy_engine_bestest::model("600").expect("case 600");
    let Value::Object(base) = encode_model(&model) else { panic!("object") };
    for (method, key) in [("AirChanges/Hour", "air_changes_per_hour"), ("Flow/ExteriorArea", "flow_rate_per_exterior_surface_area")] {
        for (rate, accepted, expected) in [
            (None, true, 0.0), (Some(Value::from(0.0)), true, 0.0), (Some(Value::from(0.25)), true, 0.25),
            (Some(Value::from(-0.1)), false, 0.0), (Some(Value::from("NaN")), false, 0.0),
            (Some(Value::from("0.25")), false, 0.0), (Some(Value::from("")), false, 0.0),
            (Some(Value::Null), false, 0.0), (Some(Value::from(true)), false, 0.0),
            (Some(Value::from(f64::INFINITY)), false, 0.0), (Some(Value::from(f64::NAN)), false, 0.0),
        ] {
            let mut root = base.clone();
            let Some(Value::Object(group)) = root.get_mut("ZoneInfiltration:DesignFlowRate") else { panic!("infiltration") };
            for (_, value) in group.iter_mut() {
                let Value::Object(entry) = value else { panic!("object") };
                entry.insert("design_flow_rate_calculation_method", Value::from(method));
                entry.remove(key);
                if let Some(rate) = &rate { entry.insert(key, rate.clone()); }
            }
            let import = decode_model(&Value::Object(root)).expect("decode");
            assert_eq!(import.model.infiltrations.len(), usize::from(accepted), "{method} {rate:?}");
            assert_eq!(import.diagnostics.iter().any(|d| d.code.as_str() == "epjson.infiltration.invalid-rate"), !accepted, "{method} {rate:?}");
            if accepted {
                let entry = &import.model.infiltrations[0];
                let actual = if method == "AirChanges/Hour" { entry.design_flow_ach } else { entry.flow_per_exterior_area_m3_s_m2 };
                assert_eq!(actual, expected, "{method} {rate:?}");
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn idf_infiltration_selected_rate_preserves_blank_and_zero_and_rejects_bad_values() {
    for method in ["AirChanges/Hour", "Flow/ExteriorArea"] {
        for (value, accepted, parser_refusal) in [("", true, false), ("0", true, false), ("0.25", true, false), ("-0.1", false, false), ("NaN", false, true), ("nonnumeric", false, true)] {
            let numeric = if method == "AirChanges/Hour" { format!(", , , , {value}") } else { format!(", , , {value}") };
            let text = format!("Building, B; Zone, Z; Schedule:Constant, On, , 1; ZoneInfiltration:DesignFlowRate, I, Z, On, {method}{numeric};");
            let result = semio_s_artifact_energy_model_import::idf::import_bytes(text.as_bytes());
            if parser_refusal { assert!(result.is_err(), "{method} {value:?}"); continue; }
            let import = result.expect("IDF decode");
            assert_eq!(import.model.infiltrations.len(), usize::from(accepted), "{method} {value:?}");
            assert_eq!(import.diagnostics.iter().any(|d| d.code.as_str() == "epjson.infiltration.invalid-rate"), !accepted, "{method} {value:?}");
            if accepted {
                let entry = &import.model.infiltrations[0];
                let actual = if method == "AirChanges/Hour" { entry.design_flow_ach } else { entry.flow_per_exterior_area_m3_s_m2 };
                assert_eq!(actual, if value.is_empty() { 0.0 } else { value.parse().unwrap() }, "{method} {value:?}");
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn infiltration_guard_checks_only_the_selected_rate() {
    let model = semio_s_plugin_energy_engine_bestest::model("600").expect("case 600");
    let Value::Object(mut root) = encode_model(&model) else { panic!("object") };
    let Some(Value::Object(group)) = root.get_mut("ZoneInfiltration:DesignFlowRate") else { panic!("infiltration") };
    for (_, value) in group.iter_mut() {
        let Value::Object(entry) = value else { panic!("object") };
        entry.insert("design_flow_rate_calculation_method", Value::from("Flow/ExteriorArea"));
        entry.insert("flow_rate_per_exterior_surface_area", Value::from(0.25));
        entry.insert("air_changes_per_hour", Value::from("unused"));
    }
    let import = decode_model(&Value::Object(root)).expect("decode");
    assert_eq!(import.model.infiltrations.len(), 1);
    assert!(!import.diagnostics.iter().any(|d| d.code.as_str() == "epjson.infiltration.invalid-rate"));
}

#[test]
fn export_refuses_a_wall_basis_that_would_be_lost() {
    use semio_s_artifact_energy_model_export::{epjson, idf};
    use semio_s_artifact_energy_model_snapshot::EnergyModelSnapshot;

    let mut model = semio_s_plugin_energy_engine_bestest::model("600").expect("case 600");
    let row = model.infiltrations.first_mut().expect("infiltration");
    row.method = InfiltrationMethod::PerExteriorWallArea;
    row.flow_per_exterior_area_m3_s_m2 = 0.00018;
    let schedule = row.schedule_id;
    let exact = EnergyModelSnapshot::from_model(&model).expect("exact wall basis");
    assert!(epjson::serialize_noticed(&exact).is_ok());
    assert!(idf::serialize_noticed(&exact).is_ok());

    model.schedules.constants.iter_mut().find(|row| row.id == schedule).expect("constant schedule").value = 1.5;
    let unsupported = EnergyModelSnapshot::from_model(&model).expect("native model keeps the schedule");
    let epjson_error = epjson::serialize_noticed(&unsupported).err().expect("epJSON refusal");
    let idf_error = idf::serialize_noticed(&unsupported).err().expect("IDF refusal");
    for error in [epjson_error.to_string(), idf_error] {
        assert!(error.contains("exact outside-wall basis"));
        assert!(error.contains("exakte Außenwandfläche"));
    }
}

#[semio_framework_async_macros::async_test]
async fn output_schedule_gate_is_not_imported_as_unconditional() {
    let fixture = semio_framework_pack_json::parse(include_str!("output-schedule.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for case in fixture.get("cases").unwrap().as_array().unwrap() {
        let id = case.get("id").unwrap().as_str().unwrap();
        let fields = case.get("fields").unwrap().clone();
        let mut root = Object::new();
        root.insert("Building", Value::Object(Object::from_iter([("Example".to_string(), Value::Object(Object::new()))])));
        root.insert("Output:Variable", Value::Object(Object::from_iter([(id.to_string(), fields)])));
        let imported = decode_model(&Value::Object(root)).unwrap();
        let retained = case.get("retained").unwrap().as_bool().unwrap();
        let warned = case.get("notice").unwrap().as_bool().unwrap();
        assert_eq!(!imported.model.output_variables.is_empty(), retained, "{id}");
        let notices: Vec<_> = imported.diagnostics.iter().filter(|n| n.code.as_str() == "epjson.output.schedule-unsupported").collect();
        assert_eq!(notices.len(), usize::from(warned), "{id}");
        if let Some(notice) = notices.first() {
            assert_eq!(semio_s_artifact_energy_model_export::report::object_of(notice), ("Output:Variable", id));
            assert!(semio_s_artifact_energy_model_export::report::line(notice, false).contains("skipped") && semio_s_artifact_energy_model_export::report::line(notice, true).contains("übersprungen"));
        }
        let ignored: Vec<_> = imported.diagnostics.iter().filter(|n| n.code.as_str() == "epjson.field.ignored").collect();
        assert_eq!(!ignored.is_empty(), id == "gated", "{id}");
        if id == "gated" { assert!(semio_s_artifact_energy_model_export::report::line(ignored[0], false).contains("other_field") && !semio_s_artifact_energy_model_export::report::line(ignored[0], false).contains("schedule_name")); }
    }
    for case in fixture.get("idf").unwrap().as_array().unwrap() {
        let imported = semio_s_artifact_energy_model_import::idf::import_bytes(case.get("text").unwrap().as_str().unwrap().as_bytes()).unwrap();
        assert_eq!(!imported.model.output_variables.is_empty(), case.get("retained").unwrap().as_bool().unwrap());
        assert_eq!(imported.diagnostics.iter().any(|n| n.code.as_str() == "epjson.output.schedule-unsupported"), case.get("notice").unwrap().as_bool().unwrap());
    }
}

#[semio_framework_async_macros::async_test]
async fn ungated_output_frequencies_remain_distinct() {
    let input = r#"{"Building":{"Example":{}},"Output:Variable":{"one":{"key_value":"Zone","variable_name":"Zone Mean Air Temperature","reporting_frequency":"hourly"},"two":{"key_value":"Zone","variable_name":"Zone Mean Air Temperature","reporting_frequency":"Daily"}}}"#;
    let imported = decode_model(&semio_framework_pack_json::parse(input, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()).unwrap();
    assert_eq!(imported.model.output_variables.len(), 2);
    assert_ne!(imported.model.output_variables[0].reporting_frequency, imported.model.output_variables[1].reporting_frequency);
}
