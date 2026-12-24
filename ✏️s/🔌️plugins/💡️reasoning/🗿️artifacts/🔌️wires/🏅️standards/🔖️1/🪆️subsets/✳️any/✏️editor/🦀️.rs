//! ✏️ Wires document editing with gestures owned by each concrete canvas window.

pub use semio_s_artifact_reasoning_wires_window_transient::editor::wires::window_transient;

use crate::editor::wires::commands::add_node;
use crate::editor::wires::commands::add_relationship;
use crate::editor::wires::commands::delete_selection;
use crate::editor::wires::commands::set_active_example;
use crate::editor::wires::commands::graph_files::{WIRES_GRAPH_FILE_BYTES, WIRES_GRAPH_FILE_RAW_BYTES};
use crate::editor::wires::commands::{export_graph, import_graph, import_graph_request};
use crate::editor::wires::commands::{canvas_pointer_down, canvas_pointer_move, canvas_pointer_up, node_graph_viewport};
use crate::editor::wires::modes::edit;
use crate::editor::wires::modes::edit::tools::reorganize;
use crate::editor::wires::panels::{catalogue as catalogue_panel, document as document_panel, inspection as inspection_panel};
use crate::WiresMutation;
use crate::{WiresComposed, WiresSnapshot};
use semio_framework::kernel::Effect;
use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactory, ToolJobFactoryError};
use semio_plugin::app::InteractionView;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactOwnedToolJobFactory;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactToolPublicationContract;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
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
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::MergeMode;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::SelectionMethod;
use semio_plugin::SelectionMode;
use semio_plugin::SelectionSpec;
use semio_plugin::INTERACTION_SELECT_ACTION_ID;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_framework_2d_compute::EngineHandles;
use semio_framework_tool_machine::node_drag_emit;
use semio_s_artifact_stdio_semio_graph::schema::mutations::drag_nodes::DragNodes;

//#region 🔖️Constants
pub const WIRES_PLAY_APP_ID: &str = "reasoning-wires-play";
pub use catalogue_panel::WIRES_PLAY_BODY_CATALOGUE;
pub use document_panel::WIRES_PLAY_BODY_ARTIFACT;
pub use edit::windows::canvas::{WIRES_PLAY_BODY_COMPOSITE, WIRES_PLAY_WINDOW_CANVAS};
pub use inspection_panel::WIRES_PLAY_BODY_PROPERTIES;

/// 🎯️ An `ActionDescriptor` addressed at this app — the single factory every taxonomy node's chrome
/// (`📌️panels/*`) builds its `on_change`/item actions with.
pub fn wires_action(action: &str, args: Option<semio_plugin::UiValue>) -> semio_plugin::UiAssemblyResult<(semio_plugin::ActionId, Option<semio_plugin::UiValue>)> {
    semio_plugin::ActionFactory::new(WIRES_PLAY_APP_ID).action(action, args)
}

/// 🧱️ Admits one fixed UI text action value without JSON staging.
pub fn ui_label(value: impl AsRef<str>) -> semio_plugin::UiAssemblyResult<semio_ui_contract::Label> {
    semio_ui_contract::Label::try_from(value.as_ref()).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.label-capacity", "wires label exceeds its fixed capacity"))
}

/// 📝️ Admits text into an action payload.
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

/// 🔁️ Builds a `Effect::LoadDocument` for `document` — the sanctioned non-history "replace the
/// whole document" gesture (`ArtifactStore::reset`, applied host-side) that
/// `🎮️commands/🧬️set-active-example::set_active_example` uses instead of a banned whole-snapshot mutation. The
/// spr is a fresh, edit-free op-log — a genesis envelope with no history to encode.
pub fn reset_wires_document_effect(document: &WiresSnapshot) -> Effect {
    let pack = <WiresSnapshot as pack::snapshot::ArtifactPack>::encode_pack(document);
    let spr = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr("reasoning-wires", crate::MINDMAP_WIRES_SCHEMA));
    Effect::LoadDocument { pack, spr }
}
//#endregion 🔖️Constants

//#region 🔖️Interaction
/// 🕹️ The one framework-owned interaction domain wires declares — identities (nodes) and
/// relationships (edges) on the mindmap canvas plus the document tree's identity/relationship rows
/// (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM). `Flat`: the mindmap graph
/// (`infinite_board_normal_undirected`) is a normal undirected identity/relationship graph — no
/// parent/child structure exists anywhere in `WiresSnapshot`/the fixture schema to build a topology
/// from, unlike writer's AST or procedural's DAG, so this crate's own migration deliberately disagrees
/// with the original per-crate brief's "Topology over parent links" guess.
pub const WIRES_INTERACTION_GRAPH: &str = "graph";
pub const WIRES_GRANULARITY_NODE: &str = "node";
pub const WIRES_GRANULARITY_EDGE: &str = "edge";

/// 🕹️ Builds `interactionSelect`'s args for one merge over `ids` at `granularity` — shared by the canvas pointer/add
/// commands (wrapped into a `Effect::DispatchAction`) and any document-tree row whose click should select a real canvas
/// identity/relationship. `targets` is the JSON text of the target list, written by the in-repo JSON writer.
pub fn wires_select_action_args(ids: &[String], granularity: &str, merge: &str) -> semio_framework_value::DslValue {
    let text = |value: &str| semio_framework_value::DslValue::String(value.to_string());
    let targets = semio_framework_value::DslValue::Array(ids.iter().map(|id| semio_framework_value::DslValue::object([("granularity".to_string(), text(granularity)), ("id".to_string(), text(id))])).collect());
    semio_framework_value::DslValue::object([
        ("domainId".to_string(), text(WIRES_INTERACTION_GRAPH)),
        ("targets".to_string(), text(&semio_framework_pack_json::to_string(&semio_framework_pack_json::from_dsl_value(&targets)))),
        ("merge".to_string(), text(merge)),
        ("method".to_string(), text("pick")),
    ])
}

/// 🕹️ Wraps [`wires_select_action_args`] into the redispatch effect a canvas gesture's own `handle`
/// returns — `dispatch_action` intercepts the six framework interaction verbs BEFORE routing to
/// `ArtifactApp::handle`, so a plain config mutation can no longer express a selection change; the app
/// asks the host to redispatch `interactionSelect` instead (master doc: "surfaces do geometric
/// hit-testing and emit one batched `interactionSelect`").
pub fn wires_select_effect(ids: &[String], granularity: &str, merge: &str) -> Effect {
    Effect::DispatchAction { req: semio_plugin::RequestId(112), action: INTERACTION_SELECT_ACTION_ID.into(), args: Some(wires_select_action_args(ids, granularity, merge)), delay_ms: 0 }
}
//#endregion 🔖️Interaction

