//! 🔀️ DAG play app — the `ArtifactEditor` impl (dispatch-only), the aggregated command enum and the
//! manifest stitch.
//!
//! Everything substantive lives in a taxonomy node: command bodies in `🎮️commands/*`, the window renders
//! in `🎭️modes/*/🪟️windows/*`, panel trees in `📌️panels/*`, labels in `🦀️terminology.rs`, view state in
//! `🦀️config.rs`, shared compute in the artifact's `⚙️engine`. This file is a routing table: `handle` →
//! `DagCommand::dispatch`, `render` → body-key → node, and a `🔖️Manifest` region that calls one
//! `definition()` per node.

// 🧯️ `clippy::result_large_err` — every `🎮️commands/*` handler returns
// `Result<Emit<DagMutation, DagConfigMutation>, Fault>`, the exact signature `ArtifactEditor::handle` and
// `app_commands!`'s generated `dispatch` require. `Fault` is a framework-owned error type; boxing it here
// would diverge from the trait it must satisfy, and the lint does not fire on the trait impl itself (only
// on the free functions the taxonomy split creates), so this is a pure artefact of decomposition.
#![allow(clippy::result_large_err)]

use crate::editor::dag::commands::{add_node, patch_dag_nodes, remove_node, rename_dag_node};
use crate::editor::dag::commands::{connect_media_ports, delete_selection, disconnect, move_media_node, node_graph_edit};
use crate::editor::dag::commands::{graph_pointer_down, node_graph_viewport, set_active_example};
use crate::editor::dag::commands::graph_files::{DAG_GRAPH_FILE_BYTES, DAG_GRAPH_FILE_RAW_BYTES};
use crate::editor::dag::commands::{export_graph, import_graph, import_graph_request};
use crate::editor::dag::config::{dag_config_camera, DagConfig, DagConfigMutation};
use crate::editor::dag::modes::edit;
use crate::editor::dag::modes::edit::tools::reorganize;
use crate::editor::dag::modes::edit::windows::{compiled, main};
use crate::editor::dag::panels::{catalogue as catalogue_panel, document as document_panel, inspection as inspection_panel};
use crate::editor::dag::terminology::dag_play_labels;
use crate::{DagMutation, DagSnapshot};
use semio_framework::kernel::Effect;
use semio_framework::{ToolExecutionContract, ToolFactoryKey, ToolJobFactoryError};
use semio_plugin::app::{Dialect, InteractionView};
use semio_plugin::retained_command::{ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::ActionDefinition;
use semio_plugin::CommandDefinition;
use semio_plugin::ActionFactory;
use semio_plugin::ActionKind;
use semio_plugin::AppActionRegistry;
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactToolPublicationContract;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::ContextMenuItemSpec;
use semio_plugin::ContextMenuRequest;
use semio_plugin::DomainTopology;
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::GranularityDefinition;
use semio_plugin::HierarchyProvider;
use semio_plugin::HoverSpec;
use semio_plugin::InteractionDefinition;
use semio_plugin::InteractionRef;
use semio_plugin::InteractionTopology;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::MergeMode;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::SelectionMethod;
use semio_plugin::SelectionMode;
use semio_plugin::SelectionSpec;
use semio_plugin::TopologyNode;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Constants
pub const DAG_PLAY_APP_ID: &str = "s.dag.dag@1/*#editor";
/// 🕹️ The `graph` interaction domain id (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM) —
/// node/edge selection + transitive hover over the DAG's own edge-derived parent links.
pub const DAG_PLAY_INTERACTION_DOMAIN: &str = "graph";
pub use catalogue_panel::DAG_PLAY_BODY_CATALOGUE;
pub use compiled::{DAG_PLAY_BODY_COMPILED, DAG_PLAY_WINDOW_COMPILED};
pub use document_panel::DAG_PLAY_BODY_ARTIFACT;
pub use inspection_panel::DAG_PLAY_BODY_INSPECTOR;
pub use main::{DAG_PLAY_BODY_MAIN, DAG_PLAY_WINDOW_MAIN};

/// 🎯️ An `ActionDescriptor` addressed at this app — the single factory every taxonomy node's chrome
/// (`📌️panels/*`) builds its `on_change`/item actions with.
pub fn dag_action(action: &str, args: Option<semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<(semio_plugin::ActionId, Option<semio_plugin::UiValue>)> {
    ActionFactory::new(DAG_PLAY_APP_ID).action(action, args)
}

/// 🧱️ Admits one fixed UI text action value without JSON staging.
pub fn ui_value_text(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    semio_plugin::UiText::try_from_str(value.as_ref()).map(semio_plugin::UiValue::Text).ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI text admission failed"))
}

/// 🔘️ Admits one boolean UI action value.
pub fn ui_value_bool(value: bool) -> semio_plugin::UiValue {
    semio_plugin::UiValue::Bool(value)
}

/// 🔢️ Admits one numeric UI action value.
pub fn ui_value_number(value: impl Into<f64>) -> semio_plugin::UiValue {
    semio_plugin::UiValue::Number(value.into())
}

/// 📚️ Admits one fixed UI list action value without dynamic staging.
pub fn ui_value_list(values: impl IntoIterator<Item = semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiListBuilder::try_new().ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list admission failed"))?;
    for value in values {
        builder.push(value).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list item admission failed"))?;
    }
    Ok(semio_plugin::UiValue::List(builder.finish()))
}

/// 🗺️ Admits one ordered fixed UI map action value without JSON staging.
pub fn ui_value_map(values: impl IntoIterator<Item = (&'static str, semio_plugin::UiValue)>) -> semio_plugin::UiAssemblyResult<semio_plugin::UiValue> {
    let mut builder = semio_plugin::UiMapBuilder::try_new().ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map admission failed"))?;
    for (key, value) in values {
        builder.push(key.to_owned(), value).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map entry admission failed"))?;
    }
    Ok(semio_plugin::UiValue::Map(builder.finish()))
}

/// 🌳️ The framework's one node-list admission — the crate-local copy is gone (ticket
/// 26/09/16/ARTIFACT-TREE-VIRTUALISED-STREAMING §8.3).
pub use semio_plugin::ui_node_list;

/// 🕹️ A domain pick row: [`semio_plugin::tree_item_desc`] plus the granularity that marks
/// the row a pick target of the panel tree's `.interaction_domain(..)`, so no per-row
/// `interactionSelect` argument map is ever built.
pub fn pick_item<I: AsRef<str>, L: TryInto<semio_ui_contract::Label>>(
    id: I,
    label: L,
    description: Option<String>,
    granularity: &str,
) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut node = semio_plugin::tree_item_desc(id, label, description)?;
    if let semio_plugin::Component::TreeItem(props) = &mut node.component {
        props.granularity = Some(semio_plugin::UiText::try_from_str(granularity).ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "interaction granularity admission failed"))?);
    }
    Ok(node)
}

//#endregion 🔖️Constants

