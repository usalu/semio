//! ⚖️ Contribution invalidation preserves partial progress across admitted turns.
use super::*;

#[test]
fn contribution_invalidation_retains_progress_across_waits() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🔣️invalidation.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut state = ContributionInvalidation::default();
        for step in row["steps"].as_array().unwrap() {
            match step["result"].as_str().unwrap() {
                "changed" => state.settle(true),
                "unchanged" => state.settle(false),
                "wait" => {},
                _ => panic!("unknown fixture step"),
            }
        }
        assert_eq!(u64::from(state.cursor), row["cursor"].as_u64().unwrap());
        assert_eq!(state.changed, row["changed"].as_bool().unwrap());
    }
}
