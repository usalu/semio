//! 🕸️ Generation3d play app — the main flow-graph window (edit mode).

use semio_s_artifact_procedural_3d_editor_config::Generation3dConfig;
use semio_s_artifact_procedural_3d_terminology::Generation3dLabels;
use crate::windows::preview::PreviewInteractionMarks;
use semio_s_artifact_procedural_3d_model::GraphTargetKind::{self, Edge, Handle, Node};
use crate::windows::preview::GENERATION_3D_INTERACTION_DOMAIN;
use semio_s_artifact_procedural_3d_model::GENERATION_3D_PLAY_APP_ID;
use semio_s_artifact_procedural_3d_preview_eval::dag_host_snapshot_to_workflow;
use semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshot;
use semio_os_flow::{flow_backed_node_graph_extras, FlowEvalSession, FlowHost};
use semio_os_kernel::Viewport2d;
use semio_plugin::plugin_app_close_prelude::{Trigger, UiAssemblyResult};
use semio_plugin::{Buildable, HasBase, HasChildren};
use semio_plugin::plugin_app_close_prelude::HasStackLayout;
use semio_plugin::tree_window_item;
use semio_plugin::ActionFactory;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::NodeGraphScene;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::SurfaceKind;
use semio_plugin::TreeWindows;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowMeasure;
use semio_plugin::WindowOptions;
use semio_ui_declaration::ui::{NodeGraphEdgeRecord, NodeGraphFindItem, NodeGraphNodeRecord, NodeGraphOperatorChannelRecord, NodeGraphOperatorRecord, NodeGraphPortRecord};

//#region 🔖️Constants
pub const GENERATION_3D_PLAY_WINDOW_MAIN: &str = "procedural-main";
pub const GENERATION_3D_PLAY_BODY_MAIN: &str = "procedural.play.main";
const GENERATION_3D_PLAY_SURFACE_MAIN: &str = "procedural.play";
const GENERATION_3D_PLAY_OUTLINE_MAIN: &str = "procedural-play-graph";
pub const GENERATION_3D_PLAY_OUTLINE_NODES: &str = "procedural-play-graph.nodes";
pub const GENERATION_3D_PLAY_OUTLINE_WIRES: &str = "procedural-play-graph.wires";
/// 🎯️ The `graph` domain granularity a node row picks into — the same one the canvas reports for a
/// widget hit, so a row click and a canvas click are one selection.
/// 🎯️ …and the one a wire row picks into: a synapse is an `edge` target.
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: GENERATION_3D_PLAY_WINDOW_MAIN.into(),
        label: LocalizedLabel::native("Flow", "Workflow"),
        body_key: GENERATION_3D_PLAY_BODY_MAIN.into(),
        surface_kind: SurfaceKind::NodeGraph,
        icon_id: "flow-graph".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

/// 🎚️ The LOD chrome measure for this window — collected fresh per frame, never frozen into the manifest.
pub fn window_measures(lod_mode: &str, is_de: bool, on_change: impl Fn(&str, Option<semio_plugin::DslValue>) -> semio_plugin::ActionDescriptor) -> Vec<WindowMeasure> {
    let current = if lod_mode.is_empty() { "medium" } else { lod_mode };
    vec![WindowMeasure::Select {
        id: "generation3d-measure-lod".into(),
        label: Some(if is_de { "Detailgrad" } else { "LOD" }.into()),
        value: current.into(),
        items: semio_s_artifact_procedural_3d_editor_config::GENERATION_3D_LOD_MODES
            .iter()
            .map(|mode| {
                let label = match (*mode, is_de) {
                    ("coarse", true) => "Grob",
                    ("coarse", false) => "Coarse",
                    ("fine", true) => "Fein",
                    ("fine", false) => "Fine",
                    (_, true) => "Mittel",
                    (_, false) => "Medium",
                };
                semio_plugin::MeasureSelectItem { id: format!("generation3d-measure-lod-{mode}"), value: (*mode).into(), label: label.into() }
            })
            .collect(),
        on_change: on_change("setLodMode", None),
    }]
}
//#endregion 🔖️Definition

//#region 🔖️Outline
/// 🎯️ Encodes one graph selection target in the interaction batch format.
pub fn graph_targets_json(kind: GraphTargetKind, id: &str) -> String {
    let mut target = semio_framework_pack_json::Object::new();
    target.insert("granularity", semio_framework_pack_json::Value::String(kind.granularity().into()));
    target.insert("id", semio_framework_pack_json::Value::String(kind.target(id)));
    semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::Array(vec![semio_framework_pack_json::Value::Object(target)]))
}

