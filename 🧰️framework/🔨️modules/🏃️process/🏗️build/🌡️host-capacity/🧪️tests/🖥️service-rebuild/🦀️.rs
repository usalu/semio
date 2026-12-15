//! 🔁️ The Rust decision admits the rebuild of a resident service ahead of a waiting top head, as the shared vectors say.
//! @see ./🧫️fixtures/🔣️.json
//! @see ./🟦️.ts
use semio_framework_capacity_decision::evaluate;
use serde_json::Value;

#[test]
fn a_service_rebuild_that_fits_is_admitted_ahead_of_a_waiting_top_head() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let mut policy = build["hostCapacity"].clone();
    let ledger = fixture["ledger"].as_array().unwrap().clone();
    for row in fixture["cases"].as_array().unwrap() {
        let waiters = row["waiters"].as_array().unwrap().clone();
        let found = evaluate(&policy, &fixture["host"], &ledger, &waiters, fixture["nowMs"].as_f64().unwrap(), &|| false).unwrap();
        for (id, verdict) in row["verdicts"].as_object().unwrap() {
            let decision = found["decisions"].as_array().unwrap().iter().find(|each| each["id"] == *id).unwrap();
            assert_eq!(decision["verdict"], *verdict, "{} {}", row["name"], id);
        }
    }
}