//#region 🔖️Composed
/// 🪆️ The composed document a render reads (§20.15): the parent with its live board child (the tool run's provisional child
/// state while a reorganize run holds it); a missing child is an assembly error naming its fault code.
pub fn wires_render_composed(doc: &ArtifactView<'_, WiresSnapshot>) -> semio_plugin::UiAssemblyResult<WiresComposed> {
    crate::wires_composed_from_children(doc.snapshot, &doc.children).map_err(|fault| semio_plugin::PluginAssemblyError::new(fault.code.0, fault.message))
}

/// 🔖️ The app fault notices of the wires editor (`code → {en, de}`), the layout run's included.
pub fn wires_fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::OnceLock<Vec<(&'static str, LocalizedLabel)>> = std::sync::OnceLock::new();
    NOTICES
        .get_or_init(|| {
            vec![
                ("wires.content.unavailable", LocalizedLabel::native("The wires board is not loaded yet.", "Das Leitungsbrett ist noch nicht geladen.")),
                ("wires.content.dialect", LocalizedLabel::native("The wires board child is not a Semio graph.", "Das Kind des Leitungsbretts ist kein Semio-Graph.")),
                ("wires.layout.run", LocalizedLabel::native("Reorganize could not lay out this board.", "Neu anordnen konnte dieses Brett nicht anordnen.")),
                ("wires.relationship.endpoints-missing", LocalizedLabel::native("Name two nodes or select two nodes to relate.", "Zwei Knoten angeben oder zwei Knoten zum Verbinden auswählen.")),
                ("wires.relationship.endpoint-missing", LocalizedLabel::native("A relationship needs both a source and a target node.", "Eine Beziehung braucht einen Quell- und einen Zielknoten.")),
                ("wires.relationship.self", LocalizedLabel::native("A node cannot be related to itself.", "Ein Knoten kann nicht mit sich selbst verbunden werden.")),
                ("wires.selection.empty", LocalizedLabel::native("Select a node or relationship to delete.", "Einen Knoten oder eine Beziehung zum Löschen auswählen.")),
                ("wires.action.unhandled", LocalizedLabel::native("This action is not available in the wires editor.", "Diese Aktion ist im Leitungseditor nicht verfügbar.")),
                ("wires.exchange.format", LocalizedLabel::native("This file format is not supported here. Use JSON, text or GraphML to import.", "Dieses Dateiformat wird hier nicht unterstützt. Zum Importieren JSON, Text oder GraphML verwenden.")),
                ("wires.exchange.unreadable", LocalizedLabel::native("The file is not a graph this editor can read.", "Die Datei ist kein Graph, den dieser Editor lesen kann.")),
                ("wires.exchange.unwritable", LocalizedLabel::native("The board cannot be written in this format.", "Das Brett kann in diesem Format nicht geschrieben werden.")),
                ("wires.child.projection", LocalizedLabel::native("The wires document's board child could not be restored.", "Das Brett-Kind des Leitungsdokuments konnte nicht wiederhergestellt werden.")),
            ]
        })
        .as_slice()
}
//#endregion 🔖️Composed

//#region 🔖️Commands
semio_plugin::app_commands! {
    /// 🎯️ `ReasoningWiresPlayApp::Command` — the SOLE dispatch surface for this app's behavior,
    /// assembled from the `🎮️commands/*` payload modules. Each row states BOTH the manifest action id
    /// (`command_id()`, the camelCase id declared in `🔖️Manifest` below) and the `dsl` wire keyword (the
    /// kebab-case `#[dsl(key = ..)]` the binary/text codec uses) — they are genuinely different
    /// ordinal: appending is safe, reordering is a wire-format break.**
    pub enum WiresCommand for WiresSnapshot, WiresMutation, NoConfig, NoConfigMutation {
        "setActiveExample" as "active-example" => set_active_example::SetActiveExample,
        "addNode" as "add-node" => add_node::AddNode,
        "addRelationship" as "add-relationship" => add_relationship::AddRelationship,
        "deleteSelection" as "delete-selection" => delete_selection::DeleteSelection,
        "canvasPointerMove" as "pointer-move" => canvas_pointer_move::CanvasPointerMove,
        "canvasPointerDown" as "pointer-down" => canvas_pointer_down::CanvasPointerDown,
        "canvasPointerUp" as "pointer-up" => canvas_pointer_up::CanvasPointerUp,
        "nodeGraphViewport" as "node-graph-viewport" => node_graph_viewport::NodeGraphViewport,
        "exportGraph" as "export-graph" => export_graph::ExportGraph,
        "importGraphRequest" as "import-graph-request" => import_graph_request::ImportGraphRequest,
        "importGraph" as "import-graph" => import_graph::ImportGraph,
    }
}
//#endregion 🔖️Commands

//#region 🔖️ReasoningWiresPlayApp
/// 🪟️ Stateless editor whose captured window owns each pointer gesture.
#[derive(Default)]
pub struct ReasoningWiresPlayApp;

//#region 🧵️RetainedCommands
/// 🧵️ Every verb the shell may dispatch is a retained tool: `validate_ui_dispatch_classification`
/// refuses anything not classified `Migrated`, and `Migrated` in turn only survives the guest's
/// `interactive-job.catalog-incomplete` boot check when this list, the publication contracts and the
/// `bounded_first_step_tool_proofs!` row below name the same ids.
pub const WIRES_RETAINED_TOOL_IDS: &[&str] = &["setActiveExample", "addNode", "addRelationship", "deleteSelection", "canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "nodeGraphViewport", "exportGraph", "importGraphRequest"];
/// 📥️ The verb whose payload is a whole file, run by its own factory under a larger wire ceiling.
pub const WIRES_IMPORT_TOOL_IDS: &[&str] = &["importGraph"];
/// 📏️ The wire ceiling of `importGraph`: the file payload, its name and the Pack framing.
pub const WIRES_IMPORT_RAW_BYTES: usize = WIRES_GRAPH_FILE_BYTES + WIRES_RETAINED_RAW_BYTES;
pub const WIRES_IMPORT_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: "importGraph", lanes: &[ArtifactToolPublicationLane::Child] }];
const WIRES_RETAINED_PAYLOAD_SCHEMA: &str = "reasoning.wires.tool-command.v1";
pub const WIRES_RETAINED_RAW_BYTES: usize = 8_192;
pub const WIRES_RETAINED_WORK_ITEMS: usize = 1_048_576;
pub const WIRES_RETAINED_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "addNode", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "addRelationship", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "deleteSelection", lanes: &[ArtifactToolPublicationLane::Child] },
    ArtifactToolPublicationContract { tool_id: "canvasPointerDown", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "canvasPointerMove", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "canvasPointerUp", lanes: &[ArtifactToolPublicationLane::Child, ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "nodeGraphViewport", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "exportGraph", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "importGraphRequest", lanes: &[ArtifactToolPublicationLane::HostOnly] },
];

