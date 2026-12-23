//! 🧪️ The shared crop rows against the command's own rule.
use crate::crop_canvas::{change, CropCanvas};
use semio_s_artifact_raster_raster_model::RasterCanvas;
use serde_json::Value;

#[test]
fn shared_crop_rows_commit_keep_or_refuse() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("the fixture parses");
    let number = |value: &Value, key: &str| value[key].as_f64().expect("a number");
    let canvas = |value: &Value| RasterCanvas { x: number(value, "x"), y: number(value, "y"), width: number(value, "width") as u32, height: number(value, "height") as u32 };
    for row in fixture["cases"].as_array().expect("cases") {
        let payload = canvas(&row["payload"]);
        let result = change(&CropCanvas { x: payload.x, y: payload.y, width: payload.width, height: payload.height }, canvas(&fixture["canvas"]));
        match (&row["expected"], result) {
            (Value::Null, Ok(None)) => {}
            (Value::String(code), Err(refused)) => assert_eq!(code, refused, "{}", row["name"]),
            (expected @ Value::Object(_), Ok(Some(changed))) => assert_eq!(changed.canvas, canvas(expected), "{}", row["name"]),
            (_, other) => panic!("{}: {other:?}", row["name"]),
        }
    }
}
