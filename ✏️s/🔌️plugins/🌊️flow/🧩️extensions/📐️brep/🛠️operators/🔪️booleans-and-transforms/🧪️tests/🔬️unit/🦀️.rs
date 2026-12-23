use super::*;
use neural_engine::{Atom, Value};

fn input(value: f64) -> Dictionary {
    Dictionary::new().insert("count", Value::Dictionary(Dictionary::new().insert("value", Value::Atom(Atom::Decimal(value)))))
}

/// 🧪️ Every value of the language-agnostic `pattern-count` fixture is admitted unchanged or refused in both languages, never truncated.
#[test]
fn pattern_counts_are_admitted_or_refused_never_truncated() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/pattern-count/🔣️.json")).unwrap();
    let mut values: Vec<(f64, bool)> = fixture["cases"].as_array().unwrap().iter().map(|case| (case["value"].as_f64().unwrap(), case["admitted"].as_bool().unwrap())).collect();
    values.extend(fixture["nonFinite"].as_array().unwrap().iter().map(|text| (text.as_str().unwrap().parse::<f64>().unwrap(), false)));
    for (value, admitted) in values {
        match read_pattern_count(&input(value), "count") {
            Ok(count) => {
                assert!(admitted, "{value} must be refused, got {count}");
                assert_eq!(count as f64, value);
            }
            Err(error) => {
                assert!(!admitted, "{value} must be admitted, got {error}");
                for key in ["code", "en", "de"] {
                    assert!(error.to_string().contains(fixture["refusal"][key].as_str().unwrap()), "{error}");
                }
            }
        }
    }
}