fn wires_retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(WIRES_RETAINED_RAW_BYTES, 16, WIRES_RETAINED_WORK_ITEMS as u64, 16_384, 7_500)
}

fn wires_import_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(WIRES_IMPORT_RAW_BYTES, 16, WIRES_RETAINED_WORK_ITEMS as u64, 16_384, 7_500)
}

fn wires_command_maximum_raw_bytes(command: &WiresCommand) -> usize {
    match command {
        WiresCommand::ImportGraph(_) => WIRES_IMPORT_RAW_BYTES,
        _ => WIRES_RETAINED_RAW_BYTES,
    }
}

fn wires_retained_extent(command: &WiresCommand, _snapshot: &WiresSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    match command {
        WiresCommand::SetActiveExample(_) | WiresCommand::AddNode(_) | WiresCommand::AddRelationship(_) | WiresCommand::DeleteSelection(_) => Some(1),
        WiresCommand::ImportGraphRequest(_) => Some(1),
        WiresCommand::ExportGraph(payload) if payload.format.len() <= 64 => Some(1),
        WiresCommand::ImportGraph(payload) if payload.name.len() <= 1_024 && payload.payload.len() <= WIRES_GRAPH_FILE_BYTES => Some(1),
        WiresCommand::CanvasPointerUp(_) => Some(WIRES_RETAINED_WORK_ITEMS),
        WiresCommand::CanvasPointerDown(payload) if payload.id.as_ref().is_none_or(|id| id.len() <= 1_024) && payload.x.is_finite() && payload.y.is_finite() => Some(WIRES_RETAINED_WORK_ITEMS),
        WiresCommand::CanvasPointerMove(payload) if payload.is_finite() => Some(1),
        WiresCommand::NodeGraphViewport(payload) if payload.viewport.validate().is_ok() => Some(1),
        _ => None,
    }
}

/// 🌉️ Resolves the React/wgpu shells' `{action, args}` pair into the typed `WiresCommand` every
/// dispatch path already speaks. `ArtifactApp::command_from_action`'s default refuses EVERY id
/// (`app.command.unsupported`), so without this bridge the boot `setActiveExample`, every
/// Actions-pane row and every canvas gesture died before reaching `WiresCommand::dispatch`.
fn wires_command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<WiresCommand, Fault> {
    let entries: &[(String, semio_framework_value::DslValue)] = match args {
        Some(semio_framework_value::DslValue::Object(object)) => object.as_slice(),
        _ => &[],
    };
    let lookup = |keys: &[&str]| keys.iter().find_map(|key| entries.iter().find(|(name, _)| name == key).map(|(_, value)| value));
    let text = |keys: &[&str], fallback: &str| match lookup(keys) {
        Some(semio_framework_value::DslValue::String(raw)) if !raw.is_empty() => raw.clone(),
        Some(other) => semio_framework_pack_json::to_json_string(other),
        None => fallback.to_string(),
    };
    let number = |keys: &[&str]| match lookup(keys) {
        Some(semio_framework_value::DslValue::Number(value)) => value.as_f64(),
        Some(semio_framework_value::DslValue::String(raw)) => raw.trim().parse::<f64>().unwrap_or_default(),
        _ => 0.0,
    };
    let flag = |keys: &[&str]| match lookup(keys) {
        Some(semio_framework_value::DslValue::Bool(value)) => *value,
        Some(semio_framework_value::DslValue::String(raw)) => raw == "true",
        _ => false,
    };
    match action {
        "setActiveExample" => Ok(WiresCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: text(&["exampleId", "example_id", "id", "value"], crate::examples::demo::ID) })),
        "addNode" => Ok(WiresCommand::AddNode(add_node::AddNode { kind: text(&["kind", "value"], "identity") })),
        "addRelationship" => Ok(WiresCommand::AddRelationship(add_relationship::AddRelationship { kind: text(&["kind", "value"], ""), source_id: text(&["sourceId", "source"], ""), target_id: text(&["targetId", "target"], "") })),
        "deleteSelection" => Ok(WiresCommand::DeleteSelection(delete_selection::DeleteSelection {})),
        "canvasPointerDown" => Ok(WiresCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown {
            id: lookup(&["id"]).and_then(|value| if let semio_framework_value::DslValue::String(raw) = value { Some(raw.clone()) } else { None }),
            x: number(&["x"]),
            y: number(&["y"]),
        })),
        "canvasPointerMove" => Ok(WiresCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { x: number(&["x"]), y: number(&["y"]), samples: Vec::new() })),
        "canvasPointerUp" => Ok(WiresCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { cancelled: flag(&["cancelled"]) })),
        "nodeGraphViewport" => Ok(WiresCommand::NodeGraphViewport(node_graph_viewport::NodeGraphViewport {
            viewport: semio_os_kernel::Viewport2d { x: number(&["x"]), y: number(&["y"]), zoom: if lookup(&["zoom"]).is_some() { number(&["zoom"]) } else { 1.0 } },
        })),
        "exportGraph" => Ok(WiresCommand::ExportGraph(export_graph::ExportGraph { format: text(&["format", "value"], "json") })),
        "importGraphRequest" => Ok(WiresCommand::ImportGraphRequest(import_graph_request::ImportGraphRequest {})),
        "importGraph" => Ok(WiresCommand::ImportGraph(import_graph::ImportGraph { name: text(&["name", "filename"], ""), payload: text(&["payload", "contents"], "") })),
        other => Err(Fault::new(
            semio_plugin::FaultOrigin::App,
            semio_plugin::FaultCode::new("wires.action.unhandled"),
            format!("action '{other}' is not one of this app's declared verbs (setActiveExample/addNode/addRelationship/deleteSelection/canvasPointer*/nodeGraphViewport/exportGraph/importGraphRequest/importGraph)"),
        )),
    }
}

/// 🧵️ One-shot reducer for the document verbs — the retained-tool shape of the very dispatch the
/// app already performs, so the bounded job and the batch path stay the same code.
fn wires_retained_document_reduce(
    command: &WiresCommand,
    snapshot: &WiresSnapshot,
    config: &NoConfig,
    history: &semio_plugin::HistoryView,
    interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<ReasoningWiresPlayApp>>>,
    operation: &AppOperationContext,
) -> Result<Emit<WiresMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    let children = context.map(|context| semio_plugin::app::ChildContentView::clone(&context.children)).unwrap_or(semio_plugin::app::ChildContentView::EMPTY);
    let doc = ArtifactView::with_children(snapshot, history, children).bound_to_operation(operation.clone());
    match command {
        WiresCommand::DeleteSelection(payload) => delete_selection::apply_with_state(payload, &doc, interaction),
        WiresCommand::AddRelationship(payload) => add_relationship::apply_with_state(payload, &doc, interaction),
        WiresCommand::ExportGraph(payload) => export_graph::handle_in_view(payload, &doc, context.and_then(|context| context.view_state.as_deref())),
        WiresCommand::ImportGraph(payload) => import_graph::handle_in_view(payload, &doc, context.and_then(|context| context.view_state.as_deref())),
        _ => command.dispatch(&doc, &ConfigView { snapshot: config, window: None }),
    }
}