//#region 🔖️Commands
semio_plugin::app_commands! {
    /// 🎯️ `DagPlayApp::Command` — the SOLE dispatch surface for dag's own behavior, assembled from the
    /// `🎮️commands/*` payload modules. Each row states BOTH the manifest action id (`command_id()`, the
    /// camelCase id declared in `🔖️Manifest` below) and the `dsl` wire keyword (the kebab-case
    /// `#[dsl(keyword = ..)]` the codec uses) — genuinely different vocabularies for every row except
    /// the row that proves it. **Row order is the binary variant ordinal: appending is safe, reordering
    /// is a wire-format break.**
    pub enum DagCommand for DagSnapshot, DagMutation, DagConfig, DagConfigMutation {
        "addNode" as "add-node" => add_node::AddNode,
        "removeNode" as "remove-node" => remove_node::RemoveNode,
        "deleteSelection" as "delete-selection" => delete_selection::DeleteSelection,
        "nodeGraphEdit" as "node-graph-edit" => node_graph_edit::NodeGraphEdit,
        "connectMediaPorts" as "connect-media-ports" => connect_media_ports::ConnectMediaPorts,
        "disconnect" as "disconnect" => disconnect::Disconnect,
        "moveMediaNode" as "move-media-node" => move_media_node::MoveMediaNode,
        "renameDagNode" as "rename-dag-node" => rename_dag_node::RenameDagNode,
        "patchDagNodes" as "patch-dag-nodes" => patch_dag_nodes::PatchDagNodes,
        "nodeGraphViewport" as "node-graph-viewport" => node_graph_viewport::NodeGraphViewport,
        "graphPointerDown" as "graph-pointer-down" => graph_pointer_down::GraphPointerDown,
        "setActiveExample" as "active-example" => set_active_example::SetActiveExample,
        "exportGraph" as "export-graph" => export_graph::ExportGraph,
        "importGraphRequest" as "import-graph-request" => import_graph_request::ImportGraphRequest,
        "importGraph" as "import-graph" => import_graph::ImportGraph,
    }
}
//#endregion 🔖️Commands

//#region 🔖️ContextMenu
fn dag_context_menu_items(registry: &AppActionRegistry, labels: &crate::editor::dag::terminology::DagPlayLabels, view_state: &semio_plugin::ViewModel, selected: &[String], request: &ContextMenuRequest) -> Vec<ContextMenuItemSpec> {
    use semio_plugin::{node_graph_delete_selection_spec, selection_domains_from_surface, Menu, NodeGraphDeleteDispatch};

    let (nodes, edges) = selection_domains_from_surface(request.surface.as_ref(), selected, &[]);
    let hit_edge_id = request.surface.as_ref().and_then(|target| target.hits.iter().find(|hit| hit.domain == "edge")).map(|hit| hit.id.clone());

    let mut menu = Menu::of(registry, view_state).command_args("addNode", semio_framework_value::DslValue::object([("kind".to_string(), semio_framework_value::DslValue::String("computation".to_string()))]));
    if nodes.len() == 1 {
        menu = menu.command("renameDagNode");
    }
    if let Some(edge_id) = hit_edge_id {
        menu = menu.group("transfer", |m| m.command_args("disconnect", semio_framework_value::DslValue::object([("edgeId".to_string(), semio_framework_value::DslValue::String(edge_id))])));
    }
    menu.item(node_graph_delete_selection_spec(labels.delete_selection.as_str(), view_state, &nodes, &edges, NodeGraphDeleteDispatch::ViaNodeGraphEdit)).build()
}
//#endregion 🔖️ContextMenu

//#region 🔖️DagPlayApp
/// 🧪️ Unit struct whose editor-owned camera state lives in [`DagConfig`] and whose host-owned
/// preferences arrive through the canonical [`ViewModel`].
#[derive(Default)]
pub struct DagPlayApp;

/// 🧬️ The whole-document replacement `setActiveExample` emits. `store::os_store::text_format::empty_document_spr` (never a
/// minted `create_document_envelope`) is what keeps the guest off the `terminal shell reached Drop
/// before its app-owned bounded retirement authority detached` trap on this path.
pub fn reset_dag_document_effect(document: &DagSnapshot) -> Effect {
    let pack = <DagSnapshot as pack::snapshot::ArtifactPack>::encode_pack(document);
    let spr = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr("dag", crate::DAG_DOCUMENT_SCHEMA));
    Effect::LoadDocument { pack, spr }
}

//#region 🧵️RetainedDocumentCommands
/// 🧵️ Every document verb the shell may dispatch is a retained tool.
/// `validate_ui_dispatch_classification` refuses anything not classified `Migrated`, and `Migrated`
/// only survives the guest's `interactive-job.catalog-incomplete` boot check when this list, the
/// publication contracts, the extent function and the `bounded_first_step_tool_proofs!` block below
/// all name the same ids. Every one of these verbs was `BatchOnlyPendingRewrite` and therefore hard
/// dead in the shell (`UI dispatch rejected action:addNode with interactive-job classification
/// BatchOnlyPendingRewrite`).
const DAG_RETAINED_DOCUMENT_TOOL_IDS: &[&str] =
    &["setActiveExample", "addNode", "removeNode", "deleteSelection", "nodeGraphEdit", "connectMediaPorts", "disconnect", "moveMediaNode", "renameDagNode", "patchDagNodes", "graphPointerDown", "exportGraph", "importGraphRequest"];

/// 🧾️ The ONE roster the tool-proof catalog joins against. `bounded_first_step_tool_proofs!` binds
/// every id it lists to a single `factory_type`, and the catalog authority then demands that the
/// registered concrete factory for each id IS that type (`typed_join=false` otherwise → guest
/// `unreachable` at boot). Two factories over one owner therefore cannot both be proven, so the
/// config verb and the document verbs share one factory and the reduce is picked per id in
/// `build_tool_job`.
pub const DAG_RETAINED_TOOL_IDS: &[&str] = &[
    "nodeGraphViewport",
    "setActiveExample",
    "addNode",
    "removeNode",
    "deleteSelection",
    "nodeGraphEdit",
    "connectMediaPorts",
    "disconnect",
    "moveMediaNode",
    "renameDagNode",
    "patchDagNodes",
    "graphPointerDown",
    "exportGraph",
    "importGraphRequest",
];

/// 📥️ The verb whose payload is a whole file, run by its own factory under a larger wire ceiling.
pub const DAG_IMPORT_TOOL_IDS: &[&str] = &["importGraph"];
/// 📏️ The wire ceiling of `importGraph`: the file payload, its name and the Pack framing.
pub const DAG_IMPORT_RAW_BYTES: usize = DAG_GRAPH_FILE_BYTES + DAG_RETAINED_RAW_BYTES;
pub const DAG_IMPORT_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: "importGraph", lanes: &[ArtifactToolPublicationLane::Child] }];

fn dag_retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(DAG_RETAINED_RAW_BYTES, 64, 1, 16_384, 7_500)
}

fn dag_import_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(DAG_IMPORT_RAW_BYTES, 64, 1, 16_384, 7_500)
}

fn dag_command_maximum_raw_bytes(command: &DagCommand) -> usize {
    match command {
        DagCommand::ImportGraph(_) => DAG_IMPORT_RAW_BYTES,
        _ => DAG_RETAINED_RAW_BYTES,
    }
}

/// 🚦️ The config verb's lane in front of the document verbs' lanes, in `DAG_RETAINED_TOOL_IDS` order. Every verb that
/// edits the graph publishes leaves of the composed `content` child (design §20.15: the parent vocabulary is
/// uninhabited), so its lane is `Child`; an `Artifact` lane could never carry anything.
pub const DAG_RETAINED_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: "nodeGraphViewport", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "addNode", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "removeNode", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "deleteSelection", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "nodeGraphEdit", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "connectMediaPorts", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "disconnect", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "moveMediaNode", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "renameDagNode", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "patchDagNodes", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "graphPointerDown", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "exportGraph", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "importGraphRequest", lanes: &[ArtifactToolPublicationLane::HostOnly] },
];

