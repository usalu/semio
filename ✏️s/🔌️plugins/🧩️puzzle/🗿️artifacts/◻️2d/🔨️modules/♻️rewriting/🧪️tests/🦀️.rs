use super::*;
use engine::{Edge, Effect, Endpoint, JsonMemberPolicy, Target, from_json_str};
use semio_s_artifact_puzzle_2d_mutations::standards::v1::subsets::any::schema::mutations::{apply_puzzle2d_mutation, inverse_puzzle2d_mutation};

fn cases() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🧪️cases.json")).unwrap()
}

fn snapshot(value: &serde_json::Value) -> Puzzle2dSnapshot {
    from_json_str(&value.to_string(), JsonMemberPolicy::Reject).unwrap()
}

fn document(name: &str) -> Puzzle2dSnapshot {
    let text = match name {
        "concrete-forest" => include_str!("../🧫️fixtures/concrete-forest.json").to_string(),
        "nakagin-capsule-tower" => include_str!("../🧫️fixtures/nakagin-capsule-tower.json").to_string(),
        other => cases()["documents"][other].to_string(),
    };
    from_json_str(&text, JsonMemberPolicy::Reject).unwrap()
}

fn rule(value: serde_json::Value) -> engine::Rule {
    from_json_str(&value.to_string(), JsonMemberPolicy::Reject).unwrap()
}

fn run(before: &Puzzle2dSnapshot, rule: engine::Rule) -> Result<Vec<Puzzle2dMutation>, Puzzle2dRefusal> {
    let mut rewrite = Puzzle2dRewrite::new(before, rule, engine::Properties::new())?;
    for _ in 0..100_000 {
        if let Puzzle2dTurn::Done(mutations) = rewrite.advance(32)? {
            return Ok(mutations);
        }
    }
    panic!("the rewrite did not end");
}

fn apply(before: &Puzzle2dSnapshot, mutations: &[Puzzle2dMutation]) -> Puzzle2dSnapshot {
    let mut after = before.clone();
    for mutation in mutations {
        apply_puzzle2d_mutation(&mut after, mutation).unwrap();
    }
    after
}

fn undo(before: &Puzzle2dSnapshot, mutations: &[Puzzle2dMutation]) -> Puzzle2dSnapshot {
    let mut current = before.clone();
    let mut inverses = Vec::new();
    for mutation in mutations {
        inverses.push(inverse_puzzle2d_mutation(&current, mutation).unwrap());
        apply_puzzle2d_mutation(&mut current, mutation).unwrap();
    }
    for inverse in inverses.iter().rev().flatten() {
        apply_puzzle2d_mutation(&mut current, inverse).unwrap();
    }
    current
}

#[test]
fn every_shared_case_matches_the_independent_oracle_and_undoes_exactly() {
    for case in cases()["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let before = document(case["document"].as_str().unwrap());
        match (run(&before, rule(case["rule"].clone())), case["expected"]["refusal"].as_str()) {
            (Err(refusal), Some(expected)) => assert_eq!(refusal.name(), expected, "{name}: {refusal}"),
            (Ok(mutations), None) => {
                assert_eq!(apply(&before, &mutations), snapshot(&case["expected"]["document"]), "{name}");
                assert_eq!(undo(&before, &mutations), before, "{name}: undo");
            }
            (actual, expected) => panic!("{name}: {actual:?} instead of {expected:?}"),
        }
    }
}

#[test]
fn handles_become_undirected_ports_named_without_their_node() {
    let projection = project_puzzle2d(&document("linked")).unwrap();
    let node = projection.graph.node("a").unwrap();
    assert_eq!(node.kind, "Source");
    assert_eq!(node.ports.iter().map(|port| (port.id.as_str(), port.kind.as_str(), port.direction)).collect::<Vec<_>>(), [("in", "socket", engine::PortDirection::Undirected), ("out", "plug", engine::PortDirection::Undirected)]);
    let edge = projection.graph.edge("ab").unwrap();
    assert_eq!(edge.source, Endpoint { node: "a".into(), port: Some("out".into()) });
    assert_eq!(edge.target, Endpoint { node: "b".into(), port: Some("in".into()) });
    assert_eq!(projection.handles[&("b".to_string(), "in".to_string())], "b:in");
}

