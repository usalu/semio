//! 🔀️ Archive command identity keeps restore, merge and copy distinct.
use super::ArchiveLoadIntent;

#[test]
fn command_intent_matches_only_its_exact_recipient() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows {
        let intent = match row["intent"].as_str().unwrap() {
            "Restore" => ArchiveLoadIntent::Restore,
            "Merge" => ArchiveLoadIntent::Merge,
            "Copy" => ArchiveLoadIntent::Copy,
            _ => panic!("unknown archive intent"),
        };
        assert_eq!(intent == ArchiveLoadIntent::from_merge(row["merge"].as_bool().unwrap()), row["matches"].as_bool().unwrap());
    }
}

