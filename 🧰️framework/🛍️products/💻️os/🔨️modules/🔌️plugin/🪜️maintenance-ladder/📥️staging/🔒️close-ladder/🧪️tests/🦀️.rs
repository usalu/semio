/// 🧪️ The close ladder's rung priority follows the alias-release orders of its JSON law.
#[test]
fn a_rung_holding_a_cancellation_alias_drains_before_the_rung_blocked_on_it() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("close rung order law");
    let source = include_str!("../🦀️.rs");
    let priority = source.split("pub fn close_rung(&self) -> CloseRung {").nth(1).and_then(|rest| rest.split("\n    }\n").next()).expect("close_rung body");
    let position = |rung: &str| priority.find(&format!("return {rung};")).unwrap_or_else(|| panic!("{rung} has no priority line"));
    for order in law["orders"].as_array().expect("orders") {
        let (first, then) = (order["first"].as_str().unwrap(), order["then"].as_str().unwrap());
        assert!(position(first) < position(then), "{first} must drain before {then}: {}", order["reason"]);
    }
}