/// 🪪️ The verb a released canvas node drag commits its tool transaction under: `<appId>#canvasPointerUp`.
pub const WIRES_NODE_DRAG_VERB: &str = "canvasPointerUp";

/// ✋️ A released canvas drag of `node_id` by the board offset `(dx, dy)`: ONE relative graph `drag-nodes` leaf in the composed
/// board child, committed through the node-drag machine as one child tool transaction (one edit, one history row, one undo
/// step, design §12); a zero offset is no edit.
pub fn wires_node_drag_emit(operation: &AppOperationContext, snapshot: &WiresSnapshot, gesture: &str, node_id: &str, dx: f64, dy: f64) -> Emit<WiresMutation, NoConfigMutation, NoDraftMutation> {
    if (dx, dy) == (0.0, 0.0) {
        return Emit::default();
    }
    let leaf = crate::SemioGraphMutation::DragNodes(DragNodes { targets: vec![crate::GraphNodeId::new(node_id)], dx, dy });
    Emit::node_drag_child::<crate::SemioGraphSnapshot, _>(node_drag_emit(WIRES_PLAY_APP_ID, WIRES_NODE_DRAG_VERB, &operation.authoring_seed, gesture, vec![leaf]), crate::WIRES_CONTENT_SLOT, &snapshot.content.child_id)
}

struct WiresWindowDragWork {
    tool_id: &'static str,
    node_ids: Option<Vec<String>>,
    node_cursor: usize,
    visited: usize,
    consumed: bool,
}

impl WiresWindowDragWork {
    /// 🔎️ The board node ids the gesture walks, composed once from the run's live children (§20.15).
    fn board_ids(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<ReasoningWiresPlayApp>>) -> Result<&[String], Fault> {
        if self.node_ids.is_none() {
            let children = input.context.map(|context| context.children.as_ref()).ok_or_else(|| crate::wires_content_fault("wires.content.unavailable", "a canvas gesture needs the composed board child".into()))?;
            let composed = crate::wires_composed_from_children(input.snapshot, children)?;
            self.node_ids = Some(crate::schema::board_snapshot_nodes(&composed.board).iter().filter_map(|node| crate::schema::entity_id(node, "id").map(str::to_string)).collect());
        }
        Ok(self.node_ids.as_deref().unwrap_or_default())
    }

    fn drag_mutation(window: &semio_plugin::WindowTransientSnapshot, node_id: Option<String>, start_x: f64, start_y: f64, last_x: f64, last_y: f64, zoom: f64) -> semio_plugin::WindowTransientMutation {
        semio_plugin::WindowTransientMutation::of::<window_transient::WiresCanvasTransientOwner>(window.window_id(), window_transient::SetDrag { node_id, start_x, start_y, last_x, last_y, zoom }.into())
    }

    fn clear(window: &semio_plugin::WindowTransientSnapshot) -> semio_plugin::WindowTransientMutation {
        Self::drag_mutation(window, None, 0.0, 0.0, 0.0, 0.0, 1.0)
    }

    fn complete_down(&mut self, window: &semio_plugin::WindowTransientSnapshot, node_id: Option<String>, x: f64, y: f64, zoom: f64) -> ArtifactCommandWorkStep<EditorApp<ReasoningWiresPlayApp>> {
        self.consumed = true;
        let effects = node_id.as_ref().map(|id| vec![wires_select_effect(std::slice::from_ref(id), WIRES_GRANULARITY_NODE, "replace")]).unwrap_or_default();
        let mutation = Self::drag_mutation(window, node_id, x, y, x, y, zoom);
        ArtifactCommandWorkStep::CompleteWithEphemeral { emit: Emit { effects, ..Default::default() }, ephemeral: semio_plugin::EphemeralEmit { presence: Vec::new(), transient: Vec::new(), window_transient: vec![mutation] } }
    }

    fn complete_clear(&mut self, window: &semio_plugin::WindowTransientSnapshot) -> ArtifactCommandWorkStep<EditorApp<ReasoningWiresPlayApp>> {
        self.consumed = true;
        ArtifactCommandWorkStep::CompleteWithEphemeral { emit: Emit::default(), ephemeral: semio_plugin::EphemeralEmit { presence: Vec::new(), transient: Vec::new(), window_transient: vec![Self::clear(window)] } }
    }
}