/// 🚦 The `NodeEvalStatus` tag `flow_backed_node_graph_extras` reported for one widget, localized —
/// `build_flow_status_json` keys `{"<widgetId>": {"status": "ok" | "queued" | …}}`.
fn node_status_label(statuses: Option<&semio_framework_pack_json::Value>, node_id: &str, labels: &Generation3dLabels) -> Option<String> {
    let entry = statuses?.get(node_id)?;
    let label = match entry.get("status")?.as_str()? {
        "queued" => labels.status_queued.as_str(),
        "computing" => labels.status_computing.as_str(),
        "error" => labels.status_error.as_str(),
        "blocked" => labels.status_blocked.as_str(),
        "stale" => labels.mesh_output_stale.as_str(),
        "ok" => labels.status_ok.as_str(),
        _ => return None,
    };
    Some(match entry.get("message").and_then(semio_framework_pack_json::Value::as_str) {
        Some(message) => format!("{label}: {message}"),
        None => label.to_owned(),
    })
}

/// 🔌️ A node's ports as one row per direction, keyed by the canvas handle id.
fn node_ports<'a>(node: &'a NodeGraphNodeRecord, labels: &Generation3dLabels) -> Vec<(&'a NodeGraphPortRecord, &'static str)> {
    node.inputs.iter().map(|port| (port, labels.graph_input_port.as_str()))
        .chain(node.outputs.iter().map(|port| (port, labels.graph_output_port.as_str())))
        .collect()
}

/// 🖱️ Publishes the same graph hover target from a retained semantic control or row.
pub fn bind_graph_hover<B: HasBase>(node: B, factory: &ActionFactory, kind: GraphTargetKind, id: &str) -> UiAssemblyResult<B> {
    let (hover, args) = factory.action(
        semio_plugin::INTERACTION_HOVER_ACTION_ID,
        Some(semio_s_procedural_core_semantic_ui::graph_hover_args(&kind.target(id), kind.granularity())?),
    )?;
    node.try_on_with(Trigger::HoverPreview, hover, args.ok_or_else(|| outline_error("row.hover-args"))?)
        .map_err(|_| outline_error("row.hover"))
}

/// 🎯️ A graph row picks through its tree and publishes hover for its own target.
fn graph_row(factory: &ActionFactory, kind: GraphTargetKind, id: &str, label: &str) -> UiAssemblyResult<semio_ui_contract::TreeItemBuilder> {
    let row = semio_ui_contract::tree_item(semio_s_procedural_core_semantic_ui::ui_label(label)?)
        .try_id(&kind.target(id)).map_err(|_| outline_error("row.id"))?
        .granularity(semio_s_procedural_core_semantic_ui::ui_text(kind.granularity())?);
    bind_graph_hover(row, factory, kind, id)
}

fn node_row(windows: &TreeWindows<'_>, node: &NodeGraphNodeRecord, status: Option<String>, labels: &Generation3dLabels, factory: &ActionFactory) -> UiAssemblyResult<BuiltNode> {
    let ports = node_ports(node, labels);
    let mut builder = graph_row(factory, Node, &node.id, node.label.as_deref().unwrap_or(&node.id))?;
    if let Some(status) = status {
        builder = builder.description(semio_ui_contract::UiText::clipped(&status));
    }
    tree_window_item(windows, builder, &Node.target(&node.id), true, &ports, |(port, directions)| {
        let name = port.label.as_deref().filter(|label| !label.is_empty()).unwrap_or(&port.id);
        graph_row(factory, Handle, &port.id, name)?
            .description(semio_s_procedural_core_semantic_ui::ui_text(directions)?)
            .try_build().map_err(|_| outline_error("port-row"))
    })
}

fn wire_row(factory: &ActionFactory, edge: &NodeGraphEdgeRecord) -> UiAssemblyResult<BuiltNode> {
    let raw = semio_s_artifact_procedural_3d_model::graph_port_channel;
    let label = format!("{}@{} → {}@{}", edge.source_node_id, raw(&edge.source_port_id), edge.target_node_id, raw(&edge.target_port_id));
    graph_row(factory, Edge, &edge.id, &label)?
        .try_build().map_err(|_| outline_error("wire-row"))
}