/// 🧵️ One-shot reducer for the document verbs — the very dispatch `DagPlayApp::handle` performs, over a view composing the
/// `content` child the admission captured (design §20.15), so the bounded job and the batch path stay one piece of code. `deleteSelection`/`nodeGraphEdit`
/// read the `graph` domain off the raw `protocol::InteractionState` (`InteractionView`'s fields are
/// framework-private) through each command's own `apply_with_state`.
#[expect(clippy::too_many_arguments, reason = "Implements the framework ArtifactCommandReducer callback signature.")]
fn dag_retained_document_reduce(
    command: &DagCommand,
    snapshot: &DagSnapshot,
    config: &DagConfig,
    history: &semio_plugin::HistoryView,
    interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<DagPlayApp>>>,
    operation: &AppOperationContext,
) -> Result<Emit<DagMutation, DagConfigMutation, NoDraftMutation>, Fault> {
    if !DAG_RETAINED_DOCUMENT_TOOL_IDS.contains(&command.command_id()) && !DAG_IMPORT_TOOL_IDS.contains(&command.command_id()) {
        return Err(Fault::from("dag-retained-document-route-mismatch"));
    }
    let context = context.ok_or_else(|| Fault::from("dag-retained-document-children-required"))?;
    let doc = ArtifactView::with_children(snapshot, history, (*context.children).clone()).bound_to_operation(operation.clone());
    let cfg = ConfigView { snapshot: config, window: None };
    match command {
        DagCommand::DeleteSelection(payload) => delete_selection::apply_with_state(payload, &doc, &cfg, interaction),
        DagCommand::ExportGraph(payload) => export_graph::handle_in_view(payload, &doc, context.view_state.as_deref()),
        DagCommand::ImportGraph(payload) => import_graph::handle_in_view(payload, &doc, context.view_state.as_deref()),
        _ => command.dispatch(&doc, &cfg),
    }
}

fn dag_retained_document_extent(command: &DagCommand, _snapshot: &DagSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    match command {
        DagCommand::ExportGraph(payload) => (payload.format.len() <= 64).then_some(1),
        DagCommand::ImportGraph(payload) => (payload.name.len() <= 1_024 && payload.payload.len() <= DAG_GRAPH_FILE_BYTES).then_some(1),
        _ => DAG_RETAINED_DOCUMENT_TOOL_IDS.contains(&command.command_id()).then_some(1),
    }
}

/// 🌉️ Resolves the React/wgpu shells' `{action, args}` pair into the typed `DagCommand` every
/// dispatch path already speaks. `ArtifactEditor::command_from_action`'s default refuses EVERY id
/// (`app.command.unsupported`), so without this bridge no Actions-pane row, example pick or canvas
/// gesture could ever reach `DagCommand::dispatch`.
fn dag_command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<DagCommand, Fault> {
    let entries: &[(String, semio_framework_value::DslValue)] = match args {
        Some(semio_framework_value::DslValue::Object(object)) => object.as_slice(),
        _ => &[],
    };
    let lookup = |keys: &[&str]| keys.iter().find_map(|key| entries.iter().find(|(name, _)| name == key).map(|(_, value)| value));
    let text = |keys: &[&str], fallback: &str| match lookup(keys) {
        Some(semio_framework_value::DslValue::String(raw)) if !raw.is_empty() => raw.clone(),
        Some(semio_framework_value::DslValue::String(_)) | None => fallback.to_string(),
        Some(other) => semio_framework_pack_json::to_json_string(other),
    };
    let number = |keys: &[&str]| match lookup(keys) {
        Some(semio_framework_value::DslValue::Number(value)) => Some(value.as_f64()),
        Some(semio_framework_value::DslValue::String(raw)) => raw.trim().parse::<f64>().ok(),
        _ => None,
    };
    let required = |keys: &[&str], code: &str, message: &str| {
        Some(text(keys, "")).filter(|value| !value.is_empty()).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message))
    };
    match action {
        "setActiveExample" => Ok(DagCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: text(&["exampleId", "example_id", "id", "value"], crate::examples::demo::ID) })),
        "addNode" => Ok(DagCommand::AddNode(add_node::AddNode { kind: text(&["kind", "value"], "computation"), x: number(&["x"]), y: number(&["y"]) })),
        "removeNode" => Ok(DagCommand::RemoveNode(remove_node::RemoveNode { node_id: text(&["nodeId", "node_id", "id", "value"], "") })),
        "deleteSelection" => Ok(DagCommand::DeleteSelection(delete_selection::DeleteSelection {})),
        "disconnect" => Ok(DagCommand::Disconnect(disconnect::Disconnect { edge_id: text(&["edgeId", "edge_id", "id", "value"], "") })),
        "graphPointerDown" => Ok(DagCommand::GraphPointerDown(graph_pointer_down::GraphPointerDown {})),
        "nodeGraphViewport" => Ok(DagCommand::NodeGraphViewport(node_graph_viewport::NodeGraphViewport {
            viewport: semio_os_kernel::Viewport2d { x: number(&["x"]).unwrap_or_default(), y: number(&["y"]).unwrap_or_default(), zoom: number(&["zoom"]).unwrap_or(1.0) },
        })),
        "nodeGraphEdit" => node_graph_edit::NodeGraphEdit::from_action_args(args).map(DagCommand::NodeGraphEdit),
        "moveMediaNode" => {
            let node_id = required(&["nodeId", "node_id", "id"], "dag.move-media-node.malformed", "moveMediaNode needs a nodeId")?;
            match (number(&["x"]), number(&["y"])) {
                (Some(x), Some(y)) => Ok(DagCommand::MoveMediaNode(move_media_node::MoveMediaNode { node_id, x, y })),
                _ => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("dag.move-media-node.malformed"), "moveMediaNode needs a numeric x and y")),
            }
        }
        "patchDagNodes" => {
            let node_ids: Vec<String> = match lookup(&["nodeIds", "node_ids"]) {
                Some(semio_framework_value::DslValue::Array(ids)) => ids.iter().filter_map(semio_framework_value::DslValue::as_str).map(str::to_string).collect(),
                _ => Vec::new(),
            };
            let field = required(&["field"], "dag.patch-dag-nodes.malformed", "patchDagNodes needs a field")?;
            let value = match lookup(&["value"]) {
                Some(semio_framework_value::DslValue::Number(value)) => value.as_f64().to_string(),
                Some(_) => text(&["value"], ""),
                None => return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("dag.patch-dag-nodes.malformed"), "patchDagNodes needs a value")),
            };
            if node_ids.is_empty() {
                return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("dag.patch-dag-nodes.malformed"), "patchDagNodes needs at least one node id"));
            }
            Ok(DagCommand::PatchDagNodes(patch_dag_nodes::PatchDagNodes { node_ids, field, value }))
        }
        "renameDagNode" => {
            let old_id = required(&["oldId", "old_id"], "dag.rename-dag-node.malformed", "renameDagNode needs an oldId")?;
            match lookup(&["value"]) {
                Some(_) => Ok(DagCommand::RenameDagNode(rename_dag_node::RenameDagNode { old_id, value: text(&["value"], "") })),
                None => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("dag.rename-dag-node.malformed"), "renameDagNode needs a value")),
            }
        }
        "connectMediaPorts" => Ok(DagCommand::ConnectMediaPorts(connect_media_ports::ConnectMediaPorts {
            source_node_id: required(&["sourceNodeId"], "dag.connect-media-ports.malformed", "connectMediaPorts needs a sourceNodeId")?,
            source_port_id: text(&["sourcePortId"], "out"),
            target_node_id: required(&["targetNodeId"], "dag.connect-media-ports.malformed", "connectMediaPorts needs a targetNodeId")?,
            target_port_id: text(&["targetPortId"], "in"),
        })),
        "exportGraph" => Ok(DagCommand::ExportGraph(export_graph::ExportGraph { format: text(&["format", "value"], "json") })),
        "importGraphRequest" => Ok(DagCommand::ImportGraphRequest(import_graph_request::ImportGraphRequest {})),
        "importGraph" => Ok(DagCommand::ImportGraph(import_graph::ImportGraph { name: text(&["name", "filename"], ""), payload: text(&["payload", "contents"], "") })),
        other => Err(Fault::new(
            semio_plugin::FaultOrigin::App,
            semio_plugin::FaultCode::new("dag.unhandled-action"),
            format!("dag declares no action '{other}'"),
        )),
    }
}