impl ArtifactCommandWork<EditorApp<ReasoningWiresPlayApp>> for WiresWindowDragWork {
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(::core::mem::size_of::<Self>())
    }

    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(&self, command: &WiresCommand, snapshot: &WiresSnapshot, interaction: &protocol::InteractionState, context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<ReasoningWiresPlayApp>>>) -> Option<usize> {
        let context = context?;
        if matches!(command, WiresCommand::NodeGraphViewport(_)) {
            context.window_config.as_ref()?.get::<edit::windows::canvas::config::WiresCanvasWindowConfigOwner>()?;
        } else {
            context.window_transient.as_ref()?.get::<window_transient::WiresCanvasTransientOwner>()?;
            if matches!(command, WiresCommand::CanvasPointerDown(_)) {
                context.window_config.as_ref()?.get::<edit::windows::canvas::config::WiresCanvasWindowConfigOwner>()?;
            }
        }
        (command.command_id() == self.tool_id).then(|| wires_retained_extent(command, snapshot, interaction)).flatten()
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<ReasoningWiresPlayApp>>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<ReasoningWiresPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
        if self.consumed || self.visited >= WIRES_RETAINED_WORK_ITEMS {
            return Err(Fault::from("wires-window-drag-work-capacity"));
        }
        self.visited += 1;
        match input.command {
            WiresCommand::CanvasPointerDown(payload) => {
                let window = input.context.and_then(|context| context.window_transient.as_ref()).ok_or_else(|| Fault::from("wires-drag-requires-window"))?;
                let Some(id) = payload.id.as_ref() else {
                    return Ok(self.complete_clear(window));
                };
                let window_config = input
                    .context
                    .and_then(|context| context.window_config.as_ref())
                    .and_then(|snapshot| snapshot.get::<edit::windows::canvas::config::WiresCanvasWindowConfigOwner>())
                    .ok_or_else(|| Fault::from("wires-drag-requires-window-config"))?;
                let zoom = window_config.camera.zoom;
                if !zoom.is_finite() || zoom <= 0.0 {
                    return Err(Fault::from("wires-drag-camera-invalid"));
                }
                let cursor = self.node_cursor;
                let Some(hit) = self.board_ids(input)?.get(cursor).map(|candidate| candidate == id) else {
                    return Ok(self.complete_clear(window));
                };
                self.node_cursor += 1;
                if hit {
                    return Ok(self.complete_down(window, Some(id.clone()), payload.x, payload.y, zoom));
                }
                Ok(ArtifactCommandWorkStep::Progress { stage: "canvas-hit", preview: &[] })
            }
            WiresCommand::CanvasPointerMove(payload) => {
                let window = input.context.and_then(|context| context.window_transient.as_ref()).ok_or_else(|| Fault::from("wires-drag-requires-window"))?;
                let transient = window.get::<window_transient::WiresCanvasTransientOwner>().ok_or_else(|| Fault::from("wires-drag-window-kind"))?;
                let Some(id) = transient.drag_node_id.as_ref() else {
                    self.consumed = true;
                    return Ok(ArtifactCommandWorkStep::Complete(Emit::default()));
                };
                if id.len() > 1_024 {
                    return Err(Fault::from("wires-drag-node-capacity"));
                }
                if !transient.drag_zoom.is_finite() || transient.drag_zoom <= 0.0 {
                    return Err(Fault::from("wires-drag-camera-invalid"));
                }
                self.consumed = true;
                let [last_x, last_y] = payload.last_sample();
                let gesture = Self::drag_mutation(window, Some(id.clone()), transient.drag_start_x, transient.drag_start_y, last_x, last_y, transient.drag_zoom);
                Ok(ArtifactCommandWorkStep::CompleteWithEphemeral { emit: Emit::default(), ephemeral: semio_plugin::EphemeralEmit { presence: Vec::new(), transient: Vec::new(), window_transient: vec![gesture] } })
            }
            WiresCommand::CanvasPointerUp(payload) => {
                let window = input.context.and_then(|context| context.window_transient.as_ref()).ok_or_else(|| Fault::from("wires-drag-requires-window"))?;
                let transient = window.get::<window_transient::WiresCanvasTransientOwner>().ok_or_else(|| Fault::from("wires-drag-window-kind"))?;
                if payload.cancelled {
                    return Ok(self.complete_clear(window));
                }
                let Some(id) = transient.drag_node_id.as_ref() else {
                    return Ok(self.complete_clear(window));
                };
                if id.len() > 1_024 || !transient.drag_zoom.is_finite() || transient.drag_zoom <= 0.0 {
                    return Err(Fault::from("wires-drag-transient-invalid"));
                }
                let id = id.clone();
                let (drag_x, drag_y) = ((transient.drag_last_x - transient.drag_start_x) / transient.drag_zoom, (transient.drag_last_y - transient.drag_start_y) / transient.drag_zoom);
                let cursor = self.node_cursor;
                let Some(hit) = self.board_ids(input)?.get(cursor).map(|candidate| *candidate == id) else {
                    return Ok(self.complete_clear(window));
                };
                self.node_cursor += 1;
                if !hit {
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "canvas-move-target", preview: &[] });
                }
                if !drag_x.is_finite() || !drag_y.is_finite() {
                    return Err(Fault::from("wires-drag-offset-non-finite"));
                }
                self.consumed = true;
                let gesture = format!("{}:{id}", window.window_id());
                Ok(ArtifactCommandWorkStep::CompleteWithEphemeral {
                    emit: wires_node_drag_emit(input.operation, input.snapshot, &gesture, &id, drag_x, drag_y),
                    ephemeral: semio_plugin::EphemeralEmit { presence: Vec::new(), transient: Vec::new(), window_transient: vec![Self::clear(window)] },
                })
            }
            WiresCommand::NodeGraphViewport(payload) => {
                let window = input.context.and_then(|context| context.window_config.as_ref()).ok_or_else(|| Fault::from("wires-viewport-requires-window"))?;
                let mutation = semio_plugin::WindowConfigMutation::of::<edit::windows::canvas::config::WiresCanvasWindowConfigOwner>(
                    window.window_id(),
                    edit::windows::canvas::config::WiresCanvasWindowConfigMutation::SetCamera(edit::windows::canvas::config::SetCamera {
                        camera: edit::windows::canvas::config::WiresCanvasCamera { x: payload.viewport.x, y: payload.viewport.y, zoom: payload.viewport.zoom },
                    }),
                );
                self.consumed = true;
                Ok(ArtifactCommandWorkStep::Complete(Emit { window_config_mutations: vec![mutation], ..Default::default() }))
            }
            _ => Err(Fault::from("wires-window-drag-route")),
        }
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

pub struct WiresRetainedCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl WiresRetainedCommandJobFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: WIRES_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for WiresRetainedCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<ReasoningWiresPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<ReasoningWiresPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        WIRES_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        wires_retained_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: WIRES_RETAINED_RAW_BYTES, checkpoint_resume: false);

}

impl ArtifactOwnedToolJobFactory for WiresRetainedCommandJobFactory {
    type Owner = EditorApp<ReasoningWiresPlayApp>;
    const TOOL_IDS: &'static [&'static str] = WIRES_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = crate::MINDMAP_WIRES_SCHEMA;

    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = WIRES_RETAINED_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️RetainedCommands

/// 📥️ The retained factory of `importGraph`.
pub struct WiresImportJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl WiresImportJobFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: WIRES_IMPORT_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for WiresImportJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<ReasoningWiresPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<ReasoningWiresPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        WIRES_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        wires_import_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: WIRES_IMPORT_RAW_BYTES, checkpoint_resume: false);
}

impl ArtifactOwnedToolJobFactory for WiresImportJobFactory {
    type Owner = EditorApp<ReasoningWiresPlayApp>;
    const TOOL_IDS: &'static [&'static str] = WIRES_IMPORT_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = crate::MINDMAP_WIRES_SCHEMA;

    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = WIRES_IMPORT_PUBLICATION_CONTRACTS;
}

impl ArtifactEditor for ReasoningWiresPlayApp {
    /// 📥️ A graph file arrives as one base64 payload.
    fn import_maximum_bytes(action: &str) -> usize {
        if action == "importGraph" { WIRES_GRAPH_FILE_BYTES } else { semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES }
    }

    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<WiresCommand>> {
        Some(&semio_plugin::OriginalActionCommandBridge(<Self as ArtifactEditor>::command_from_action, wires_command_maximum_raw_bytes))
    }

    /// 🧩️ The roster the composed `s.stdio.semio` `content` child opens through. A `NoMembers` editor
    /// cannot materialise the child `genesis_child_pack` derives, so every whole-document load
    /// (`setActiveExample` → `Effect::LoadDocument`) failed its archive closure.
    type Members = semio_s_artifact_stdio_semio::SemioMembers;
    type Snapshot = WiresSnapshot;
    type Mutation = WiresMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = semio_plugin::NoPresence;
    type PresenceMutation = semio_plugin::NoPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;

