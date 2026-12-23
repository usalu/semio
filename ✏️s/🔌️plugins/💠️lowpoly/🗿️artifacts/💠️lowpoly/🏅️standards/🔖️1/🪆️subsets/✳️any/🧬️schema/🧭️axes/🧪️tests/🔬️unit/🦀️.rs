use super::*;

fn triple(value: &serde_json::Value) -> [f64; 3] {
    std::array::from_fn(|axis| value[axis].as_f64().expect("number"))
}

fn rotate([x, y, z, w]: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let t = [2.0 * (y * v[2] - z * v[1]), 2.0 * (z * v[0] - x * v[2]), 2.0 * (x * v[1] - y * v[0])];
    [v[0] + w * t[0] + (y * t[2] - z * t[1]), v[1] + w * t[1] + (z * t[0] - x * t[2]), v[2] + w * t[2] + (x * t[1] - y * t[0])]
}

#[test]
fn points_map_as_the_fixture_states_and_the_instance_rotation_agrees_with_them() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("axes fixture");
    for row in fixture["points"].as_array().expect("points") {
        let (document, view) = (triple(&row["document"]), triple(&row["view"]));
        assert_eq!(to_view(document), view, "{row}");
        assert_eq!(from_view(view), document, "{row}");
        let turned = rotate(view_rotation([0.0, 0.0, 0.0, 1.0]), document);
        assert!((0..3).all(|axis| (turned[axis] - view[axis]).abs() < 1e-9), "{turned:?} {row}");
    }
}
