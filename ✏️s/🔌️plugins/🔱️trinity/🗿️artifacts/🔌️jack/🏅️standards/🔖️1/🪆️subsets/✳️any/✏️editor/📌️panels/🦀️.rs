//! 🧩️ Closely related Jack editor components.

pub mod document {
//! 📄️ Trinity Jack app — Document panel (node/edge tree).

use crate::editor::jack::terminology::TrinityJackLabels;

use semio_plugin::{Buildable, HasBase};
use semio_plugin::{PanelTreeBuilder, TreeWindows};
use semio_ui_contract as ui;

//#region 🔖️Render
/// 🕹️ One `"ast"`-domain pick row: keyed by the node's RAW document id (matching `interaction_topology`
/// and the node-graph surface's own pick targets, so a click here and a click on the canvas land in the
/// same selection) and marked with the domain's `"node"` granularity. The tree-level
/// `.interaction_domain(...)` binding carries the dispatch, so the row itself binds no action and spends
/// no `UiValue` arena — which is what lets a full window of rows exist at all.
fn node_row(node: &semio_s_artifact_trinity_jack_graph_query::JackContentNodeView<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let label = crate::editor::jack::ui_label(node.presented_label())?;
    let granularity = semio_plugin::UiText::try_from_str("node").ok_or_else(|| semio_plugin::PluginAssemblyError::new("trinity.document.granularity", "the fixed pick granularity exceeds its UI bound"))?;
    let mut builder = ui::tree_item(label)
        .try_id(node.id.to_string())
        .map_err(|_| semio_plugin::PluginAssemblyError::new("trinity.document.node-id", "the node row id exceeds its UI bound"))?
        .granularity(granularity);
    if !node.kind.is_empty() {
        builder = builder.description(semio_plugin::UiText::try_from_str(node.kind).ok_or_else(|| semio_plugin::PluginAssemblyError::new("trinity.document.node-kind", "the node kind exceeds its UI bound"))?);
    }
    builder.try_build().map_err(|_| semio_plugin::PluginAssemblyError::new("trinity.document.node", "the node row exceeds its UI bound"))
}

fn edge_row(edge: &semio_s_artifact_trinity_jack_graph_query::JackContentEdgeView<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let label = crate::editor::jack::ui_label(format!("{}{} → {}{}",edge.source,edge.source_port.map(|port|format!("@{port}")).unwrap_or_default(),edge.target,edge.target_port.map(|port|format!("@{port}")).unwrap_or_default()))?;
    semio_plugin::tree_item(format!("trinity-document.edge.{}", edge.id), label)
}

pub fn render(content: &dyn semio_s_artifact_trinity_jack_graph_query::JackContentVisual, _cfg: &semio_plugin::NoConfig, labels: &TrinityJackLabels, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let (node_count,edge_count)=content.visual_counts();
    let nodes:Vec<_>=(0..node_count).filter_map(|index|content.node_view(index)).collect();
    let edges:Vec<_>=(0..edge_count).filter_map(|index|content.edge_view(index)).collect();
    PanelTreeBuilder::new("trinity-document")?
        .window_section(windows, "trinity-document.nodes", Some(crate::editor::jack::ui_label(labels.pieces.as_str())?), true, &nodes, node_row)?
        .window_section(windows, "trinity-document.edges", Some(crate::editor::jack::ui_label(labels.connections.as_str())?), false, &edges, edge_row)?
        .interaction_domain(crate::editor::jack::TRINITY_JACK_PLAY_CONTROLLER_ID, "ast")?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests

}

pub mod catalogue {
//! 📚️ Trinity Jack app — Catalogue panel (fixture presets, example queries, manifest kinds).

use crate::editor::jack::terminology::TrinityJackLabels;
use semio_plugin::{tree_item, tree_item_with_action, ui_node_list, PanelTreeBuilder, TreeWindows};

//#region 🔖️Render
/// 📚️ One bundled graph fixture the catalogue can load.
struct GraphExample {
    id: &'static str,
    label: &'static str,
}

/// 📚️ One canned Jack query the catalogue can run.
struct ExampleQuery {
    id: &'static str,
    label: &'static str,
    query: &'static str,
}

const GRAPH_EXAMPLES: [GraphExample; 2] = [GraphExample { id: "nakagin", label: "Nakagin — Table" }, GraphExample { id: "branch-chain", label: "Branch — Graph" }];

const EXAMPLES: [ExampleQuery; 8] = [
    ExampleQuery { id: "where-or", label: "Where Or", query: "MATCH (a:Piece) WHERE a.name = 't_f0_b_c0' OR a.name = 't_f0_b_c1' RETURN a.name" },
    ExampleQuery { id: "return-graph", label: "Return Graph", query: "MATCH (a:Piece)-[r:Connection]->(b:Piece) WHERE a.name = 'b' RETURN a, r, b" },
    ExampleQuery { id: "set-label", label: "Set Label", query: "MATCH (a:Piece) WHERE a.name = 'b' SET a.label = 'demo-label'" },
    ExampleQuery { id: "set-position", label: "Set Position", query: "MATCH (a:Piece) WHERE a.name = 'b' SET a.x = 300, a.y = 120" },
    ExampleQuery { id: "create-node", label: "Create Node", query: "CREATE (n:Piece)" },
    ExampleQuery { id: "create-edge", label: "Create Edge", query: "MATCH (a:Piece), (b:Piece) WHERE a.name = 'b' AND b.name != 'b' CREATE (a)-[:Connection]->(b)" },
    ExampleQuery { id: "delete-leaf", label: "Delete Leaf", query: "MATCH (n:Piece) WHERE n.name = 'b' DELETE n" },
    ExampleQuery { id: "merge-edge", label: "Merge Edge", query: "MERGE (x:Piece)-[:Connection]->(y:Piece)" },
];

fn graph_example_row(preset: &GraphExample) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let args = crate::editor::jack::ui_value_map([("exampleId", crate::editor::jack::ui_value_text(preset.id)?)])?;
    tree_item_with_action(
        format!("trinity-jack-catalogue.graph-example.{}", preset.id),
        crate::editor::jack::ui_label(preset.label)?,
        Some(crate::editor::jack::commands::set_active_example::preset_query(preset.id).into()),
        crate::editor::jack::jack_action("setActiveExample", Some(args))?,
    )
}

fn example_row(example: &ExampleQuery) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let args = crate::editor::jack::ui_value_map([("query", crate::editor::jack::ui_value_text(example.query)?)])?;
    tree_item_with_action(format!("trinity-jack-catalogue.example.{}", example.id), crate::editor::jack::ui_label(example.label)?, Some(example.query.into()), crate::editor::jack::jack_action("runQuery", Some(args))?)
}

