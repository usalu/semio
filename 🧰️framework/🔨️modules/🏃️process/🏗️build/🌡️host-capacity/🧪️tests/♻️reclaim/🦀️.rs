//! ♻️ The Rust ledger gives a grant back exactly when the TypeScript ledger and the hand-computed fixture say: a dead holder, or an orphaned grant that holds next to nothing.
//! @see ./🔣️.json
//! @see ./🟦️.ts
use semio_framework_capacity_decision::reclaim;
use serde_json::{json, Value};

const NOW: u64 = 1_000_000_000;

#[test]
fn only_dead_holders_and_orphaned_empty_grants_are_reclaimed() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let build: Value = serde_json::from_str(include_str!("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
    let policy = build["hostCapacity"].clone();
    for row in fixture["cases"].as_array().unwrap() {
        let mut grant = json!({"id": "reclaimxxxxxx", "operation": row.get("operation").unwrap_or(&json!("run")), "jobs": 1, "cpu": 1, "reservedMegabytes": fixture["reservedMegabytes"],
            "admittedAtMs": NOW - 3_600_000, "observedMegabytes": row["observedMegabytes"], "pid": 10, "startMs": 1, "bootAtMs": 0});
        if let Some(age) = row["lowAgeMilliseconds"].as_u64() { grant["lowSinceMs"] = json!(NOW - age); }
        if let Some(age) = row["childlessAgeMilliseconds"].as_u64() { grant["childlessSinceMs"] = json!(NOW - age); }
        if row["retainReservation"] == true { grant["retainReservation"] = json!(true); }
        if let Some(age) = row["lentAgeMilliseconds"].as_u64() { grant["lentSinceMs"] = json!(NOW - age); }
        let got = reclaim(&policy, &grant, NOW, row["alive"].as_bool().unwrap());
        assert_eq!(got.map_or(Value::Null, |why| json!(why)), row["expected"], "{}", row["name"]);
    }
}
