//! 🧮️ Lifetime guest memory warnings follow the authored boundary and once-only law.
use super::guest_memory_pressure_warning;

#[test]
fn memory_warning_matches_the_portable_threshold_and_witness_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    assert_eq!(fixture["version"], 1);
    for row in fixture["cases"].as_array().unwrap() {
        let number = |name: &str| usize::try_from(row[name].as_u64().unwrap()).unwrap();
        let actual = guest_memory_pressure_warning(
            number("bytes"), number("witnessed"), number("ceiling"),
            row["reported"].as_bool().unwrap(), number("percent"),
            number("grant"), number("threshold"),
        );
        assert_eq!(actual.as_deref(), row["expected"].as_str(), "{}", row["id"].as_str().unwrap());
    }
}
