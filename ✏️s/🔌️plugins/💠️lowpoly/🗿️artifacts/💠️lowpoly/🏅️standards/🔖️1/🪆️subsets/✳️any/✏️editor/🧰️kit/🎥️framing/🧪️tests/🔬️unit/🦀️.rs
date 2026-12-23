use super::*;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("framing fixture")
}

fn point(value: &Value) -> [f64; 3] {
    std::array::from_fn(|axis| value[axis].as_f64().expect("coordinate"))
}

fn close(actual: [f64; 3], expected: [f64; 3], row: &Value) {
    for axis in 0..3 {
        assert!((actual[axis] - expected[axis]).abs() < 1e-6, "{actual:?} != {expected:?} for {row}");
    }
}

#[test]
fn standard_views_match_the_fixture() {
    for row in fixture()["views"].as_array().expect("view rows") {
        let view = row["view"].as_str().expect("view");
        close(view_position(view, point(&row["position"]), point(&row["target"])).expect("known view"), point(&row["expected"]), row);
    }
    assert_eq!(view_position("isometric", [1.0; 3], [0.0; 3]), None);
}

#[test]
fn framing_matches_the_independent_oracle_fixture() {
    for row in fixture()["frames"].as_array().expect("frame rows") {
        let points: Vec<[f64; 3]> = row["points"].as_array().expect("points").iter().map(point).collect();
        let (position, target) = frame_points(&points, point(&row["position"]), point(&row["target"]), row["fov"].as_f64().expect("fov")).expect("framed");
        close(position, point(&row["expectedPosition"]), row);
        close(target, point(&row["expectedTarget"]), row);
    }
    assert_eq!(frame_points(&[], [1.0; 3], [0.0; 3], 45.0), None);
}

#[test]
fn the_camera_record_states_a_projection_only_when_one_was_chosen() {
    let free: Value = serde_json::from_str(&camera_json([1.0, 2.0, 3.0], [0.0; 3], 45.0, "", "")).expect("json");
    assert_eq!(free.get("projection"), None);
    let top: Value = serde_json::from_str(&camera_json([0.0, 0.0, 5.0], [0.0; 3], 45.0, "top", "orthographic")).expect("json");
    assert_eq!(top["projection"], json!({ "mode": { "kind": "orthographic" }, "orientation": { "type": "cardinal", "view": "top" } }));
    assert_eq!(top["up"], json!([0.0, 1.0, 0.0]));
}
