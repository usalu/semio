//! 🧪️ Factors, display text, typed values and the round trip rule against the shared cases.

use super::*;
use serde_json::Value;

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap()
}

fn near(actual: f64, expected: f64) {
    assert!((actual - expected).abs() <= 1e-6, "{actual} != {expected}");
}

#[test]
fn units_match_the_shared_cases() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let factors = fixture["factors"].as_array().unwrap();
    assert_eq!(factors.len(), UNITS.len());
    for (row, (name, factor)) in factors.iter().zip(UNITS) {
        assert_eq!(text(&row["unit"]), name);
        near(factor, number(&row["factor"]));
    }
    for row in fixture["formats"].as_array().unwrap() {
        assert_eq!(format_length(number(&row["pixels"]), text(&row["unit"]), text(&row["locale"])).as_deref(), Some(text(&row["text"])), "{row}");
    }
    for row in fixture["unshown"].as_array().unwrap() {
        assert_eq!(format_length(number(&row["pixels"]), text(&row["unit"]), "en"), None);
    }
    for row in fixture["parses"].as_array().unwrap() {
        match (evaluate(text(&row["text"]), number(&row["current"]), row["unit"].as_str()), row["value"].as_f64()) {
            (Some(actual), Some(expected)) => near(actual, expected),
            (actual, expected) => assert_eq!(actual, expected, "{row}"),
        }
    }
    for row in fixture["commits"].as_array().unwrap() {
        near(commit_length(text(&row["text"]), number(&row["current"]), text(&row["unit"]), text(&row["locale"])).unwrap(), number(&row["value"]));
    }
    for (name, _) in UNITS {
        for locale in ["en", "de"] {
            let shown = format_length(123.456789, name, locale).unwrap();
            assert_eq!(commit_length(&shown, 123.456789, name, locale), Some(123.456789));
            assert_eq!(format_length(evaluate(&shown, 0.0, Some(name)).unwrap(), name, locale), Some(shown));
        }
    }
}
