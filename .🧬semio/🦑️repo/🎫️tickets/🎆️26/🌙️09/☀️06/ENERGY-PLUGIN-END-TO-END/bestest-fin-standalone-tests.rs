//! 🪟️ Source-bound BESTEST fin exchange laws.
use semio_framework_pack_json::Value;
use semio_s_artifact_energy_model_import::epjson::decode_model;

#[test]
fn bestest_fin_width_matches_energyplus_and_reimports() {
    for source in [
        include_str!("../../../../🧪️tests/🧫️fixtures/🏛️bestest-630/🔋️model.json"),
        include_str!("../../../../🧪️tests/🧫️fixtures/🏛️bestest-930/🔋️model.json"),
    ] {
        let encoded = semio_s_artifact_energy_model_export::epjson::epjson_from_model_json(source).expect("BESTEST fin export");
        let value = semio_framework_pack_json::parse(&encoded, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let fins = value.get("Shading:Fin:Projection").and_then(Value::as_object).unwrap();
        for name in ["East Window Fins", "West Window Fins"] {
            let fin = fins.get(name).unwrap();
            for field in ["left_depth_as_fraction_of_window_door_width", "right_depth_as_fraction_of_window_door_width"] {
                assert!((fin.get(field).and_then(Value::as_f64).unwrap() - 1.0 / 3.0).abs() < 1e-10);
            }
        }
        for (field, number) in [
            ("right_depth_as_fraction_of_window_door_width", 0.5),
            ("left_distance_above_top_of_window", 1.0),
            ("left_distance_below_bottom_of_window", 1.0),
            ("right_distance_above_top_of_window", 1.0),
            ("right_distance_below_bottom_of_window", 1.0),
            ("left_tilt_angle_from_window_door", 89.0),
            ("right_tilt_angle_from_window_door", 91.0),
        ] {
            let mut changed = value.clone();
            let fin = changed.as_object_mut().unwrap().get_mut("Shading:Fin:Projection").unwrap().as_object_mut().unwrap().get_mut("East Window Fins").unwrap().as_object_mut().unwrap();
            fin.insert(field, Value::from(number));
            let rejected = decode_model(&changed).expect("import unrepresentable fin");
            assert!(rejected.diagnostics.iter().any(|n| n.code.as_str() == "epjson.shading.fin-unsupported"), "{field}");
            assert_eq!(rejected.model.fenestrations.iter().find(|w| w.name == "East Window").unwrap().fin_depth_m, 0.0, "{field}");
        }
        let mut overflow = value.clone();
        let fin = overflow.as_object_mut().unwrap().get_mut("Shading:Fin:Projection").unwrap().as_object_mut().unwrap().get_mut("East Window Fins").unwrap().as_object_mut().unwrap();
        fin.insert("left_depth_as_fraction_of_window_door_width", Value::from(1e308));
        fin.insert("right_depth_as_fraction_of_window_door_width", Value::from(1e308));
        let rejected = decode_model(&overflow).unwrap();
        assert!(rejected.diagnostics.iter().any(|n| n.code.as_str() == "epjson.shading.fin-unsupported"));
        let mut duplicate = value.clone();
        let fins = duplicate.as_object_mut().unwrap().get_mut("Shading:Fin:Projection").unwrap().as_object_mut().unwrap();
        let mut copied = fins.get("East Window Fins").unwrap().clone();
        copied.as_object_mut().unwrap().insert("window_or_door_name", Value::from("EAST WINDOW"));
        fins.insert("Duplicate East Fin", copied);
        let rejected = decode_model(&duplicate).unwrap();
        assert!(rejected.diagnostics.iter().any(|n| n.code.as_str() == "epjson.shading.fin-unsupported"));
        let mut defaults = value.clone();
        let fin = defaults.as_object_mut().unwrap().get_mut("Shading:Fin:Projection").unwrap().as_object_mut().unwrap().get_mut("East Window Fins").unwrap().as_object_mut().unwrap();
        fin.remove("left_tilt_angle_from_window_door");
        fin.remove("right_tilt_angle_from_window_door");
        let accepted = decode_model(&defaults).unwrap();
        assert!((accepted.model.fenestrations.iter().find(|w| w.name == "East Window").unwrap().fin_depth_m - 1.0).abs() < 1e-10);
        let decoded = decode_model(&value).expect("import corrected fins");
        assert_eq!(decoded.model.fenestrations.len(), 2);
        for window in &decoded.model.fenestrations { assert!((window.fin_depth_m - 1.0).abs() < 1e-10); }
        let mut malformed = semio_framework_pack_json::parse(source, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let windows = malformed.as_object_mut().unwrap().get_mut("fenestrations").unwrap().as_array_mut().unwrap();
        let triangle = [[8.0, 1.0, 0.2], [8.0, 4.0, 0.2], [8.0, 2.0, 2.2]];
        windows[0].as_object_mut().unwrap().insert("vertices_m", Value::Array(triangle.into_iter().map(|p| Value::Array(p.into_iter().map(Value::from).collect())).collect()));
        let malformed_json = semio_framework_pack_json::to_string(&malformed);
        let notices = semio_s_artifact_energy_model_export::epjson::epjson_diagnostics_json(&malformed_json).unwrap();
        assert!(notices.contains("epjson.shading.fin-unsupported"));
        assert!(semio_s_artifact_energy_model_export::epjson::epjson_from_model_json(&malformed_json).is_err());
    }
}

#[test]
fn fin_width_uses_host_oriented_rectangle() {
    use semio_s_artifact_energy_model_export::epjson::rectangular_aperture_width;
    let host = [[0.0, 0.0, 0.0], [4.0, 3.0, 0.0], [4.0, 3.0, 3.0], [0.0, 0.0, 3.0]];
    let rectangle = [[0.8, 0.6, 0.2], [3.2, 2.4, 0.2], [3.2, 2.4, 2.2], [0.8, 0.6, 2.2]];
    assert!((rectangular_aperture_width(&host, &rectangle).unwrap() - 3.0).abs() < 1e-10);
    assert!(rectangular_aperture_width(&host, &rectangle[..3]).is_none());
    let mut warped = rectangle; warped[2][0] += 0.2;
    assert!(rectangular_aperture_width(&host, &warped).is_none());
}
