//! 🧿️ Companion tests of the host-capacity admission decision: the exclusive key vectors and the idle grant report.
//!
//! 🧭️ The decision library is exercised directly against the shared fixtures.
#![cfg(test)]

#[path = "../.."]
mod decision {
    use semio_framework_capacity_decision::{blockers, evaluate, idle_report, with_unmanaged};
    use serde_json::{json, Value};

    #[path = "🧪️tests/👁️observed-tree/🦀️.rs"]
    mod observed_tree_tests;

    #[path = "📏️decision/🧾️blockers/🧪️tests/🦀️.rs"]
    mod blockers_tests;

    #[path = "📏️decision/💳️charge/🧪️tests/🦀️.rs"]
    mod fixed_scope_charge_tests;

    #[path = "🧪️tests/🔑️exclusive-key/🦀️.rs"]
    mod exclusive_key_tests;

    #[path = "🧪️tests/💤️idle-grant/🦀️.rs"]
    mod idle_report_tests;

    #[path = "🧪️tests/🎰️run-slots/🦀️.rs"]
    mod run_slots_tests;

    #[path = "🧪️tests/🪨️unit-peak/🦀️.rs"]
    mod unit_peak_tests;
}

#[test]
fn admission_matches_shared_sqlite_reference() {
    use semio_framework_capacity_decision::{evaluate, Value};
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let mut pinned = fixture["policy"].clone();
    pinned["gates"]["cargo"]["megabytes"] = 32768.into();
    for group in ["cases", "corpus", "rampCases", "rampCorpus"] {
        let policy = if group.starts_with("ramp") { &pinned } else { &fixture["policy"] };
        for case in fixture[group].as_array().unwrap() {
            let actual = evaluate(
                policy, &case["host"], case["ledger"].as_array().unwrap(),
                case["queue"].as_array().unwrap(), case["nowMs"].as_f64().unwrap(), &|| false,
            ).unwrap();
            assert_eq!(actual, case["expect"], "{}", case["name"]);
        }
    }
}

#[test]
fn paid_graph_owner_borrows_no_unrealized_balance() {
    use semio_framework_capacity_decision::{evaluate, evaluate_paid_graph, Value};
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["paidGraphCases"].as_array().unwrap() {
        let (host, ledger, queue, now) = (&case["host"], case["ledger"].as_array().unwrap(), case["queue"].as_array().unwrap(), case["nowMs"].as_f64().unwrap());
        assert_eq!(evaluate_paid_graph(&fixture["policy"], host, ledger, queue, now, &|| false).unwrap(), case["expect"], "{}", case["name"]);
        assert_eq!(evaluate(&fixture["policy"], host, ledger, queue, now, &|| false).unwrap(), case["expectLoaned"], "{}", case["name"]);
    }
}
