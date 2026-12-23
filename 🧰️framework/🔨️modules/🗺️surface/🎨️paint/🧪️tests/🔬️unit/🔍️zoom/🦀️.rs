//! 🧪️ The shared zoom fixture against the Rust zoom tool.

use super::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🔍️zoom/🔣️.json")).unwrap()
}

fn numbers<const N: usize>(value: &Value) -> [f64; N] {
    std::array::from_fn(|index| value[index].as_f64().unwrap())
}

fn near(actual: [f64; 3], expected: [f64; 3], name: &Value) {
    assert!(actual.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-9), "{name}: {actual:?} != {expected:?}");
}

#[test]
fn pointer_gestures_match_the_shared_fixture() {
    let fixture = fixture();
    let viewport = numbers::<2>(&fixture["viewport"]);
    for row in fixture["gestures"].as_array().unwrap() {
        let mut tool = ZoomTool::default();
        tool.press(numbers(&row["press"]), row["alt"].as_bool().unwrap());
        for point in row["moves"].as_array().unwrap() {
            tool.drag_to(numbers(point));
        }
        let after = tool.release(numbers(&row["camera"]), viewport, numbers(&row["release"])).unwrap();
        near(after, numbers(&row["expected"]), &row["name"]);
        assert_eq!(tool.marquee(), None);
    }
}

#[test]
fn keys_match_the_shared_fixture() {
    let fixture = fixture();
    let viewport = numbers::<2>(&fixture["viewport"]);
    for row in fixture["keys"].as_array().unwrap() {
        let mut tool = ZoomTool::default();
        let mut camera: Camera = numbers(&row["camera"]);
        for step in row["steps"].as_array().unwrap() {
            let outcome = tool.key(camera, viewport, step["key"].as_str().unwrap(), step["shift"].as_bool().unwrap(), step["alt"].as_bool().unwrap(), step["locale"].as_str().unwrap());
            match (step["kind"].as_str().unwrap(), outcome) {
                ("ignored", ZoomKey::Ignored) => {}
                ("consumed", ZoomKey::Consumed(text)) => assert_eq!(text, step["text"].as_str().unwrap()),
                ("camera", ZoomKey::Camera(next, text)) => {
                    near(next, numbers(&step["cameraAfter"]), &row["name"]);
                    assert_eq!(text, step["text"].as_str().unwrap());
                    camera = next;
                }
                (kind, outcome) => panic!("{}: expected {kind}, got {outcome:?}", row["name"]),
            }
            assert_eq!(tool.marquee(), (!step["rect"].is_null()).then(|| numbers(&step["rect"])), "{}", row["name"]);
        }
    }
}
