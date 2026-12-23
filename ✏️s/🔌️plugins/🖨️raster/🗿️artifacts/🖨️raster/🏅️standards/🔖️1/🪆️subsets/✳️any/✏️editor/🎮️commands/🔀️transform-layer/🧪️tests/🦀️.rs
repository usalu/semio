//! 🧪️ Laws of the free layer transform: the neutral rows compose controls with a placement in parent coordinates.

use crate::controls::{identity, placed, RasterTransformControls};
use semio_s_artifact_raster_raster_model::RasterTransform;
use serde_json::Value;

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
