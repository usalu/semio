//! 🧪️ Verifies full fixed scope charge through ramp, idle and measured overshoot.
use semio_framework_capacity_decision::{committed_megabytes, idle_report, unrealized_megabytes};
use serde_json::{json, Value};

#[test]
fn fixed_scope_never_discounted() {
    let cases: Value = serde_json::from_str(include_str!("fixed-scope.json")).unwrap();
    let policy = json!({"rampMilliseconds":60000,"rampLookaheadMilliseconds":2000,
        "settledAfterMilliseconds":120000,"retainedKeepBasisPoints":10000,"retainedKeepMegabytes":32,
        "idle":{"observedBasisPoints":3000,"afterMilliseconds":1000,"childlessAfterMilliseconds":200,
            "keepMegabytes":100,"keepBasisPoints":10000}});
    for case in cases.as_array().unwrap() {
        let now = 10000. + case["ageMs"].as_f64().unwrap();
        let held = case["observedMiB"].as_f64().unwrap();
        let grant = json!({"operation":"command","retainReservation":true,"rebuildScopeMode":"fixed-retained",
            "reservedMegabytes":768,"observedMegabytes":held,"admittedAtMs":10000,"lowSinceMs":10000});
        assert_eq!(committed_megabytes(&policy, 4096., &grant, now), case["committedMiB"].as_f64().unwrap(), "{}", case["case"]);
        assert_eq!(unrealized_megabytes(&policy, 4096., &grant, held, now), case["unrealizedMiB"].as_f64().unwrap(), "{}", case["case"]);
        assert!(idle_report(&json!({"memory":policy}), &grant, now as u64).is_none());
    }
}

#[test]
fn ramping_grant_is_charged_by_the_measured_curve() {
    let fixture: Value = serde_json::from_str(include_str!("curve-keep.json")).unwrap();
    let policy = fixture["memory"].clone();
    for case in fixture["cases"].as_array().unwrap() {
        let at = 10000. + case["ageMs"].as_f64().unwrap();
        let held = case["observed"].as_f64().unwrap();
        let mut grant = json!({"operation":"cargo","reservedMegabytes":case["reserved"],"observedMegabytes":held,
            "admittedAtMs":10000,"rampMilliseconds":case["rampMilliseconds"]});
        for (field, key) in [("curve", "curveMegabytes"), ("peak", "peakMegabytes"), ("observations", "observations"), ("rise", "riseMegabytes")] {
            if let Some(value) = case.get(field) {grant[key] = value.clone();}
        }
        assert_eq!(committed_megabytes(&policy, 4096., &grant, at), case["expected"].as_f64().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn a_reservation_that_never_became_resident_ages_out_of_the_ledger() {
    let fixture: Value = serde_json::from_str(include_str!("unobserved.json")).unwrap();
    let policy = fixture["memory"].clone();
    for case in fixture["cases"].as_array().unwrap() {
        let mut grant = json!({"operation":case["operation"],"retainReservation":true,"reservedMegabytes":case["reserved"],"observedMegabytes":case["observed"],"admittedAtMs":10000});
        if let Some(label) = case.get("label") { grant["label"] = label.clone(); }
        let at = 10000. + case["ageMs"].as_f64().unwrap();
        assert_eq!(committed_megabytes(&policy, 4096., &grant, at), case["committed"].as_f64().unwrap(), "{}", case["case"]);
    }
}