    type Command = WiresCommand;

    const DIALECT: Dialect = crate::WIRES_DIALECT;
    /// 🧬️ The crate's one loaded-parent child projection (`crate::wires_child_restore_projection`).
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        crate::wires_child_restore_projection(snapshot)
    }

    const DOCUMENT_SCHEMA: &'static str = crate::MINDMAP_WIRES_SCHEMA;

    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(Box::new(semio_plugin::ArtifactDocumentStoreDisposer::<Self::Snapshot, Self::Mutation>::new()))
    }
    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::no_config_store_disposer())
    }
    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(semio_plugin::no_draft_store_disposer())
    }
    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(semio_plugin::no_presence_store_disposer())
    }
    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_local_root_retirement_factory())
    }
    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_peer_retirement_factory())
    }
    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }
    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::no_transient_local_root_retirement_factory())
    }

    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        registry.register::<window_transient::WiresCanvasTransientOwner>()
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<edit::windows::canvas::config::WiresCanvasWindowConfigOwner>()
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::plugin_app_close_prelude::ArtifactBoundedFirstStepProof> {
        let proof = |factory, tool, contract| {
            semio_plugin::plugin_app_close_prelude::ArtifactBoundedFirstStepProof::new::<EditorApp<ReasoningWiresPlayApp>>(
                "✏️s/🔌️plugins/💡️reasoning/🗿️artifacts/🔌️wires/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
                "s.reasoning.wires@1/*#editor",
                factory,
                tool,
                "reasoning.wires.identity.snapshot",
                contract,
            )
        };
        let mut proofs: Vec<_> = WIRES_RETAINED_TOOL_IDS.iter().map(|tool| proof("WiresRetainedCommandJobFactory", *tool, wires_retained_contract()).with_factory_type::<EditorApp<ReasoningWiresPlayApp>, WiresRetainedCommandJobFactory>()).collect();
        proofs.extend(WIRES_IMPORT_TOOL_IDS.iter().map(|tool| proof("WiresImportJobFactory", *tool, wires_import_contract()).with_factory_type::<EditorApp<ReasoningWiresPlayApp>, WiresImportJobFactory>()));
        proofs
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(WiresRetainedCommandJobFactory::new(&controller))?;
        registry.register(WiresImportJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !WIRES_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) && !WIRES_IMPORT_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "Wires command does not match its exact retained tool registration").into());
        }
        if wires_retained_extent(&original.command, &original.snapshot, &original.interaction_state).is_none() {
            return Err(Fault::from("wires-command-payload-too-large").into());
        }
        let maximum_raw_bytes = wires_command_maximum_raw_bytes(&original.command);
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, WiresCommand::command_id, maximum_raw_bytes, WIRES_RETAINED_WORK_ITEMS, false, |request| -> Box<dyn ArtifactCommandWork<EditorApp<Self>>> { match *request.command {
            WiresCommand::SetActiveExample(_) | WiresCommand::AddNode(_) | WiresCommand::AddRelationship(_) | WiresCommand::DeleteSelection(_) | WiresCommand::ExportGraph(_) | WiresCommand::ImportGraphRequest(_) | WiresCommand::ImportGraph(_) => {
                Box::new(semio_plugin::retained_command::BoundedArtifactCommandWork::new(request.command.command_id(), wires_retained_document_reduce, wires_retained_extent))
            }
            _ => Box::new(WiresWindowDragWork { tool_id: request.command.command_id(), node_ids: None, node_cursor: 0, visited: 0, consumed: false }),
        } })
    }

    /// ⏯️ Builds the reorganize tool's layout run over the board child the run edits (`ToolRunDefinition.member`); resumed from
    /// the ledger's checkpoint and provisional child moves on a settings change.
    fn build_tool_run_job(request: semio_plugin::ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<semio_plugin::ToolRunJob>, Fault> {
        if request.tool_id != reorganize::TOOL_ID || request.purpose != semio_plugin::ToolRunJobPurpose::Run {
            return Ok(None);
        }
        let composed = crate::wires_composed_from_children(&request.snapshot, &request.children)?;
        reorganize::build_job(request.identity, &composed.board, request.checkpoint, request.member_ops).map(Some)
    }

    /// 🔖️ Every app fault code this editor raises, in every locale (design §20.12).
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        wires_fault_notices()
    }

    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
 Ok((||{
        crate::genesis_wires_child_pack(snapshot, slot, child_id)
    
})())
}

    fn reference_birth()->Option<fn()->Result<WiresSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::empty_wires_snapshot())
    })}

    /// 🏷️ Supplied wholesale by `app_commands!`'s generated `command_id()`.
    fn command_id(command: &WiresCommand) -> &'static str {
        command.command_id()
    }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<WiresCommand, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        wires_command_from_action(action, args)
    }

    /// 🕹️ `deleteSelection` reads the "graph" interaction domain directly (bypassing the
    /// `app_commands!`-generated `dispatch`, whose per-row `$module::handle(payload, doc, cfg)`
    /// signature is framework-fixed and has no `interaction` slot) — ticket
    /// 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM.
    fn handle(
        command: &WiresCommand,
        doc: &ArtifactView<'_, WiresSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        interaction: &InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<WiresMutation, NoConfigMutation, Self::DraftMutation>, Fault> {
        match command {
            WiresCommand::DeleteSelection(payload) => delete_selection::apply(payload, doc, cfg, interaction),
            WiresCommand::AddRelationship(payload) => add_relationship::apply(payload, doc, interaction),
            WiresCommand::ExportGraph(payload) => export_graph::handle_in_view(payload, doc, view_state),
            WiresCommand::ImportGraph(payload) => import_graph::handle_in_view(payload, doc, view_state),
            WiresCommand::NodeGraphViewport(payload) => {
                let view = view_state.ok_or_else(|| Fault::from("wires-canvas-window-context-required"))?;
                let mut emit = Emit::default();
                emit.window_config_mutations
                    .push(edit::windows::canvas::config::addressed(view, edit::windows::canvas::config::WiresCanvasWindowConfigMutation::SetCamera(edit::windows::canvas::config::SetCamera {
                        camera: edit::windows::canvas::config::WiresCanvasCamera { x: payload.viewport.x, y: payload.viewport.y, zoom: payload.viewport.zoom },
                    }))?);
                Ok(emit)
            }
            _ => command.dispatch(doc, cfg),
        }
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, WiresSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let document = doc.snapshot;
        let labels = semio_plugin::resolve_labels::<crate::editor::wires::terminology::WiresLabels>(view_state);
        match body_key {
            WIRES_PLAY_BODY_COMPOSITE => {
                let window = edit::windows::canvas::config::current(cfg).cloned().unwrap_or_default();
                let composed = wires_render_composed(doc)?;
                edit::windows::canvas::render(&composed.board, &composed.identity_snapshot, &window, view_state.locale)
            }
            WIRES_PLAY_BODY_ARTIFACT => document_panel::render(&wires_render_composed(doc)?, labels, &semio_plugin::TreeWindows::for_body(view_state, WIRES_PLAY_BODY_ARTIFACT)),
            WIRES_PLAY_BODY_CATALOGUE => catalogue_panel::render(&document.wires_snapshot, labels, &semio_plugin::TreeWindows::for_body(view_state, WIRES_PLAY_BODY_CATALOGUE)),
            WIRES_PLAY_BODY_PROPERTIES => inspection_panel::render(&wires_render_composed(doc)?, labels),
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "wires diagnostic admission failed")),
        }
        .map(semio_plugin::built_to_component_tree)
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, WiresSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, semio_plugin::NoTransient>,
        _interaction: &InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        if body_key == WIRES_PLAY_BODY_COMPOSITE {
            let window = edit::windows::canvas::config::current(cfg).cloned().unwrap_or_default();
            let gesture = transient.window::<window_transient::WiresCanvasTransientOwner>().cloned().unwrap_or_default();
            let WiresComposed { identity_snapshot: fixture, mut board } = wires_render_composed(doc)?;
            if let Some(node_id) = gesture.drag_node_id.as_deref() {
                if gesture.drag_zoom.is_finite() && gesture.drag_zoom > 0.0 {
                    if let Some((current_x, current_y)) = crate::schema::board_node(&board, node_id).map(crate::schema::node_position) {
                        let preview_x = current_x + (gesture.drag_last_x - gesture.drag_start_x) / gesture.drag_zoom;
                        let preview_y = current_y + (gesture.drag_last_y - gesture.drag_start_y) / gesture.drag_zoom;
                        if preview_x.is_finite() && preview_y.is_finite() {
                            crate::schema::set_node_field(&mut board, node_id, "x", semio_framework_value::DslValue::float(preview_x));
                            crate::schema::set_node_field(&mut board, node_id, "y", semio_framework_value::DslValue::float(preview_y));
                        }
                    }
                }
            }
            return edit::windows::canvas::render(&board, &fixture, &window, view_state.locale).map(semio_plugin::built_to_component_tree);
        }
        Self::render(body_key, doc, cfg, view_state)

        })();
        rendered.map(Some).map_err(Into::into)
        }
}
//#endregion 🔖️ReasoningWiresPlayApp