pub fn render(labels: &TrinityJackLabels, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let kind_items = ui_node_list([
        tree_item("trinity-jack-catalogue.piece", crate::editor::jack::ui_label(labels.piece.as_str())?),
        tree_item("trinity-jack-catalogue.connection", crate::editor::jack::ui_label(labels.connection.as_str())?),
        tree_item("trinity-jack-catalogue.connector", crate::editor::jack::ui_label(labels.connector.as_str())?),
    ])?;
    PanelTreeBuilder::new("trinity-jack-catalogue")?
        .window_section(windows, "trinity-jack-catalogue.graph-examples", Some(crate::editor::jack::ui_label(labels.graph_examples.as_str())?), true, &GRAPH_EXAMPLES, graph_example_row)?
        .window_section(windows, "trinity-jack-catalogue.examples", Some(crate::editor::jack::ui_label(labels.example_queries.as_str())?), true, &EXAMPLES, example_row)?
        .section("trinity-jack-catalogue.kinds", Some(crate::editor::jack::ui_label(labels.manifest_kinds.as_str())?), false, kind_items)?
        .build()
}
//#endregion 🔖️Render

}

pub mod inspection {
//! 🔍️ Trinity Jack app — Inspection panel (selected node geometry/identity fields).
//!
//! 🕹️ ticket `26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM`: node selection is now
//! framework-owned (`InteractionView`), but `ArtifactApp::render` was NOT given an `interaction`
//! parameter (only `handle`/`copy_fragment`/`cut_operations` were, per the W3b plugin-SDK pass) —
//! see `semio_plugin::ArtifactApp::render`'s signature. A per-selection details form built
//! purely inside `render` therefore has no data source anymore; this panel degrades to a static
//! prompt until a future wave either threads interaction state through `render` or restructures this
//! panel as an `interaction_domain`-bound tree the client filters by presence. Flagged, not silently
//! dropped.

use crate::editor::jack::ui_label;
use semio_plugin::{tree_item_desc, ui_node_list, BuiltNode, PanelTreeBuilder, UiAssemblyResult};

pub fn render() -> UiAssemblyResult<BuiltNode> {
    let prompt = ui_label("Select one or more pieces")?;
    let section_label = ui_label("Inspection")?;
    let items = ui_node_list([tree_item_desc("trinity-inspector.prompt", prompt, None)])?;
    PanelTreeBuilder::new("trinity-inspector")?.section("trinity-inspector.empty", Some(section_label), true, items)?.build()
}

}

