//! 📋 Reads the exposure decisions from the two documents available to the Cargo build.
use super::missing;
use serde_json::Value;
use std::collections::BTreeSet;

pub(super) fn missing_in_documents(catalogue: &Value, policy: &Value) -> Vec<String> {
    let mut covered = BTreeSet::new();
    for group in ["tools", "excluded"] {
        for row in policy[group].as_array().expect("MCP coverage rows") {
            covered.insert((row["operation"].as_str().expect("MCP operation"), row["subcommand"].as_str().unwrap_or("")));
        }
    }
    if policy["fleet"].is_object() { covered.insert(("fleet", "run")); }
    let operations = catalogue["operations"].as_array().expect("catalogue operations").iter().map(|row| {
        let children = row["subcommands"].as_array().into_iter().flatten().map(|child| child["name"].as_str().expect("catalogue subcommand"));
        (row["name"].as_str().expect("catalogue operation"), children)
    });
    missing(operations, &covered)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coverage_matches_the_neutral_release_cases() {
        let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/build-coverage.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            assert_eq!(serde_json::json!(missing_in_documents(&fixture["catalogue"], &case["policy"])), case["missing"]);
        }
    }
}
