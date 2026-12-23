//! 🕸️ The language-agnostic generation2d graph laws (`🧫️fixtures/🕸️graph-laws`), which graphlib answers in TypeScript.

use semio_framework_artifact_flow_flow::{SynapseSpec, Widget};
use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_procedural_2d_model::empty_generation2d_snapshot;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_s_artifact_procedural_2d_mutations::central_apply::apply_generation2d_mutation;
use semio_s_artifact_procedural_2d_mutations::*;
use protocol::Mutation;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🕸️graph-laws/🔣️.json")).expect("graph laws decode")
}

fn text(value: &Value) -> String {
    value.as_str().expect("text").to_string()
}

fn synapse(row: &Value) -> SynapseSpec {
    SynapseSpec { id: text(&row[0]), from: text(&row[1]), from_port: text(&row[2]), to: text(&row[3]), to_port: text(&row[4]) }
}

fn graph(case: &Value) -> Generation2dSnapshot {
    let mut snapshot = empty_generation2d_snapshot();
    snapshot.host_snapshot.widgets = case["widgets"].as_array().expect("widgets").iter().map(|id| Widget::InputNote { id: text(id), text: String::new() }).collect();
    snapshot.host_snapshot.synapses = case["synapses"].as_array().expect("synapses").iter().map(synapse).collect();
    snapshot
}

/// ♻️ Applies `mutation`, then its inverse rows last to first, and requires the base back.
fn restores(mutation: &Generation2dMutation, base: &Generation2dSnapshot, name: &str) -> Generation2dSnapshot {
    let inverse = inverse_generation2d_mutation(base, mutation).expect("inverse");
    let mut applied = base.clone();
    apply_generation2d_mutation(&mut applied, mutation).expect("forward applies");
    let mut restored = applied.clone();
    for step in inverse.iter().rev() {
        apply_generation2d_mutation(&mut restored, step).expect("inverse row applies");
    }
    assert_eq!(&restored, base, "{name}: the inverse restores the base");
    restored.retire_cold();
    applied
}

#[test]
fn connect_refuses_self_loops_cycles_and_leaves_no_inverse_for_refusals() {
    for case in fixture()["connect"].as_array().expect("cases") {
        let name = text(&case["name"]);
        let base = graph(case);
        let mutation = connect_synapse::<Generation2dMutation>(base.host_snapshot.synapses.len(), synapse(&case["synapse"]));
        let (delta, messages) = ::semio_os_kernel::ColdMutation::diff(&mutation, &base).into_parts();
        delta.retire_cold();
        assert_eq!(messages.first().map(|message| message.code.0.clone()), case["refusal"]["code"].as_str().map(str::to_string), "{name}");
        if case["refusal"].is_null() {
            restores(&mutation, &base, &name).retire_cold();
        } else {
            assert!(inverse_generation2d_mutation(&base, &mutation).expect("inverse").is_empty(), "{name}: a refused wire has no inverse");
        }
        base.retire_cold();
    }
}

#[test]
fn delete_widget_removes_its_synapses_and_the_inverse_restores_both() {
    for case in fixture()["delete"].as_array().expect("cases") {
        let name = text(&case["name"]);
        let base = graph(case);
        let id = text(&case["id"]);
        let applied = restores(&delete_widget::<Generation2dMutation>(id.clone()), &base, &name);
        let removed: Vec<String> = base.host_snapshot.synapses.iter().filter(|synapse| !applied.host_snapshot.synapses.contains(synapse)).map(|synapse| synapse.id.clone()).collect();
        let expected: Vec<String> = case["removedSynapses"].as_array().expect("removed").iter().map(text).collect();
        assert_eq!(removed, expected, "{name}");
        assert!(applied.host_snapshot.synapses.iter().all(|synapse| synapse.from != id && synapse.to != id), "{name}: no synapse dangles");
        applied.retire_cold();
        base.retire_cold();
    }
}

#[test]
fn topology_counts_only_live_synapses() {
    use protocol::Inference;
    for case in fixture()["topology"].as_array().expect("cases") {
        let snapshot = graph(case);
        let topology = semio_s_artifact_procedural_2d_model::inferences::Generation2dInference::infer(&snapshot).expect("inference").topology;
        snapshot.retire_cold();
        let answered = serde_json::json!([topology.node_count, topology.edge_count, topology.depth, topology.cycle_free]);
        assert_eq!(answered, serde_json::json!([case["nodeCount"], case["edgeCount"], case["depth"], case["cycleFree"]]), "{}", case["name"]);
    }
}
