//! 🕹️ Flow command: the aggregated `FlowCommand` enum assembled from the `🎮️commands/*` payload modules. See [`super`].

use crate::{FlowMutation, FlowSnapshot};
use flow::FlowEvalSession;
use semio_plugin::{NoConfig, NoConfigMutation};
use crate::editor::flow::commands::{
    add_widget, artifact_access, connect_media_ports, context_menu_at, delete_selection, disconnect, duplicate_widget, evaluate, flow_eval_cancel, flow_eval_resolve, flow_eval_tick, flow_tessellate_resolve, focus_selection, move_media_node, node_graph_edit, node_graph_viewport,
    open_spotlight, patch_flow_widgets, remove_widget, rename_flow_widget, reorganize, replace_image, set_active_example, set_catalogue_sections, set_cluster_view, set_grid_factor, set_grid_snap_enabled, set_grid_visible, set_lod_mode,
    set_contributions, set_preview_mesh, set_preview_off, set_proximity_distance, spotlight_commit, export_graph, import_graph, import_graph_request
};
use crate::editor::flow::commands::node_graph_edit::canvas_items::{add_comment, add_frame, add_template};
use crate::editor::flow::modes::generate::commands::{add_generation, remove_generation, rename_generation, select_generation, update_generation_values};

#[path = "📄️page-input/🦀️.rs"]
pub mod page_input;

/// 📄️ A page request for the addressed preview window.
pub mod set_preview_outline_page {
    use super::*;
    pub use super::page_input::page_offset;
    #[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "set-preview-outline-page")]
    pub struct SetPreviewOutlinePage { pub offset: u64, pub anchor: String }
    /// 📄️ Publication is owned by the addressed retained command route.
    pub fn handle(_: &SetPreviewOutlinePage, _: &semio_plugin::ArtifactView<'_, FlowSnapshot>, _: &semio_plugin::ConfigView<'_, NoConfig>, _: &mut FlowEvalSession) -> Result<semio_plugin::Emit<FlowMutation, NoConfigMutation>, semio_plugin::Fault> { Ok(semio_plugin::Emit::default()) }
}

