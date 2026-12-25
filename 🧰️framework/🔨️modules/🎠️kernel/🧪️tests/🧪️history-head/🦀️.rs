//! 🧪️ The history head is the newest applied edit, whatever order its rows arrive in.
use super::history_head_edit_id;

#[test]
fn the_head_is_the_newest_applied_edit() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let rows = case["rows"].as_array().unwrap().iter().map(|row| (row["seq"].as_u64().unwrap(), row["editId"].as_str(), row["applied"] == true));
        assert_eq!(history_head_edit_id(rows), case["head"].as_str().unwrap(), "{}", case["name"]);
    }
}
