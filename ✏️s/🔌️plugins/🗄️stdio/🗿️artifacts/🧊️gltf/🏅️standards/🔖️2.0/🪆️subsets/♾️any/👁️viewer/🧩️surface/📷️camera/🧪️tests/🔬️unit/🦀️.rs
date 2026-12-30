//! 🧪️ Framing puts the eye on the preset axis, outside the bounding sphere, looking at the centre.

use super::*;

#[test]
fn a_preset_frames_the_bounds_of_the_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("fixture");
    let number = |value: &serde_json::Value| value.as_f64().expect("a number");
    let corner = |at: usize| std::array::from_fn(|axis| number(&fixture["bounds"][at][axis]));
    let camera = framing((corner(0), corner(1)), preset_direction(fixture["preset"].as_str().expect("preset")));
    assert!(camera.iter().zip(fixture["camera"].as_array().expect("camera")).all(|(a, b)| (a - number(b)).abs() < 0.1), "{camera:?}");
    assert!(serde_json::from_str::<serde_json::Value>(&camera_json(&camera, "")).is_ok());
}

#[test]
fn the_camera_lane_carries_the_chosen_projection_and_zoom_of_the_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔲️projection.json")).expect("fixture");
    for row in fixture["lanes"].as_array().expect("lanes") {
        let camera: Vec<f64> = serde_json::from_value(row["camera"].clone()).expect("camera");
        let lane: serde_json::Value = serde_json::from_str(&camera_json(&camera, row["projection"].as_str().expect("projection"))).expect("lane");
        assert_eq!(lane["projection"]["mode"]["kind"], row["mode"], "{row}");
        assert_eq!(lane["zoom"], row["zoom"], "{row}");
        assert_eq!(lane["projectionFrame"].is_null(), row["mode"].is_null(), "{row}");
    }
}

#[test]
fn framed_bounds_are_the_ones_a_preset_placed_the_eye_for() {
    let bounds = ([-2.0, -2.0, -2.0], [2.0, 2.0, 2.0]);
    let (lower, upper) = framed_bounds(&framing(bounds, preset_direction("front")));
    assert!((0..3).all(|axis| (lower[axis] + 2.0).abs() < 1e-9 && (upper[axis] - 2.0).abs() < 1e-9), "{lower:?} {upper:?}");
}
