//! 🧪️ What `setToolOption` stores follows the language-neutral fixture.

use super::*;

const FIXTURE: &str = include_str!("../🗂️fixtures/🔣️.json");

#[test]
fn the_stored_value_follows_the_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let text = |name: &str| case[name].as_str().expect("text");
        assert_eq!(stored(text("tool"), text("option"), text("value")).as_deref(), case["stored"].as_str(), "{case}");
    }
}
