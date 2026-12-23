use serde_json::Value;

use super::*;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/📏️large-documents/🔣️.json")).unwrap()
}

fn size(value: &Value) -> usize {
    usize::try_from(value.as_u64().expect("size")).expect("size")
}

fn unconnected(nodes: usize, patterns: usize) -> WfcJob<GraphTopology> {
    let mut model = ModelBuilder::new();
    let ids: Vec<PatternId> = (0..patterns).map(|_| model.add_pattern(1.0)).collect();
    let adjacent = model.add_relation("adjacent");
    for &pattern in &ids {
        model.allow_mirrored(adjacent, pattern, pattern);
    }
    let model = model.compile().expect("model");
    let topology = GraphTopologyBuilder::new(nodes).build().expect("topology");
    let operation = Operation::new(allocate_operation_id(), RevisionId(3), Generation(5), 7);
    WfcJob::new(operation, model, topology, WfcJobConfig::default(), None, Vec::new())
}

#[test]
fn a_large_solve_commits_or_names_why_and_says_when_no_state_was_saved() {
    for case in fixture()["solves"].as_array().unwrap() {
        let nodes = size(&case["nodes"]);
        let mut job = unconnected(nodes, size(&case["patterns"]));
        let mut driver = TestJobDriver::new(job.operation.operation, job.operation.generation);
        let outcome = loop {
            let outcome = run_step(&mut job, &mut driver, 65_536);
            if outcome.is_terminal() {
                break outcome;
            }
        };
        match outcome {
            Seen::Complete { state, output } => {
                assert!(case["fault"].is_null(), "{case}");
                let commit = semio_framework_pack_json::from_json_str::<WfcPartialCommit>(std::str::from_utf8(&output).expect("commit UTF-8"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("commit");
                assert_eq!(commit.assignment.len(), nodes, "{case}");
                assert!(commit.assignment.iter().all(Option::is_some), "{case}");
                assert_eq!(if state.is_empty() { "absent" } else { "saved" }, case["state"], "{case}");
                let restore = WfcRestore::new(job.operation, job.model.clone(), job.topology.clone(), job.config, None, Vec::new(), state);
                match restore {
                    Ok(mut restore) => {
                        assert_eq!(case["state"], "saved", "{case}");
                        let mut restore_driver = TestJobDriver::new(restore.operation.operation, restore.operation.generation);
                        close_job(&mut restore, &mut restore_driver);
                    }
                    Err(code) => assert_eq!((code.as_str(), case["state"].as_str()), ("wfc-checkpoint-state-absent", Some("absent")), "{case}"),
                }
            }
            Seen::Fault(detail) => assert_eq!(serde_json::json!(String::from_utf8(detail).expect("fault UTF-8")), case["fault"], "{case}"),
            other => panic!("unexpected terminal outcome {other:?} for {case}"),
        }
        close_job(&mut job, &mut driver);
    }
}

#[test]
fn a_large_turn_is_not_cut_short_by_the_preview_cadence() {
    let case = &fixture()["largeTurns"];
    let mut job = checkerboard(size(&case["nodes"]), 83);
    let mut driver = TestJobDriver::new(job.operation.operation, job.operation.generation);
    let fuel = case["fuel"].as_u64().unwrap();
    let steps = (1..=size(&case["maximumSteps"])).find(|_| run_step(&mut job, &mut driver, fuel).is_terminal());
    assert!(steps.is_some(), "the solve did not finish within {} steps", case["maximumSteps"]);
    close_job(&mut job, &mut driver);
}

#[test]
fn headless_runner_messages_map_to_named_refusals() {
    for case in fixture()["headless"].as_array().unwrap() {
        assert_eq!(headless_refusal(case["message"].as_str().unwrap()), case["code"].as_str().unwrap(), "{case}");
    }
}
