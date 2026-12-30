//! 🧪️ The shared nudge rows against the command's own rule.
use crate::nudge_layer::{move_layer, NudgeLayer};
use crate::RasterSnapshot;
use semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot;
use serde_json::{json, Value};

#[test]
fn shared_nudge_rows_move_stay_or_are_refused() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("the fixture parses");
    for row in fixture["cases"].as_array().expect("cases") {
        let transform = &fixture["layer"]["transform"];
        let document = json!({ "schema": "raster.document", "id": "nudge", "canvas": fixture["canvas"], "guides": [], "layers": [{ "kind": "pixel", "id": "paint", "name": "Paint", "visible": true, "locked": row["locked"], "opacity": 1, "blendMode": "normal", "transform": transform, "mask": null, "width": 4, "height": 4, "imageKey": null }] });
        let snapshot: RasterSnapshot = semio_framework_pack_json::from_json_str(&document.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the document decodes");
        let payload = NudgeLayer { layer_id: "paint".into(), dx: row["payload"]["dx"].as_f64().expect("dx"), dy: row["payload"]["dy"].as_f64().expect("dy") };
        match (&row["expected"], move_layer(&payload, "paint", &snapshot)) {
            (Value::Null, Ok(None)) => {}
            (Value::String(code), Err(refused)) => assert_eq!(code, refused, "{}", row["name"]),
            (expected @ Value::Object(_), Ok(Some(changed))) => assert_eq!((Some(changed.transform.x), Some(changed.transform.y)), (expected["x"].as_f64(), expected["y"].as_f64()), "{}", row["name"]),
            (_, other) => panic!("{}: {other:?}", row["name"]),
        }
        retire_raster_snapshot(snapshot);
    }
}

fn group_document(canvas: &Value, transform: &Value, row: &Value) -> RasterSnapshot {
    let mut layer = json!({ "kind": "pixel", "id": "inner", "name": "Paint", "visible": true, "locked": row["childLocked"], "opacity": 1, "blendMode": "normal", "transform": transform, "mask": null, "width": 4, "height": 4, "imageKey": null });
    for depth in (0..row["depth"].as_u64().expect("a depth")).rev() {
        let (id, locked) = if depth == 0 { ("paint".to_string(), row["groupLocked"].clone()) } else { (format!("group-{depth}"), json!(false)) };
        layer = json!({ "kind": "group", "id": id, "name": "Group", "visible": true, "locked": locked, "opacity": 1, "blendMode": "normal", "transform": transform, "children": [layer] });
    }
    let document = json!({ "schema": "raster.document", "id": "group", "canvas": canvas, "guides": [], "layers": [layer] });
    semio_framework_pack_json::from_json_str(&document.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the document decodes")
}

#[test]
fn a_group_holding_a_locked_layer_is_not_nudged() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("the fixture parses");
    for row in fixture["groupCases"].as_array().expect("cases") {
        let snapshot = group_document(&fixture["canvas"], &fixture["layer"]["transform"], row);
        match (&row["expected"], move_layer(&NudgeLayer { layer_id: "paint".into(), dx: 1.0, dy: 0.0 }, "paint", &snapshot)) {
            (Value::String(code), Err(refused)) => assert_eq!(code, refused, "{}", row["name"]),
            (expected @ Value::Object(_), Ok(Some(changed))) => assert_eq!((Some(changed.transform.x), Some(changed.transform.y)), (expected["x"].as_f64(), expected["y"].as_f64()), "{}", row["name"]),
            (_, other) => panic!("{}: {other:?}", row["name"]),
        }
        retire_raster_snapshot(snapshot);
    }
}

#[test]
fn nudge_requires_the_exact_selected_owner() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("the fixture parses");
    for row in fixture["ownerCases"].as_array().expect("owner cases") {
        let selected: Vec<String> = serde_json::from_value(row["selected"].clone()).expect("ids");
        assert_eq!(crate::nudge_layer::selected_owner(row["target"].as_str().expect("target"), &selected).is_ok(), row["allowed"].as_bool().expect("allowed"));
    }
}
