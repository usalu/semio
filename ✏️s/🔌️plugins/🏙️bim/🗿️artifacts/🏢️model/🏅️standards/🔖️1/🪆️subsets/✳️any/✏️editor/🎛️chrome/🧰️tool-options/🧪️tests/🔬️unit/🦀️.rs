//! 🧪️ The type a tool draws with follows the language-neutral fixture.

use super::*;

const FIXTURE: &str = include_str!("../🗂️fixtures/🔣️.json");

fn pairs(value: &serde_json::Value) -> Vec<(String, String)> {
    value.as_array().expect("pairs").iter().map(|pair| (pair[0].as_str().expect("key").to_string(), pair[1].as_str().expect("value").to_string())).collect()
}

#[test]
fn the_type_in_use_follows_the_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture");
    let group = group_of("wall-arc").expect("wall group");
    for case in fixture["cases"].as_array().expect("cases") {
        let selected: Vec<String> = case["selected"].as_array().expect("selected").iter().map(|id| id.as_str().expect("id").to_string()).collect();
        let found = in_use(&pairs(&fixture["types"]), &pairs(&case["entries"]), group, &selected);
        assert_eq!(found.map(|(id, _)| id).as_deref(), case["inUse"].as_str(), "{}", case["why"]);
    }
}

#[test]
fn every_group_belongs_to_a_utility_of_the_table() {
    let grouped: Vec<&str> = semio_s_artifact_bim_model_kit::editor::bim::utilities::UTILITIES.iter().map(|row| row.id).filter(|id| group_of(id).is_some()).collect();
    assert_eq!(grouped.len(), 15);
}