/// 🕸️ The flow graph as semantic UI for the Artifact panel: every node with its ports and every wire.
/// The Flow window paints the same records on the GPU; this tree is what keyboard and screen-reader
/// users traverse under the framework's `graph` interaction domain.
///
/// 🪟️ Both sections and every node's port list are WINDOWED: each states its full `total` and
/// materialises only the rows the host's viewport asked for, so a graph with hundreds of widgets
/// scrolls instead of refusing at the 33rd row (ticket 26/09/16/ARTIFACT-TREE-VIRTUALISED-STREAMING).
pub fn graph_outline(windows: &TreeWindows<'_>, nodes: &[NodeGraphNodeRecord], edges: &[NodeGraphEdgeRecord], status_json: Option<&String>, labels: &Generation3dLabels) -> UiAssemblyResult<BuiltNode> {
    let factory = ActionFactory::new(GENERATION_3D_PLAY_APP_ID);
    let statuses = status_json.and_then(|json| semio_framework_pack_json::parse(json, semio_framework_pack_json::JsonMemberPolicy::Reject).ok());
    PanelTreeBuilder::new(GENERATION_3D_PLAY_OUTLINE_MAIN)?
        .window_section_or_placeholder(windows, GENERATION_3D_PLAY_OUTLINE_NODES, Some(semio_s_procedural_core_semantic_ui::ui_label(labels.graph_nodes.as_str())?), true, nodes, |node| {
            node_row(windows, node, node_status_label(statuses.as_ref(), &node.id, labels), labels, &factory)
        }, semio_s_procedural_core_semantic_ui::ui_label(labels.graph_empty.as_str())?)?
        .window_section_or_placeholder(windows, GENERATION_3D_PLAY_OUTLINE_WIRES, Some(semio_s_procedural_core_semantic_ui::ui_label(labels.graph_wires.as_str())?), true, edges, |edge| wire_row(&factory, edge), semio_s_procedural_core_semantic_ui::ui_label(labels.graph_unwired.as_str())?)?
        .interaction_domain(GENERATION_3D_PLAY_APP_ID, GENERATION_3D_INTERACTION_DOMAIN)?
        .build()
}

fn outline_error(scope: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new("ui.flow-window", scope)
}
//#endregion 🔖️Outline


fn operator_channel(code: &str, label: &str) -> NodeGraphOperatorChannelRecord {
    NodeGraphOperatorChannelRecord {
        code: code.to_string(),
        abbreviation: code.to_string(),
        name: label.to_string(),
        full_name: label.to_string(),
        operators: Vec::new(),
        value_types: Vec::new(),
        item_types: Vec::new(),
        default_json: None,
        label: Some(label.to_string()),
        cardinality: "!".into(),
    }
}

fn kind_extension_name(kind: &str) -> (String, String) {
    match kind.rsplit_once('.') {
        Some((extension, name)) => (extension.to_string(), name.to_string()),
        None => (String::new(), kind.to_string()),
    }
}

/// 🛍️ Document-derived operator records — one per neuron KIND the open graph actually holds, the way
/// the OS workflow window seeds `NodeGraphScene.operators` so the canvas can lay ports out without
/// waiting for the app-static catalogue (which may not have been contributed yet). Built-in `core.*`
/// widgets are omitted: the engine already knows them. Never the registered catalogue.
fn document_operator_records(dag: &semio_os_infinite_directed_presentation::DagHostSnapshot, nodes: &[NodeGraphNodeRecord]) -> Vec<NodeGraphOperatorRecord> {
    let catalogue = semio_os_flow::flow_operator_catalogue_records();
    let node_by_id: std::collections::BTreeMap<&str, &NodeGraphNodeRecord> = nodes.iter().map(|node| (node.id.as_str(), node)).collect();
    let mut kinds: Vec<String> = Vec::new();
    for spec in &dag.nodes {
        let Some(kind) = spec.operator_kind.as_deref().filter(|kind| !kind.is_empty() && !kind.starts_with("core.")) else { continue };
        if !kinds.iter().any(|known| known == kind) {
            kinds.push(kind.to_string());
        }
    }
    kinds
        .into_iter()
        .map(|kind| {
            if let Some(record) = catalogue.iter().find(|record| record.id == kind) {
                return record.clone();
            }
            let mut inputs = Vec::new();
            let mut outputs = Vec::new();
            let mut seen_in = std::collections::BTreeSet::new();
            let mut seen_out = std::collections::BTreeSet::new();
            for spec in &dag.nodes {
                if spec.operator_kind.as_deref() != Some(kind.as_str()) {
                    continue;
                }
                let Some(node) = node_by_id.get(spec.id.as_str()) else { continue };
                for port in &node.inputs {
                    let Some(code) = port.code.as_deref() else { continue; };
                    if seen_in.insert(code) {
                        inputs.push(operator_channel(code, port.label.as_deref().unwrap_or(code)));
                    }
                }
                for port in &node.outputs {
                    let Some(code) = port.code.as_deref() else { continue; };
                    if seen_out.insert(code) {
                        outputs.push(operator_channel(code, port.label.as_deref().unwrap_or(code)));
                    }
                }
            }
            let (extension, name) = kind_extension_name(&kind);
            NodeGraphOperatorRecord {
                id: kind,
                extension: extension.clone(),
                name: name.clone(),
                abbreviation: name.chars().next().map(|ch| ch.to_uppercase().to_string()).unwrap_or_else(|| "?".into()),
                icon: "box".into(),
                summary: String::new(),
                inputs,
                outputs,
                variadic_input: None,
                variadic_output: None,
                group: if extension.is_empty() { Vec::new() } else { vec![extension] },
            }
        })
        .collect()
}

