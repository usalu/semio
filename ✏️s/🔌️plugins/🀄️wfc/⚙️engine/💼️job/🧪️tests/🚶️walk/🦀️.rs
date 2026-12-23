use std::collections::BTreeMap;

use serde_json::Value;

use super::*;

#[test]
fn a_headless_solve_under_a_whole_grant_crosses_the_host_only_for_its_commit() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🚶️walk/🔣️.json")).unwrap();
    let mut job = bench::job(&fixture["problem"], fixture["seed"].as_u64().unwrap()).with_terminal_publications();
    let fuel = fixture["fuel"].as_u64().unwrap();
    let mut driver = TestJobDriver::with_work_stock(job.operation.operation, job.operation.generation, fuel);
    let mut walk = BTreeMap::<String, usize>::new();
    let crossings = (1..1_000_000usize).find(|_| {
        let outcome = run_step(&mut job, &mut driver, fuel);
        let kind = match &outcome {
            Seen::Yield => "yield",
            Seen::Preview(_) => "preview",
            Seen::Checkpoint(_) => "checkpoint",
            Seen::Fault(_) => "fault",
            Seen::Cancelled => "cancelled",
            Seen::Complete { .. } => "complete",
        };
        *walk.entry(format!("{kind} publishing={} stage={:?}", job.publication.is_some(), job.state.stage)).or_default() += 1;
        outcome.is_terminal()
    });
    assert!(job.commit().is_some(), "the solve commits: {walk:?}");
    close_job(&mut job, &mut driver);
    assert!(!walk.keys().any(|step| step.starts_with("preview") || step.starts_with("checkpoint")), "nothing intermediate is published: {walk:?}");
    let crossings = crossings.expect("terminal");
    assert!(crossings <= usize::try_from(fixture["maximumCrossings"].as_u64().unwrap()).unwrap(), "{crossings} crossings: {walk:?}");
}
