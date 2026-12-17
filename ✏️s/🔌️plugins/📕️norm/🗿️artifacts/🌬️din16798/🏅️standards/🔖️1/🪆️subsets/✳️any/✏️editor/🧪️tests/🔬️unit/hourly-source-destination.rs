//! 🧪️ Selected-zone source destinations reject stale or unrelated action intent.
use semio_s_artifact_norm_din16798_editor::hourly_source_destination::{HourlySourceAction, HourlySourceDestination};
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

#[test]
fn hourly_source_destination_matches_neutral_law() {
    let law: serde_json::Value = serde_json::from_str(include_str!("hourly-source-destination.json")).unwrap();
    let document = Din16798Snapshot::default();
    let base = [law["revisionByte"].as_u64().unwrap() as u8; 32];
    for row in law["cases"].as_array().unwrap() {
        let current = [row["revisionByte"].as_u64().unwrap() as u8; 32];
        let action = HourlySourceAction { path: row["path"].as_str().unwrap().into(), base_revision: base };
        let result = HourlySourceDestination::admit(&action, &current, row["selected"].as_str().unwrap(), &document);
        assert_eq!(result.is_some(), row["accepted"].as_bool().unwrap(), "{}", row["name"]);
        if let Some(destination) = result {
            assert!(destination.matches(&current, row["selected"].as_str().unwrap(), &document));
            assert!(!destination.matches(&[8; 32], row["selected"].as_str().unwrap(), &document));
            assert!(!destination.matches(&current, "zone-other", &document));
        }
    }
}
