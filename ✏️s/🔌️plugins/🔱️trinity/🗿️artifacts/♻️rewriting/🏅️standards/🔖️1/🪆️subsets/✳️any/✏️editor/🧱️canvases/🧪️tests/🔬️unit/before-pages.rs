use super::*;
use semio_ui_contract::Component;

#[test]
fn editable_pages_keep_only_visible_selection_and_preserve_camera() {
    use crate::viewer::rewriting::{rule_canvas::{board_scene, editable_board_record_page}, rule_views::RuleView};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("before-pages.json")).unwrap();
    let count = fixture["edgeCount"].as_u64().unwrap() as usize;
    let nodes: Vec<NodeGraphNodeRecord> = fixture["nodes"].as_array().unwrap().iter().map(|row| NodeGraphNodeRecord { id: row["id"].as_str().unwrap().into(), x: row["x"].as_f64().unwrap(), y: row["y"].as_f64().unwrap(), ..Default::default() }).collect();
    let mut edges: Vec<_> = (0..count).map(|index| edge_record(&format!("e{index}"), ("a", None), ("b", None))).collect();
    edges.push(edge_record("loop", ("a", None), ("a", None)));
    let selected: Vec<String> = fixture["selected"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().into()).collect();
    let saved = RewritingWindowConfig { camera: Some(semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::graph::Camera { x: 7.0, y: 8.0, zoom: 2.0 }), ..Default::default() };
    for row in fixture["pages"].as_array().unwrap() {
        let mut view = semio_plugin::ViewModel::new(Locale::En, semio_plugin::Terminology::Native);
        view.window_id = fixture["window"].as_str().map(str::to_owned);
        view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: fixture["body"].as_str().unwrap().into(), node_key: fixture["window"].as_str().unwrap().into(), open: None, offset: row["index"].as_u64().unwrap() as u32, rows: 1 });
        let canvas = Canvas { directed_edges: DirectedEdges::All, selection: selected.clone(), editable: true, domain: GRAPH_DOMAIN, ..Default::default() };
        let (body, visible) = graph_surface(TRINITY_REWRITING_PLAY_SURFACE_BEFORE, nodes.clone(), edges.clone(), (0.0, 0.0, 1.0), &saved, canvas, Locale::En, "Before", &view, fixture["body"].as_str().unwrap()).unwrap();
        let expected: Vec<String> = row["visible"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().into()).collect();
        assert_eq!(visible, expected);
        let mut pending = vec![&body]; let mut surface = None; let mut control = None;
        while let Some(node) = pending.pop() {
            if matches!(&node.component, Component::Surface(_)) { surface = Some(node); }
            if node.key.as_str() == "trinity.rewriting.before.page" { control = Some(node); }
            pending.extend(node.children.iter());
        }
        assert!(control.is_some());
        let Component::Surface(props) = &surface.unwrap().component else { panic!("board") };
        let scene: semio_plugin::Board2dScene = semio_ui_scene::decode(props).unwrap();
        assert!(scene.interactive && scene.selectable_nodes && scene.selectable_edges);
        let camera: serde_json::Value = serde_json::from_str(&scene.camera_json).unwrap();
        assert_eq!((camera["x"].as_f64().unwrap(), camera["y"].as_f64().unwrap(), camera["zoom"].as_f64().unwrap()), (7.0, 8.0, 2.0));
        assert_eq!(serde_json::from_str::<Vec<String>>(&scene.selection_json).unwrap(), visible);
        assert_eq!(scene.selection_action.as_deref(), Some("applyBoardSelection"));
        assert_eq!(scene.domain_id.as_deref(), Some(GRAPH_DOMAIN));
        let index = row["index"].as_u64().unwrap() as usize;
        if index != 0 {
            let records = RuleView { nodes: nodes.clone(), edges: edges.clone(), marks: vec![], directed_edges: DirectedEdges::All };
            let page = editable_board_record_page(records, index);
            let expected = board_scene(page.view, scene.camera_json.clone(), true).unwrap();
            assert_eq!(scene.snapshot_json, expected.snapshot_json);
        }
    }
    let mut collision_nodes = nodes.clone();
    collision_nodes.push(NodeGraphNodeRecord { id: fixture["collision"]["offPageNode"].as_str().unwrap().into(), ..Default::default() });
    let mut view = semio_plugin::ViewModel::new(Locale::En, semio_plugin::Terminology::Native);
    view.window_id = fixture["window"].as_str().map(str::to_owned);
    let canvas = Canvas { directed_edges: DirectedEdges::All, selection: vec![fixture["collision"]["offPageNode"].as_str().unwrap().into(), fixture["collision"]["visibleHandle"].as_str().unwrap().into()], editable: true, domain: GRAPH_DOMAIN, ..Default::default() };
    let (_, visible) = graph_surface(TRINITY_REWRITING_PLAY_SURFACE_BEFORE, collision_nodes, edges, (0.0, 0.0, 1.0), &saved, canvas, Locale::En, "Before", &view, fixture["body"].as_str().unwrap()).unwrap();
    assert_eq!(visible, vec![fixture["collision"]["visibleHandle"].as_str().unwrap().to_owned()]);

}

