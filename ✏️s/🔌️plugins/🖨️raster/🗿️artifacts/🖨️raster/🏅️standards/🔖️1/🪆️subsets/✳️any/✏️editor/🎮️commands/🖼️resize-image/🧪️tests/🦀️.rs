//! 🧪️ Laws of the image resize: the neutral side and placement rows, and a resize that keeps the size.

use super::*;
use serde_json::Value;

fn decoded<T: semio_framework_value::FromValue>(value: &Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the row decodes")
}

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("the fixture parses")
}

#[test]
fn sides_round_and_never_vanish() {
    for row in fixture()["sides"].as_array().expect("rows") {
        let actual = scaled_side(row["side"].as_u64().expect("a side") as u32, row["ratio"].as_f64().expect("a ratio"));
        assert_eq!(u64::from(actual), row["expected"].as_u64().expect("a side"), "{row}");
    }
}

#[test]
fn a_placement_follows_the_scaled_document() {
    for row in fixture()["placements"].as_array().expect("rows") {
        let placement: RasterTransform = decoded(&row["placement"]);
        let expected: RasterTransform = decoded(&row["expected"]);
        let actual = scaled_placement(&placement, row["ratio"][0].as_f64().expect("a ratio"), row["ratio"][1].as_f64().expect("a ratio"));
        for (got, wanted) in [(actual.x, expected.x), (actual.y, expected.y), (actual.a, expected.a), (actual.b, expected.b), (actual.c, expected.c), (actual.d, expected.d)] {
            assert!((got - wanted).abs() < 1e-9, "{row}: {actual:?}");
        }
    }
}

#[test]
fn guides_follow_the_axis_they_cross() {
    let fixture = fixture();
    let row = &fixture["guides"];
    let list = |key: &str| row[key].as_array().expect("guides").iter().map(decoded::<RasterGuide>).collect::<Vec<_>>();
    assert_eq!(scaled_guides(&list("before"), row["ratio"][0].as_f64().expect("a ratio"), row["ratio"][1].as_f64().expect("a ratio")), list("after"));
}
