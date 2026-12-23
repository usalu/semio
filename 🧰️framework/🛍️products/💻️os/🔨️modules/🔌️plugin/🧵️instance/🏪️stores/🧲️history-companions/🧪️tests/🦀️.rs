//! 🧪️ The shared history-companion cases against a one-field config.
use super::HistoryCompanions;
use serde_json::Value;

#[test]
fn shared_cases_follow_undo_and_redo() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("the fixture parses");
    for case in fixture["cases"].as_array().expect("cases") {
        let mut ledger = HistoryCompanions::<String>::default();
        let mut selection = fixture["initial"]["selection"].as_str().expect("initial").to_string();
        for step in case["steps"].as_array().expect("steps") {
            if let Some(edit) = step["record"].as_str() {
                let value = step["value"].as_str().expect("value").to_string();
                ledger.record(edit, vec![value.clone()], |_| Ok(vec![selection.clone()])).expect("records");
                selection = value;
            } else if let Some(value) = step["set"].as_str() {
                selection = value.to_string();
            } else {
                let applied: Vec<&str> = step["applied"].as_array().expect("applied").iter().filter_map(Value::as_str).collect();
                while let Some(writes) = ledger.next(|id| applied.contains(&id), |_| Ok(vec![selection.clone()])).expect("reconciles") {
                    selection = writes.into_iter().last().expect("a write");
                }
                assert_eq!(Some(selection.as_str()), step["expect"].as_str(), "{}", case["name"]);
            }
        }
    }
}