pub struct DagRetainedCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl DagRetainedCommandJobFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: DAG_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for DagRetainedCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<DagPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<DagPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        DAG_RETAINED_COMMAND_SCHEMA
    }
    fn classification(&self) -> semio_framework::InteractiveJobClassification {
        semio_framework::InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> ToolExecutionContract {
        dag_retained_contract()
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: DAG_RETAINED_RAW_BYTES, checkpoint_resume: false);

}

impl semio_plugin::ArtifactOwnedToolJobFactory for DagRetainedCommandJobFactory {
    type Owner = EditorApp<DagPlayApp>;
    const TOOL_IDS: &'static [&'static str] = DAG_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = "dag.dag";
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = DAG_RETAINED_PUBLICATION_CONTRACTS;
}
/// 📥️ The retained factory of `importGraph`.
pub struct DagImportJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl DagImportJobFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: DAG_IMPORT_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for DagImportJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<DagPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<DagPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        DAG_RETAINED_COMMAND_SCHEMA
    }
    fn classification(&self) -> semio_framework::InteractiveJobClassification {
        semio_framework::InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> ToolExecutionContract {
        dag_import_contract()
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: DAG_IMPORT_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for DagImportJobFactory {
    type Owner = EditorApp<DagPlayApp>;
    const TOOL_IDS: &'static [&'static str] = DAG_IMPORT_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = "dag.dag";
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = DAG_IMPORT_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️RetainedDocumentCommands

/// 📢️ The localized notices of every refusal code of this editor: the graph files' and the reorganize run's.
pub fn dag_fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<Vec<(&'static str, LocalizedLabel)>> = std::sync::LazyLock::new(|| {
        let mut notices = vec![
            ("dag.exchange.format", LocalizedLabel::native("This file format is not supported here. Use JSON, text or GraphML to import.", "Dieses Dateiformat wird hier nicht unterstützt. Zum Importieren JSON, Text oder GraphML verwenden.")),
            ("dag.exchange.unreadable", LocalizedLabel::native("The file is not a graph this editor can read.", "Die Datei ist kein Graph, den dieser Editor lesen kann.")),
            ("dag.exchange.unwritable", LocalizedLabel::native("The graph cannot be written in this format.", "Der Graph kann in diesem Format nicht geschrieben werden.")),
        ];
        notices.extend(reorganize::layout_run_fault_notices().iter().cloned());
        notices
    });
    NOTICES.as_slice()
}

//#region 🧵️RetainedConfigCommands
const DAG_RETAINED_CONFIG_TOOL_IDS: &[&str] = &["nodeGraphViewport"];
const DAG_RETAINED_COMMAND_SCHEMA: &str = "dag.dag/v1.tool-command.v1";
const DAG_RETAINED_RAW_BYTES: usize = 8_192;

#[expect(clippy::too_many_arguments, reason = "Implements the framework ArtifactCommandReducer callback signature.")]
fn dag_retained_config_reduce(
    command: &DagCommand,
    snapshot: &DagSnapshot,
    config: &DagConfig,
    history: &semio_plugin::HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<DagPlayApp>>>,
    operation: &AppOperationContext,
) -> Result<Emit<DagMutation, DagConfigMutation, NoDraftMutation>, Fault> {
    if !DAG_RETAINED_CONFIG_TOOL_IDS.contains(&command.command_id()) {
        return Err(Fault::from("dag-retained-config-route-mismatch"));
    }
    command.dispatch(&ArtifactView::with_operation(snapshot, history, operation.clone()), &ConfigView { snapshot: config, window: None })
}

fn dag_retained_config_extent(command: &DagCommand, _snapshot: &DagSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    DAG_RETAINED_CONFIG_TOOL_IDS.contains(&command.command_id()).then_some(1)
}

//#endregion 🧵️RetainedConfigCommands

//#region 📬️ConfigStorePreparation
pub const DAG_CONFIG_STORE_MAXIMUM_BYTES: usize = 768;
const DAG_CONFIG_METADATA_BYTES: usize = 64;
const DAG_CONFIG_PREPARATION_COPY_BYTES: usize = DAG_CONFIG_STORE_MAXIMUM_BYTES * 4 + 1_024;

#[derive(semio_framework_value::FactoryPayloadRetirement)]
struct DagConfigPreparationFactory;

struct DagConfigPreparation {
    owners: store::OneItemOwners<DagConfig, DagConfigMutation>,
    checkpoint: store::os_store::one_item::ArtifactStoreOneItemCheckpoint,
    cancelled: bool,
    last_work: u64,
}

pub fn dag_config_footprint(mutation: &DagConfigMutation) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
    match mutation {
        DagConfigMutation::ReplaceConfig(crate::editor::dag::config::ReplaceConfig { .. }) => return Err("DAG Config preparation rejects whole-snapshot input".into()),
        DagConfigMutation::ChangeCamera(crate::editor::dag::config::ChangeCamera { .. }) => {}
    }
    Ok(store::os_store::one_item::ArtifactStoreOneItemFootprint::for_leaf(mutation, DAG_CONFIG_PREPARATION_COPY_BYTES))
}

pub fn prepare_dag_config(base: &DagConfig, mutation: &DagConfigMutation) -> Result<(DagConfig, Vec<DagConfigMutation>), String> {
    dag_config_footprint(mutation)?;
    let mut post = base.clone();
    let inverse = match mutation {
        DagConfigMutation::ReplaceConfig(crate::editor::dag::config::ReplaceConfig { .. }) => return Err("DAG Config preparation rejects whole-snapshot input".into()),
        DagConfigMutation::ChangeCamera(crate::editor::dag::config::ChangeCamera { x, y, zoom }) => {
            post.camera_x = *x;
            post.camera_y = *y;
            post.camera_zoom = *zoom;
            DagConfigMutation::ChangeCamera(crate::editor::dag::config::ChangeCamera { x: base.camera_x, y: base.camera_y, zoom: base.camera_zoom })
        }
    };
    Ok((post, vec![inverse]))
}

impl store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<DagConfig, DagConfigMutation> for DagConfigPreparationFactory {
    fn begin_batch_digest(&self, edit: &mut Option<Box<protocol::Edit<DagConfigMutation>>>, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<Option<(Box<dyn store::ArtifactStoreBatchDigest<DagConfigMutation>>, semio_framework_value::retained_clone::RetainedCloneProgress)>, semio_framework_value::ValueError> { store::admit_artifact_batch_digest(edit, grant) }

    fn preflight(&self, mutation: &DagConfigMutation, lane: store::os_store::store_schema::HistoryLane) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
        if lane != store::os_store::store_schema::HistoryLane::Document {
            return Err("DAG Config preparation rejected its lane".into());
        }
        dag_config_footprint(mutation)
    }

