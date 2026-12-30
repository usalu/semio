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

#[test]
fn hourly_source_destination_resolves_only_one_exact_zone() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/hourly-source-reader.json")).unwrap();
    let revision = [7; 32];
    for row in law["cases"].as_array().unwrap() {
        let mut document = Din16798Snapshot::default();
        let template = document.zones[0].clone();
        document.zones = row["ids"].as_array().unwrap().iter().map(|id| {
            let mut zone = template.clone();
            zone.id = id.as_str().unwrap().into();
            zone
        }).collect();
        let selected = row["zone"].as_str().unwrap();
        let action = HourlySourceAction { path: format!("zones[id={selected}].hourlyComfort"), base_revision: revision };
        let admitted = HourlySourceDestination::admit(&action, &revision, selected, &document);
        let actual = admitted.as_ref().and_then(|destination| document.zones.iter().position(|zone| destination.path() == format!("zones[id={}].hourlyComfort", zone.id)));
        assert_eq!(actual, row["expected"].as_u64().map(|value| value as usize), "{}", row["name"]);
    }
}
