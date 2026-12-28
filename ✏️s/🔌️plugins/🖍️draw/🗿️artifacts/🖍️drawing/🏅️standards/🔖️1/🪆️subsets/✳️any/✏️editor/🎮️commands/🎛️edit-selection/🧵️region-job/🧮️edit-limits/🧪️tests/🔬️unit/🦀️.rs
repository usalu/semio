//! 🧪️ The edit limits against the shared cases.
use super::*;

#[test]
fn every_case_matches() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let lengths = row["runs"].as_array().unwrap().iter().flat_map(|run| std::iter::repeat_n(run["length"].as_u64().unwrap() as usize, run["times"].as_u64().unwrap() as usize));
        assert_eq!(fits(lengths), row["fits"].as_bool().unwrap(), "{}", row["name"]);
    }
}