    fn begin_demand(&self, _mutation: &DagConfigMutation, _lane: store::os_store::store_schema::HistoryLane) -> Result<semio_framework_value::retained_clone::RetainedCloneBirthDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: size_of::<DagConfigPreparation>(), depth: 1 })
    }

    fn begin_copy_byte_demand(&self, mutation: &DagConfigMutation, lane: store::os_store::store_schema::HistoryLane) -> Result<usize, semio_framework_value::ValueError> {
        let demand = self.begin_demand(mutation, lane)?;
        size_of::<store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<DagConfig, DagConfigMutation, DagConfigMutation>>()
            .checked_add(demand.capacity_bytes)
            .ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "DAG config preparation header quote overflow"))
    }

    fn begin(&self, request: store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<DagConfig, DagConfigMutation, DagConfigMutation>, grant: store::os_store::one_item::ArtifactStoreOneItemGrant) -> Result<(Box<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparation<DagConfig, DagConfigMutation>>, semio_framework_value::retained_clone::RetainedCloneProgress), (semio_framework_value::ValueError, store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<DagConfig, DagConfigMutation, DagConfigMutation>)> {
        let demand = match self.begin_demand(&request.mutation, request.lane) { Ok(demand) => demand, Err(error) => return Err((error, request)) };
        let progress = match demand.admit(grant.retained_grant()) { Ok(progress) => progress, Err(error) => return Err((error, request)) };

        if self.preflight(&request.mutation, request.lane).is_err()
            || request.operation != request.authority.operation()
            || request.generation != request.authority.generation()
            || request.base_revision != request.authority.base_revision()
            || request.authority.actor().len() > DAG_CONFIG_METADATA_BYTES
        {
            return Err((semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "preparation rejected original publication authority"), request));
        }
        Ok((Box::new(DagConfigPreparation {
            owners: store::OneItemOwners::from_request(request),
            checkpoint: store::os_store::one_item::ArtifactStoreOneItemCheckpoint::default(),
            cancelled: false,
            last_work: 0,
        }), progress))
    }
}

impl DagConfigPreparation {
    fn advance_owned(&mut self) -> Result<store::os_store::one_item::ArtifactStoreOneItemPreparationStep, semio_framework_value::ValueError> {
        let bytes = DAG_CONFIG_PREPARATION_COPY_BYTES;
        let progress = semio_framework_value::retained_clone::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
        if self.owners.candidate.is_none() {
            let base = self.owners.base.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "DAG Config preparation lost its exact base root"))?.get();
            let mutation = self.owners.mutation.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "DAG Config preparation lost its mutation owner"))?;
            let (post, inverse) = prepare_dag_config(base, mutation).map_err(|_| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "DAG Config preparation refused its original mutation"))?;
            let forward = self.owners.mutation.take().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "DAG Config preparation lost its mutation owner"))?;
            *self.owners.candidate = Some((post, inverse, forward));
            self.checkpoint = store::os_store::one_item::ArtifactStoreOneItemCheckpoint { cursor: 1, completed_items: 1, completed_bytes: bytes as u64, digest: [0; 32] };
            return Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Progress(self.checkpoint, progress));
        }
        let authority = self.owners.authority.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "DAG Config preparation lost its Store authority"))?;
        let (post, inverse, forward) = self.owners.candidate.take().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "DAG Config preparation lost its candidate"))?;
        let prepared = match authority.prepare_one_item(authority.next_edit(forward, inverse), std::sync::Arc::new(post)) {
            Ok(prepared) => prepared,
            Err((error, edit, post)) => {
                *self.owners.refused = Some((edit, post));
                return Err(error);
            }
        };
        self.checkpoint = store::os_store::one_item::ArtifactStoreOneItemCheckpoint { cursor: 2, completed_items: 2, completed_bytes: bytes as u64, digest: prepared.edit_digest() };
        *self.owners.prepared = Some(prepared);
        Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Prepared(self.checkpoint, progress))
    }
}

impl store::os_store::one_item_publication::ArtifactStoreOneItemPreparation<DagConfig, DagConfigMutation> for DagConfigPreparation {
    fn advance(&mut self, _body: usize, grant: store::os_store::one_item::ArtifactStoreOneItemGrant, receiving: &mut store::MemberNativeDecodeControl<'_>) -> Result<store::os_store::one_item::ArtifactStoreOneItemPreparationStep, semio_framework_value::OriginalReceivingPrimary> {
        use store::os_store::one_item::ArtifactStoreOneItemPreparationStep::{Blocked, Prepared};
        self.last_work = 0;
        if !grant.permits_one() || self.cancelled || self.owners.is_closing() {
            return Ok(Blocked);
        }
        if self.owners.refused.is_some() {
            return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "preparation retains its original semantic refusal").into());
        }
        if self.owners.prepared.is_some() {
            return Ok(Prepared(self.checkpoint, Default::default()));
        }
        if grant.maximum_copy_bytes < DAG_CONFIG_PREPARATION_COPY_BYTES || !receiving.prepare_work(1)? {
            return Ok(Blocked);
        }
        self.last_work = 1;
        let outcome = self.advance_owned();
        receiving.commit_work(u128::from(self.last_work))?;
        outcome.map_err(Into::into)
    }

    fn last_turn_work(&self) -> u64 { self.last_work }
    fn has_pending_receiving_recovery(&self) -> bool { false }
    fn pending_receiving_demand(&self) -> Option<semio_framework_value::RetirementDemand> { None }
    fn pending_receiving_recovery(&mut self) -> Option<semio_framework_value::native_decoding::construction::NativeRecoveryLoan<'_>> { None }
    fn finish_receiving_recovery(&mut self, _body: usize, _control: &mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::retained_clone::RetainedCloneProgress, semio_framework_value::OriginalReceivingPrimary> {
        semio_framework_value::RetainedWorkOutcome {
            result: Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "DAG Config preparation has no pending receiving recovery").into()),
            work: 0,
        }
    }

    fn checkpoint(&self) -> store::os_store::one_item::ArtifactStoreOneItemCheckpoint { self.checkpoint }
    fn prepared(&self) -> Option<&store::os_store::one_item_publication::ArtifactStoreOneItemPrepared<DagConfig, DagConfigMutation>> { self.owners.prepared.as_ref() }
    fn take_prepared(&mut self) -> Option<store::os_store::one_item_publication::ArtifactStoreOneItemPrepared<DagConfig, DagConfigMutation>> { self.owners.prepared.take() }
    fn cancel(&mut self) { self.cancelled = true; }
    fn begin_close(&mut self) { self.owners.begin_close(); }
    fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { self.owners.close_step(effect) }
    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(maximum_copy_bytes)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(self.owners.close_demands(0)?.depth) }
    fn terminal_is_empty(&self) -> bool { self.owners.terminal_is_empty() }
}
//#endregion 📬️ConfigStorePreparation

impl ArtifactEditor for DagPlayApp {
    /// 🧩️ The roster the composed `s.stdio.semio` `content` child opens through. A `NoMembers` editor
    /// cannot materialise the child `genesis_child_pack` derives, so every whole-document load fails
    /// its archive closure.
    type Members = semio_s_artifact_stdio_semio::SemioMembers;
    type Snapshot = DagSnapshot;
    type Mutation = DagMutation;
    type Config = DagConfig;
    type ConfigMutation = DagConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = crate::editor::dag::presence::DagPresence;
    type PresenceMutation = crate::editor::dag::presence::DagPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;

    type Command = DagCommand;

