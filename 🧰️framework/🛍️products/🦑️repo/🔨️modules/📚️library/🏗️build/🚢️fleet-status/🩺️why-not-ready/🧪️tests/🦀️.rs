//! 🧪️ The native reader and renderer use the shared oracle vectors.

use super::{blocker, report, select_origin};
use serde_json::Value;

#[test]
fn bilingual_blockers_match_the_python_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("../🧪️cases.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let evidence = &row["evidence"];
        let actual = blocker(evidence["origin"].as_str().unwrap(), evidence["nowMs"].as_u64().unwrap(), evidence);
        assert_eq!(actual.kind, row["expected"]["kind"], "{}", row["name"]);
        assert_eq!(actual.en, row["expected"]["en"], "{}", row["name"]);
        assert_eq!(actual.de, row["expected"]["de"], "{}", row["name"]);
    }
}

#[test]
fn a_unique_short_origin_matches_without_changing_exact_names() {
    let names = ["g1-m01".to_owned(), "g1-m03".to_owned(), "g2-m01".to_owned()];
    assert_eq!(select_origin("g1-m01", &names), Some("g1-m01"));
    assert_eq!(select_origin("M03", &names), Some("g1-m03"));
    assert_eq!(select_origin("m01", &names), None);
}

#[test]
fn a_blocked_report_retains_the_machine_facing_shape() {
    let fixture: Value = serde_json::from_str(include_str!("../🧪️cases.json")).unwrap();
    let worker = blocker("g1-m03", 1, &serde_json::json!({"credential": true}));
    assert_eq!(report(&[worker], None), fixture["reports"]["blocked"]);
    assert_eq!(report(&[], Some("unknown-worker")), fixture["reports"]["unknown"]);
}