#[test]
fn shipped_examples_project_every_node_and_edge() {
    for name in ["concrete-forest", "nakagin-capsule-tower"] {
        let snapshot = document(name);
        let projection = project_puzzle2d(&snapshot).unwrap();
        assert_eq!((projection.graph.node_count(), projection.graph.edge_count()), (snapshot.nodes.len(), snapshot.edges.len()), "{name}");
    }
}

#[test]
fn a_reversing_rule_is_refused_as_a_cycle() {
    let mut board = cases()["documents"]["linked"].clone();
    board["meta"]["kindCompatibility"][0]["bidirectional"] = true.into();
    let before = snapshot(&board);
    let reverse = rule(serde_json::json!({
        "left": {"nodes": [{"var": "a"}, {"var": "b"}], "edges": [{"var": "e", "source": {"node": "a"}, "target": {"node": "b"}}]},
        "right": {"nodes": [{"var": "a"}, {"var": "b"}], "edges": [{"var": "e", "source": {"node": "b"}, "target": {"node": "a"}}]},
        "strategy": {"mode": "exhaustive"},
    }));
    assert_eq!(run(&before, reverse).unwrap_err().name(), "cycle");
}

#[test]
fn a_cancelled_run_publishes_nothing() {
    let before = document("free");
    let case = cases()["cases"][0]["rule"].clone();
    let mut rewrite = Puzzle2dRewrite::new(&before, rule(case), engine::Properties::new()).unwrap();
    assert!(matches!(rewrite.advance(1).unwrap(), Puzzle2dTurn::Running { changes: 0, .. }));
    rewrite.cancel();
    assert_eq!(rewrite.advance(1).unwrap_err(), Puzzle2dRefusal::Cancelled);
}

#[test]
fn locked_handles_and_edges_refuse_every_edit() {
    let mut board = cases()["documents"]["linked"].clone();
    board["edges"][0]["locked"] = true.into();
    let edge_locked = snapshot(&board);
    assert_eq!(prepare_puzzle2d_effects(&edge_locked, &[Effect::DeleteEdge("ab".into())]).unwrap_err(), Puzzle2dRefusal::Locked { element: Puzzle2dElement::Edge, id: "ab".into() });
    let gap = Effect::SetProperty { target: Target::Edge("ab".into()), property: "gap".into(), value: Some(engine::Value::Number(1.0)) };
    assert_eq!(prepare_puzzle2d_effects(&edge_locked, &[gap]).unwrap_err().name(), "locked");
    let mut board = cases()["documents"]["free"].clone();
    board["nodes"][0]["handles"][1]["locked"] = true.into();
    let handle_locked = snapshot(&board);
    let connect = Effect::CreateEdge(Edge { id: "f".into(), source: Endpoint { node: "a".into(), port: Some("out".into()) }, target: Endpoint { node: "b".into(), port: Some("in".into()) }, ..Edge::default() });
    assert_eq!(prepare_puzzle2d_effects(&handle_locked, &[connect]).unwrap_err(), Puzzle2dRefusal::Locked { element: Puzzle2dElement::Handle, id: "a:out".into() });
}

#[test]
fn a_batch_is_refused_as_a_whole() {
    let before = document("linked");
    let effects = [
        Effect::Rename { node: "a".into(), name: "Renamed".into() },
        Effect::CreateEdge(Edge { id: "new".into(), source: Endpoint { node: "a".into(), port: Some("out".into()) }, target: Endpoint { node: "b".into(), port: Some("missing".into()) }, ..Edge::default() }),
    ];
    assert_eq!(prepare_puzzle2d_effects(&before, &effects).unwrap_err().name(), "unknown-handle");
    assert_eq!(before, document("linked"));
}

#[test]
fn every_refusal_reads_in_english_and_german() {
    let refusal = Puzzle2dRefusal::Locked { element: Puzzle2dElement::Node, id: "a".into() };
    assert_eq!(refusal.messages(), ["The node a is locked.".to_string(), "Gesperrt: Knoten a.".to_string()]);
}
