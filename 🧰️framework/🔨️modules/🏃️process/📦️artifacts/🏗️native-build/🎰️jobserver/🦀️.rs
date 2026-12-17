//! 🛑 Positive Cargo job ceilings shared by local jobserver producers.

/// 🔢 Reads the positive safe-integer job limit from the application environment.
pub fn local_cargo_limit(configured: &str) -> Option<u64> {
    configured.parse::<u64>().ok().filter(|jobs| (1..=9_007_199_254_740_991).contains(jobs))
}

#[cfg(test)]
#[test]
fn the_native_ceiling_matches_the_managed_jobserver() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔢️local-limit/📋️cases.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let admitted = row["admitted"].as_u64().unwrap();
        let limit = row["configured"].as_str().and_then(local_cargo_limit);
        assert_eq!(limit.map_or(admitted, |limit| admitted.min(limit)), row["tokens"].as_u64().unwrap(), "{row}");
    }
}
