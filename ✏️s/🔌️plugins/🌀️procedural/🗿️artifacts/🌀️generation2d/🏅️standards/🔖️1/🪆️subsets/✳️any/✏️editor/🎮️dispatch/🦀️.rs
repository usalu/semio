//! 🎮️ Generation2d editor dispatch: the typed command schema, the instance operation owner and the drawing text preview works that any app serving this schema mounts.
#![allow(clippy::result_large_err)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;

use semio_s_artifact_procedural_retained_source::export_input;
use semio_s_artifact_procedural_2d_editor_commands::add_generation;
use semio_s_artifact_procedural_2d_editor_commands::add_widget;
use semio_s_artifact_procedural_2d_editor_commands::canvas_pointer_down;
use semio_s_artifact_procedural_2d_editor_commands::canvas_pointer_move;
use semio_s_artifact_procedural_2d_editor_commands::canvas_pointer_up;
use semio_s_artifact_procedural_2d_editor_commands::canvas_wheel;
use semio_s_artifact_procedural_2d_editor_commands::connect_media_ports;
use semio_s_artifact_procedural_2d_editor_commands::enter_generate;
use semio_s_artifact_procedural_2d_editor_commands::export_document;
use semio_s_artifact_procedural_2d_editor_commands::flow_eval_resolve;
use semio_s_artifact_procedural_2d_editor_commands::flow_eval_tick;
use semio_s_artifact_procedural_2d_editor_commands::{import_drawing, import_drawing_request};
use semio_s_artifact_procedural_2d_editor_commands::move_media_node;
use semio_s_artifact_procedural_2d_node_graph_edit as node_graph_edit;
use semio_s_artifact_procedural_2d_editor_commands::node_graph_viewport;
use semio_s_artifact_procedural_2d_editor_commands::remove_generation;
use semio_s_artifact_procedural_2d_editor_commands::remove_widget;
use semio_s_artifact_procedural_2d_editor_commands::rename_generation;
use semio_s_artifact_procedural_2d_editor_commands::reorganize;
use semio_s_artifact_procedural_2d_editor_commands::select_generation;
use semio_s_artifact_procedural_2d_editor_commands::set_active_example;
use semio_s_artifact_procedural_2d_editor_commands::set_contributions;
use semio_s_artifact_procedural_2d_editor_commands::set_eval_outputs;
use semio_s_artifact_procedural_2d_editor_commands::set_show_mode;
use semio_s_artifact_procedural_2d_editor_commands::update_generation_values;
use semio_s_artifact_procedural_2d_editor_config::Generation2dConfig;
use semio_s_artifact_procedural_2d_editor_config::Generation2dConfigMutation;
use semio_s_artifact_procedural_2d_editor_commands::flow_eval_tick::generation2d_preview_target;
use semio_s_artifact_procedural_2d_mode_edit::windows::preview as edit_preview;
use semio_s_artifact_procedural_2d_mode_generate::windows::preview as generate_preview;
use semio_s_artifact_procedural_2d_mutations::Generation2dMutation;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_framework::InteractiveJobClassification;
use semio_os_flow::FlowEvalSession;
use semio_plugin::retained_command::ArtifactRetainedWorkCapacity;
use semio_plugin::ActionDefinition;
use semio_plugin::ActionKind;
use semio_plugin::ArtifactView;
use semio_plugin::CommandDefinition;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::MediaClass;
use semio_plugin::MediaForm;
use semio_plugin::MediaType;
use semio_plugin::NoDraftMutation;
use semio_s_artifact_procedural_2d_preview_eval::PreviewEvalRunLink;
use semio_s_artifact_procedural_2d_preview_eval::PreviewEvalRunOwner;
use semio_s_artifact_procedural_2d_preview_eval::PreviewEvalSessions;
use semio_s_artifact_procedural_2d_preview_eval::PreviewEvalWindow;
use semio_s_artifact_procedural_retained_source::retained_catalogue_lifecycle;

#[path = "../🛰️owner-and-io/🦀️.rs"]
mod owner_and_io;
pub use owner_and_io::*;

use text_preview::scan as text_scan;

/// 🎮️ Any app that serves the generation2d command schema over generation2d snapshots.
pub trait Generation2dCommandApp: semio_plugin::ArtifactApp<Command = Generation2dCommand, Snapshot = Generation2dSnapshot> {}

impl<A: semio_plugin::ArtifactApp<Command = Generation2dCommand, Snapshot = Generation2dSnapshot>> Generation2dCommandApp for A {}

