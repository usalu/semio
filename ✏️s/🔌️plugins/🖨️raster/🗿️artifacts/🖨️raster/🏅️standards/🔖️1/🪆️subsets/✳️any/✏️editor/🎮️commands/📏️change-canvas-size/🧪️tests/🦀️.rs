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
