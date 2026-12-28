//! 🧪️ Similarity parts against the shared cases.
use super::*;
use serde_json::Value;

#[test]
fn parts_match_the_shared_cases() {
    let cases: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let parts = similarity_parts(serde_json::from_value(row["matrix"].clone()).unwrap());
        assert_eq!(parts.is_none(), row["parts"].is_null(), "{}", row["name"]);
        let Some(parts) = parts else { continue };
        let expected = &row["parts"];
        let offset: [f64; 2] = serde_json::from_value(expected["offset"].clone()).unwrap();
        assert!((parts.scale - expected["scale"].as_f64().unwrap()).abs() < 1e-9 && (parts.angle - expected["angle"].as_f64().unwrap()).abs() < 1e-9 && parts.offset == offset, "{}: {parts:?}", row["name"]);
    }
}
