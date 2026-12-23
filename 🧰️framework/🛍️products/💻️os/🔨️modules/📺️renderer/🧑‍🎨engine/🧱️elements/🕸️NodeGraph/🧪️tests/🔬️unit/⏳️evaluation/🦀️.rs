//! ⏳️ The native reading of an evaluation against the cases the React bar reads.

use super::*;

#[test]
fn evaluation_matches_the_shared_cases() {
    let fixture: Value = serde_json::from_str(include_str!("../../../⏳️evaluation/🧫️fixtures/🔣️.json")).expect("shared evaluation fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let found = graph_evaluation(Some(&case["capabilities"].to_string()), Some(&case["status"].to_string()));
        let Some(found) = found else {
            assert!(case["expected"].is_null(), "{}", case["name"]);
            continue;
        };
        let phase = match found.phase {
            GraphEvaluationPhase::Running => "running",
            GraphEvaluationPhase::Cancelled => "cancelled",
            GraphEvaluationPhase::Idle => "idle",
        };
        assert_eq!(serde_json::json!({ "phase": phase, "done": found.done, "total": found.total }), case["expected"], "{}", case["name"]);
        assert_eq!(found.action(), case["action"].as_str(), "{}", case["name"]);
    }
}
