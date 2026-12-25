//! 🧪️ The reusable `wfc-graph` window — projection, ports and the copy contract `wfc3d` depends on.

use semio_framework::InteractiveJobClassification;
use crate::editor::wfc2d::modes::edit::windows::graph::{commands, definition, graph_records, graph_selection, render, status_json, GraphCamera, GraphNodeMark, GraphNodeStatus, GraphOverlay, GraphEdgeView, GraphSlotView, SlotGraphView, WFC_GRAPH_BODY, WFC_GRAPH_PORT_IN, WFC_GRAPH_PORT_OUT, WFC_GRAPH_WINDOW};

/// 🧩️ A local view with no artifact behind it at all — the point of the trait is that this compiles.
struct TwoSlots;

impl SlotGraphView for TwoSlots {
    fn graph_slots(&self) -> Vec<GraphSlotView> {
        vec![
            GraphSlotView { id: "a".into(), x: 0.0, y: 0.0, width: 2.0, height: 2.0, pinned_tile_id: None },
            GraphSlotView { id: "b".into(), x: 4.0, y: 0.0, width: 2.0, height: 2.0, pinned_tile_id: Some("wall".into()) },
        ]
    }
    fn graph_edges(&self) -> Vec<GraphEdgeView> {
        vec![GraphEdgeView { id: "e".into(), from_slot_id: "a".into(), to_slot_id: "b".into(), relation: "adjacent".into() }]
    }
}

/// 🪪️ The window kind id and body key are the shared constants `wfc3d` copies verbatim.
#[test]
fn window_identity_is_the_shared_contract() {
    assert_eq!(WFC_GRAPH_WINDOW, "wfc-graph");
    assert_eq!(WFC_GRAPH_BODY, "wfc.graph");
    let definition = definition();
    assert_eq!(definition.id, WFC_GRAPH_WINDOW);
    assert_eq!(definition.body_key, WFC_GRAPH_BODY);
    assert!(definition.actions.is_empty(), "the graph verbs are whole-artifact commands");
    assert_eq!(commands().len(), 10);
}

/// 🚦️ Every verb is `Migrated`: a `BatchOnly` verb never reaches interactive dispatch and would be
/// dead in the pane.
#[test]
fn every_declared_verb_is_interactive() {
    for command in commands() {
        assert_eq!(command.semantics.execution.interactive_job, semio_framework::InteractiveJobClassification::Migrated, "{} is not interactive", command.id);
    }
}

/// 🕸️ One node per slot, one edge per adjacency, one in/out port pair each.
#[test]
fn projection_is_one_node_per_slot() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let (nodes, edges) = graph_records(&TwoSlots, &GraphOverlay::default());
    assert_eq!(nodes.len(), 2);
    assert_eq!(edges.len(), 1);
    assert_eq!(nodes[0].inputs.len(), 1);
    assert_eq!(nodes[0].outputs.len(), 1);
    assert_eq!(nodes[0].inputs[0].id, format!("a@{WFC_GRAPH_PORT_IN}"));
    assert_eq!(edges[0].source_port_id, format!("a@{WFC_GRAPH_PORT_OUT}"));
    assert_eq!(edges[0].target_port_id, format!("b@{WFC_GRAPH_PORT_IN}"));
    assert_eq!(edges[0].label.as_deref(), Some("adjacent"));
    assert!(nodes[1].label.as_deref().is_some_and(|label| label.contains("wall")), "a pinned slot says so in its caption");
}

/// 🖼️ The surface renders non-empty for a real view.
#[test]
fn render_produces_a_surface() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    render(&TwoSlots, GraphCamera::default(), "slot", &GraphOverlay { selection: vec!["a".into()], ..Default::default() }, semio_ui_locale::Locale::En).expect("the graph window renders");
}

/// 🎯️ Nodes and edges are never highlighted together: a picked node wins, a lone picked edge switches the canvas to edges.
#[test]
fn the_canvas_highlights_one_kind_of_pick() {
    let edge = TwoSlots.graph_edges().remove(0).id;
    let picked = format!("edge:{edge}");
    assert_eq!(graph_selection(&TwoSlots, &["a".into(), picked.clone()]), (vec!["a".to_string()], None));
    assert_eq!(graph_selection(&TwoSlots, std::slice::from_ref(&picked)), (vec![edge], Some("edge")));
    assert_eq!(graph_selection(&TwoSlots, &["tile:x".into()]), (Vec::new(), None));
}

/// 📶️ Only nodes a run works on carry a status badge.
#[test]
fn status_badges_name_the_active_slot_the_wave_and_the_contradiction() {
    let mark = |status| GraphNodeMark { caption: String::new(), icon: None, status };
    let overlay = GraphOverlay { marks: [("a".to_string(), mark(GraphNodeStatus::Active)), ("b".to_string(), mark(GraphNodeStatus::Wave)), ("c".to_string(), mark(GraphNodeStatus::Contradiction("none".into()))), ("d".to_string(), mark(GraphNodeStatus::Idle))].into_iter().collect(), ..Default::default() };
    let found: serde_json::Value = serde_json::from_str(&status_json(&overlay).unwrap()).unwrap();
    assert_eq!(found, serde_json::json!({"a": {"status": "computing"}, "b": {"status": "queued"}, "c": {"status": "error", "message": "none"}}));
    assert_eq!(status_json(&GraphOverlay::default()), None);
}
