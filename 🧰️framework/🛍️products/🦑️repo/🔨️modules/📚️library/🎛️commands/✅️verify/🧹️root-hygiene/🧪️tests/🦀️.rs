//! 🧫️ Shared root-hygiene cases and localized native command results.

use super::{report, Policy, POLICY};
use serde::Deserialize;

#[derive(Deserialize)]
struct Vectors {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    entries: Vec<String>,
    breaches: Vec<String>,
}

#[test]
fn matches_the_shared_root_hygiene_vectors() {
    let vectors: Vectors = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let policy = Policy::parse(POLICY).unwrap();
    for row in vectors.cases {
        assert_eq!(policy.breaches(&row.entries), row.breaches, "{}", row.name);
    }
}

#[test]
fn normalizes_names_and_rejects_malformed_policy() {
    let policy = Policy::parse(r#"{"version":1,"allowed":["Café"],"machineState":[],"machineStatePatterns":[]}"#).unwrap();
    assert!(policy.breaches(&["Cafe\u{301}".into()]).is_empty());
    assert!(Policy::parse(r#"{"version":1,"allowed":[],"machineState":[],"machineStatePatterns":["["]}"#).is_err());
}

#[test]
fn reports_clean_and_unexpected_entries_in_the_selected_language() {
    let clean = report(&[], "en");
    let breach = report(&["stray".into()], "de");

    assert_eq!(clean.unwrap(), "[verify root-hygiene] 0 root entries, all allowed");
    let lines = breach.unwrap_err();
    assert_eq!(lines[0], "[verify root-hygiene] Unerwarteter Eintrag an der Repository-Wurzel: stray");
    assert!(lines[1].contains("1 unerwartete(r)"));
}
