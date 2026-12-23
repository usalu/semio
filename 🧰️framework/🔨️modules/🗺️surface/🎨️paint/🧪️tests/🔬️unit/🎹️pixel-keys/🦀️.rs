//! 🧪️ The shared keyboard fixture against the Rust pixel-key functions.

use super::*;

fn keyboard_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/⌨️keyboard/🔣️.json")).unwrap()
}

fn pair(value: &serde_json::Value) -> (u32, u32) {
    (value[0].as_u64().unwrap() as u32, value[1].as_u64().unwrap() as u32)
}

fn cursor_of(value: &serde_json::Value) -> PixelCursor {
    let (x, y) = pair(value);
    PixelCursor { x, y }
}

fn extent_of(value: &serde_json::Value) -> PixelExtent {
    let (width, height) = pair(value);
    PixelExtent { width, height }
}

/// ⌨️ The pure keyboard functions answer the shared fixture exactly as `Paint2dHost/✍️editing/⌨️keyboard` does.
#[test]
fn keyboard_functions_match_the_shared_fixture() {
    let fixture = keyboard_fixture();
    for case in fixture["cursorSteps"].as_array().unwrap() {
        let moved = step_keyboard_cursor(cursor_of(&case["cursor"]), case["key"].as_str().unwrap(), extent_of(&case["extent"]), case["stride"].as_u64().unwrap() as u32);
        assert_eq!(moved, (!case["expected"].is_null()).then(|| cursor_of(&case["expected"])), "{case}");
    }
    for case in fixture["marquees"].as_array().unwrap() {
        let marquee = keyboard_marquee(cursor_of(&case["anchor"]), cursor_of(&case["cursor"]));
        let expected: Vec<u32> = case["expected"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
        assert_eq!([marquee.x, marquee.y, marquee.width, marquee.height], expected.as_slice(), "{case}");
    }
    for case in fixture["announcements"].as_array().unwrap() {
        assert_eq!(cursor_announcement(case["locale"].as_str().unwrap(), cursor_of(&case["cursor"]), extent_of(&case["extent"])), case["expected"].as_str().unwrap());
    }
    for case in fixture["cameras"].as_array().unwrap() {
        let camera: [f64; 3] = serde_json::from_value(case["camera"].clone()).unwrap();
        let expected: Option<[f64; 3]> = serde_json::from_value(case["expected"].clone()).unwrap();
        assert_eq!(keyboard_camera_step(camera, case["key"].as_str().unwrap(), case["stride"].as_f64().unwrap()), expected, "{case}");
    }
    for case in fixture["limits"].as_array().unwrap() {
        let state = match stroke_limit_state(case["count"].as_u64().unwrap() as usize) {
            StrokeLimit::Ok => "ok",
            StrokeLimit::Warn => "warn",
            StrokeLimit::Full => "full",
        };
        assert_eq!(state, case["expected"].as_str().unwrap(), "{case}");
    }
    for case in fixture["rollover"].as_array().unwrap() {
        let points: Vec<[f64; 2]> = (0..case["points"].as_u64().unwrap()).map(|index| [index as f64, 0.0]).collect();
        let rolled = rollover_stroke(&points, case["sent"].as_u64().unwrap() as usize, case["cap"].as_u64().unwrap() as usize);
        if case["expected"].is_null() && case.get("expectedBatch").is_none() {
            assert!(rolled.is_none());
            continue;
        }
        let rolled = rolled.unwrap();
        let xs = |points: &[[f64; 2]]| points.iter().map(|point| point[0]).collect::<Vec<_>>();
        assert_eq!(xs(&rolled.batch), serde_json::from_value::<Vec<f64>>(case["expectedBatch"].clone()).unwrap());
        assert_eq!(xs(&rolled.points), serde_json::from_value::<Vec<f64>>(case["expectedKept"].clone()).unwrap());
        assert_eq!(rolled.sent as u64, case["expectedSent"].as_u64().unwrap());
    }
    assert_eq!(keyboard_stamp_path(PixelCursor { x: 5, y: 4 }), [[5.5, 4.5], [5.5, 4.5]]);
}
