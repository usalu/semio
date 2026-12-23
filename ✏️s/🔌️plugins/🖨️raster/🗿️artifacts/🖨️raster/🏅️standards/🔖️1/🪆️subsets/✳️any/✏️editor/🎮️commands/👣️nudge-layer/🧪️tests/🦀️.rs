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
        let payload = NudgeLayer { dx: row["payload"]["dx"].as_f64().expect("dx"), dy: row["payload"]["dy"].as_f64().expect("dy") };
        match (&row["expected"], move_layer(&payload, "paint", &snapshot)) {
            (Value::Null, Ok(None)) => {}
            (Value::String(code), Err(refused)) => assert_eq!(code, refused, "{}", row["name"]),
            (expected @ Value::Object(_), Ok(Some(changed))) => assert_eq!((Some(changed.transform.x), Some(changed.transform.y)), (expected["x"].as_f64(), expected["y"].as_f64()), "{}", row["name"]),
            (_, other) => panic!("{}: {other:?}", row["name"]),
        }
        retire_raster_snapshot(snapshot);
    }
}
