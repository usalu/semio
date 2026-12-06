//! 🧿️ Companion tests of the host-capacity admission decision: the exclusive key vectors and the idle grant report.
//!
//! 🧭️ The decision library is exercised directly against the shared fixtures.
#![cfg(test)]

#[path = "../.."]
mod decision {
    use semio_framework_capacity_decision::{evaluate, idle_report};
    use serde_json::{json, Value};

    #[path = "🧪️tests/🔑️exclusive-key/🦀️.rs"]
    mod exclusive_key_tests;

    #[path = "🧪️tests/💤️idle-grant/🦀️.rs"]
    mod idle_report_tests;
}

#[test]
fn admission_matches_shared_sqlite_reference() {
    use semio_framework_capacity_decision::{evaluate, Value};
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for group in ["cases", "corpus", "rampCases", "rampCorpus"] {
        for case in fixture[group].as_array().unwrap() {
            let actual = evaluate(
                &fixture["policy"], &case["host"], case["ledger"].as_array().unwrap(),
                case["queue"].as_array().unwrap(), case["nowMs"].as_f64().unwrap(), &|| false,
            ).unwrap();
            assert_eq!(actual, case["expect"], "{}", case["name"]);
        }
    }
}
