//! 🧪️ Verifies inherited nominal plan custody against the neutral matrix.
use super::*;

#[test]
fn carried_plan_requires_physical_authority() {
    let cases:Vec<Value>=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in cases {
        let mut row=json!({"id":"owned-1234","jobs":1,"cpu":2,"retainReservation":case["retained"],"reservedMegabytes":case["booked"]});
        if !case["issued"].is_null() { row["plan"]=case["issued"].clone(); }
        let carried=(!case["carried"].is_null()).then(||case["carried"].to_string());
        assert_eq!(resolve_plan(&row,carried.as_deref()).is_ok(),case["expected"]==true,"{}",case["name"]);
    }
}