semio_plugin::app_commands! {
    /// 🎯️ `FlowPlayApp::Command` — the SOLE dispatch surface for flow's own behavior, assembled from the
    /// `🎮️commands/*` payload modules. Each row states BOTH the manifest action id (`command_id()`, the
    /// camelCase id declared in `🔖️Manifest` below) and the `dsl` wire keyword (the kebab-case
    /// `#[dsl(key = ..)]` the binary/text codec uses) — they are genuinely different vocabularies, and
    /// is safe, reordering is a wire-format break.**
    ///
    /// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: `setSelection`/`clearSelection`/
    /// `selectAll`/`selectNode`/`nodeGraphSelect`/`nodeGraphHover`/`graphPointerDown` are deleted — the
    /// framework auto-injects `interactionSelect`/`interactionHover`/`clearSelection`/`selectAll`/
    /// `setSelectionMode`/`setInteractionGranularity` for the declared "graph" domain instead (see
    /// `🔖️Manifest`). `deleteSelection`/`focusSelection`/`nodeGraphEdit`/`spotlightCommit` read that
    /// domain's live selection via `InteractionView` — `FlowPlayApp::handle` routes them through their
    /// own `apply` (this macro's generated `dispatch(doc, cfg, session)` has no `interaction` slot).
    pub enum FlowCommand for FlowSnapshot, FlowMutation, NoConfig, NoConfigMutation, ctx = FlowEvalSession {
        "addWidget" as "add-widget" => add_widget::AddWidget,
        "removeWidget" as "remove-widget" => remove_widget::RemoveWidget,
        "duplicateWidget" as "duplicate-widget" => duplicate_widget::DuplicateWidget,
        "deleteSelection" as "delete-selection" => delete_selection::DeleteSelection,
        "disconnect" as "disconnect" => disconnect::Disconnect,
        "connectMediaPorts" as "connect-media-ports" => connect_media_ports::ConnectMediaPorts,
        "moveMediaNode" as "move-media-node" => move_media_node::MoveMediaNode,
        "reorganize" as "reorganize" => reorganize::Reorganize,
        "patchFlowWidgets" as "patch-flow-widgets" => patch_flow_widgets::PatchFlowWidgets,
        "renameFlowWidget" as "rename-flow-widget" => rename_flow_widget::RenameFlowWidget,
        "nodeGraphEdit" as "node-graph-edit" => node_graph_edit::NodeGraphEdit,
        "spotlightCommit" as "spotlight-commit" => spotlight_commit::SpotlightCommit,
        "setActiveExample" as "set-active-example" => set_active_example::SetActiveExample,
        "evaluate" as "evaluate" => evaluate::Evaluate,
        "focusSelection" as "focus-selection" => focus_selection::FocusSelection,
        "nodeGraphViewport" as "node-graph-viewport" => node_graph_viewport::NodeGraphViewport,
        "setLodMode" as "set-lod-mode" => set_lod_mode::SetLodMode,
        "setProximityDistance" as "set-proximity-distance" => set_proximity_distance::SetProximityDistance,
        "setGridVisible" as "set-grid-visible" => set_grid_visible::SetGridVisible,
        "setGridSnapEnabled" as "set-grid-snap-enabled" => set_grid_snap_enabled::SetGridSnapEnabled,
        "setGridFactor" as "set-grid-factor" => set_grid_factor::SetGridFactor,
        "contextMenuAt" as "context-menu-at" => context_menu_at::ContextMenuAt,
        "setPreviewOff" as "set-preview-off" => set_preview_off::SetPreviewOff,
        "openSpotlight" as "open-spotlight" => open_spotlight::OpenSpotlight,
        "replaceImage" as "replace-image" => replace_image::ReplaceImage,
        "setCatalogueSections" as "set-catalogue-sections" => set_catalogue_sections::SetCatalogueSections,
        "addGeneration" as "add-generation" => add_generation::AddGeneration,
        "removeGeneration" as "remove-generation" => remove_generation::RemoveGeneration,
        "selectGeneration" as "select-generation" => select_generation::SelectGeneration,
        "renameGeneration" as "rename-generation" => rename_generation::RenameGeneration,
        "updateGenerationValues" as "update-generation-values" => update_generation_values::UpdateGenerationValues,
        "flowEvalTick" as "flow-eval-tick" => flow_eval_tick::FlowEvalTick,
        "flowEvalResolve" as "flow-eval-resolve" => flow_eval_resolve::FlowEvalResolve,
        "setContributions" as "set-contributions" => set_contributions::SetContributions,
        "flowArtifactSync" as "flow-artifact-sync" => artifact_access::FlowArtifactSync,
        "flowArtifactAnswer" as "flow-artifact-answer" => artifact_access::FlowArtifactAnswer,
        "flowRunOutput" as "flow-run-output" => artifact_access::FlowRunOutput,
        "flowArtifactChoose" as "flow-artifact-choose" => artifact_access::FlowArtifactChoose,
        "flowArtifactRelease" as "flow-artifact-release" => artifact_access::FlowArtifactRelease,
        "flowEvalCancel" as "flow-eval-cancel" => flow_eval_cancel::FlowEvalCancel,
        "setClusterView" as "set-cluster-view" => set_cluster_view::SetClusterView,
        "flowTessellateResolve" as "flow-tessellate-resolve" => flow_tessellate_resolve::FlowTessellateResolve,
        "setPreviewMesh" as "set-preview-mesh" => set_preview_mesh::SetPreviewMesh,
        "addComment" as "add-comment" => add_comment::AddComment,
        "addFrame" as "add-frame" => add_frame::AddFrame,
        "addTemplate" as "add-template" => add_template::AddTemplate,
        "exportGraph" as "export-graph" => export_graph::ExportGraph,
        "importGraphRequest" as "import-graph-request" => import_graph_request::ImportGraphRequest,
        "importGraph" as "import-graph" => import_graph::ImportGraph,
        "setPreviewOutlinePage" as "set-preview-outline-page" => set_preview_outline_page::SetPreviewOutlinePage,
    }
}
