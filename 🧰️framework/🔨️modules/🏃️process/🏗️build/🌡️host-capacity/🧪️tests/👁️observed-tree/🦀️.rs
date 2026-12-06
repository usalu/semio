use super::{evaluate, with_unmanaged};
use serde_json::{json, Value};

#[test]
fn coherent_measurements_share_only_the_physical_footprint() {
    let neutral: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut policy = neutral["policy"].clone();
    for (field, amount) in [("floorBasisPoints",0),("floorMinimumMegabytes",1000),
        ("floorMaximumMegabytes",1000),("budgetBasisPoints",8000),
        ("interactiveReserveBasisPoints",0),("interactiveReserveMinimumMegabytes",0)] {
        policy["memory"][field] = json!(amount);
    }
    for case in fixture["cases"].as_array().unwrap() {
        let grants = (0..2).map(|index| {
            let change = if index == 0 { "same" } else { case["second"].as_str().unwrap() };
            let mut proof = fixture["owner"].clone();
            proof["megabytes"] = fixture["readings"][index].clone();
            proof["scope"] = fixture[if change == "scope" { "otherScope" } else { "scope" }].clone();
            if change == "birth" { proof["startMs"] = json!(5500); }
            if change == "boot" { proof["bootAtMs"] = json!(1500); }
            let kept = case.get("bookings").is_some();
            let mut grant = json!({
                "id":format!("held-{index}"),"operation":"command","jobs":1,"cpu":1,
                "reservedMegabytes":if kept { case["bookings"][index].clone() } else { json!(1000) },
                "retainReservation":kept, "admittedAtMs":10000,"observedMegabytes":proof["megabytes"],
                "pid":proof["pid"],"startMs":proof["startMs"],"bootAtMs":proof["bootAtMs"]
            });
            if change != "unknown" { grant["observedTree"] = proof; }
            grant
        }).collect::<Vec<_>>();
        let host = with_unmanaged(&fixture["host"], &grants);
        let result = evaluate(&policy, &host, &grants, &[], 100000., &||false).unwrap();
        assert_eq!(host["unmanagedMegabytes"].as_f64(), case["unmanaged"].as_f64(), "{}", case["name"]);
        for (field, expected) in [("headroomMegabytes","headroom"),("reachableMegabytes","drained"),("unrealizedMegabytes","unrealized")] {
            assert_eq!(result[field].as_f64(), case[expected].as_f64(), "{} {field}", case["name"]);
        }
    }
}
