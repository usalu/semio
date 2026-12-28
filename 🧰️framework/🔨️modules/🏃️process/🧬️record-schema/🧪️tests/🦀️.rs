use super::validates;
use serde_json::{json, Value};

#[test]
fn observed_tree_scope_matches_schema_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let rule = json!({"type":"string","pattern":fixture["pattern"]});
    for row in fixture["cases"].as_array().unwrap() {
        assert_eq!(validates(&row["value"], &rule, &Value::Null), row["valid"].as_bool().unwrap());
    }
    assert!(!validates(&json!("anything"), &json!({"type":"string","pattern":"unknown"}), &Value::Null));
}
