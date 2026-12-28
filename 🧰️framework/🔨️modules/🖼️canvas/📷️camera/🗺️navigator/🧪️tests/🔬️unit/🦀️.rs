//! 🧪️ Map layout, view quadrilateral, drags and keys against the shared cases.

use super::*;
use serde_json::Value;

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap()
}

fn array<const N: usize>(value: &Value) -> [f64; N] {
    std::array::from_fn(|at| number(&value[at]))
}

fn camera(value: &Value) -> RotatedCamera {
    RotatedCamera { x: number(&value["x"]), y: number(&value["y"]), zoom: number(&value["zoom"]), rotation: number(&value["rotation"]) }
}

fn content(value: &Value) -> Option<[f64; 4]> {
    (!value.is_null()).then(|| array(value))
}

fn near(actual: &[f64], expected: &[f64]) {
    assert_eq!(actual.len(), expected.len());
    for (a, b) in actual.iter().zip(expected) {
        assert!((a - b).abs() <= 1e-6 * b.abs().max(1.0), "{actual:?} != {expected:?}");
    }
}

fn near_camera(actual: RotatedCamera, expected: RotatedCamera) {
    near(&[actual.x, actual.y, actual.zoom, actual.rotation], &[expected.x, expected.y, expected.zoom, expected.rotation]);
}

#[test]
fn layouts_drags_and_keys_match_the_shared_cases() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["layouts"].as_array().unwrap() {
        let (view, viewport) = (camera(&row["camera"]), array::<2>(&row["viewport"]));
        let layout = navigator_layout(content(&row["content"]), &view, viewport, array(&row["map"]), number(&row["padding"]));
        near(&[layout.scale, layout.offset[0], layout.offset[1]], &[number(&row["scale"]), number(&row["offset"][0]), number(&row["offset"][1])]);
        near(&navigator_view(&layout, &view, viewport).concat(), &(0..4).flat_map(|at| array::<2>(&row["view"][at])).collect::<Vec<_>>());
    }
    for row in fixture["drags"].as_array().unwrap() {
        let (view, viewport) = (camera(&row["camera"]), array::<2>(&row["viewport"]));
        let layout = navigator_layout(content(&row["content"]), &view, viewport, array(&row["map"]), number(&row["padding"]));
        let (pressed, drag) = navigator_press(layout, &view, viewport, array(&row["press"]));
        near_camera(pressed, camera(&row["pressed"]));
        near_camera(navigator_drag(&drag, &pressed, array(&row["move"])), camera(&row["moved"]));
    }
    for row in fixture["keys"].as_array().unwrap() {
        let next = navigator_key(content(&row["content"]), &camera(&row["camera"]), array(&row["viewport"]), row["key"].as_str().unwrap(), row["shift"].as_bool().unwrap());
        near_camera(next.unwrap(), camera(&row["expected"]));
    }
    for key in fixture["ignored"].as_array().unwrap() {
        assert_eq!(navigator_key(None, &RotatedCamera::default(), [800.0, 600.0], key.as_str().unwrap(), false), None);
    }
}