fn graph_find_items(nodes: &[NodeGraphNodeRecord], category: &str) -> Vec<NodeGraphFindItem> {
    nodes
        .iter()
        .map(|node| NodeGraphFindItem { id: node.id.clone(), label: node.label.clone().unwrap_or_else(|| node.id.clone()), category: category.into() })
        .collect()
}

//#region 🔖️Render
pub fn render(document: &Generation3dSnapshot, config: &Generation3dConfig, session: &FlowEvalSession, marks: &PreviewInteractionMarks, labels: &Generation3dLabels, locale: semio_plugin::Locale) -> UiAssemblyResult<BuiltNode> {
    let host_snapshot = &document.host_snapshot;
    let dag = FlowHost::project_registered_dag_snapshot(host_snapshot);
    let (mut nodes, edges) = dag_host_snapshot_to_workflow(&dag, &host_snapshot.synapses);
    let language = match locale {
        semio_plugin::Locale::En => "en",
        semio_plugin::Locale::De => "de",
    };
    semio_os_flow::flow_label_nodes(nodes.iter_mut().map(|node| (node.id.as_str(), &mut node.label)), &host_snapshot.widgets, &host_snapshot.synapses, &semio_os_flow::catalogue::flow_text_surfaces(), language);
    let operators = document_operator_records(&dag, &nodes);
    let viewport = Viewport2d { x: host_snapshot.camera.x, y: host_snapshot.camera.y, zoom: host_snapshot.camera.zoom };
    let flow_extras = flow_backed_node_graph_extras(host_snapshot, &config.lod_mode, 0.0, true, false, semio_ui_styling::metrics::board::GRID_FACTOR_DEFAULT, Some(session));
    let surface = semio_s_procedural_core_semantic_ui::accessible_scene_surface(
        GENERATION_3D_PLAY_SURFACE_MAIN,
        semio_ui_contract::SurfaceKind::NodeGraph,
        &NodeGraphScene {
            editable: Some(true),
            interaction_domain: Some(semio_ui_declaration::ui::NodeGraphInteractionDomain {
                id: GENERATION_3D_INTERACTION_DOMAIN.into(),
                node_target_prefix: Node.prefix().into(),
                edge_target_prefix: Edge.prefix().into(),
                handle_target_prefix: Handle.prefix().into(),
            }),
            capabilities_json: flow_extras.capabilities_json,
            lod_json: flow_extras.lod_json,
            host_snapshot_json: flow_extras.host_snapshot_json,
            eval_json: flow_extras.eval_json,
            status_json: flow_extras.status_json,
            operators,
            find_items: graph_find_items(&nodes, labels.graph_nodes.as_str()),
            selection: marks.scene_selection_ids(),
            selection_granularity: Some(match marks.selection_granularity.as_str() {
                "edge" => "edge",
                "handle" => "handle",
                _ => "node",
            }.into()),
            highlighted: marks.graph_highlight_ids(),
            hover: marks.hovered_graph_target(),
            ..NodeGraphScene::base(nodes, edges, viewport)
        },
        labels.graph_canvas.as_str(),
        labels.graph_canvas_hint.as_str(),
        semio_ui_contract::Liveness::Off,
    )?;
    let surface = semio_s_procedural_core_semantic_ui::activatable_scene_surface(surface, GENERATION_3D_PLAY_APP_ID, "activateSelection", "Enter")?;
    semio_ui_contract::column()
        .grow(true)
        .try_id("procedural-play-main.body")
        .map_err(|_| outline_error("body.id"))?
        .try_child(surface)
        .map_err(|_| outline_error("body.canvas-child"))?
        .try_build()
        .map_err(|_| outline_error("body.build"))
}
//#endregion 🔖️Render