semio_plugin::app_commands! {
    /// 🎯️ `Generation2dPlayApp::Command` — the SOLE dispatch surface for generation2d's own behavior.
    /// Each row states BOTH the manifest action id (`command_id()`) and the `dsl` wire keyword
    /// order is the binary variant ordinal: appending is safe, reordering is a wire-format break.**
    pub enum Generation2dCommand for Generation2dSnapshot, Generation2dMutation, Generation2dConfig, Generation2dConfigMutation, ctx = FlowEvalSession {
        "nodeGraphEdit" as "node-graph-edit" => node_graph_edit::NodeGraphEdit,
        "moveMediaNode" as "move-media-node" => move_media_node::MoveMediaNode,
        "addWidget" as "add-widget" => add_widget::AddWidget,
        "removeWidget" as "remove-widget" => remove_widget::RemoveWidget,
        "connectMediaPorts" as "connect-media-ports" => connect_media_ports::ConnectMediaPorts,
        "reorganize" as "reorganize" => reorganize::Reorganize,
        "addGeneration" as "add-generation" => add_generation::AddGeneration,
        "removeGeneration" as "remove-generation" => remove_generation::RemoveGeneration,
        "renameGeneration" as "rename-generation" => rename_generation::RenameGeneration,
        "updateGenerationValues" as "update-generation-values" => update_generation_values::UpdateGenerationValues,
        "nodeGraphViewport" as "node-graph-viewport" => node_graph_viewport::NodeGraphViewport,
        "setShowMode" as "set-show-mode" => set_show_mode::SetShowMode,
        "generate" as "generate" => enter_generate::Generate,
        "setEvalOutputs" as "set-eval-outputs" => set_eval_outputs::SetEvalOutputs,
        "canvasPointerDown" as "canvas-pointer-down" => canvas_pointer_down::CanvasPointerDown,
        "canvasPointerMove" as "canvas-pointer-move" => canvas_pointer_move::CanvasPointerMove,
        "canvasPointerUp" as "canvas-pointer-up" => canvas_pointer_up::CanvasPointerUp,
        "canvasWheel" as "canvas-wheel" => canvas_wheel::CanvasWheel,
        "selectGeneration" as "select-generation" => select_generation::SelectGeneration,
        "flowEvalTick" as "flow-eval-tick" => flow_eval_tick::FlowEvalTick,
        "flowEvalResolve" as "flow-eval-resolve" => flow_eval_resolve::FlowEvalResolve,
        "flowDrawTextResolve" as "flow-draw-text-resolve" => text_preview::FlowDrawTextResolve,
        "setContributions" as "set-contributions" => set_contributions::SetContributions,
        "setActiveExample" as "active-example" => set_active_example::SetActiveExample,
        "flowDrawTextScan" as "flow-draw-text-scan" => text_scan::FlowDrawTextScan,
        "exportDocument" as "export-document" => export_document::ExportDocument,
        "importDrawingRequest" as "import-drawing-request" => import_drawing_request::ImportDrawingRequest,
        "importDrawing" as "import-drawing" => import_drawing::ImportDrawing,
    }
}

/// 🧬️ The action id and arguments of a generation command; `None` for any other command.
pub fn generation_action(command: &Generation2dCommand) -> Option<(&'static str, Option<semio_framework_value::DslValue>)> {
    use semio_framework_value::DslValue;
    match command {
        Generation2dCommand::AddGeneration(_) => Some(("addGeneration", None)),
        Generation2dCommand::RemoveGeneration(payload) => Some(("removeGeneration", Some(DslValue::object([("id".into(), DslValue::String(payload.id.clone()))])))),
        Generation2dCommand::RenameGeneration(payload) => Some(("renameGeneration", Some(DslValue::object([("id".into(), DslValue::String(payload.id.clone())), ("name".into(), DslValue::String(payload.name.clone()))])))),
        Generation2dCommand::UpdateGenerationValues(payload) => Some(("updateGenerationValues", Some(payload.arguments()))),
        Generation2dCommand::SelectGeneration(payload) => Some(("selectGeneration", Some(DslValue::object([("id".into(), payload.id.clone().map_or(DslValue::Null, DslValue::String))])))),
        _ => None,
    }
}

/// 🧮️ The ONE declared quantity of every generation2d retained route: at most 32 point-invertible
/// durable items per gesture. The preflight ceiling below, every `extent` a work answers, both
/// durable lanes' one-item store footprint and the bounded proof's work units are all read off it —
/// never spelled again. No extent grows with the document: work that reads every widget runs in
/// bounded steps.
pub const GENERATION2D_RETAINED_CAPACITY: ArtifactRetainedWorkCapacity = ArtifactRetainedWorkCapacity::for_invertible_items(32);

pub const GENERATION2D_RETAINED_WORK_ITEMS: usize = GENERATION2D_RETAINED_CAPACITY.work_items();

/// 🧮️ Every generation2d retained route owes the rows of one durable item.
pub fn generation2d_bounded_extent(_command: &Generation2dCommand, _snapshot: &Generation2dSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    GENERATION2D_RETAINED_CAPACITY.rows_for_items(1)
}

impl Default for Generation2dInstanceOperationOwner {
    fn default() -> Self {
        Self::new()
    }
}
