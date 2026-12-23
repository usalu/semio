//! 🧪️ Laws of the free layer transform: the neutral rows compose controls with a placement in parent coordinates.

use super::{change, TransformLayer};
use crate::controls::{identity, placed, RasterTransformControls};
use crate::RasterSnapshot;
use semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot;
use semio_s_artifact_raster_raster_model::RasterTransform;
use serde_json::{json, Value};

fn decoded<T: semio_framework_value::FromValue>(value: &Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the row decodes")
}

#[test]
fn the_controls_compose_with_the_placement() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("the fixture parses");
    let placement: RasterTransform = decoded(&fixture["placement"]);
    for row in fixture["cases"].as_array().expect("rows") {
        let controls: RasterTransformControls = decoded(&row["controls"]);
        let actual = placed(controls.matrix().expect("an invertible matrix"), &placement);
        let expected: RasterTransform = decoded(&row["expected"]);
        for (got, wanted) in [(actual.x, expected.x), (actual.y, expected.y), (actual.a, expected.a), (actual.b, expected.b), (actual.c, expected.c), (actual.d, expected.d)] {
            assert!((got - wanted).abs() < 1e-9, "{}: {actual:?}", row["name"]);
        }
    }
}

#[test]
fn the_default_controls_move_nothing() {
    assert!(identity(RasterTransformControls::default().matrix().expect("the identity")));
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
fn a_group_holding_a_locked_layer_is_not_transformed() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("the fixture parses");
    let canvas = json!({ "x": -4, "y": -4, "width": 8, "height": 8 });
    for row in fixture["groupCases"].as_array().expect("cases") {
        let snapshot = group_document(&canvas, &fixture["placement"], row);
        let payload = TransformLayer { layer_id: "paint".into(), controls: decoded(&fixture["cases"][0]["controls"]) };
        match (&row["expected"], change(&payload, &snapshot)) {
            (Value::String(code), Err(refused)) => assert_eq!(code, refused, "{}", row["name"]),
            (expected @ Value::Object(_), Ok(Some(changed))) => assert_eq!((Some(changed.transform.x), Some(changed.transform.y)), (expected["x"].as_f64(), expected["y"].as_f64()), "{}", row["name"]),
            (_, other) => panic!("{}: {other:?}", row["name"]),
        }
        retire_raster_snapshot(snapshot);
    }
}
