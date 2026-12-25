//! 🧭️ The hand-authored language-neutral rule vectors run through this implementation: apply, inverse, codecs, refusals, commuting edits and the shipped examples.

use crate::standards::v1::subsets::any::io::binary::mutations::{decode_op, encode_op};
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::io::text::diff::{decode_rewriting_diff_json, encode_rewriting_diff_json};
use crate::standards::v1::subsets::any::io::text::mutations::{apply_rewriting_mutation_reporting, decode_rewriting_mutation_json, encode_rewriting_mutation_json, inverse_rewriting_mutation_steps};
use crate::standards::v1::subsets::any::io::text::snapshot::{decode_rewriting_snapshot_json, encode_rewriting_snapshot_json, parse_rewriting_dsl, print_rewriting_dsl};
use crate::standards::v1::subsets::any::schema::application::{compile_rule, effective_bindings};
use crate::standards::v1::subsets::any::schema::mutations::RewriteRuleMutation;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use pack::snapshot::{ArtifactPack, ArtifactSqliteSnapshot};
use protocol::{ColdMutation, DiffBinary, DiffText, OpText};
use semio_os_kernel::sqlite_snapshot::{SqliteDatabaseLimits, SqliteSnapshotControl};
use semio_s_trinity_port_graph_rewriting as engine;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../🧪️tests/🧫️fixtures/🧬️mutations")
}

fn read(path: &std::path::Path) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap_or_else(|error| panic!("fixture {}: {error}", path.display()))).unwrap()
}

fn snapshot(value: &serde_json::Value) -> RewritingSnapshot {
    decode_rewriting_snapshot_json(&value.to_string()).unwrap()
}

fn mutation(value: &serde_json::Value) -> RewriteRuleMutation {
    decode_rewriting_mutation_json(&value.to_string()).unwrap()
}

fn json(text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap()
}

fn cases() -> Vec<std::path::PathBuf> {
    let mut cases: Vec<_> = std::fs::read_dir(root())
        .unwrap()
        .flat_map(|mutation| std::fs::read_dir(mutation.unwrap().path()).into_iter().flatten())
        .map(|case| case.unwrap().path())
        .filter(|case| case.join("🦠️mutation").is_dir())
        .collect();
    cases.sort();
    cases
}

fn assert_codecs(state: &RewritingSnapshot, name: &str) {
    assert_eq!(&parse_rewriting_dsl(&print_rewriting_dsl(state)).unwrap(), state, "{name}: text");
    assert_eq!(&RewritingSnapshot::decode_pack(&state.encode_pack()).unwrap(), state, "{name}: binary");
    let mut proceed = |_| true;
    let mut control = SqliteSnapshotControl::new(&mut proceed, SqliteDatabaseLimits::default());
    let database = state.to_sqlite_database(&mut control).unwrap();
    assert_eq!(&RewritingSnapshot::from_sqlite_database(&database, &mut control).unwrap(), state, "{name}: sqlite");
}

#[test]
fn every_mutation_vector_applies_inverts_and_round_trips() {
    let mut kinds = std::collections::BTreeSet::new();
    for case in cases() {
        let name = case.display().to_string();
        let before = snapshot(&read(&case.join("📸️snapshot/⬅️before/🔣️.json")));
        let after = read(&case.join("📸️snapshot/➡️after/🔣️.json"));
        let written = read(&case.join("🦠️mutation/🔣️.json"));
        let edit = mutation(&written);
        kinds.insert(written["mutation"].as_str().unwrap().to_string());
        assert_eq!(json(&encode_rewriting_mutation_json(&edit).unwrap()), written, "{name}: mutation json");
        assert_eq!(RewriteRuleMutation::parse_op(&edit.print_op()).unwrap(), edit, "{name}: op text");
        assert_eq!(decode_op(&encode_op(&edit).unwrap()).unwrap(), edit, "{name}: op binary");

        let expected_diff = decode_rewriting_diff_json(&read(&case.join("🔺️diff/🔣️.json")).to_string()).unwrap();
        let outcome = ColdMutation::diff(&edit, &before);
        assert_eq!(outcome.diff(), &expected_diff, "{name}: diff");
        assert_eq!(json(&encode_rewriting_diff_json(&expected_diff).unwrap()), read(&case.join("🔺️diff/🔣️.json")), "{name}: diff json");
        assert_eq!(&<RewritingDiff as DiffText>::parse_diff(&expected_diff.print_diff()).unwrap(), &expected_diff, "{name}: diff text");
        assert_eq!(&<RewritingDiff as DiffBinary>::decode_diff(&expected_diff.encode_diff().unwrap()).unwrap(), &expected_diff, "{name}: diff binary");

        let mut state = before.clone();
        let reported = apply_rewriting_mutation_reporting(&mut state, &edit);
        assert!(reported.iter().all(|(code, _)| code == "mutation.cascade"), "{name}: {reported:?}");
        assert_eq!(json(&encode_rewriting_snapshot_json(&state).unwrap()), after, "{name}: after");
        assert_codecs(&state, &name);
        for step in inverse_rewriting_mutation_steps(&edit, &before).unwrap().iter().rev() {
            assert!(apply_rewriting_mutation_reporting(&mut state, step).iter().all(|(code, _)| code == "mutation.cascade"), "{name}: inverse step");
        }
        assert_eq!(state, before, "{name}: inverse");
    }
    assert_eq!(kinds.len(), 20, "every mutation kind owns a vector: {kinds:?}");
}