//#region 🔖️Manifest
/// 🧱️ The manifest stitch: one call per taxonomy node, each sourced from that node's own `definition()`.
///
/// 🚧️ SDK GAP (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.4/§7.4):
/// `EditorBuilder` has no `.example(...)`/`.workflow(...)` methods — `AppBuilder`'s `App { definition,
/// examples }` split means `.editor::<E>(def: AppDefinition)` only ever takes the definition, so the
/// old metabolism example registration and the `"reasoning-wires"` workflow tag are dropped here, not
/// silently lost. The subset's own `📚️examples/🎬️demo` facet is the documented replacement mechanism
/// for the former; `metabolism_wires_example_snapshot()` itself still lives on and is exercised
/// directly by this file's own tests below.
pub fn create_wires_app() -> semio_plugin::AppDefinition {
    Editor::builder(crate::WIRES_DIALECT)
        .document(["semio", "reasoning", "mindmap", "wires"])
        .artifact_kind(crate::artifact_kind())
        .icon_id("reasoning-wires")
        .mode_def(edit::definition())
        .tool(reorganize::definition())
        .default_mode_id(edit::WIRES_PLAY_MODE_EDIT)
        .window_kind_def(edit::windows::canvas::definition())
        .default_layout(edit::layout())
        .panel_tab_def(document_panel::definition())
        .panel_tab_def(catalogue_panel::definition())
        .panel_tab_def(inspection_panel::definition())
        .command(semio_plugin::CommandDefinition::new("setActiveExample", LocalizedLabel::native("Set Active Example", "Aktives Beispiel festlegen"), "document", "panel-left", semio_plugin::ActionKind::Mutation))
        .action_destructive("setActiveExample")
        .mutation_command("addNode", LocalizedLabel::native("Add Node", "Knoten hinzufügen"), "document")
        .command_args("addNode", vec![semio_plugin::ActionArgDef::text("kind", LocalizedLabel::native("Node Kind", "Knotenart"))])
        .mutation_command("addRelationship", LocalizedLabel::native("Add Relationship", "Beziehung hinzufügen"), "document")
        .command_args(
            "addRelationship",
            vec![
                semio_plugin::ActionArgDef::text("sourceId", LocalizedLabel::native("Source Node", "Quellknoten")),
                semio_plugin::ActionArgDef::text("targetId", LocalizedLabel::native("Target Node", "Zielknoten")),
                semio_plugin::ActionArgDef::text("kind", LocalizedLabel::native("Relationship Kind", "Beziehungsart")),
            ],
        )
        .mutation_command("deleteSelection", LocalizedLabel::native("Delete Selection", "Auswahl löschen"), "document")
        .action_destructive("deleteSelection")
        .command(semio_plugin::CommandDefinition::new("exportGraph", LocalizedLabel::native("Export Graph…", "Graph exportieren…"), "transfer", "download", semio_plugin::ActionKind::Shell))
        .command_args("exportGraph", vec![
                semio_plugin::ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), semio_s_artifact_stdio_exchange_graph::GraphFormat::ALL.into_iter().map(|format| semio_plugin::ActionArgOption::new(format.id(), LocalizedLabel::native(format.label(semio_s_artifact_stdio_exchange_graph::Language::En), format.label(semio_s_artifact_stdio_exchange_graph::Language::De)))).collect()).required().default_value(&"json"),
            ])
        .command(semio_plugin::CommandDefinition::new("importGraphRequest", LocalizedLabel::native("Import Graph…", "Graph importieren…"), "transfer", "upload", semio_plugin::ActionKind::Shell))
        .command(semio_plugin::CommandDefinition::bounded_catalog("importGraph", LocalizedLabel::native("Import Graph File", "Graphdatei importieren"), "transfer", semio_plugin::ActionKind::Mutation).with_in_palette(false))
        .command_args("importGraph", semio_plugin::ActionArgDef::file_drop(&[".json", ".txt", ".graphml", ".xml"], WIRES_GRAPH_FILE_RAW_BYTES))
        .action_destructive("importGraph")
        .action_interactive_job("exportGraph", InteractiveJobClassification::Migrated)
        .action_interactive_job("importGraphRequest", InteractiveJobClassification::Migrated)
        .action_interactive_job("importGraph", InteractiveJobClassification::Migrated)
        .action_with(semio_plugin::ActionDefinition::new("canvasPointerMove", LocalizedLabel::native("Canvas Pointer Move", "Leinwand-Zeiger bewegt"), semio_plugin::ActionKind::View, "mouse-pointer"))
        .action_audience("canvasPointerMove", semio_plugin::CapabilityAudience::Input)
        .action_with(semio_plugin::ActionDefinition::new("canvasPointerDown", LocalizedLabel::native("Canvas Pointer Down", "Leinwand-Zeiger gedrückt"), semio_plugin::ActionKind::View, "mouse-pointer"))
        .action_audience("canvasPointerDown", semio_plugin::CapabilityAudience::Input)
        .action_with(semio_plugin::ActionDefinition::new("canvasPointerUp", LocalizedLabel::native("Canvas Pointer Up", "Leinwand-Zeiger losgelassen"), semio_plugin::ActionKind::Mutation, "mouse-pointer"))
        .action_audience("canvasPointerUp", semio_plugin::CapabilityAudience::Input)
        .action_with(semio_plugin::ActionDefinition::new("nodeGraphViewport", LocalizedLabel::native("Node Graph Viewport", "Knotengraph-Ansicht"), semio_plugin::ActionKind::View, "camera"))
        .action_interactive_job("canvasPointerUp", InteractiveJobClassification::Migrated)
        .action_interactive_job("setActiveExample", InteractiveJobClassification::Migrated)
        .action_interactive_job("addNode", InteractiveJobClassification::Migrated)
        .action_interactive_job("addRelationship", InteractiveJobClassification::Migrated)
        .action_interactive_job("deleteSelection", InteractiveJobClassification::Migrated)
        .action_interactive_job("canvasPointerMove", InteractiveJobClassification::Migrated)
        .action_interactive_job("canvasPointerDown", InteractiveJobClassification::Migrated)
        .action_interactive_job("nodeGraphViewport", InteractiveJobClassification::Migrated)
        .interaction(InteractionDefinition {
            id: WIRES_INTERACTION_GRAPH.into(),
            label: LocalizedLabel::native("Graph", "Graph"),
            granularities: vec![
                GranularityDefinition { id: WIRES_GRANULARITY_NODE.into(), label: LocalizedLabel::native("Node", "Knoten"), icon_id: "circle".into() },
                GranularityDefinition { id: WIRES_GRANULARITY_EDGE.into(), label: LocalizedLabel::native("Edge", "Kante"), icon_id: "minus".into() },
            ],
            hierarchy: HierarchyProvider::Flat,
            hover: HoverSpec::default(),
            selection: SelectionSpec { modes: vec![SelectionMode::Single], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace], transitive: false, broadcast: true },
        })
        .window_kind_interactions(WIRES_PLAY_WINDOW_CANVAS, vec![InteractionRef::new(WIRES_INTERACTION_GRAPH)])
        .config(ReasoningWiresPlayApp::config_spec())
        .action_describe("setActiveExample", LocalizedLabel::native("Replaces the whole reasoning board with the bundled metabolism example, or with an empty board for any other example id.", "Ersetzt das gesamte Denkbrett durch das mitgelieferte Stoffwechsel-Beispiel, bei jeder anderen Beispiel-Id durch ein leeres Brett."))
        .action_describe("addNode", LocalizedLabel::native("Adds a new node of the given kind (identity by default) to the reasoning board and selects it.", "Fügt dem Denkbrett einen neuen Knoten der angegebenen Art (standardmäßig Identität) hinzu und wählt ihn aus."))
        .action_describe("addRelationship", LocalizedLabel::native("Connects the node sourceId to the node targetId (or the first two selected nodes) with a new relationship edge of the given kind (owns by default) and selects it; unknown or missing nodes are refused by name.", "Verbindet den Knoten sourceId mit dem Knoten targetId (oder die ersten beiden ausgewählten Knoten) durch eine neue Beziehungskante der angegebenen Art (standardmäßig besitzt) und wählt sie aus; unbekannte oder fehlende Knoten werden namentlich abgelehnt."))
        .action_describe("deleteSelection", LocalizedLabel::native("Deletes every currently selected node and relationship from the reasoning board; with nothing selected it is refused.", "Löscht alle aktuell ausgewählten Knoten und Beziehungen vom Denkbrett; ohne Auswahl wird es abgelehnt."))
        .action_describe("exportGraph", LocalizedLabel::native("Writes the board as a graph file in the chosen format to a download; JSON, text and GraphML hold the whole document.", "Schreibt das Brett als Graphdatei im gewählten Format in einen Download; JSON, Text und GraphML enthalten das ganze Dokument."))
        .action_describe("importGraphRequest", LocalizedLabel::native("Opens the host's file picker for a graph file whose graph then replaces the board.", "Öffnet die Dateiauswahl des Hosts für eine Graphdatei, deren Graph dann das Brett ersetzt."))
        .action_describe("importGraph", LocalizedLabel::native("Replaces the board with the graph of an imported JSON, text or GraphML file, as one undoable edit.", "Ersetzt das Brett durch den Graphen einer importierten JSON-, Text- oder GraphML-Datei, als eine rückgängig machbare Änderung."))
        .action_audience("nodeGraphViewport", semio_plugin::CapabilityAudience::Chrome)
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️UnitTests
/// 🧪️ Shared test scaffolding for every taxonomy node's own `🧪️Tests` region — a component file must be
/// able to drive the whole app without re-deriving the harness.
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
pub mod unit_tests;


