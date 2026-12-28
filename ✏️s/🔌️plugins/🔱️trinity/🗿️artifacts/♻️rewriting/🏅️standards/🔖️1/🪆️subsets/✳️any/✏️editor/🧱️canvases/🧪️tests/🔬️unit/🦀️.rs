use super::*;
use crate::editor::rewriting::examples::growing_rule;
use crate::editor::rewriting::preview::PreviewRequest;
use semio_s_trinity_port_graph_rewriting::{Explanation, MissReason};
use semio_s_artifact_stdio_semio_graph::schema::snapshot::{GraphNodeId, SemioGraphNode};

fn finished() -> (SemioGraphSnapshot, PreviewStore) {
    let mut graph = SemioGraphSnapshot::default();
    graph.nodes = vec![SemioGraphNode { id: GraphNodeId::new("x"), kind: "Piece".into(), label: "x".into(), ..Default::default() }];
    let mut rule = growing_rule();
    rule.strategy.limits.steps = 2;
    let mut store = PreviewStore::default();
    store.request(PreviewRequest { rule, layout: Default::default(), bindings: Default::default(), selected: None, graph: std::sync::Arc::new(graph.clone()), digest: 1 });
    while store.owes_work() {
        store.advance(4_096);
    }
    (graph, store)
}

#[test]
fn replaying_steps_marks_added_elements_and_scrubbing_back_removes_them() {
    let (graph, store) = finished();
    let shown = store.shown().unwrap();
    let (nodes, edges) = working_records(&graph);
    let (all_nodes, all_edges, marks, _) = replay(nodes.clone(), edges.clone(), shown.steps_until(None), Locale::En);
    assert_eq!((all_nodes.len(), all_edges.len()), (3, 2));
    assert_eq!(marks.iter().filter(|mark| mark.tone == NodeGraphMarkTone::Added).count(), 4);
    let (none_nodes, none_edges, marks, summaries) = replay(nodes, edges, shown.steps_until(Some(0)), Locale::En);
    assert_eq!((none_nodes.len(), none_edges.len(), marks.len(), summaries.len()), (1, 0, 0, 0));
}

#[test]
fn the_selected_match_is_focused_and_the_others_only_marked() {
    let (_, store) = finished();
    let shown = store.shown().unwrap();
    assert!(match_marks(shown, None, Locale::En).iter().all(|mark| mark.tone == NodeGraphMarkTone::Matched));
    assert!(match_marks(shown, Some(0), Locale::De).iter().any(|mark| mark.tone == NodeGraphMarkTone::Focused));
}

#[test]
fn every_outcome_is_said_in_both_languages_with_its_remedy() {
    let (_, store) = finished();
    for locale in [Locale::En, Locale::De] {
        let words = outcome::status_words(&store, locale);
        assert!(words.contains('2') && words.len() > 30, "{words}");
    }
}

#[test]
fn without_a_match_the_reason_is_said_and_the_partial_match_marked() {
    let result = PreviewResult {
        matches_complete: true,
        explanation: Some(Explanation { partial: semio_s_trinity_port_graph_rewriting::Match { nodes: [("a".to_owned(), "x".to_owned())].into_iter().collect(), edges: Default::default(), ..Default::default() }, element: Some("b".into()), reason: MissReason::NotConnected }),
        ..PreviewResult::default()
    };
    let marks = match_marks(&result, None, Locale::En);
    assert_eq!(marks.iter().map(|mark| (mark.target.as_str(), mark.tone)).collect::<Vec<_>>(), [("x", NodeGraphMarkTone::Matched)]);
    let reasons = [MissReason::NoCandidate, MissReason::KindMissing, MissReason::PortMissing, MissReason::NotConnected, MissReason::NotInjective, MissReason::ConditionFalse, MissReason::Forbidden { group: "g".into() }, MissReason::Dangling, MissReason::Inadmissible];
    for reason in reasons {
        let explanation = Explanation { partial: Default::default(), element: Some("b".into()), reason };
        for locale in [Locale::En, Locale::De] {
            let words = outcome::miss_words(&explanation, locale);
            assert!(!words.is_empty() && !words.contains('{'), "{words}");
        }
    }
}

