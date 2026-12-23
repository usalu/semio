//! 🧪️ The reusable `wfc-graph` window — projection, ports and the copy contract `wfc3d` depends on.

use semio_framework::InteractiveJobClassification;
use crate::editor::wfc3d::modes::edit::windows::graph::{commands, definition, graph_records, render, run_caption, status_json, GraphCamera, GraphEdgeView, GraphRun, GraphRunPhase, GraphSlotView, SlotGraphView, WFC_GRAPH_BODY, WFC_GRAPH_PORT_IN, WFC_GRAPH_PORT_OUT, WFC_GRAPH_WINDOW};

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
    let (nodes, edges) = graph_records(&TwoSlots, &GraphRun::default(), semio_ui_locale::Locale::En);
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
    render(&TwoSlots, GraphCamera::default(), &["slot:a".into()], &GraphRun::default(), semio_ui_locale::Locale::En).expect("the graph window renders");
}

/// 🎬️ Two steps of a run draw two different scenes, and each state is said in words in both languages.
#[test]
fn the_scene_changes_between_the_steps_of_a_run() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use semio_ui_locale::Locale;
    let open = GraphRun { phase: GraphRunPhase::Solving, open: [("a".to_string(), 3)].into(), ..GraphRun::default() };
    let decided = GraphRun { phase: GraphRunPhase::Paused, collapsed: [("a".to_string(), "roof".to_string())].into(), active: Some("a".into()), ..GraphRun::default() };
    let label = |run: &GraphRun, locale| graph_records(&TwoSlots, run, locale).0[0].label.clone().unwrap();
    assert_eq!(label(&open, Locale::En), "a · Candidates: 3");
    assert_eq!(label(&decided, Locale::En), "▶ a · Collapsed: roof · just decided");
    assert_eq!(label(&decided, Locale::De), "▶ a · Festgelegt: roof · gerade entschieden");
    assert_eq!(graph_records(&TwoSlots, &open, Locale::De).0[1].label.as_deref(), Some("b · 📌 Angeheftet: wall"));
    assert_eq!(run_caption(&TwoSlots, &open, Locale::En), "Solving · Collapsed: 0 · Pinned: 1 · Slots: 2");
    assert_eq!(run_caption(&TwoSlots, &decided, Locale::De), "Pausiert · Festgelegt: 1 · Angeheftet: 1 · Slots: 2 · zuletzt: a");
    assert_eq!(status_json(&open, Locale::En), None);
    assert!(status_json(&decided, Locale::En).is_some_and(|status| status.contains("computing")));
    let scene = |run: &GraphRun| semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(render(&TwoSlots, GraphCamera::default(), &[], run, Locale::En).expect("renders"))).expect("the fixture tree projects");
    assert_ne!(scene(&open), scene(&decided));
}
