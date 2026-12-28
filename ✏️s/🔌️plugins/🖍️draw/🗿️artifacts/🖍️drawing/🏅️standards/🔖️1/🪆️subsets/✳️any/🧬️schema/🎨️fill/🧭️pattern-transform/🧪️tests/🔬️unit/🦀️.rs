//! 🧪️ Pattern transforms against the shared cases, which gl-matrix made.
use super::*;

fn numbers(value: &serde_json::Value) -> Vec<f64> {
    value.as_array().unwrap().iter().map(|entry| entry.as_f64().unwrap()).collect()
}

fn near(actual: &[f64], expected: &[f64], context: &str) {
    assert_eq!(actual.len(), expected.len(), "{context}");
    assert!(actual.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-9), "{context}: {actual:?} != {expected:?}");
}

#[test]
fn pattern_transforms_match_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["placements"].as_array().unwrap() {
        let field = |name: &str| row["placement"][name].as_f64().unwrap();
        let placement = PatternPlacement { x: field("x"), y: field("y"), angle: field("angle"), skew: field("skew"), scale_x: field("scaleX"), scale_y: field("scaleY") };
        let transform: [f64; 6] = numbers(&row["transform"]).try_into().unwrap();
        let context = row["placement"].to_string();
        near(&compose_pattern_transform(placement).unwrap(), &transform, &context);
        let read = decompose_pattern_transform(transform).unwrap();
        near(&[read.x, read.y, read.angle, read.skew, read.scale_x, read.scale_y], &[placement.x, placement.y, placement.angle, placement.skew, placement.scale_x, placement.scale_y], &context);
    }
    for row in fixture["refused"].as_array().unwrap() {
        assert_eq!(decompose_pattern_transform(numbers(row).try_into().unwrap()), None);
    }
    assert_eq!(compose_pattern_transform(PatternPlacement { x: 0.0, y: 0.0, angle: 0.0, skew: 90.0, scale_x: 1.0, scale_y: 1.0 }), None);
}