#[test]
fn every_refusal_is_named_and_changes_nothing() {
    let fixture = read(&root().join("🚫️refusals/🔣️.json"));
    let before = snapshot(&fixture["before"]);
    for case in fixture["cases"].as_array().unwrap() {
        let edit = mutation(&case["mutation"]);
        let mut state = before.clone();
        let reported = apply_rewriting_mutation_reporting(&mut state, &edit);
        assert_eq!(reported.first().map(|(code, _)| code.as_str()), case["code"].as_str(), "{}: {reported:?}", case["name"]);
        let refused = reported.iter().any(|(_, level)| level == "Error" || level == "Fatal");
        assert_eq!(refused, case["status"] == "rejected", "{}: {reported:?}", case["name"]);
        assert_eq!(state, before, "{}", case["name"]);
        assert!(inverse_rewriting_mutation_steps(&edit, &before).unwrap().is_empty(), "{}", case["name"]);
    }
}

#[test]
fn edits_of_different_elements_commute() {
    let fixture = read(&root().join("🔀️commuting/🔣️.json"));
    let before = snapshot(&fixture["before"]);
    for pair in fixture["pairs"].as_array().unwrap() {
        let (first, second) = (mutation(&pair[0]), mutation(&pair[1]));
        let run = |edits: [&RewriteRuleMutation; 2]| {
            let mut state = before.clone();
            for edit in edits {
                let reported = apply_rewriting_mutation_reporting(&mut state, edit);
                assert!(reported.iter().all(|(code, _)| code == "mutation.cascade"), "{pair}: {reported:?}");
            }
            state
        };
        assert_eq!(run([&first, &second]), run([&second, &first]), "{pair}");
    }
}

fn port_graph(child_id: &str) -> engine::PortGraph {
    let text = crate::standards::v1::subsets::any::content::EXAMPLE_GRAPHS.iter().find(|(id, _)| *id == child_id).unwrap().1;
    let graph = json(text);
    let nodes = graph["nodes"].as_array().unwrap().iter().map(|node| engine::Node {
        id: node["id"]["value"].as_str().unwrap().into(),
        kind: node["kind"].as_str().unwrap().into(),
        name: node["label"].as_str().unwrap().into(),
        ports: node["ports"]
            .as_array()
            .unwrap()
            .iter()
            .map(|port| engine::Port { id: port["name"].as_str().unwrap().into(), direction: if port["kind"] == "in" { engine::PortDirection::In } else { engine::PortDirection::Out }, ..Default::default() })
            .collect(),
        ..Default::default()
    });
    let end = |edge: &serde_json::Value, node: &str, port: &str| engine::Endpoint { node: edge[node]["value"].as_str().unwrap().into(), port: edge[port].as_str().map(Into::into) };
    let edges = graph["edges"].as_array().unwrap().iter().map(|edge| engine::Edge { id: edge["id"]["value"].as_str().unwrap().into(), kind: edge["kind"].as_str().unwrap().into(), source: end(edge, "source", "sourcePort"), target: end(edge, "target", "targetPort"), ..Default::default() });
    engine::PortGraph::from_parts(nodes.collect(), edges.collect()).unwrap()
}

/// 🏁️ Runs an example to its outcome and returns it with the node and edge counts of the result.
fn run(text: &str) -> (engine::Outcome, usize, usize) {
    let state = parse_rewriting_dsl(text).unwrap();
    assert_eq!(print_rewriting_dsl(&state), text);
    assert_codecs(&state, "example");
    let rule = compile_rule(&state.rule).unwrap();
    assert_eq!(engine::diagnose(&rule), Vec::new());
    let graph = port_graph(&state.working_graph.content.child_id);
    let mut rewrite = engine::Rewrite::new(graph, rule, effective_bindings(&state.rule, &state.parameter_bindings), None).unwrap();
    for _ in 0..100_000 {
        if let engine::Progress::Done(outcome) = rewrite.advance(64) {
            return (outcome, rewrite.graph().node_count(), rewrite.graph().edge_count());
        }
    }
    panic!("the example does not reach an outcome");
}

#[test]
fn shipped_examples_reach_their_outcomes() {
    use crate::examples;
    assert_eq!(run(examples::prune_stubs::PRIMARY_TEXT), (engine::Outcome::Converged, 1, 0));
    assert_eq!(run(examples::cap_open_ports::PRIMARY_TEXT), (engine::Outcome::Converged, 6, 3));
    assert_eq!(run(examples::grow_chain::PRIMARY_TEXT), (engine::Outcome::StepLimit, 33, 32));
}
