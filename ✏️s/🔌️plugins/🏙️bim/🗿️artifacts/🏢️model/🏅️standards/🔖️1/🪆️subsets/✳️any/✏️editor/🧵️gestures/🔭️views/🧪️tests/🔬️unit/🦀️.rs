use super::*;
use serde_json::Value;

#[semio_framework_async_macros::async_test]
async fn the_drawn_view_follows_the_shared_fixture() {
    let cases: Value = serde_json::from_str(include_str!("🗃️placed.json")).expect("fixture");
    let point = |value: &Value| [value[0].as_f64().expect("x"), value[1].as_f64().expect("y")];
    for case in cases.as_array().expect("cases") {
        let (plane, depth) = placed(point(&case["start"]), point(&case["end"]), point(&case["pointer"]), case["flipped"].as_bool().expect("flipped"));
        assert_eq!([[plane.start.x, plane.start.y], [plane.end.x, plane.end.y]], [point(&case["plane"][0]), point(&case["plane"][1])], "{case}");
        assert!((depth - case["depth"].as_f64().expect("depth")).abs() < 1e-9, "{case}");
    }
}
