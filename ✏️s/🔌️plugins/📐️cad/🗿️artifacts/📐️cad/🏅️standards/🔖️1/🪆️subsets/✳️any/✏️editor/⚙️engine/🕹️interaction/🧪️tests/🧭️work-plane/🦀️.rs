//! 🧭️ Construction planes agree with the independent reference (`../🧫️fixtures/🧭️work-plane`).

use super::super::parse_vec3;
use super::super::work_plane::WorkPlane;
use semio_framework_value::DslValue;

fn point(value: &DslValue, key: &str) -> [f64; 3] {
    value.get(key).and_then(parse_vec3).unwrap_or_else(|| panic!("{key} is a point"))
}

fn near(found: [f64; 3], wanted: [f64; 3], what: &str) {
    assert!(found.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 1e-9), "{what}: {found:?}, expected {wanted:?}");
}

#[test]
fn planes_match_the_reference() {
    let fixture: DslValue = semio_framework_pack_json::from_json_str(semio_framework_test_fixtures::fixture_text!("../../🧪️tests/🧫️fixtures/🧭️work-plane/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture parses");
    for case in fixture.get("cases").and_then(DslValue::as_array).expect("cases") {
        let plane = WorkPlane::through(point(case, "origin"), point(case, "along"), point(case, "toward")).expect("spans a plane");
        near(plane.x_axis, point(case, "xAxis"), "x axis");
        near(plane.y_axis, point(case, "yAxis"), "y axis");
        near(plane.normal(), point(case, "normal"), "normal");
        near(plane.to_local(point(case, "probe")), point(case, "local"), "local");
        near(plane.to_world(plane.to_local(point(case, "probe"))), point(case, "probe"), "round trip");
        let [x, y, z, w] = plane.quaternion();
        near(super::super::scene::rotate([x, y, z, w], [1.0, 0.0, 0.0]), plane.x_axis, "rotation of x");
        near(super::super::scene::rotate([x, y, z, w], [0.0, 1.0, 0.0]), plane.y_axis, "rotation of y");
    }
}
