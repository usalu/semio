use super::*;
use serde_json::json;

const FIXTURE: &str = include_str!("🔣️.json");
const BIRTH: &str = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌱️birth";

fn oracle() -> Value {
    let mut at = std::env::current_dir().unwrap();
    while !at.join(BIRTH).exists() { assert!(at.pop(), "workspace root not found"); }
    let base = at.join(BIRTH);
    let output = std::process::Command::new("python3").args(["-I", &base.join("🧪️tests/🐍️.py").to_string_lossy(), &base.join("🧪️tests/🔣️.json").to_string_lossy()]).output().expect("python3 is required by the independent oracle");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn unborn_reservations_equal_the_authored_ids_and_the_sqlite_oracle() {
    let (fixture, answers): (Value, Value) = (serde_json::from_str(FIXTURE).unwrap(), oracle());
    for row in fixture["cases"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let ids = unborn_reservations(&row["request"]).unwrap();
        assert_eq!(json!(ids), row["ids"], "{id}");
        assert_eq!(json!(ids), answers[id], "{id}");
    }
    let mut request = fixture["cases"][0]["request"].clone();
    request["childPresent"] = json!("no");
    assert_eq!(unborn_reservations(&request).unwrap_err(), "Closed unborn reservation evidence required");
}

#[test]
fn the_birth_order_follows_exactly_one_of_the_protocol_paths() {
    let mut state = birth();
    for stage in ["accepted", "parent-reader", "journal-loan", "parent-reserved", "child-owned"] { state = next(&state, stage).unwrap(); }
    assert_eq!(state.accepted, 5);
    assert!(next(&state, "complete").is_err());
    assert!(next(&state, "parent-reader").is_err());
    let retained = next(&state, "child-retained").unwrap();
    assert_eq!(next(&retained, "complete").unwrap().accepted, 7);
    let retired = next(&next(&state, "child-retired").unwrap(), "parent-retired").unwrap();
    assert_eq!(next(&retired, "complete").unwrap().stage.as_deref(), Some("complete"));
    assert!(next(&birth(), "parent-reader").is_err());
    assert!(next(&next(&retired, "complete").unwrap(), "accepted").is_err());
}

#[test]
fn cleanup_decisions_are_closed_pure_obligations() {
    let unborn = |known, entered, joined, phase| json!({"version": 1, "known": known, "entered": entered, "ordinaryJoined": joined, "phase": phase});
    assert!(unborn_cleanup(&unborn(true, false, true, "cleanup")).unwrap());
    for refused in [unborn(false, false, true, "cleanup"), unborn(true, true, true, "cleanup"), unborn(true, false, false, "cleanup"), unborn(true, false, true, "body")] { assert!(!unborn_cleanup(&refused).unwrap()); }
    assert!(unborn_cleanup(&json!({"version": 1, "known": true})).is_err());
    let entered = |physical, claim| json!({"version": 1, "known": true, "entered": true, "ordinaryJoined": true, "failed": true, "physicalRetired": physical, "phase": "cleanup", "claimRetired": claim});
    assert!(entered_cleanup(&entered(true, true)).unwrap());
    assert!(!entered_cleanup(&entered(true, false)).unwrap() && !entered_cleanup(&entered(false, true)).unwrap());
    assert!(entered_cleanup(&json!({"version": 2})).is_err());
}

#[test]
fn the_funded_charge_is_backing_plus_accepted_metadata() {
    assert_eq!(funded_child_charge(&json!({"version": 1, "maximumPhysicalBytes": 1000, "metadataBytes": 65536})).unwrap(), 66536);
    for bad in [json!({"version": 1, "maximumPhysicalBytes": 0, "metadataBytes": 65536}), json!({"version": 1, "maximumPhysicalBytes": 1, "metadataBytes": 65535}), json!({"version": 1, "maximumPhysicalBytes": 1, "metadataBytes": 67108865}), json!({"version": 1, "maximumPhysicalBytes": 1, "metadataBytes": 65536, "total": 1}), json!({"version": 1, "maximumPhysicalBytes": 9_007_199_254_740_991u64, "metadataBytes": 65536})] { assert!(funded_child_charge(&bad).is_err(), "{bad}"); }
}
