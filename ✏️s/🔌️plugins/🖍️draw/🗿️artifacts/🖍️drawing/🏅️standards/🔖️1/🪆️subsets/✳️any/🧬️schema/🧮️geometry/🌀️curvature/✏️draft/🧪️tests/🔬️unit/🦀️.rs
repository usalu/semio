//! 🧪️ Draft editing against the shared cases.
use super::*;
use serde_json::Value;

fn point(value: &Value) -> [f64; 2] {
    serde_json::from_value(value.clone()).unwrap()
}

#[test]
fn drafts_match_the_shared_cases() {
    let cases: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let mut draft = CurvatureDraftState::default();
        let mut closed = false;
        for event in row["events"].as_array().unwrap() {
            if !event["press"].is_null() {
                draft.press(point(&event["press"]), 4.0, event["corner"].as_bool().unwrap());
            } else if !event["drag"].is_null() {
                draft.drag(point(&event["drag"]), 4.0);
            } else if !event["release"].is_null() {
                closed = draft.release();
            } else {
                draft.remove_last();
            }
        }
        let points: Vec<CurvaturePoint> = row["points"].as_array().unwrap().iter().map(|entry| CurvaturePoint { point: point(&entry["point"]), corner: entry["corner"].as_bool().unwrap() }).collect();
        assert_eq!(draft.points, points, "{}", row["name"]);
        assert_eq!(closed, row["closed"].as_bool().unwrap(), "{}", row["name"]);
    }
}
