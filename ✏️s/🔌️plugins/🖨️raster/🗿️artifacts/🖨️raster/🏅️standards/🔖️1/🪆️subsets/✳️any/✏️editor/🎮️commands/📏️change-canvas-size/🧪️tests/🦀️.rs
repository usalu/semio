//! 🧪️ Laws of the canvas size: the neutral anchor rows and the refusal of an unknown anchor.

use super::*;
use serde_json::Value;

fn decoded<T: semio_framework_value::FromValue>(value: &Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the row decodes")
}

#[test]
fn the_anchor_stays_where_it_is() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("the fixture parses");
    let old: RasterCanvas = decoded(&fixture["canvas"]);
    for row in fixture["cases"].as_array().expect("rows") {
        let payload: ChangeCanvasSize = decoded(&row["payload"]);
        assert_eq!(resized(&payload, old), Ok(decoded::<RasterCanvas>(&row["expected"])), "{row}");
    }
    assert!(resized(&ChangeCanvasSize { width: 10, height: 10, anchor: "middle".into(), constrain: false }, old).is_err());
    assert!(resized(&ChangeCanvasSize { width: 0, height: 10, anchor: "center".into(), constrain: false }, old).is_err());
}

#[test]
fn the_first_image_of_an_empty_document_sets_the_canvas() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🖼️first-image.json")).expect("the fixture parses");
    let old: RasterCanvas = decoded(&fixture["canvas"]);
    for row in fixture["cases"].as_array().expect("rows") {
        let layers = if row["layered"].as_bool().expect("a flag") { vec![fixture["layer"].clone()] } else { Vec::new() };
        let document: RasterSnapshot = decoded(&serde_json::json!({ "schema": "raster.document", "id": "first", "canvas": fixture["canvas"], "guides": [], "layers": layers }));
        let side = |key: &str| row[key].as_u64().expect("a side") as u32;
        let expected = (!row["expected"].is_null()).then(|| RasterMutation::ChangeCanvas(ChangeCanvas { expected: old, canvas: decoded(&row["expected"]) }));
        assert_eq!(first_image(&document, side("width"), side("height")), expected, "{row}");
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
    }
}
