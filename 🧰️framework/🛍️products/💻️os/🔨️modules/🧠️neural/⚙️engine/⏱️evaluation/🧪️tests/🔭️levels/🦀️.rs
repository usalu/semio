//! 🔭️ The shared level cases: opening a level dispatches each of its nodes at most once inside the granted turns, keeps them, and closing it releases them.

use super::input_law::{WORK, drain, grant, registry, tree};
use super::*;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_framework_value_ordered::ordered::SharedOwner;
use semio_os_kernel_neural_engine_model::testkit::EffectCaller;
use serde_json::{Value as Json, json};

fn body(prefix: &str, cluster: &Json) -> Json {
    let operators = cluster["operators"].as_u64().unwrap();
    let mut nodes: Vec<Json> = (0..operators).map(|index| json!({ "id": format!("{prefix}{index}"), "kind": "test.echo", "params": { "v": index } })).collect();
    for (id, nested) in cluster.as_object().unwrap().iter().filter(|(key, _)| key.as_str() != "operators") {
        nodes.push(json!({ "id": id, "kind": "cluster", "params": {}, "tree": body(id, nested) }));
    }
    json!({ "nodes": nodes, "edges": [] })
}

fn source(case: &Json) -> Tree {
    let rest = case["clusters"]["rest"].as_u64().unwrap();
    let mut nodes: Vec<Json> = (0..rest).map(|index| json!({ "id": format!("rest{index}"), "kind": "test.echo", "params": { "v": index } })).collect();
    nodes.push(json!({ "id": "c", "kind": "cluster", "params": {}, "tree": body("c", &case["clusters"]["c"]) }));
    tree(&json!({ "nodes": nodes, "edges": [] }))
}

struct Run {
    channels: EvalChannels,
    records: Vec<LevelRecord>,
    evaluated: usize,
}

fn evaluate(source: &Tree, open: Vec<LevelPick>, infos: &HistoryFoldIndex<String, OperatorInfo>, registry: &SharedRegistry, previous: Option<Run>) -> Run {
    let (channels, former) = previous.map_or((None, Vec::new()), |run| (Some(SharedOwner::from_cold(run.channels)), run.records));
    let baseline = channels.is_some();
    let mut state = BudgetedEvalState::new(SharedOwner::from_cold(source.clone()), SharedOwner::from_cold(HistoryFoldIndex::new()), HistoryFoldIndex::new(), SharedOwner::from_cold(infos.clone()), registry.clone(), channels);
    if baseline {
        state = state.with_previous_tree(SharedOwner::from_cold(source.clone()));
    }
    let unopened = if open.is_empty() {
        former.into_iter().for_each(LevelRecord::retire_cold);
        None
    } else {
        Some(LevelRecorder::new(open, 1, former))
    };
    if let Some(recorder) = unopened {
        state = state.observing(recorder);
    }
    let mut caller = EffectCaller::new();
    let copy = 1 << 16;
    let complete = loop {
        let grant = grant(copy, state.next_step_demands(copy).unwrap());
        if let BudgetedEvalStep::Complete(complete) = caller.turn(grant, WORK, |context| state.step(context)).unwrap() {
            break complete;
        }
        let progress = state.normal_step_progress();
        assert!(progress.fits(grant), "grant {grant:?} progress {progress:?}");
    };
    let evaluated = state.evaluated_neurons();
    let records = state.take_recorder().map_or_else(Vec::new, |recorder| {
        assert!(recorder.former.is_empty());
        recorder.records
    });
    state.begin_close();
    while !state.terminal_is_empty() {
        let grant = grant(copy, state.next_close_demands(copy).unwrap());
        caller.poll(grant, WORK, |effect| state.close_step(grant.maximum_copy_bytes, effect)).unwrap();
    }
    Run { channels: complete.channels, records, evaluated }
}

#[test]
fn opening_a_level_evaluates_only_its_body_once_and_closing_releases_it() {
    let fixture: Json = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let (reader, mut retirement, infos) = registry(&fixture);
    for case in fixture["cases"].as_array().unwrap() {
        let source = source(case);
        let mut previous = None;
        for (step, run) in case["runs"].as_array().unwrap().iter().enumerate() {
            let open = run["open"].as_array().unwrap().iter().map(|id| LevelPick { id: id.as_str().unwrap().into(), item: 0, round: 0 }).collect();
            let next = evaluate(&source, open, &infos, &reader, previous.take());
            assert_eq!(next.evaluated as u64, run["evaluated"].as_u64().unwrap(), "{} run {step} dispatches", case["id"]);
            let recorded: std::collections::BTreeMap<&str, u64> = next.records.iter().map(|record| (record.path.as_str(), record.channels.outputs.iter().filter(|(id, _)| record.channels.outputs.get(id.as_str()).is_some_and(|output| output.get("seen").is_some())).count() as u64)).collect();
            let expected: std::collections::BTreeMap<&str, u64> = run["recorded"].as_object().unwrap().iter().map(|(path, count)| (path.as_str(), count.as_u64().unwrap())).collect();
            assert_eq!(recorded, expected, "{} run {step} records", case["id"]);
            previous = Some(next);
        }
        if let Some(run) = previous {
            run.records.into_iter().for_each(LevelRecord::retire_cold);
            drain(run.channels);
        }
    }
    drop(reader);
    let mut caller = EffectCaller::new();
    while !retirement.terminal_is_empty() {
        let copy = retirement.next_copy_byte_demand().unwrap().max(1 << 16);
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: retirement.next_capacity_byte_demand(copy).unwrap(), maximum_release_bytes: retirement.next_release_byte_demand().unwrap(), maximum_depth: retirement.next_depth_demand().unwrap() };
        caller.poll(grant, WORK, |effect| retirement.close_step(copy, effect)).unwrap();
    }
}
