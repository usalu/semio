use super::*;
use semio_s_artifact_stdio_semio_graph::schema::snapshot::{GraphEdgeId, GraphNodeId, SemioGraphEdge, SemioGraphNode};
use semio_ui_contract::Component;

#[test]
fn after_paging_keeps_parallel_edges_and_exact_window_controls() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("after-pages.json")).unwrap();
    let count = fixture["edgeCount"].as_u64().unwrap() as usize;
    let mut graph = SemioGraphSnapshot::default();
    graph.nodes = fixture["nodes"].as_array().unwrap().iter().map(|row| {
        let mut node = SemioGraphNode { id: GraphNodeId::new(row["id"].as_str().unwrap()), ..Default::default() };
        node.position.x = row["x"].as_f64().unwrap();
        node.position.y = row["y"].as_f64().unwrap();
        node
    }).collect();
    graph.edges = (0..count).map(|index| SemioGraphEdge { id: GraphEdgeId::new(format!("e{index}")), source: GraphNodeId::new("a"), target: GraphNodeId::new("b"), ..Default::default() }).collect();
    graph.edges.push(SemioGraphEdge { id: GraphEdgeId::new(fixture["loop"].as_str().unwrap()), source: GraphNodeId::new("a"), target: GraphNodeId::new("a"), ..Default::default() });
    let state = RewritingSnapshot::default();
    let preview = PreviewStore::default();
    let config = RewritingWindowConfig::default();
    for window in fixture["windows"].as_array().unwrap() {
        let window = window.as_str().unwrap();
        let mut view = semio_plugin::ViewModel::new(Locale::En, semio_plugin::Terminology::Native);
        view.window_id = Some(window.into());
        view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: fixture["body"].as_str().unwrap().into(), node_key: window.into(), open: None, offset: 1, rows: 1 });
        let context = PreviewCanvas { graph: &graph, state: &state, preview: &preview, config: &config, selection: &[], locale: Locale::En, view: &view, body_key: fixture["body"].as_str().unwrap() };
        let result = after_canvas(&context).unwrap();
        let mut pending = vec![&result];
        let (mut surface, mut previous, mut page_label, mut step) = (None, None, None, false);
        while let Some(node) = pending.pop() {
            if matches!(&node.component, Component::Surface(_)) { surface = Some(node); }
            if node.key.as_str() == "trinity.rewriting.after.previous" { previous = Some(node); }
            if node.key.as_str() == "trinity-rewriting.after.step" { step = true; }
            if node.key.as_str() == "trinity.rewriting.after.page" { page_label = Some(node); }
            pending.extend(node.children.iter());
        }
        assert!(step, "step scrub controls remain visible");
        let args = serde_json::to_value(previous.expect("page control").bindings.iter().next().unwrap().args.as_ref().unwrap()).unwrap();
        assert_eq!(args["windowId"], window);
        assert_eq!(args["page"], 0);
        assert_eq!(page_label.expect("page label").accessibility.live, semio_ui_contract::Liveness::Polite);
        let surface = surface.expect("admitted board");
        let Component::Surface(props) = &surface.component else { panic!("board surface") };
        let scene: semio_plugin::Board2dScene = semio_ui_scene::decode(props).unwrap();
        assert!(!scene.interactive && scene.browse);
        let camera: serde_json::Value = serde_json::from_str(&scene.camera_json).unwrap();
        assert_eq!((camera["x"].as_f64().unwrap(), camera["y"].as_f64().unwrap()), (487.5, 376.5));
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
        let edges = snapshot["edges"].as_array().unwrap();
        assert!(edges.iter().any(|edge| edge["id"] == fixture["loop"]));
        assert!(edges.iter().any(|edge| edge["id"] == format!("e{}", count - 1)));
        let (nodes, edges) = working_records(&graph);
        let step = std::sync::Arc::new(Step { matches: vec![], effects: vec![Effect::SetProperty { target: Target::Edge(fixture["loop"].as_str().unwrap().into()), property: "weight".into(), value: None }] });
        let (nodes, edges, marks, _) = replay(nodes, edges, &[step], Locale::En);
        let canvas = Canvas { directed_edges: DirectedEdges::All, marks, selection: vec![], editable: false, domain: GRAPH_DOMAIN };
        let (marked, _) = graph_surface(TRINITY_REWRITING_PLAY_SURFACE_AFTER, nodes, edges, (0.0, 0.0, 1.0), &config, canvas, Locale::En, "After", &view, fixture["body"].as_str().unwrap()).unwrap();
        let mut pending = vec![&marked];
        let mut marked_surface = None;
        while let Some(node) = pending.pop() {
            if matches!(&node.component, Component::Surface(_)) { marked_surface = Some(node); }
            pending.extend(node.children.iter());
        }
        let lane = marked_surface.unwrap().children.iter().find(|child| child.key.as_str() == semio_ui_scene::Board2dSceneLane::Snapshot.body_key()).unwrap();
        let mut payload = String::new();
        let mut pending = vec![lane];
        while let Some(node) = pending.pop() {
            if let Component::Text(text) = &node.component { payload.push_str(&text.packed_payload()); }
            pending.extend(node.children.iter().rev());
        }
        let marked: serde_json::Value = serde_json::from_str(&payload).unwrap();
        let loop_edge = marked["edges"].as_array().unwrap().iter().find(|edge| edge["id"] == fixture["loop"]).unwrap();
        assert_eq!(loop_edge["edgeKind"], "matched-directed");
    }
}

