//! 🔨️ The Rust decision of a rebuild (`rebuild_carries`) equals the shared vectors the TypeScript test reads.
//! @see ./🔣️.json
//! @see ./🟦️.ts
use semio_framework_capacity_decision::rebuild_carries;
use serde_json::Value;

#[test]
fn a_serving_grant_is_carried_again_exactly_as_the_shared_vectors_say() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let mut policy = build["hostCapacity"].clone();
    let now = fixture["nowMs"].as_u64().unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let list = |name: &str| row[name].as_array().unwrap().clone();
        let carried = rebuild_carries(&policy, &row["host"], &row["grant"], &list("ledger"), &list("waiters"), now);
        assert_eq!(carried, row["carries"].as_bool().unwrap(), "{}", row["name"]);
    }
}