    const DIALECT: Dialect = crate::DAG_DIALECT;
    /// 🧬️ The crate's one loaded-parent child projection (`crate::dag_child_restore_projection`).
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        crate::dag_child_restore_projection(snapshot)
    }
    const DOCUMENT_SCHEMA: &'static str = "dag.dag";

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::plugin_app_close_prelude::ArtifactBoundedFirstStepProof> {
        let proof = |factory, tool, contract| {
            semio_plugin::plugin_app_close_prelude::ArtifactBoundedFirstStepProof::new::<EditorApp<DagPlayApp>>(
                "✏️s/🔌️plugins/🕸️dag/🗿️artifacts/🕸️dag/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
                "s.dag.dag@1/*#editor",
                factory,
                tool,
                "dag.dag",
                contract,
            )
        };
        let mut proofs: Vec<_> = DAG_RETAINED_TOOL_IDS.iter().map(|tool| proof("DagRetainedCommandJobFactory", *tool, dag_retained_contract()).with_factory_type::<EditorApp<DagPlayApp>, DagRetainedCommandJobFactory>()).collect();
        proofs.extend(DAG_IMPORT_TOOL_IDS.iter().map(|tool| proof("DagImportJobFactory", *tool, dag_import_contract()).with_factory_type::<EditorApp<DagPlayApp>, DagImportJobFactory>()));
        proofs
    }

    /// 📥️ A graph file arrives as one base64 payload.
    fn import_maximum_bytes(action: &str) -> usize {
        if action == "importGraph" { DAG_GRAPH_FILE_BYTES } else { semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES }
    }

    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<DagCommand>> {
        Some(&semio_plugin::OriginalActionCommandBridge(<Self as ArtifactEditor>::command_from_action, dag_command_maximum_raw_bytes))
    }

    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(std::sync::Arc::new(DagConfigPreparationFactory))
    }

    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(semio_plugin::bounded_document_store_disposer::<Self::Snapshot, Self::Mutation>())
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
    }

    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(semio_plugin::no_draft_store_disposer())
    }

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Presence>())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Presence>())
    }

    /// 👥️ DAG presence is three inline camera scalars, so the default root is its exact empty terminal.
    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(Box::new(semio_plugin::PresenceStoreOwnedDisposer::new(std::sync::Arc::new(Self::Presence::default()), |_| true).expect("default DAG presence is the exact empty terminal")))
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::no_transient_local_root_retirement_factory())
    }

    /// 🕳️ The parent vocabulary is uninhabited, so no parent mutation can be prepared and the document lane is denied.
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        None
    }

    /// ⏯️ Builds the reorganize tool's layout run over the run's base (`ToolRunDefinition.runJob`); resumed from the
    /// ledger's checkpoint and provisional moves on a settings change.
    fn build_tool_run_job(request: semio_plugin::ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<semio_plugin::ToolRunJob>, Fault> {
        if request.tool_id != reorganize::TOOL_ID || request.purpose != semio_plugin::ToolRunJobPurpose::Run {
            return Ok(None);
        }
        let scene = crate::dag_scene_from_children(&request.snapshot, &request.children)?;
        reorganize::build_job(request.identity, &scene, &request.config, request.checkpoint, request.member_ops).map(Some)
    }

    /// 📢️ The localized notices of the editor's own refusal codes (design §20.12).
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        dag_fault_notices()
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(DagRetainedCommandJobFactory::new(&controller))?;
        registry.register(DagImportJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        let is_config = DAG_RETAINED_CONFIG_TOOL_IDS.contains(&original.tool_id.as_str());
        if !is_config && !DAG_RETAINED_DOCUMENT_TOOL_IDS.contains(&original.tool_id.as_str()) && !DAG_IMPORT_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "DAG command does not match its exact registered tool").into());
        }
        let tool_id = original.command.command_id();
        let maximum_raw_bytes = dag_command_maximum_raw_bytes(&original.command);
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, DagCommand::command_id, maximum_raw_bytes, 1, false, |request| { let work: Box<dyn semio_plugin::retained_command::ArtifactCommandWork<_>> = if is_config {
                Box::new(BoundedArtifactCommandWork::new(tool_id, dag_retained_config_reduce, dag_retained_config_extent))
            } else {
                Box::new(BoundedArtifactCommandWork::new(tool_id, dag_retained_document_reduce, dag_retained_document_extent))
            }; work })
    }

    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(crate::editor::dag::config::schema::app_schema_descriptor())
    }

    /// 🏗️ Admits the whole-document replacement `reset_dag_document_effect` emits for every example
    /// switch. The trait default refuses the envelope, so the host answered every `setActiveExample`
    /// with `artifact-store.persisted-initializer-refused` at the archive-load boundary.
    fn build_document_store_initialization_job(
        envelope: store::os_store::store_schema::ArtifactEnvelope<Self::Snapshot, Self::Mutation>,
        operation: semio_framework_job::OperationId,
        generation: semio_framework_job::Generation,
        actor: protocol::ActorId,
    ) -> Result<semio_plugin::ArtifactStoreInitializationJob<Self::Snapshot, Self::Mutation>, store::os_store::store_schema::ArtifactEnvelope<Self::Snapshot, Self::Mutation>> {
        Ok(semio_plugin::bounded_document_store_initialization_job::<_,_,::semio_os_kernel::os_store::document_store_owners::BoundedDocumentStoreOwnerProducer>(envelope, crate::DAG_DOCUMENT_SCHEMA, operation, generation, actor))
    }

    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
 Ok((||{
        crate::genesis_dag_child_pack(snapshot, slot, child_id)
    
})())
}

    fn reference_birth()->Option<fn()->Result<DagSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::default_snapshot())
    })}

    /// 🏷️ The manifest action id each command was declared under — supplied wholesale by
    /// `app_commands!`'s generated `command_id()`.
    fn command_id(command: &DagCommand) -> &'static str {
        command.command_id()
    }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<DagCommand, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        dag_command_from_action(action, args)
    }

    /// 🕹️ `deleteSelection`/`nodeGraphEdit` read the `graph` interaction domain directly (bypassing the
    /// `app_commands!`-generated `dispatch`, whose per-row `$module::handle(payload, doc, cfg)` signature
    /// is framework-fixed and has no `interaction` slot) — ticket
    /// 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM.
    fn handle(
        command: &DagCommand,
        doc: &ArtifactView<'_, DagSnapshot>,
        cfg: &ConfigView<'_, DagConfig>,
        interaction: &InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<DagMutation, DagConfigMutation, Self::DraftMutation>, Fault> {
        match command {
            DagCommand::DeleteSelection(payload) => delete_selection::apply(payload, doc, cfg, interaction),
            DagCommand::ExportGraph(payload) => export_graph::handle_in_view(payload, doc, view_state),
            DagCommand::ImportGraph(payload) => import_graph::handle_in_view(payload, doc, view_state),
            _ => command.dispatch(doc, cfg),
        }
    }

    /// 🕹️ `render` carries no `InteractionView` (`ArtifactEditor`'s breaking pass only added it to
    /// `handle`/`copy_fragment`/`cut_operations` — see ticket 26/08/14's w3b-summary.md) — the main
    /// node-graph canvas and the inspector both degrade to "nothing selected" until a future wave
    /// threads interaction into render; the document tree instead binds `interaction_domain("graph")`
    /// so the framework's own post-render stamp paints its selection/hover, no app code needed.
    /// Flagged as a discovered framework gap, not worked around here (matches `space`'s identical gap).
    fn render(body_key: &str, doc: &ArtifactView<'_, DagSnapshot>, cfg: &ConfigView<'_, DagConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let scene = crate::dag_scene(doc).map_err(|error| semio_plugin::PluginAssemblyError::new("dag.child-content", format!("{error:?}")))?;
        let config = cfg.snapshot;
        let camera = dag_config_camera(config);
        let labels = dag_play_labels(view_state);
        let node = match body_key {
            DAG_PLAY_BODY_MAIN => main::render(&scene, &camera, labels, view_state.locale),
            DAG_PLAY_BODY_COMPILED => compiled::render(&scene, &camera, view_state.locale),
            DAG_PLAY_BODY_ARTIFACT => document_panel::render(&scene, labels, &semio_plugin::TreeWindows::for_body(view_state, DAG_PLAY_BODY_ARTIFACT)),
            DAG_PLAY_BODY_CATALOGUE => catalogue_panel::render(labels, &semio_plugin::TreeWindows::for_body(view_state, DAG_PLAY_BODY_CATALOGUE)),
            DAG_PLAY_BODY_INSPECTOR => inspection_panel::render(&scene, &[], labels),
            _ => return semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }?;
        Ok(semio_plugin::built_to_component_tree(node))
    }

    /// 🕹️ `context_menu` carries no `InteractionView` either (same gap as `render`), so the
    /// selection-dependent rows below always take the "nothing selected" branch — `request.surface`'s
    /// own click-carried selection (independent of `graph`'s live state) still drives the menu.
    fn context_menu(request: &ContextMenuRequest, _doc: &ArtifactView<'_, DagSnapshot>, _cfg: &ConfigView<'_, DagConfig>, view_state: &semio_plugin::ViewModel, registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
        let labels = dag_play_labels(view_state);
        dag_context_menu_items(registry, labels, view_state, &[], request)
    }

    /// 🕹️ `graph`'s `HierarchyProvider::Topology` — every node's parent is the source of its first
    /// incoming edge (`None` for a root with no incoming edge), and every edge is registered as a
    /// sibling child of that same source node — so hovering/selecting a node transitively covers its
    /// downstream nodes AND edges (the DAG's actual data-flow direction), while `validate_state` prunes
    /// a deleted node/edge id out of `graph`'s selection the moment it disappears from the document. A
    /// join (a node with multiple incoming edges) picks its FIRST incoming edge's source as the single
    /// parent — `TopologyNode` has one parent slot, so a true multi-parent DAG only gets one branch of
    /// its transitive closure; a documented approximation, matching `PathDelimited`'s own precedent.
    fn interaction_topology(doc: &ArtifactView<'_, DagSnapshot>, _cfg: &ConfigView<'_, DagConfig>) -> Result<InteractionTopology, semio_framework_value::ValueError> {
        Ok(dag_interaction_topology(&crate::dag_scene(doc).unwrap_or_default()))
    }
}