#[test]
fn run_warnings_are_said_next_to_the_outcome_in_both_languages() {
    let warning = semio_s_trinity_port_graph_rewriting::Diagnostic { code: semio_s_trinity_port_graph_rewriting::DiagnosticCode::InvalidFieldValue, element: Some("a".into()), severity: semio_s_trinity_port_graph_rewriting::Severity::Warning };
    for locale in [Locale::En, Locale::De] {
        let words = outcome::diagnostic_words(&warning, locale);
        assert!(words.starts_with("a:") && !words.contains('{'), "{words}");
    }
}

#[test]
fn a_canvas_draws_the_part_of_a_large_graph_that_is_closest_to_its_view() {
    let node = |index: usize| NodeGraphNodeRecord { id: format!("n{index}"), x: index as f64 * 100.0, ..Default::default() };
    let edge = |index: usize| edge_record(&format!("e{index}"), (&format!("n{index}"), None), (&format!("n{}", index + 1), None));
    let mark = |index: usize| NodeGraphMark { target: format!("n{index}"), tone: NodeGraphMarkTone::Added, label: None };
    let scene = |count: usize| ((0..count).map(node).collect::<Vec<_>>(), (0..count - 1).map(edge).collect::<Vec<_>>(), (0..count).map(mark).collect::<Vec<_>>());
    let (nodes, edges, marks) = scene(CANVAS_NODES);
    let whole = scene_part(nodes, edges, marks, &RewritingWindowConfig::default());
    assert_eq!((whole.nodes.len(), whole.edges.len(), whole.words(Locale::En)), (CANVAS_NODES, CANVAS_NODES - 1, None));
    let (nodes, edges, marks) = scene(5_000);
    let start = scene_part(nodes, edges, marks, &RewritingWindowConfig::default());
    assert_eq!((start.nodes.len(), start.edges.len(), start.marks.len()), (CANVAS_NODES, CANVAS_NODES - 1, CANVAS_NODES));
    assert_eq!((start.nodes[0].id.as_str(), start.words(Locale::En).is_some(), start.words(Locale::De).is_some()), ("n0", true, true));
    let (nodes, edges, marks) = scene(5_000);
    let panned = RewritingWindowConfig { camera: Some(semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::graph::Camera { x: -300_000.0, y: 0.0, zoom: 1.0 }), ..Default::default() };
    assert!(scene_part(nodes, edges, marks, &panned).nodes.iter().any(|node| node.id == "n3000"));
}

#[test]
fn replay_updates_ports_and_replaces_recreated_records() {
    use semio_s_trinity_port_graph_rewriting::{Edge, Node, Port};
    let ports = vec![Port { id: "in".into(), direction: PortDirection::In, ..Default::default() }, Port { id: "both".into(), direction: PortDirection::Undirected, ..Default::default() }];
    let node = Node { id: "x".into(), name: "new".into(), ..Default::default() };
    let edge = Edge { id: "e".into(), ..Default::default() };
    let steps = [std::sync::Arc::new(Step { matches: vec![], effects: vec![Effect::DeleteNode("x".into()), Effect::CreateNode(node), Effect::SetPorts { node: "x".into(), ports }, Effect::DeleteEdge("e".into()), Effect::CreateEdge(edge)] })];
    let nodes = vec![NodeGraphNodeRecord { id: "x".into(), ..Default::default() }];
    let edges = vec![edge_record("e", ("x", None), ("x", None))];
    let (nodes, edges, _, _) = replay(nodes, edges, &steps, Locale::En);
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].label.as_deref(), Some("new"));
    assert_eq!(nodes[0].inputs.iter().map(|port| port.id.as_str()).collect::<Vec<_>>(), ["x@in", "x@both"]);
    assert_eq!(nodes[0].outputs.iter().map(|port| port.id.as_str()).collect::<Vec<_>>(), ["x@both"]);
    assert_eq!(edges.len(), 1);
}

