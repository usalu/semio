//! 🧪️ Unit tests of the `panels` leaves.

mod artifact {
use super::super::artifact::*;
use crate::editor::equation::unit_tests::context::{math_app, render as render_body};
use crate::{EquationEdge, EquationGeometry, EquationGraph, EquationNode, EquationPoint};
use semio_plugin::{BuiltNode, Component, PanelGroup, PanelTabKind, TreeWindowRequest, TreeWindows, ViewModel, FRAMEWORK_PANEL_TAB_ARTIFACT_ID, INTERACTION_SELECT_ACTION_ID};

const OVERSIZED: usize = 200;

fn view() -> ViewModel {
    ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
}

fn graph(nodes: usize, edges: usize) -> EquationGraph {
    EquationGraph {
        directed: true,
        nodes: (0..nodes).map(|index| EquationNode { id: format!("node-{index:03}"), label: format!("N{index}"), x: index as f64, y: 0.0 }).collect(),
        edges: (0..edges).map(|index| EquationEdge { id: format!("edge-{index:03}"), source: format!("node-{:03}", index % nodes.max(1)), target: format!("node-{:03}", (index + 1) % nodes.max(1)) }).collect(),
        algorithm: "topo".into(),
        algorithm_seed: None,
    }
}

fn geometry(points: usize) -> EquationGeometry {
    EquationGeometry { points: (0..points).map(|index| EquationPoint { x: index as f64, y: 1.0 }).collect() }
}

fn window_request(node_key: &str, open: Option<bool>, offset: u32, rows: u32) -> TreeWindowRequest {
    TreeWindowRequest { body_key: MATH_PLAY_BODY_ARTIFACT.into(), node_key: node_key.into(), open, offset, rows }
}

fn find<'a>(root: &'a BuiltNode, key: &str) -> &'a BuiltNode {
    fn walk<'a>(node: &'a BuiltNode, key: &str) -> Option<&'a BuiltNode> {
        if node.key.as_str() == key {
            return Some(node);
        }
        node.children.iter().find_map(|child| walk(child, key))
    }
    walk(root, key).unwrap_or_else(|| panic!("no node keyed {key}"))
}

fn extent(node: &BuiltNode) -> (u32, u32) {
    let window = match &node.component {
        Component::TreeSection(props) => props.window,
        _ => None,
    };
    let window = window.unwrap_or_else(|| panic!("{} stamps no window", node.key.as_str()));
    (window.total, window.offset)
}

fn no_row_bindings(node: &BuiltNode) {
    for child in node.children.iter() {
        assert!(child.bindings.is_empty(), "{} must carry no binding of its own", child.key.as_str());
        no_row_bindings(child);
    }
}

fn render_with(graph: &EquationGraph, geometry: &EquationGeometry, windows: &TreeWindows<'_>) -> BuiltNode {
    render(graph, geometry, labels(&view()), windows).expect("the artifact tree builds")
}

#[test]
fn definition_is_the_first_workbench_artifact_tab_bound_to_this_body_key() {
    let definition = definition();
    assert!(matches!(&definition.kind, PanelTabKind::App(id) if id == FRAMEWORK_PANEL_TAB_ARTIFACT_ID));
    assert_eq!(definition.id(), FRAMEWORK_PANEL_TAB_ARTIFACT_ID);
    assert!(matches!(definition.group, PanelGroup::Workbench));
    assert_eq!(definition.body_key.as_deref(), Some(MATH_PLAY_BODY_ARTIFACT));
    let manifest = crate::editor::equation::create_equation_app();
    assert!(matches!(manifest.panel_tabs.first().map(|tab| &tab.kind), Some(PanelTabKind::App(id)) if id == FRAMEWORK_PANEL_TAB_ARTIFACT_ID));
}

#[test]
fn the_tree_lists_entity_rows_with_one_tree_level_interaction_select_and_no_row_bindings() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let model = ViewModel { tree_windows: vec![window_request(MATH_PLAY_ARTIFACT_EDGES, Some(true), 0, 32), window_request(MATH_PLAY_ARTIFACT_POINTS, Some(true), 0, 32)], ..view() };
    let tree = render_with(&graph(3, 2), &geometry(2), &TreeWindows::for_body(&model, MATH_PLAY_BODY_ARTIFACT));
    assert_eq!(tree.bindings.len(), 1);
    assert_eq!(tree.bindings.iter().next().expect("the tree binding").action.name.as_str(), INTERACTION_SELECT_ACTION_ID);
    let Component::Tree(props) = &tree.component else { panic!("the root is a tree") };
    assert_eq!(props.interaction_domain.as_deref(), Some(MATH_PLAY_INTERACTION_DOMAIN));
    no_row_bindings(&tree);
    for (section, granularity, ids) in [(MATH_PLAY_ARTIFACT_NODES, "node", vec!["node-000", "node-001", "node-002"]), (MATH_PLAY_ARTIFACT_EDGES, "edge", vec!["edge-000", "edge-001"]), (MATH_PLAY_ARTIFACT_POINTS, "point", vec!["point-0", "point-1"])] {
        let rows = find(&tree, section);
        assert_eq!(rows.children.iter().map(|row| row.key.as_str().to_string()).collect::<Vec<_>>(), ids);
        for row in rows.children.iter() {
            let Component::TreeItem(props) = &row.component else { panic!("{} is not a tree row", row.key.as_str()) };
            assert_eq!(props.granularity.as_ref().map(semio_plugin::UiText::as_str), Some(granularity));
        }
    }
}

