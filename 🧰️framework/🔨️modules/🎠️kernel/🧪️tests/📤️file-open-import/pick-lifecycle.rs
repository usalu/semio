//! 🧪️ The shared pick lifecycle fixture rejects late and retired transfers.
use super::PickLifecycle;
#[test]
fn lifecycle_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📤️file-open-import/pick-lifecycle.json")).unwrap();
    let mut lifecycle = PickLifecycle::default();
    for case in fixture["cases"].as_array().unwrap() {
        assert_eq!(lifecycle.apply(case["event"].as_str().unwrap(), case["sequence"].as_str().unwrap()), case["accepted"].as_bool().unwrap(), "{case}");
    }
}