#[test]
fn property_changes_match_neutral_fixture_and_follow_the_scrubbed_prefix() {
    use semio_s_trinity_port_graph_rewriting::Value;
    fn value(v: &serde_json::Value) -> Value {
        match v {
            serde_json::Value::Null => Value::Null,
            serde_json::Value::Bool(v) => Value::Bool(*v),
            serde_json::Value::Number(v) => Value::Number(v.as_f64().unwrap()),
            serde_json::Value::String(v) => Value::String(v.clone()),
            serde_json::Value::Array(v) => Value::Array(v.iter().map(value).collect()),
            serde_json::Value::Object(v) => Value::Object(v.iter().map(|(k, v)| (k.clone(), value(v))).collect()),
        }
    }
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧫️.json")).unwrap();
    let rows = rows.as_array().unwrap();
    let nodes: Vec<_> = rows.iter().filter(|row| row["target"] == "node").filter_map(|row| row["label"].as_str().map(|label| NodeGraphNodeRecord {
        id: row["id"].as_str().unwrap().into(), label: Some(label.into()), ..Default::default()
    })).collect();
    let edges: Vec<_> = rows.iter().filter_map(|row| row["endpoints"].as_array().map(|endpoints| edge_record(
        row["id"].as_str().unwrap(), (endpoints[0].as_str().unwrap(), None), (endpoints[1].as_str().unwrap(), None),
    ))).collect();
    let steps: Vec<_> = rows.iter().map(|row| {
        let id = row["id"].as_str().unwrap().to_owned();
        let target = if row["target"] == "node" { Target::Node(id) } else { Target::Edge(id) };
        let effect = Effect::SetProperty { target, property: row["property"].as_str().unwrap().into(), value: row.get("value").map(value) };
        std::sync::Arc::new(Step { matches: vec![], effects: vec![effect] })
    }).collect();
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        for count in 0..=steps.len() {
            let (_, _, _, summaries) = replay(nodes.clone(), edges.clone(), &steps[..count], locale);
            let expected: Vec<_> = rows[..count].iter().map(|row| row[key].as_str().unwrap()).collect();
            assert_eq!(summaries, expected);
        }
    }
}

#[test]
fn property_summaries_are_bounded_without_serializing_containers() {
    use semio_s_trinity_port_graph_rewriting::Value;
    let effect = Effect::SetProperty { target: Target::Node("n".repeat(10000)), property: "p".repeat(10000), value: Some(Value::String("v".repeat(100000))) };
    let steps = [std::sync::Arc::new(Step { matches: vec![], effects: vec![effect; 20] })];
    let (_, _, _, summaries) = replay(vec![], vec![], &steps, Locale::En);
    assert_eq!(summaries.len(), 9);
    assert!(summaries.iter().all(|line| line.chars().count() < 250));
    assert!(summaries.last().unwrap().contains("12"));
}

#[test]
fn edge_property_summary_keeps_both_long_endpoint_labels() {
    use semio_s_trinity_port_graph_rewriting::Value;
    let nodes = vec![NodeGraphNodeRecord { id: "a".into(), label: Some("A".repeat(100)), ..Default::default() }, NodeGraphNodeRecord { id: "b".into(), label: Some("B".repeat(100)), ..Default::default() }];
    let edges = vec![edge_record("e", ("a", None), ("b", None))];
    let steps = [std::sync::Arc::new(Step { matches: vec![], effects: vec![Effect::SetProperty { target: Target::Edge("e".into()), property: "p".into(), value: Some(Value::Bool(true)) }] })];
    let (_, _, _, summaries) = replay(nodes, edges, &steps, Locale::En);
    assert!(summaries[0].contains(" → BBB"), "{}", summaries[0]);
}

#[test]
fn preview_status_is_a_polite_live_region() {
    let status = preview_status("preview", "Searching for matches…").unwrap();
    assert!(matches!(status.accessibility.live, semio_ui_contract::Liveness::Polite));
}
