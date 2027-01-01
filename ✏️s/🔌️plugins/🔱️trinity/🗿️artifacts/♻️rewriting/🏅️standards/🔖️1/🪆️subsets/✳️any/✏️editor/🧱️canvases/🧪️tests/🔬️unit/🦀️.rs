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
fn working_graph_edges_keep_authored_labels() {
    use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphEdge;
    let graph = SemioGraphSnapshot {
        edges: vec![SemioGraphEdge { label: "Feed line".into(), ..Default::default() }, SemioGraphEdge::default()],
        ..Default::default()
    };
    let (_, edges) = working_records(&graph);
    assert_eq!(edges[0].label.as_deref(), Some("Feed line"));
    assert!(edges[1].label.is_none());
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
fn editable_pages_keep_distant_nodes_and_marks_at_authored_positions() {
    use crate::viewer::rewriting::{rule_canvas::{board_visibility_notice, editable_board_record_page}, rule_views::RuleView};
    let node = |index: usize| NodeGraphNodeRecord { id: format!("n{index}"), x: index as f64 * 100.0, ..Default::default() };
    let edge = |index: usize| edge_record(&format!("e{index}"), (&format!("n{index}"), None), (&format!("n{}", index + 1), None));
    let mark = |index: usize| NodeGraphMark { target: format!("n{index}"), tone: NodeGraphMarkTone::Added, label: None };
    let view = RuleView { nodes: (0..5_000).map(node).collect(), edges: (0..4_999).map(edge).collect(), marks: (0..5_000).map(mark).collect(), ..RuleView::default() };
    let start = editable_board_record_page(view.clone(), 0);
    assert_eq!((start.view.nodes.len(), start.view.edges.len(), start.view.marks.len()), (2048, 2047, 2048));
    assert_eq!(start.view.nodes[0].id, "n0");
    assert_eq!(board_visibility_notice(Locale::En, start.view.nodes.len(), 5_000, start.view.edges.len(), 4_999).as_deref(), Some("2048 of 5000 nodes and 2047 of 4999 connections are shown."));
    assert_eq!(board_visibility_notice(Locale::De, start.view.nodes.len(), 5_000, start.view.edges.len(), 4_999).as_deref(), Some("2048 von 5000 Knoten und 2047 von 4999 Verbindungen sind sichtbar."));
    let distant = editable_board_record_page(view, 1);
    let node = distant.view.nodes.iter().find(|node| node.id == "n3000").expect("later page includes distant authored node");
    assert_eq!(node.x, 300_000.0);
    assert!(distant.view.marks.iter().any(|mark| mark.target == "n3000"));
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

#[test]
fn replay_keeps_the_label_of_a_recreated_edge() {
    use semio_s_trinity_port_graph_rewriting::{Edge, Effect, Step};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🏁️apply/🧪️tests/🔬️unit/edge-retention.json")).unwrap();
    let id = fixture["id"].as_str().unwrap();
    let label = fixture["label"].as_str().unwrap();
    let mut original = edge_record(id, ("x", None), ("y", None));
    original.label = Some(label.into());
    let replacement = Edge { id: id.into(), label: label.into(), origin: Some(id.into()), ..Default::default() };
    let steps = [std::sync::Arc::new(Step { matches: vec![], effects: vec![Effect::DeleteEdge(id.into()), Effect::CreateEdge(replacement)] })];
    let (_, edges, _, _) = replay(vec![], vec![original], &steps, Locale::En);
    assert_eq!(edges[0].label.as_deref(), Some(label));
}

#[test]
fn editable_board_pages_preserve_every_parallel_connection() {
    use crate::viewer::rewriting::{rule_canvas::{board_visibility_notice, editable_board_record_page}, rule_views::RuleView};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("parallel-edges.json")).unwrap();
    let names = fixture["nodes"].as_array().unwrap();
    let nodes: Vec<_> = names.iter().map(|name| NodeGraphNodeRecord { id: name.as_str().unwrap().into(), ..Default::default() }).collect();
    for row in fixture["cases"].as_array().unwrap() {
        let total = row["connections"].as_u64().unwrap() as usize;
        let edges = (0..total).map(|i| edge_record(&format!("e{i}"), ("a", None), ("b", None))).collect();
        let view = RuleView { nodes: nodes.clone(), edges, ..RuleView::default() };
        let page = editable_board_record_page(view.clone(), 0);
        let shown = page.view.edges.len();
        assert_eq!(shown, row["shown"].as_u64().unwrap() as usize);
        assert_eq!(board_visibility_notice(Locale::En, nodes.len(), nodes.len(), shown, total).as_deref(), row["en"].as_str());
        assert_eq!(board_visibility_notice(Locale::De, nodes.len(), nodes.len(), shown, total).as_deref(), row["de"].as_str());
        let count = (0..page.pages).map(|index| editable_board_record_page(view.clone(), index).view.edges.len()).sum::<usize>();
        assert_eq!(count, total);
    }
}

#[test]
fn oversized_rule_canvases_page_exact_owner_and_keep_editing() {
    use crate::standards::v1::subsets::any::schema::model::LayoutPoint;
    use crate::standards::v1::subsets::any::schema::rule::{RuleEdge, RuleEndpoint, RuleNode, RulePort, RuleRole};
    use semio_ui_contract::Component;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("rule-pages.json")).unwrap();
    let count = fixture["edgeCount"].as_u64().unwrap() as usize;
    let first = fixture["firstPageEdges"].as_u64().unwrap() as usize;
    let mut state = RewritingSnapshot::default();
    for node in fixture["nodes"].as_array().unwrap() {
        let id = node["id"].as_str().unwrap();
        state.rule.nodes.push(RuleNode { var: id.into(), role: RuleRole::Preserve, ports: if id == "a" { vec![RulePort { id: "p".into(), ..Default::default() }] } else { Vec::new() }, ..Default::default() });
        state.rule_layout.insert(id.into(), LayoutPoint { x: node["x"].as_f64().unwrap(), y: node["y"].as_f64().unwrap() });
    }
    let make_edge = |id: String, source: &str, target: &str| RuleEdge { var: id, role: RuleRole::Preserve, directed: true, source: RuleEndpoint { node: source.into(), port: None }, target: RuleEndpoint { node: target.into(), port: None }, ..Default::default() };
    for index in 0..count {
        let (source, target) = if index % 2 == 0 { ("a", "b") } else { ("b", "a") };
        state.rule.edges.push(make_edge(if index == 0 { "r1:ap".into() } else { format!("e{index}") }, source, target));
    }
    state.rule.edges.push(make_edge(fixture["loop"].as_str().unwrap().into(), "a", "a"));
    let config = RewritingWindowConfig { camera: Some(semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::graph::Camera { x: 7.0, y: 8.0, zoom: 2.0 }), ..Default::default() };
    let selection: Vec<String> = serde_json::from_value(fixture["selection"].clone()).unwrap();
    for (side, body, surface_id, window, locale, frame_label) in [(RuleSide::Left, TRINITY_REWRITING_PLAY_BODY_LHS, TRINITY_REWRITING_PLAY_SURFACE_LHS, fixture["windows"][0].as_str().unwrap(), Locale::En, "Frame page"), (RuleSide::Right, TRINITY_REWRITING_PLAY_BODY_RHS, TRINITY_REWRITING_PLAY_SURFACE_RHS, fixture["windows"][1].as_str().unwrap(), Locale::De, "Seite einpassen")] {
        let mut view = semio_plugin::ViewModel::new(locale, semio_plugin::Terminology::Native);
        view.window_id = Some(window.into());
        view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: body.into(), node_key: window.into(), open: None, offset: 1, rows: 1 });
        view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: body.into(), node_key: "foreign-window".into(), open: None, offset: 0, rows: 1 });
        let context = RuleCanvas { state: &state, config: &config, selection: &selection, explanation: None, locale, view: &view, body_key: body };
        let result = rule_canvas(side, &context).unwrap();
        let mut pending = vec![&result];
        let (mut surface, mut previous, mut toolbar, mut role_control, mut frame) = (None, None, false, None, None);
        while let Some(node) = pending.pop() {
            if matches!(&node.component, Component::Surface(_)) { surface = Some(node); }
            if node.key.as_str() == format!("{surface_id}.previous") { previous = Some(node); }
            if node.key.as_str() == format!("{surface_id}.frame-page") { frame = Some(node); }
            if node.key.as_str() == (if side == RuleSide::Left { "trinity-rewriting.lhs.tools" } else { "trinity-rewriting.rhs.tools" }) { toolbar = true; }
            if node.key.as_str() == (if side == RuleSide::Left { "trinity-rewriting.lhs.role.delete" } else { "trinity-rewriting.rhs.role.delete" }) { role_control = Some(node); }
            pending.extend(node.children.iter());
        }
        assert!(toolbar, "rule editing controls remain visible");
        let role_control = role_control.expect("visible role control");
        assert!(!role_control.disabled);
        let args = serde_json::to_value(role_control.bindings.iter().next().unwrap().args.as_ref().unwrap()).unwrap();
        let action_ids: serde_json::Value = serde_json::from_str(args["ids"].as_str().unwrap()).unwrap();
        assert_eq!(action_ids, serde_json::json!([fixture["loop"]]));
        let args = serde_json::to_value(previous.expect("second page control").bindings.iter().next().unwrap().args.as_ref().unwrap()).unwrap();
        assert_eq!(args["windowId"], window);
        assert_eq!(args["page"], 0);
        let frame = frame.expect("frame page control");
        let Component::Button(label) = &frame.component else { panic!("frame page button") };
        assert_eq!(label.label.0.as_str(), frame_label);
        let action = frame.bindings.iter().next().unwrap();
        assert_eq!(action.action.name.as_str(), "setCamera");
        let args = serde_json::to_value(action.args.as_ref().unwrap()).unwrap();
        assert_eq!(args["surfaceId"], surface_id);
        assert_eq!(args["camera"]["x"].as_f64(), fixture["frame"]["x"].as_f64());
        assert_eq!(args["camera"]["y"].as_f64(), fixture["frame"]["y"].as_f64());
        assert_eq!(args["camera"]["zoom"].as_f64(), fixture["frame"]["zoom"].as_f64());
        let surface = surface.expect("editable board");
        let Component::Surface(props) = &surface.component else { panic!("board surface") };
        let scene: semio_plugin::Board2dScene = semio_ui_scene::decode(props).unwrap();
        assert!(scene.interactive && scene.selectable_nodes && scene.selectable_edges && scene.selectable_handles);
        assert_eq!(scene.domain_id.as_deref(), Some(RULE_DOMAIN));
        let camera: serde_json::Value = serde_json::from_str(&scene.camera_json).unwrap();
        for key in ["x", "y", "zoom"] { assert_eq!(camera[key].as_f64(), fixture["camera"][key].as_f64()); }
        let selected: serde_json::Value = serde_json::from_str(&scene.selection_json).unwrap();
        assert_eq!(selected, serde_json::json!([fixture["loop"], "s1:ap"]));
        let lane = surface.children.iter().find(|child| child.key.as_str() == semio_ui_scene::Board2dSceneLane::Snapshot.body_key()).unwrap();
        let mut payload = String::new();
        let mut pending = vec![lane];
        while let Some(node) = pending.pop() {
            if let Component::Text(text) = &node.component { payload.push_str(&text.packed_payload()); }
            pending.extend(node.children.iter().rev());
        }
        let snapshot: serde_json::Value = serde_json::from_str(&payload).unwrap();
        let nodes = snapshot["nodes"].as_array().unwrap();
        for expected in fixture["nodes"].as_array().unwrap() {
            let node = nodes.iter().find(|node| node["id"] == expected["id"]).unwrap();
            assert_eq!((node["x"].as_f64().unwrap(), node["y"].as_f64().unwrap()), (expected["x"].as_f64().unwrap(), expected["y"].as_f64().unwrap()));
        }
        let handles: std::collections::HashSet<&str> = nodes.iter().flat_map(|node| node["handles"].as_array().unwrap().iter().map(|handle| handle["id"].as_str().unwrap())).collect();
        let edges = snapshot["edges"].as_array().unwrap();
        assert_eq!(edges.len(), count - first + 1);
        for (index, edge) in edges.iter().enumerate() {
            if index < count - first { assert_eq!(edge["id"], format!("e{}", first + index)); } else { assert_eq!(edge["id"], fixture["loop"]); }
            assert!(handles.contains(edge["source"].as_str().unwrap()));
            assert!(handles.contains(edge["target"].as_str().unwrap()));
        }
    }
}
