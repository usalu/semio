//! 🧪️ Pick depth, click-through and stepping against the shared cases.
use super::*;

#[test]
fn picks_match_shared_cases() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/🧮️geometry/🪆️pick-depth/🔣️.json")).unwrap();
    let names = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect::<Vec<_>>();
    for row in cases["picked"].as_array().unwrap() {
        let chain = names(&row["chain"]);
        let chain = chain.iter().map(String::as_str).collect::<Vec<_>>();
        assert_eq!(picked(&chain, row["context"].as_str(), row["deep"].as_bool().unwrap()), row["id"].as_str(), "{row}");
    }
    for row in cases["below"].as_array().unwrap() {
        let candidates = names(&row["candidates"]);
        let candidates = candidates.iter().map(String::as_str).collect::<Vec<_>>();
        assert_eq!(below(&candidates, row["current"].as_str()), row["id"].as_str(), "{row}");
    }
    for row in cases["step"].as_array().unwrap() {
        let siblings = names(&row["siblings"]);
        let siblings = siblings.iter().map(String::as_str).collect::<Vec<_>>();
        assert_eq!(step(&siblings, row["current"].as_str(), row["backwards"].as_bool().unwrap()), row["id"].as_str(), "{row}");
    }
}
