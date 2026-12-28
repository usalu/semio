//! 🧪️ Framing puts the eye on the preset axis, outside the bounding sphere, looking at the centre.

use super::*;

#[test]
fn a_preset_frames_the_bounds_of_the_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("fixture");
    let number = |value: &serde_json::Value| value.as_f64().expect("a number");
    let corner = |at: usize| std::array::from_fn(|axis| number(&fixture["bounds"][at][axis]));
    let camera = framing((corner(0), corner(1)), preset_direction(fixture["preset"].as_str().expect("preset")));
    assert!(camera.iter().zip(fixture["camera"].as_array().expect("camera")).all(|(a, b)| (a - number(b)).abs() < 0.1), "{camera:?}");
    assert!(serde_json::from_str::<serde_json::Value>(&camera_json(&camera)).is_ok());
}