#[test]
fn before_canvas_keeps_scrub_context_and_targets_only_the_visible_selection() {
    use semio_s_artifact_stdio_semio_graph::schema::snapshot::{GraphEdgeId, GraphNodeId, SemioGraphEdge, SemioGraphNode};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("before-pages.json")).unwrap();
    let count = fixture["edgeCount"].as_u64().unwrap() as usize;
    let mut graph = SemioGraphSnapshot::default();
    graph.nodes = fixture["nodes"].as_array().unwrap().iter().map(|row| {
        let mut node = SemioGraphNode { id: GraphNodeId::new(row["id"].as_str().unwrap()), ..Default::default() };
        node.position.x = row["x"].as_f64().unwrap(); node.position.y = row["y"].as_f64().unwrap(); node
    }).collect();
    graph.edges = (0..count).map(|index| SemioGraphEdge { id: GraphEdgeId::new(format!("e{index}")), source: GraphNodeId::new("a"), target: GraphNodeId::new("b"), ..Default::default() }).collect();
    let selection: Vec<String> = fixture["selected"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().into()).collect();
    let state = RewritingSnapshot::default(); let preview = PreviewStore::default(); let config = RewritingWindowConfig::default();
    let mut view = semio_plugin::ViewModel::new(Locale::En, semio_plugin::Terminology::Native);
    view.window_id = fixture["window"].as_str().map(str::to_owned);
    view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: fixture["body"].as_str().unwrap().into(), node_key: fixture["window"].as_str().unwrap().into(), open: None, offset: 1, rows: 1 });
    let context = PreviewCanvas { graph: &graph, state: &state, preview: &preview, config: &config, selection: &selection, locale: Locale::En, view: &view, body_key: fixture["body"].as_str().unwrap() };
    let body = before_canvas(&context).unwrap();
    let mut pending = vec![&body]; let mut toolbar = None; let mut surface = None;
    while let Some(node) = pending.pop() {
        if node.key.as_str() == "trinity-rewriting.before.rule" { toolbar = Some(node); }
        if matches!(&node.component, Component::Surface(_)) { surface = Some(node); }
        pending.extend(node.children.iter());
    }
    let button = toolbar.expect("selection action"); assert!(!button.disabled);
    let args = serde_json::to_value(button.bindings.iter().next().unwrap().args.as_ref().unwrap()).unwrap();
    assert_eq!(args["ids"], "[\"a\"]");
    let Component::Surface(props) = &surface.unwrap().component else { panic!("board") };
    let scene: semio_plugin::Board2dScene = semio_ui_scene::decode(props).unwrap();
    assert!(scene.interactive && !scene.browse);
    let camera: serde_json::Value = serde_json::from_str(&scene.camera_json).unwrap();
    assert_eq!((camera["x"].as_f64().unwrap(), camera["y"].as_f64().unwrap()), (487.5, 376.5));
}