#[test]
fn an_empty_document_shows_only_empty_state_hints() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let tree = render_with(&graph(0, 0), &geometry(0), &TreeWindows::unhosted());
    for section in [MATH_PLAY_ARTIFACT_NODES, MATH_PLAY_ARTIFACT_EDGES, MATH_PLAY_ARTIFACT_POINTS] {
        assert!(find(&tree, section).children.len() <= 1, "{section} holds at most its hint");
    }
}

#[test]
fn labels_resolve_in_english_and_german() {
    let german = ViewModel::new(semio_ui_locale::Locale::De, semio_ui_locale::Terminology::Native);
    assert_eq!((labels(&view()).nodes.as_str(), labels(&view()).edges.as_str(), labels(&view()).points.as_str()), ("Nodes", "Edges", "Points"));
    assert_eq!((labels(&german).nodes.as_str(), labels(&german).edges.as_str(), labels(&german).points.as_str()), ("Knoten", "Kanten", "Punkte"));
}

#[test]
fn an_oversized_document_stamps_the_full_total_and_materialises_at_most_its_slice() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let tree = render_with(&graph(OVERSIZED, 0), &geometry(0), &TreeWindows::unhosted());
    let nodes = find(&tree, MATH_PLAY_ARTIFACT_NODES);
    assert_eq!(extent(nodes), (OVERSIZED as u32, 0));
    assert!(nodes.children.len() < OVERSIZED, "only the first-paint slice is materialised: {}", nodes.children.len());
}

#[test]
fn a_closed_section_stamps_its_total_and_builds_no_children() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let model = ViewModel { tree_windows: vec![window_request(MATH_PLAY_ARTIFACT_NODES, Some(false), 0, 32)], ..view() };
    let tree = render_with(&graph(OVERSIZED, 0), &geometry(0), &TreeWindows::for_body(&model, MATH_PLAY_BODY_ARTIFACT));
    let nodes = find(&tree, MATH_PLAY_ARTIFACT_NODES);
    assert_eq!(extent(nodes), (OVERSIZED as u32, 0));
    assert_eq!(nodes.children.len(), 0);
}

#[test]
fn a_window_request_materialises_exactly_its_slice_keyed_by_the_raw_id() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let model = ViewModel { tree_windows: vec![window_request(MATH_PLAY_ARTIFACT_NODES, Some(true), 120, 5)], ..view() };
    let tree = render_with(&graph(OVERSIZED, 0), &geometry(0), &TreeWindows::for_body(&model, MATH_PLAY_BODY_ARTIFACT));
    let nodes = find(&tree, MATH_PLAY_ARTIFACT_NODES);
    assert_eq!(extent(nodes), (OVERSIZED as u32, 120));
    assert_eq!(nodes.children.iter().map(|row| row.key.as_str().to_string()).collect::<Vec<_>>(), (120..125).map(|index| format!("node-{index:03}")).collect::<Vec<_>>());
}

#[test]
fn the_topology_registers_exactly_the_row_ids_with_edges_under_their_source_node() {
    let topology = interaction_topology(&graph(3, 2), &geometry(2));
    let ordered = &topology.domains.get(MATH_PLAY_INTERACTION_DOMAIN).expect("the equation domain").ordered;
    assert_eq!(ordered.iter().map(|entry| entry.id.as_str()).collect::<Vec<_>>(), ["node-000", "node-001", "node-002", "edge-000", "edge-001", "point-0", "point-1"]);
    assert_eq!(ordered.iter().find(|entry| entry.id == "edge-001").and_then(|entry| entry.parent.as_deref()), Some("node-001"));
    let declared = interaction_definition();
    assert_eq!(declared.id, MATH_PLAY_INTERACTION_DOMAIN);
    assert!(ordered.iter().all(|entry| declared.granularities.iter().any(|granularity| granularity.id == entry.granularity)));
}

#[semio_framework_async_macros::async_test]
async fn the_mounted_app_renders_the_artifact_body_with_the_document_entities() {
    let mut app = math_app().await;
    let json = render_body(&mut app, MATH_PLAY_BODY_ARTIFACT).await;
    app.close();
    assert!(json.contains("Nodes") && json.contains("Edges") && json.contains("Points"), "{json}");
    assert!(!json.contains("activation"), "the artifact tree owns no activation target: {json}");
}

#[semio_framework_async_macros::async_test]
async fn the_artifact_panel_is_only_the_artifact_tree() {
    let mut app = math_app().await;
    crate::editor::equation::unit_tests::context::dispatch(&mut app, crate::editor::equation::EquationCommand::AddNode(crate::editor::equation::commands::add_node::AddNode { x: 1.0, y: 2.0 })).await;
    let json = render_body(&mut app, MATH_PLAY_BODY_ARTIFACT).await;
    app.close();
    assert!(json.contains("treeItem"), "{json}");
}
}
