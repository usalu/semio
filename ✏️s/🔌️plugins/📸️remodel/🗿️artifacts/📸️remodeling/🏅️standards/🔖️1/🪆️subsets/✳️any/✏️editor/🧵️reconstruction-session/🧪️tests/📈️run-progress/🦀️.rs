//! 🧪️ Run progress laws over the language-neutral cases (`🧫️fixtures/📈️run-progress.json`).

use super::*;

#[test]
fn percent_remaining_time_and_step_follow_the_shared_cases() {
    let table: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📈️run-progress.json")).expect("fixture");
    for case in table["percent"].as_array().expect("percent") {
        assert_eq!(overall_percent(case["stage"].as_u64().expect("stage") as u16, case["completed"].as_u64().expect("completed"), case["total"].as_u64()), case["percent"].as_u64().expect("percent"), "{case}");
    }
    for case in table["remaining"].as_array().expect("remaining") {
        assert_eq!(remaining_seconds(case["elapsed"].as_u64().expect("elapsed"), case["percent"].as_u64().expect("percent")), case["seconds"].as_u64(), "{case}");
    }
    let steps: Vec<u64> = (0..ReconstructionRunStage::ALL.len() as u16).map(|stage| run_step(stage) as u64).collect();
    assert_eq!(serde_json::json!(steps), table["steps"]);
}

#[test]
fn the_percent_never_falls_along_the_stages() {
    let mut held = 0;
    for stage in 0..ReconstructionRunStage::ALL.len() as u16 {
        for completed in 0..=10 {
            let percent = overall_percent(stage, completed, Some(10));
            assert!(percent >= held, "stage {stage} at {completed}");
            held = percent;
        }
    }
}
