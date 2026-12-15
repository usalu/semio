//! 🧯️ The Rust settling of a graph decision against the paid decision equals the shared vectors the TypeScript test reads.
//! @see ./🧫️cases.json
//! @see ./🟦️.ts
use semio_framework_capacity_decision::settle_graph_plan_decision;
use serde_json::{json, Value};

#[test]
fn settling_a_graph_decision_equals_the_shared_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️cases.json")).unwrap();
    for row in fixture["settle"].as_array().unwrap() {
        let found = row["found"].clone();
        let paid = if row["paid"].is_null() { None } else { Some(row["paid"].clone()) };
        let settled = settle_graph_plan_decision(&found, paid.as_ref());
        let taken = if row["expect"] == json!("paid") { paid.as_ref().unwrap() } else { &found };
        assert_eq!(settled, taken, "{}", row["name"]);
    }
}
