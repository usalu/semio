//! 🧪️ The language-neutral merge plans, read by this test and by the TypeScript test.
use super::*;
use semio_s_artifact_raster_raster_model::retire_raster_layers;
use serde_json::{json, Value};

fn layer(node: &Value) -> Value {
    let identity = json!({"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":0.0,"d":1.0});
    let flag = |name: &str| node[name].as_bool().unwrap_or(false);
    let mut value = json!({"id":node["id"],"name":node["id"],"visible":!flag("hidden"),"locked":flag("locked"),"clipping":flag("clipping"),"opacity":node["opacity"].as_f64().unwrap_or(1.0),"blendMode":node["blend"].as_str().unwrap_or("normal"),"transform":identity});
    if let Some(children) = node["children"].as_array() {
        value["kind"] = json!("group");
        value["mask"] = Value::Null;
        value["children"] = Value::Array(children.iter().map(layer).collect());
    } else if flag("adjustment") {
        value["kind"] = json!("adjustment");
        value["adjustmentKind"] = json!("brightnessContrast");
        value["params"] = json!({});
    } else {
        value["kind"] = json!("pixel");
        value["width"] = json!(1);
        value["height"] = json!(1);
        value["mask"] = Value::Null;
        value["imageKey"] = Value::Null;
    }
    value
}

fn layers(row: &Value) -> Vec<RasterLayerNode> {
    row["layers"].as_array().unwrap().iter().map(|node| semio_framework_pack_json::from_json_str(&layer(node).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()).collect()
}

fn ids(row: &Value) -> Vec<String> {
    row["selection"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect()
}

#[test]
fn every_planned_merge_matches_the_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["planned"].as_array().unwrap() {
        let layers = layers(row);
        let set = merge_set(&layers, &ids(row)).unwrap_or_else(|code| panic!("{}: {code}", row["name"]));
        let removed: Vec<&str> = set.removed.iter().map(|path| layer_node_id(layer_at(&layers, path).unwrap())).collect();
        let blend = match set.blend { RasterBlendMode::Multiply => "multiply", RasterBlendMode::Screen => "screen", _ => "normal" };
        assert_eq!(json!({"parent":set.parent_id,"removed":removed,"skipped":set.skipped,"insert":set.insert,"blend":blend,"notes":set.notes.names(),"hidden":set.notes.hidden}), row["expected"], "{}", row["name"]);
        retire_raster_layers(layers);
    }
}

#[test]
fn every_refused_merge_names_its_reason() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["refused"].as_array().unwrap() {
        let layers = layers(row);
        assert_eq!(merge_set(&layers, &ids(row)).err(), row["code"].as_str(), "{}", row["name"]);
        retire_raster_layers(layers);
    }
}

#[test]
fn notices_speak_english_and_german_only_when_something_changes() {
    assert_eq!(MergeNotes::default().notice("en"), None);
    let notes = MergeNotes { between: true, hidden: 2, ..Default::default() };
    assert!(notes.notice("en").unwrap().starts_with("Hidden layers were not merged and are kept: 2."));
    assert!(notes.notice("de-CH").unwrap().contains("Das Bild kann anders aussehen"));
}
