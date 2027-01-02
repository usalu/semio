//! 🪟️ Fixture-backed candidate policy for future funded picker eviction.

fn first_unprotected(entries: &[usize], visible: &[usize], previous: &[usize], limit: usize) -> Option<usize> {
    if entries.len() <= limit { return None; }
    entries.iter().copied().find(|id| !visible.contains(id) && !previous.contains(id))
}

#[test]
fn visible_and_recent_windows_are_never_evicted() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let values = |name: &str| row[name].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as usize).collect::<Vec<_>>();
        let actual = first_unprotected(&values("entries"), &values("visible"), &values("previous"), row["limit"].as_u64().unwrap() as usize);
        assert_eq!(actual, row["victim"].as_u64().map(|value| value as usize), "{}", row["name"]);
    }
}

#[test]
fn retention_limit_matches_the_language_neutral_policy() {
    let schema: serde_json::Value = serde_json::from_str(include_str!("🧬️schema/🔣️.json")).unwrap();
    assert_eq!(super::RETAINED_PREVIEWS, schema["properties"]["maximumUnprotectedReady"]["const"].as_u64().unwrap() as usize);
}
