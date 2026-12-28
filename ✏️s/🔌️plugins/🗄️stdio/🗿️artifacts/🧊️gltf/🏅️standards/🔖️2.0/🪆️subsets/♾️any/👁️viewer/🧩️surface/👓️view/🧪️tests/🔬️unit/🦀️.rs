//! 🧪️ Hidden nodes are found again for the node count they were set for, so undo of a structural edit restores them.

use super::*;

#[test]
fn hidden_sets_follow_the_node_count_of_the_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("fixture");
    let mut config = GltfViewConfig::default();
    for step in fixture["steps"].as_array().expect("steps") {
        let count = step["count"].as_u64().expect("count") as usize;
        if let Some(hide) = step.get("hide") {
            let hide: Vec<u32> = serde_json::from_value(hide.clone()).expect("indices");
            config.hidden = remember(&config.hidden, count, &hide);
        }
        let expected: Vec<u32> = serde_json::from_value(step["expect"].clone()).expect("indices");
        assert_eq!(hidden_of(&config, count), expected, "{step}");
    }
}

fn args(entries: &[(&str, DslValue)]) -> DslValue {
    DslValue::object(entries.iter().map(|(key, value)| (key.to_string(), value.clone())))
}

#[test]
fn variants_are_named_chosen_and_traced_to_their_materials() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/👗️.json")).expect("fixture");
    let snapshot = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document(fixture["document"].to_string().as_bytes()).expect("opens");
    assert_eq!(serde_json::json!(variant_names(&snapshot.document)), fixture["names"]);
    assert_eq!(serde_json::json!([variants_of_material(&snapshot.document, 0), variants_of_material(&snapshot.document, 1)]), fixture["usedBy"]);
    let choose = |value: &str| plan("gltfSetViewOption", &args(&[("option", DslValue::String("variant".into())), ("value", DslValue::String(value.into()))]), &snapshot, &GltfViewConfig::default(), &[]).expect("a view command");
    assert_eq!(choose("red").expect("chosen"), vec![GltfViewConfigMutation::Variant("red".into())]);
    assert!(choose("blue").is_err());
}

#[test]
fn every_picture_request_has_a_new_id_and_bounded_sides() {
    let snapshot = GltfSnapshot::default();
    let ask = |config: &GltfViewConfig, width: &str| plan("gltfExportPicture", &args(&[("width", DslValue::String(width.into()))]), &snapshot, config, &[]).expect("a view command");
    let mut config = GltfViewConfig::default();
    for id in 1..=2 {
        let Some(GltfViewConfigMutation::Picture(request)) = ask(&config, "640").expect("plans").pop() else { panic!("a picture request") };
        let shown: serde_json::Value = serde_json::from_str(&request).expect("json");
        assert_eq!((shown["id"].as_f64(), shown["width"].as_f64()), (Some(f64::from(id)), Some(640.0)));
        config.picture = request;
    }
    assert!(ask(&config, "9000").is_err());
}

#[test]
fn palette_choices_and_slider_gestures_reach_the_view_options() {
    let snapshot = GltfSnapshot::default();
    let ask = |entries: &[(&str, DslValue)]| plan("gltfSetViewOption", &args(entries), &snapshot, &GltfViewConfig::default(), &[]).expect("a view command").expect("plans");
    assert_eq!(ask(&[("choice", DslValue::String("shading:clay".into()))]), vec![GltfViewConfigMutation::Shading("clay".into())]);
    let nested = args(&[("value", DslValue::float(2.0)), ("gesture", DslValue::String("g".into())), ("commit", DslValue::Bool(false))]);
    assert_eq!(ask(&[("option", DslValue::String("exposure".into())), ("value", nested)]), vec![GltfViewConfigMutation::Exposure(2.0)]);
    assert!(ask(&[("gesture", DslValue::String("g".into())), ("abort", DslValue::String("blur".into()))]).is_empty());
}

#[test]
fn normalized_positions_frame_in_model_units() {
    let snapshot = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document(br#"{"asset":{"version":"2.0"},"nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"accessors":[{"componentType":5123,"type":"VEC3","count":3,"normalized":true,"min":[0,0,0],"max":[65535,65535,65535]}]}"#).expect("opens");
    let (lower, upper) = selection_bounds(&snapshot, &["node-0".to_string()]).expect("bounds");
    assert!((0..3).all(|axis| upper[axis] - lower[axis] <= 1.0 + 1e-9), "{lower:?} {upper:?}");
}
