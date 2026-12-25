use std::collections::BTreeMap;

use serde_json::Value;

use super::*;

struct Walk {
    crossings: usize,
    steps: BTreeMap<String, usize>,
    state: Vec<u8>,
    commit: Option<WfcCommit>,
}

fn walk(mut job: WfcJob<GraphTopology>, fuel: u64) -> Walk {
    let mut driver = TestJobDriver::with_work_stock(job.operation.operation, job.operation.generation, fuel);
    let mut steps = BTreeMap::<String, usize>::new();
    let (crossings, state) = (1..10_000_000usize)
        .find_map(|crossing| {
            let outcome = run_step(&mut job, &mut driver, fuel);
            let kind = match &outcome {
                Seen::Yield => "yield",
                Seen::Preview(_) => "preview",
                Seen::Checkpoint(_) => "checkpoint",
                Seen::Fault(_) => "fault",
                Seen::Cancelled => "cancelled",
                Seen::Complete { .. } => "complete",
            };
            *steps.entry(format!("{kind} publishing={} stage={:?}", job.publication.is_some(), job.state.stage)).or_default() += 1;
            match outcome {
                Seen::Complete { state, .. } => Some((crossing, state)),
                Seen::Fault(_) | Seen::Cancelled => panic!("the solve ends without a commit: {steps:?}"),
                _ => None,
            }
        })
        .expect("terminal");
    let commit = job.commit();
    close_job(&mut job, &mut driver);
    Walk { crossings, steps, state, commit }
}

#[test]
fn a_headless_solve_under_a_whole_grant_crosses_the_host_only_for_its_commit() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🚶️walk/🔣️.json")).unwrap();
    let number = |value: &Value| usize::try_from(value.as_u64().expect("number")).expect("size");
    let (fuel, ceiling) = (fixture["fuel"].as_u64().unwrap(), number(&fixture["maximumCrossings"]));
    for case in fixture["cases"].as_array().expect("cases") {
        let (problem, seed, id) = (&case["problem"], case["seed"].as_u64().unwrap(), &case["id"]);
        let interactive = walk(bench::job(problem, seed), fuel);
        match case["finalState"].as_str().expect("finalState") {
            "paged" => assert!(interactive.state.len() > ceiling * number(&fixture["pageBytes"]), "{id}: {} bytes of saved state", interactive.state.len()),
            _ => assert!(interactive.state.is_empty(), "{id}"),
        }
        let commit = interactive.commit.expect("the interactive run commits");
        let (width, band) = (number(&problem["width"]), number(&problem["band"]));
        for (node, pattern) in commit.assignment.iter().enumerate() {
            let right = (node % width + 1 < width).then_some(node + 1);
            let below = Some(node + width).filter(|below| *below < commit.assignment.len());
            for other in right.into_iter().chain(below) {
                assert!(pattern.abs_diff(commit.assignment[other]) as usize <= band, "{id}: cells {node} and {other}");
            }
        }
        let headless = walk(bench::job(problem, seed).with_terminal_publications(), fuel);
        println!("{id}: {} crossings headless, {} interactive, {} bytes of final state", headless.crossings, interactive.crossings, interactive.state.len());
        assert!(headless.crossings <= ceiling, "{id}: {} crossings: {:?}", headless.crossings, headless.steps);
        assert!(!headless.steps.keys().any(|step| step.starts_with("preview") || step.starts_with("checkpoint")), "{id}: nothing intermediate is published: {:?}", headless.steps);
        assert!(headless.state.is_empty(), "{id}: a caller that reads no state is sent none");
        assert_eq!(headless.commit, Some(commit), "{id}");
    }
}
