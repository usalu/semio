//! 🧪️ Appearance scaling against the shared cases; the expected values are closed form.
use super::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

#[test]
fn factors() {
    for row in fixture()["matrices"].as_array().unwrap() {
        let matrix: [f64; 6] = serde_json::from_value(row["matrix"].clone()).unwrap();
        match (transform_factor(matrix), row["factor"].as_f64()) {
            (Some(actual), Some(expected)) => assert!((actual - expected).abs() < 1e-9, "{}", row["name"]),
            (actual, expected) => assert_eq!(actual, expected, "{}", row["name"]),
        }
        assert!((stored_factor(matrix, false) - row["keeping"].as_f64().unwrap()).abs() < 1e-9, "{}", row["name"]);
        assert_eq!(stored_factor(matrix, true), 1.0);
    }
    assert!(transform_factor([f64::NAN, 0.0, 0.0, 1.0, 0.0, 0.0]).is_none());
}

#[test]
fn strokes() {
    for row in fixture()["strokes"].as_array().unwrap() {
        let stroke: StrokeStyle = serde_json::from_value(row["stroke"].clone()).unwrap();
        let expected: Option<StrokeStyle> = serde_json::from_value(row["after"].clone()).unwrap();
        assert_eq!(scaled_stroke(&stroke, row["factor"].as_f64().unwrap()), expected, "{}", row["name"]);
    }
}

#[test]
fn effects() {
    for row in fixture()["effects"].as_array().unwrap() {
        let effects: DrawingCompositing = serde_json::from_value(row["effects"].clone()).unwrap();
        let expected: Option<DrawingCompositing> = serde_json::from_value(row["after"].clone()).unwrap();
        assert_eq!(scaled_compositing(&effects, row["factor"].as_f64().unwrap()), expected, "{}", row["name"]);
    }
}