/// 🌳️ The `graph` domain topology of a scene: every node's parent is the source of its first incoming edge (endpoints are
/// `nodeId@portId`, the port peeled off), every edge a child of its source node (see `DagPlayApp::interaction_topology`).
pub fn dag_interaction_topology(scene: &crate::DagScene) -> InteractionTopology {
    let (nodes, edges) = (&scene.nodes, &scene.edges);
    let node_id_of = |endpoint: &str| crate::schema::split_endpoint(endpoint).0;
    let mut ordered = Vec::with_capacity(nodes.len() + edges.len());
    for node in nodes {
        let parent = edges.iter().find(|edge| node_id_of(&edge.target) == node.id).map(|edge| node_id_of(&edge.source));
        ordered.push(TopologyNode { id: node.id.clone(), granularity: "node".into(), parent });
    }
    for edge in edges {
        ordered.push(TopologyNode { id: edge.id.clone(), granularity: "edge".into(), parent: Some(node_id_of(&edge.source)) });
    }
    let mut domains = std::collections::BTreeMap::new();
    domains.insert(DAG_PLAY_INTERACTION_DOMAIN.to_string(), DomainTopology { ordered });
    InteractionTopology { domains }
}
//#endregion 🔖️DagPlayApp

//#region 🔖️Manifest
/// 🧱️ The manifest stitch: one call per taxonomy node, each sourced from that node's own `definition()`.
/// Only the leaf action/keybinding declarations (which have no dedicated `_def` passthrough) are written
/// out inline.
pub fn create_dag_app() -> semio_plugin::AppDefinition {
    Editor::builder(crate::DAG_DIALECT)
            .document(["semio", "mathematical", "graph", "port", "directed", "dag"])
            .artifact_kind(crate::artifact_kind())
            .icon_id("dag")
            .mode_def(edit::definition())
            .tool(reorganize::definition())
            .default_mode_id(edit::DAG_PLAY_MODE_EDIT)
            .window_kind_def(main::definition())
            .window_kind_def(compiled::definition())
            .default_layout(edit::layout())
            .panel_tab_def(document_panel::definition())
            .panel_tab_def(catalogue_panel::definition())
            .panel_tab_def(inspection_panel::definition())
            .command(CommandDefinition::bounded_catalog("addNode", LocalizedLabel::native("Add Node", "Knoten hinzufügen"), "document", ActionKind::Mutation))
            .mutation_command("removeNode", LocalizedLabel::native("Remove Node", "Knoten entfernen"), "document")
            .action_destructive("removeNode")
            .command(CommandDefinition::bounded_catalog("deleteSelection", LocalizedLabel::native("Delete Selection", "Auswahl löschen"), "document", ActionKind::Mutation))
            .action_destructive("deleteSelection")
            .action_with(ActionDefinition::bounded_catalog("nodeGraphEdit", LocalizedLabel::native("Node Graph Edit", "Knotengraph bearbeiten"), ActionKind::Mutation).with_category("selection"))
            .mutation_command("connectMediaPorts", LocalizedLabel::native("Connect Ports", "Ports verbinden"), "document")
            .mutation_command("disconnect", LocalizedLabel::native("Disconnect", "Trennen"), "document")
            .mutation("moveMediaNode", LocalizedLabel::native("Move Node", "Knoten verschieben"))
            .mutation_command("renameDagNode", LocalizedLabel::native("Rename Node", "Knoten umbenennen"), "document")
            .mutation_command("patchDagNodes", LocalizedLabel::native("Patch Nodes", "Knoten patchen"), "document")
            .action_with(ActionDefinition::new("nodeGraphViewport", LocalizedLabel::native("Node Graph Viewport", "Knotengraph-Ansicht"), ActionKind::View, "camera"))
            .action_with(ActionDefinition::new("graphPointerDown", LocalizedLabel::native("Graph Pointer Down", "Graph-Zeiger gedrückt"), ActionKind::View, "mouse-pointer"))
            .action_audience("graphPointerDown", semio_plugin::CapabilityAudience::Input)
            .command(CommandDefinition::new("setActiveExample", LocalizedLabel::native("Set Active Example", "Beispiel setzen"), "document", "file", ActionKind::View).with_args(vec![ActionArgDef::text("exampleId", LocalizedLabel::native("Example", "Beispiel")).default_value(&crate::examples::demo::ID)]))
            .command(CommandDefinition::new("exportGraph", LocalizedLabel::native("Export Graph…", "Graph exportieren…"), "transfer", "download", ActionKind::Shell))
            .command_args("exportGraph", vec![
                ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), semio_s_artifact_stdio_exchange_graph::GraphFormat::ALL.into_iter().map(|format| ActionArgOption::new(format.id(), LocalizedLabel::native(format.label(semio_s_artifact_stdio_exchange_graph::Language::En), format.label(semio_s_artifact_stdio_exchange_graph::Language::De)))).collect()).required().default_value(&"json"),
            ])
            .command(CommandDefinition::new("importGraphRequest", LocalizedLabel::native("Import Graph…", "Graph importieren…"), "transfer", "upload", ActionKind::Shell))
            .command(CommandDefinition::bounded_catalog("importGraph", LocalizedLabel::native("Import Graph File", "Graphdatei importieren"), "transfer", ActionKind::Mutation).with_in_palette(false))
            .command_args("importGraph", ActionArgDef::file_drop(&[".json", ".txt", ".graphml", ".xml"], DAG_GRAPH_FILE_RAW_BYTES))
            .action_destructive("importGraph")
            .keybinding("delete,backspace", "deleteSelection")
            .command_args("addNode", vec![
                ActionArgDef::select("kind", LocalizedLabel::native("Kind", "Typ"), vec![
                    ActionArgOption::new("computation", LocalizedLabel::native("Computation", "Berechnung")),
                    ActionArgOption::new("slider", LocalizedLabel::native("Slider", "Schieberegler")),
                    ActionArgOption::new("select", LocalizedLabel::native("Select", "Auswahl")),
                    ActionArgOption::new("screen", LocalizedLabel::native("Screen", "Bildschirm")),
                    ActionArgOption::new("note", LocalizedLabel::native("Note", "Notiz")),
                    ActionArgOption::new("preview", LocalizedLabel::native("Preview", "Vorschau")),
                ]).default_value(&"computation"),
            ])
            .interaction(InteractionDefinition {
                id: DAG_PLAY_INTERACTION_DOMAIN.into(),
                label: LocalizedLabel::native("Graph", "Graph"),
                granularities: vec![
                    GranularityDefinition { id: "node".into(), label: LocalizedLabel::native("Node", "Knoten"), icon_id: "box".into() },
                    GranularityDefinition { id: "edge".into(), label: LocalizedLabel::native("Edge", "Kante"), icon_id: "git-commit-horizontal".into() },
                ],
                hierarchy: HierarchyProvider::Topology,
                hover: HoverSpec { transitive: true, ..HoverSpec::default() },
                selection: SelectionSpec { modes: vec![SelectionMode::Multiple, SelectionMode::Single], methods: vec![SelectionMethod::Pick, SelectionMethod::Rectangle], merges: vec![MergeMode::Replace], transitive: false, broadcast: true },
            })
            .window_kind_interactions(DAG_PLAY_WINDOW_MAIN, vec![InteractionRef::new(DAG_PLAY_INTERACTION_DOMAIN)])
            .action_interactive_job("addNode", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("removeNode", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("deleteSelection", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("nodeGraphEdit", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("connectMediaPorts", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("disconnect", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("moveMediaNode", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("renameDagNode", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("patchDagNodes", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("nodeGraphViewport", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("setActiveExample", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("graphPointerDown", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("exportGraph", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("importGraphRequest", semio_plugin::InteractiveJobClassification::Migrated)
            .action_interactive_job("importGraph", semio_plugin::InteractiveJobClassification::Migrated)
            .action_describe("exportGraph", LocalizedLabel::native("Writes the graph as a file in the chosen format to a download; JSON, text and GraphML hold the whole document.", "Schreibt den Graphen als Datei im gewählten Format in einen Download; JSON, Text und GraphML enthalten das ganze Dokument."))
            .action_describe("importGraphRequest", LocalizedLabel::native("Opens the host's file picker for a graph file whose graph then replaces the current one.", "Öffnet die Dateiauswahl des Hosts für eine Graphdatei, deren Graph dann den aktuellen ersetzt."))
            .action_describe("importGraph", LocalizedLabel::native("Replaces the graph with the graph of an imported JSON, text or GraphML file, as one undoable edit.", "Ersetzt den Graphen durch den einer importierten JSON-, Text- oder GraphML-Datei, als eine rückgängig machbare Änderung."))
            .config(DagPlayApp::config_spec())
            .action_describe("addNode", LocalizedLabel::native("Adds a new node of the given kind (such as slider, select, screen, note or preview) to the graph at x, y, or at a default spot.", "Fügt dem Graphen einen neuen Knoten der angegebenen Art (etwa Schieberegler, Auswahl, Bildschirm, Notiz oder Vorschau) an x, y oder an einer Standardstelle hinzu."))
            .action_describe("removeNode", LocalizedLabel::native("Removes one node by id from the graph together with every edge attached to it.", "Entfernt einen Knoten anhand seiner Id samt aller angeschlossenen Kanten aus dem Graphen."))
            .action_describe("deleteSelection", LocalizedLabel::native("Removes every currently selected node from the graph together with the edges attached to them.", "Entfernt alle aktuell ausgewählten Knoten samt ihrer angeschlossenen Kanten aus dem Graphen."))
            .action_describe("connectMediaPorts", LocalizedLabel::native("Connects an output port of one node to an input port of another with a new edge; an incompatible or duplicate connection changes nothing.", "Verbindet einen Ausgangsport eines Knotens mit einem Eingangsport eines anderen durch eine neue Kante; eine unverträgliche oder doppelte Verbindung ändert nichts."))
            .action_describe("disconnect", LocalizedLabel::native("Removes one edge by id, cutting the connection between its two ports.", "Entfernt eine Kante anhand ihrer Id und trennt damit die Verbindung ihrer beiden Ports."))
            .action_describe("moveMediaNode", LocalizedLabel::native("Moves one node to the canvas position x, y; consecutive moves of the same node merge into one edit.", "Verschiebt einen Knoten an die Position x, y der Fläche; aufeinanderfolgende Verschiebungen desselben Knotens werden zu einer Änderung zusammengefasst."))
            .action_describe("renameDagNode", LocalizedLabel::native("Renames a node's id from the old id to a new one and updates every edge that referenced it; a taken or empty id changes nothing.", "Benennt die Id eines Knotens von der alten in eine neue um und aktualisiert alle Kanten, die darauf verweisen; eine vergebene oder leere Id ändert nichts."))
            .action_describe("patchDagNodes", LocalizedLabel::native("Sets one field (name, or a slider's value, min or max) on every node with the given ids.", "Setzt ein Feld (Name oder Wert, Minimum oder Maximum eines Schiebereglers) auf allen Knoten mit den angegebenen Ids."))
            .action_describe("setActiveExample", LocalizedLabel::native("Replaces the whole graph with the bundled demo graph, or with an empty graph for any other example id.", "Ersetzt den gesamten Graphen durch den mitgelieferten Demo-Graphen, bei jeder anderen Beispiel-Id durch einen leeren Graphen."))
            .action_audience("nodeGraphEdit", semio_plugin::CapabilityAudience::Input)
            .action_audience("nodeGraphViewport", semio_plugin::CapabilityAudience::Chrome)
            .action_destructive("setActiveExample")
            .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️UnitTests
/// 🧪️ Shared test scaffolding for every taxonomy node's own `🧪️Tests` region — a component file must be
/// able to drive the whole app without re-deriving the harness.
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
pub(crate) mod unit_tests;
//#endregion 🧪️UnitTests

//#region 🪢️TaxonomyMounts


//#endregion 🪢️TaxonomyMounts

//#region 🧩️ArtifactItems9
pub mod artifact_items_9 {
use crate::{DAG_DOCUMENT_SCHEMA};
use semio_plugin::{ArtifactKindSpec, MediaClass, MediaForm, MediaType, OsMediaCapability};

//#region 🔖️ArtifactKind
/// 🗂️ This artifact's `ArtifactKindSpec` — stitched into the app manifest.
pub fn artifact_kind() -> ArtifactKindSpec {
    ArtifactKindSpec {
        id: "graph.dag".into(),
        label: semio_ui_locale::LocalizedLabel::native("DAG", "DAG"),
        source_format: DAG_DOCUMENT_SCHEMA.into(),
        component_kind: "dag".into(),
        dimension: "graph".into(),
        media_capability: OsMediaCapability::MeshOnly,
        media_type: MediaType { class: MediaClass::Graph, form: MediaForm::Dag },
        schema: DAG_DOCUMENT_SCHEMA.into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: crate::standards::v1::subsets::any::io::exchange::export_stdio_kinds(),
        import_stdio_kinds: crate::standards::v1::subsets::any::io::exchange::import_stdio_kinds(),
    }
}
//#endregion 🔖️ArtifactKind
}
//#endregion 🧩️ArtifactItems9
