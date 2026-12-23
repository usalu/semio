//! ♻️ The shared reuse cases: how many nodes each re-evaluation dispatches, and that it answers like a cold one.

use super::input_law::{WORK, drain, grant, plain, registry, tree};
use super::*;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_framework_value_ordered::ordered::SharedOwner;
use semio_os_kernel_neural_engine_model::testkit::EffectCaller;
use serde_json::{Value as Json, json};

fn shown(channels: &EvalChannels) -> (std::collections::BTreeMap<String, Json>, std::collections::BTreeMap<String, Json>) {
    let read = |index: &HistoryFoldIndex<String, Dictionary>| index.iter().map(|(id, entry)| (id.clone(), plain(entry))).collect();
    (read(&channels.inputs), read(&channels.outputs))
}

fn source(case: &Json, run: &Json) -> Tree {
    let Some(count) = case["independent"].as_u64() else { return tree(run) };
    let nodes: Vec<Json> = (0..count).map(|index| json!({ "id": format!("n{index}"), "kind": "test.echo", "params": { "v": index + u64::from(run["changed"].as_u64() == Some(index)) * count } })).collect();
    tree(&json!({ "nodes": nodes, "edges": [] }))
}

fn evaluate(source: &Tree, run: &Json, infos: &HistoryFoldIndex<String, OperatorInfo>, registry: &SharedRegistry, previous: Option<(EvalChannels, Tree)>) -> (EvalChannels, usize) {
    let mut dirty = HistoryFoldIndex::new();
    for id in run["dirty"].as_array().into_iter().flatten() {
        dirty.insert(id.as_str().unwrap().to_string(), ());
    }
    let (channels, former) = previous.map_or((None, None), |(channels, former)| (Some(SharedOwner::from_cold(channels)), Some(SharedOwner::from_cold(former))));
    let mut state = BudgetedEvalState::new(SharedOwner::from_cold(source.clone()), SharedOwner::from_cold(HistoryFoldIndex::new()), dirty, SharedOwner::from_cold(infos.clone()), registry.clone(), channels);
    if let Some(former) = former {
        state = state.with_previous_tree(former);
    }
    let mut caller = EffectCaller::new();
    let copy = 1 << 16;
    let complete = loop {
        let grant = grant(copy, state.next_step_demands(copy).unwrap());
        if let BudgetedEvalStep::Complete(complete) = caller.turn(grant, WORK, |context| state.step(context)).unwrap() {
            break complete;
        }
    };
    let evaluated = state.evaluated_neurons();
    state.begin_close();
    while !state.terminal_is_empty() {
        let grant = grant(copy, state.next_close_demands(copy).unwrap());
        caller.poll(grant, WORK, |effect| state.close_step(grant.maximum_copy_bytes, effect)).unwrap();
    }
    assert!(complete.pending_extensions.is_empty());
    (complete.channels, evaluated)
}

#[test]
fn re_evaluation_dispatches_only_what_changed_and_answers_like_a_cold_one() {
    let fixture: Json = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let (reader, mut retirement, infos) = registry(&fixture);
    for case in fixture["cases"].as_array().unwrap() {
        let mut previous = None;
        for (step, run) in case["runs"].as_array().unwrap().iter().enumerate() {
            let source = source(case, run);
            let (cold, _) = evaluate(&source, run, &infos, &reader, None);
            let (next, evaluated) = evaluate(&source, run, &infos, &reader, previous.take());
            assert_eq!(evaluated as u64, run["evaluated"].as_u64().unwrap(), "{} run {step} evaluated neurons", case["id"]);
            assert_eq!(shown(&next), shown(&cold), "{} run {step} against cold", case["id"]);
            drain(cold);
            previous = Some((next, source));
        }
        if let Some((channels, _)) = previous {
            drain(channels);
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
