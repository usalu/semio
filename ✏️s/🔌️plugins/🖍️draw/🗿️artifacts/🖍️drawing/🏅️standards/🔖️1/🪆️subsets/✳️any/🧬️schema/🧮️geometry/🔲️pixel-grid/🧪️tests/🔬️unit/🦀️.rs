//! 🧪️ Pixel grid and pixel preview against the shared cases.
use super::*;

#[test]
fn grid_lines_and_preview_frames_match_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    let numbers = |value: &serde_json::Value| value.as_array().unwrap().iter().map(number).collect::<Vec<_>>();
    for row in fixture["lines"].as_array().unwrap() {
        assert_eq!(pixel_grid_lines(number(&row["low"]), number(&row["high"]), number(&row["zoom"])), numbers(&row["lines"]), "{row}");
    }
    for row in fixture["frames"].as_array().unwrap() {
        let area = std::array::from_fn(|at| number(&row["box"][at]));
        let frame = pixel_preview_frame(area, number(&row["maximum"]));
        assert_eq!(frame.map(|frame| frame.to_vec()), row["frame"].as_array().map(|_| numbers(&row["frame"])), "{row}");
    }
}
