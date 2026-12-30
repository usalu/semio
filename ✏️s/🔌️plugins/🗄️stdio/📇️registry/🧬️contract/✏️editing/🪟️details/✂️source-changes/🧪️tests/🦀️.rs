use super::*;

#[test]
fn change_ranges_rebuild_the_edited_source_and_stay_small() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let padding = " ".repeat(case["repeat"].as_u64().unwrap() as usize * 4);
        let (source, from, to) = (case["source"].as_str().unwrap(), case["from"].as_str().unwrap(), case["to"].as_str().unwrap());
        let source = format!("{padding}{source}");
        let start = source[..source.find(from).expect("the edited run")].chars().count();
        let mut changes = case["changes"].clone();
        changes[0]["offset"] = serde_json::json!(start);
        let changes = changes.to_string();
        assert!(changes.len() < 128, "{}", case["name"]);
        assert_eq!(snapshot_source_with_changes(&source, &changes), Some(source.replacen(from, to, 1)), "{}", case["name"]);
    }
    for refused in fixture["refused"].as_array().unwrap() {
        assert_eq!(snapshot_source_with_changes("[1]", refused.as_str().unwrap()), None, "{refused}");
    }
}
