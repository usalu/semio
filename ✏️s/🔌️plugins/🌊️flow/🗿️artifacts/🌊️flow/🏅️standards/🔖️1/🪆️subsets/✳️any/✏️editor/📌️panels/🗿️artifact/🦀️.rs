//! 📄️ Flow play app panel — the document tree: widgets and synapses of the current snapshot.

use crate::editor::flow::terminology::FlowPlayLabels;
use crate::editor::flow::editor_vocabulary::{flow_graph_edge_target_id, flow_graph_node_target_id, pick_item, FLOW_INTERACTION_GRAPH, FLOW_PLAY_APP_ID};
use crate::schema::{widget_id, widget_kind_label, widget_tree_label};
use crate::FlowSnapshot;
use semio_framework_value::DslValue;
use semio_s_artifact_flow_flow_schema::FLOW_FRAME_KIND;
use semio_ui_contract::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::TreeWindows;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;

/// 🏷️ Converts document-tree titles into the panel builder's `Label`.
fn ui_label(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<Label> {
    Label::try_from(value.as_ref().to_string()).map_err(|error| PluginAssemblyError::new("ui.document", error))
}

//#region 🔖️Constants
pub const FLOW_PLAY_BODY_ARTIFACT: &str = "flow.play.artifact";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(FLOW_PLAY_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: item ids are the SAME canonical
/// `flow_graph_node_target_id`/`flow_graph_edge_target_id` targets `FlowPlayApp::interaction_topology`
/// declares for the "graph" domain — the framework stamps this tree's selection/hover presence from
/// that domain (`.interaction_domain`) and prunes stale ids through that same topology, so no per-item
/// click action is declared here anymore (clicks are translated into `interactionSelect` generically)?.
///
/// 🪟️ Both sections are windowed: the host's `TreeWindows` decide which slice of an unbounded widget
/// or synapse list this render materialises, and every section stamps its full `total`.
pub fn render(snapshot: &FlowSnapshot, labels: &FlowPlayLabels, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let live=snapshot.read_source().map_err(|error|PluginAssemblyError::new("flow.source",error.into_message()))?;
    render_live(&live, "[]", semio_plugin::Locale::En, labels, windows)
}

pub fn render_live(live: &dyn semio_framework_artifact_flow_flow::FlowSnapshotSource, annotations: &str, locale: semio_plugin::Locale, labels: &FlowPlayLabels, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let notes = outline(annotations, locale);
    let mut builder = PanelTreeBuilder::new("flow-play-document")?
        .window_section_or_placeholder(
            windows,
            "flow-play-document.widgets",
            Some(ui_label(labels.widgets.as_str())?),
            true,
            live.widgets(),
            |widget| pick_item(flow_graph_node_target_id(widget_id(widget)), ui_label(widget_tree_label(widget))?, Some(widget_kind_label(widget).into()), "node"),
            labels.none_placeholder.as_str(),
        )?
        .window_section_or_placeholder(
            windows,
            "flow-play-document.synapses",
            Some(ui_label(labels.synapses.as_str())?),
            false,
            live.synapses(),
            |synapse| pick_item(flow_graph_edge_target_id(&synapse.id), ui_label(format!("{} → {}", synapse.from, synapse.to))?, Some(format!("{} → {}", synapse.from_port, synapse.to_port)), "edge"),
            labels.none_placeholder.as_str(),
        )?;
    if !notes.is_empty() {
        let title = semio_plugin::surface_name(locale, "Comments and frames", "Kommentare und Rahmen");
        builder = builder.window_section(windows, "flow-play-document.annotations", Some(ui_label(title)?), true, &notes, |(id, name, kind)| pick_item(flow_graph_node_target_id(id), ui_label(name)?, Some(kind.clone()), "node"))?;
    }
    builder.interaction_domain(FLOW_PLAY_APP_ID, FLOW_INTERACTION_GRAPH)?.build()
}

/// 🗒️ One outline row per comment and frame `json` lists: its id, the first line of its text and what it is.
fn outline(json: &str, locale: semio_plugin::Locale) -> Vec<(String, String, String)> {
    let Ok(rows) = semio_framework_pack_json::from_json_str::<DslValue>(json, semio_framework_pack_json::JsonMemberPolicy::Reject) else { return Vec::new() };
    rows.as_array()
        .into_iter()
        .flatten()
        .map(|row| {
            let text = |key: &str| row.get(key).and_then(DslValue::as_str).unwrap_or_default();
            let (en, de) = if text("kind") == FLOW_FRAME_KIND { ("Frame", "Rahmen") } else { ("Comment", "Kommentar") };
            let kind = semio_plugin::surface_name(locale, en, de).to_string();
            let first: String = text("text").lines().next().unwrap_or_default().chars().take(40).collect();
            (text("id").to_string(), if first.is_empty() { kind.clone() } else { first }, kind)
        })
        .collect()
}
//#endregion 🔖️Render

//#region 🧪️Tests

//#endregion 🧪️Tests