#[test]
fn editable_pages_count_the_exact_interactive_payload_bytes() {
    use crate::viewer::rewriting::{rule_canvas::{board_scene, editable_board_record_page}, rule_views::RuleView};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("before-pages.json")).unwrap();
    let count = fixture["payloadStress"]["edgeCount"].as_u64().unwrap() as usize;
    let label = "x".repeat(fixture["payloadStress"]["labelBytes"].as_u64().unwrap() as usize);
    let nodes = vec![NodeGraphNodeRecord { id: "a".into(), ..Default::default() }];
    let edges: Vec<_> = (0..count).map(|index| { let mut edge = edge_record(&format!("e{index}"), ("a", None), ("a", None)); edge.label = Some(label.clone()); edge }).collect();
    let view = RuleView { nodes, edges, marks: vec![], directed_edges: Default::default() };
    let pages = editable_board_record_page(view.clone(), 0).pages;
    assert!(pages > 1);
    let mut rendered = 0;
    for index in 0..pages {
        let page = editable_board_record_page(view.clone(), index);
        rendered += page.view.edges.len();
        let scene = board_scene(page.view, "{}".into(), true).expect("interactive page must fit its exact payload budget");
        assert!(scene.snapshot_json.len() <= semio_ui_scene::SCENE_JSON_PAYLOAD_MAX_BYTES);
    }
    assert_eq!(rendered, count);
}

#[test]
fn clamped_scene_echoes_only_an_exact_generation() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("before-pages.json")).unwrap();
    let mut view = semio_plugin::ViewModel::new(Locale::En, semio_plugin::Terminology::Native);
    view.window_id = fixture["window"].as_str().map(str::to_owned);
    let body = fixture["body"].as_str().unwrap();
    view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: body.into(), node_key: fixture["window"].as_str().unwrap().into(), open: None, offset: 5, rows: 1 });
    view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: body.into(), node_key: "framework.board-page-generation.v1".into(), open: None, offset: 7, rows: 1 });
    let render = |view: &semio_plugin::ViewModel| {
        let canvas = Canvas { editable: true, domain: GRAPH_DOMAIN, ..Default::default() };
        let nodes = vec![NodeGraphNodeRecord { id: "a".into(), ..Default::default() }];
        let (surface, _) = graph_surface(TRINITY_REWRITING_PLAY_SURFACE_BEFORE, nodes, vec![], (0.0, 0.0, 1.0), &RewritingWindowConfig::default(), canvas, Locale::En, "Before", view, body).unwrap();
        let Component::Surface(props) = &surface.component else { panic!("clamped board") };
        let scene: semio_plugin::Board2dScene = semio_ui_scene::decode(props).unwrap();
        scene.page_resolution
    };
    assert_eq!(render(&view), Some(semio_ui_scene::BoardPageResolution { requested: 5, resolved: 0, generation: 7 }));
    view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: body.into(), node_key: "framework.board-page-generation.v1".into(), open: None, offset: 8, rows: 1 });
    assert_eq!(render(&view), None);
}

#[test]
fn rule_creation_targets_visible_nodes_in_graph_order() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("before-pages.json")).unwrap();
    for row in fixture["ruleAction"].as_array().unwrap() {
        let nodes: Vec<String> = serde_json::from_value(row["nodes"].clone()).unwrap();
        let visible: Vec<String> = serde_json::from_value(row["visible"].clone()).unwrap();
        let count = row["selectedCount"].as_u64().unwrap() as usize;
        let result = rule_selection_action(nodes.iter().map(String::as_str), &visible, count);
        let actual = match result {
            None => serde_json::json!({"mode": "disabled"}),
            Some(VisibleRuleSelection::Current) => serde_json::json!({"mode": "current"}),
            Some(VisibleRuleSelection::Page(ids)) => serde_json::json!({"mode": "page", "ids": serde_json::from_str::<Vec<String>>(&ids).unwrap()}),
        };
        assert_eq!(actual, row["expected"]);
    }
}