#[test]
fn ordinary_after_retains_its_configured_camera_and_interactive_navigation() {
    let config = RewritingWindowConfig { camera: Some(semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::graph::Camera { x: 7.0, y: 8.0, zoom: 2.0 }), ..Default::default() };
    let view = semio_plugin::ViewModel::new(Locale::En, semio_plugin::Terminology::Native);
    let nodes = vec![NodeGraphNodeRecord { id: "a".into(), ..Default::default() }];
    let (surface, _) = graph_surface(TRINITY_REWRITING_PLAY_SURFACE_AFTER, nodes, vec![], (0.0, 0.0, 1.0), &config, Canvas { editable: false, domain: GRAPH_DOMAIN, ..Default::default() }, Locale::En, "After", &view, TRINITY_REWRITING_PLAY_BODY_AFTER).unwrap();
    let Component::Surface(props) = &surface.component else { panic!("ordinary board") };
    let scene: semio_plugin::Board2dScene = semio_ui_scene::decode(props).unwrap();
    assert!(scene.interactive && scene.browse);
    let camera: serde_json::Value = serde_json::from_str(&scene.camera_json).unwrap();
    assert_eq!((camera["x"].as_f64().unwrap(), camera["y"].as_f64().unwrap(), camera["zoom"].as_f64().unwrap()), (7.0, 8.0, 2.0));
}

#[test]
fn preview_prefix_retains_physical_edges_and_authored_coordinates() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("after-replay.json")).unwrap();
    let node_rows = |rows: &serde_json::Value| serde_json::from_value::<Vec<(String, f64, f64)>>(rows.clone()).unwrap();
    let nodes: Vec<_> = node_rows(&fixture["nodes"]).into_iter().map(|(id, x, y)| NodeGraphNodeRecord {
        id, x, y, ..Default::default()
    }).collect();
    let edges: Vec<_> = serde_json::from_value::<Vec<(String, String, String)>>(fixture["edges"].clone()).unwrap()
        .into_iter().map(|(id, source, target)| edge_record(&id, (&source, None), (&target, None))).collect();
    let mut steps = Vec::new();
    for frame in fixture["frames"].as_array().unwrap() {
        let effect = if let Some(position) = frame["move"].as_array() {
            Effect::Move { node: "a".into(), x: position[0].as_f64().unwrap(), y: position[1].as_f64().unwrap() }
        } else {
            Effect::DeleteEdge(frame["remove"].as_str().unwrap().into())
        };
        steps.push(std::sync::Arc::new(Step { matches: vec![], effects: vec![effect] }));
        let (shown_nodes, shown_edges, _, _) = replay(nodes.clone(), edges.clone(), &steps, Locale::En);
        assert_eq!(shown_nodes.into_iter().map(|node| (node.id, node.x, node.y)).collect::<Vec<_>>(), node_rows(&frame["nodes"]));
        assert_eq!(shown_edges.into_iter().map(|edge| edge.id).collect::<Vec<_>>(), serde_json::from_value::<Vec<String>>(frame["edges"].clone()).unwrap());
    }
}