//#endregion 🧪️UnitTests

//#region 🪢️TaxonomyMounts


//#endregion 🪢️TaxonomyMounts

//#region 🧩️ArtifactItems4
pub mod artifact_items_4 {
use crate::{MINDMAP_WIRES_SCHEMA};
use semio_plugin::{ArtifactKindSpec, MediaClass, MediaForm, MediaType, OsMediaCapability};

//#region 🔖️ArtifactKind
/// 🗂️ This artifact's `ArtifactKindSpec` — stitched into the app manifest by
/// `crate::editor::wires::create_wires_app`'s `🔖️Manifest` region.
pub fn artifact_kind() -> ArtifactKindSpec {
    ArtifactKindSpec {
        id: "graph.wires".into(),
        label: semio_ui_locale::LocalizedLabel::native("Wires Graph", "Leitungsgraph"),
        source_format: MINDMAP_WIRES_SCHEMA.into(),
        component_kind: "wires".into(),
        dimension: "graph".into(),
        media_capability: OsMediaCapability::MeshOnly,
        media_type: MediaType { class: MediaClass::Graph, form: MediaForm::Dag },
        schema: MINDMAP_WIRES_SCHEMA.into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: crate::WIRES_EXPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect(),
        import_stdio_kinds: crate::WIRES_IMPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect(),
    }
}
//#endregion 🔖️ArtifactKind
}
//#endregion 🧩️ArtifactItems4

