//! 🧪️ Verifies full fixed scope charge through ramp, idle and measured overshoot.
use super::*;
use serde_json::json;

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
        let charge = Charge { memory: &policy, share: 4096., now };
        assert_eq!(charge.committed(&grant), case["committedMiB"].as_f64().unwrap(), "{}", case["case"]);
        assert_eq!(charge.unrealized(&grant, held), case["unrealizedMiB"].as_f64().unwrap(), "{}", case["case"]);
        assert!(idle(&policy, &grant, now).is_none());
    }
}
