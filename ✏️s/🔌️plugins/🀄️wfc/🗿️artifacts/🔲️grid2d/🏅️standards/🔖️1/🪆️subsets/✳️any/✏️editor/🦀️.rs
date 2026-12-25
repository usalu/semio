//! ✏️ 2D-grid editor — the authored `ArtifactEditor` surface for `s.wfc.grid2d@1/*`. Two panes:
//! `🔲️grid` (the interactive Canvas2d over the authored grid) and `👁️preview` (the Canvas2d render of
//! the SOLVED assignment). Every document command maps 1:1 onto a real `Grid2dMutation` builder
//! from the schema tree — no synthetic "set field" indirection, because the domain's own mutations
//! are already exactly that granular. Camera, grid and active-tile commands write the pane configuration; the solve result belongs to app transient state.

use crate::editor::grid2d::cells;
use crate::editor::grid2d::hand::{self, Situation};
use crate::editor::grid2d::modes::edit;
use crate::editor::grid2d::panels::artifact as artifact_panel;
use crate::editor::grid2d::panels::inspection as inspection_panel;
use crate::editor::grid2d::modes::edit::tools::fill as fill_tool;
use crate::mutations::replace_content;
use crate::standards::v1::subsets::any::schema::mutations::replace_content::Grid2dContent;
use crate::editor::grid2d::modes::edit::windows::{grid, preview};
use crate::editor::grid2d::window::{self, Grid2dWindowConfig};
use crate::mutations::{
    assign_cells, change_cell_size, change_periodicity, change_rule, change_seed, change_solver, change_tile_symmetry, change_tile_label, change_tile_media, change_tile_weight, create_rule, create_tile, delete_rule, delete_tile, mask_cell, pin_cell, resize_grid, unmask_cell, unpin_cell,
};
use crate::schema::snapshot::{WfcCellAssignment2d, WfcAdjacencyRule2d, WfcColor, WfcPathSegment, WfcPoint2, WfcTile2d, WfcTileMedia2d, WfcVectorPath, WfcHeuristic2d, WfcRestart2d, WfcRestartKind2d, WfcSolver2d, WfcTileSymmetry2d};
use crate::{Grid2dMutation, Grid2dSnapshot, WFC_GRID2D_DIALECT, WFC_GRID2D_DOCUMENT_SCHEMA};
use semio_framework::{ToolExecutionContract, ToolFactoryKey, ToolJobFactoryError};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandInputs, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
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
use semio_plugin::InteractiveJobClassification;
use semio_ui_locale::Label;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
#[path = "🎮️commands/📤️media/🦀️.rs"]
pub mod media;

#[path = "🫧️transient/🦀️.rs"]
pub mod transient;
use transient::{Grid2dTransient, Grid2dTransientMutation, SetSolve};
use semio_plugin::ToolRef;
use semio_plugin::ToolRunJob;
use semio_plugin::ToolRunJobPurpose;
use semio_plugin::ToolRunJobRequest;
use semio_plugin::ViewModel;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️ActiveUtility
/// 🧰️ The utility armed for the window being rendered or dispatched: the React host arms utilities
/// per window INSTANCE (`active_utility_by_window_id`) and mirrors only the shell's ACTIVE window
/// into the flat `active_utility_id`, so a pane that is not the active window would otherwise read
/// `None` and run every click as a plain pick.
pub fn grid2d_active_utility(view: &ViewModel) -> &str {
    view.contextual_utility()
        .unwrap_or(grid::UTILITY_SELECT)
}
//#endregion 🔖️ActiveUtility

//#region 🔖️Command
/// ✏️ The editor's typed command channel — one variant per real `Grid2dMutation` kind plus the
/// pane-local view verbs (camera, grid chrome, active tile, solve).
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned)]
pub enum Grid2dEditorCommand {
    #[dsl(key = "change-seed")]
    ChangeSeed { seed: u64 },
    #[dsl(key = "resize-grid")]
    ResizeGrid { width: u32, height: u32 },
    #[dsl(key = "change-cell-size")]
    ChangeCellSize { cell_width: f64, cell_height: f64 },
    #[dsl(key = "change-periodicity")]
    ChangePeriodicity { periodic_x: bool, periodic_y: bool },
    #[dsl(key = "create-tile")]
    CreateTile { id: String, label: Option<String>, weight: f64 },
    #[dsl(key = "delete-tile")]
    DeleteTile { id: String },
    #[dsl(key = "change-tile-weight")]
    ChangeTileWeight { id: String, weight: f64 },
    #[dsl(key = "change-tile-media")]
    ChangeTileMedia { id: String, kind: String, color: String },
    #[dsl(key = "change-tile-label")]
    ChangeTileLabel { id: String, label: Option<String> },
    #[dsl(key = "change-solver")]
    ChangeSolver { heuristic: String, max_backtracks: Option<u64>, restart: String, restart_base: Option<u64>, restart_factor: Option<f64>, max_attempts: u32 },
    #[dsl(key = "change-tile-symmetry")]
    ChangeTileSymmetry { id: String, symmetry: String },
    #[dsl(key = "change-rule")]
    ChangeRule { id: String, direction: String, allowed: bool },
    #[dsl(key = "create-rule")]
    CreateRule { id: String, tile_a_id: String, tile_b_id: String, direction: String, allowed: bool },
    #[dsl(key = "delete-rule")]
    DeleteRule { id: String },
    #[dsl(key = "pin-cell")]
    PinCell { x: u32, y: u32, tile_id: String },
    #[dsl(key = "unpin-cell")]
    UnpinCell { x: u32, y: u32 },
    #[dsl(key = "mask-cell")]
    MaskCell { x: u32, y: u32 },
    #[dsl(key = "unmask-cell")]
    UnmaskCell { x: u32, y: u32 },
    #[dsl(key = "assign-cells")]
    AssignCells { x: u32, y: u32, tile_id: String, allowed: String },
    /// 🖱️ One board click, resolved against the pane's ARMED utility: `pin` writes the active tile,
    /// `mask` toggles the hole, `select` changes nothing.
    #[dsl(key = "pick-cell")]
    PickCell { x: u32, y: u32 },
    #[dsl(key = "set-active-tile")]
    SetActiveTile { tile_id: String },
    #[dsl(key = "set-camera")]
    SetCamera { x: f64, y: f64, zoom: f64 },
    #[dsl(key = "set-grid-visible")]
    SetGridVisible { visible: bool },
    #[dsl(key = "set-grid-snap-enabled")]
    SetGridSnapEnabled { enabled: bool },
    #[dsl(key = "set-grid-factor")]
    SetGridFactor { factor: f64 },
    /// 🏁 Starts the interactive fill tool run; the finished cache lands via `commit-fill`.
    #[dsl(key = "solve")]
    Solve,
    /// 💾 Publishes the finished fill commit into app transient state.
    #[dsl(key = "commit-fill")]
    CommitFill { solve_json: String },
    /// 🗃️ Loads one bundled example by its registered id — the navbar switcher's verb. The swap is
    /// ONE undoable history row: the ordinary mutations that turn the current document into the
    /// example, so undo restores every authored tile, rule, pin and mask.
    #[dsl(key = "set-active-example")]
    SetActiveExample { example_id: String },
    /// 🖱️ One pointer press on a canvas surface, in that surface's CSS pixels. Only the GRID pane's
    /// surface resolves to a cell; a press on the read-only preview is inert.
    #[dsl(key = "canvas-pointer-down")]
    CanvasPointerDown { surface_id: String, x: f64, y: f64, width: f64, height: f64 },
    /// 🖱️ Every other canvas gesture the host dispatches unprompted. Declared so it is never
    /// `refused: undeclared-action`, inert because this editor tracks no hover state.
    #[dsl(key = "canvas-gesture")]
    CanvasGesture { action: String },
    /// 🎥️ `Canvas2dHost`'s own debounced camera echo. A SEPARATE variant from `SetCamera` although
    /// both write the same config: `dispatch_typed_command_inner` refuses a command whose
    /// `command_id` is not the action id it was admitted under, so two action ids may never collapse
    /// onto one command.
    #[dsl(key = "sync-camera")]
    SyncCamera { x: f64, y: f64, zoom: f64 },
    /// 🖱️ The release the host reports for a marquee it previewed itself, or for a plain click.
    #[dsl(key = "canvas-pointer-up")]
    CanvasPointerUp { surface_id: String, start_x: f64, start_y: f64, x: f64, y: f64, width: f64, height: f64, shift: bool, ctrl: bool, alt: bool, cancelled: bool },
    /// 📌️ Fully collapses the selected cells to one tile.
    #[dsl(key = "pin-cells")]
    PinCells { tile_id: String },
    /// ☑️ Toggles one candidate of the selected cells.
    #[dsl(key = "restrict-cells")]
    RestrictCells { tile_id: String },
    #[dsl(key = "release-cells")]
    ReleaseCells,
    #[dsl(key = "keep-preview")]
    KeepPreview,
    /// 🎯️ Runs the solver for the selected cells only.
    #[dsl(key = "collapse-selected")]
    CollapseSelected,
    #[dsl(key = "toggle-mask-cells")]
    ToggleMaskCells,
    #[dsl(key = "pin-candidate")]
    PinCandidate { slot: u32 },
    #[dsl(key = "select-step")]
    SelectStep { direction: String, extend: bool },
    #[dsl(key = "select-all-cells")]
    SelectAllCells,
    #[dsl(key = "exportMedia")]
    ExportMedia { format: String },
    #[dsl(key = "loadMediaRequest")]
    LoadMediaRequest,
    #[dsl(key = "importMediaFile")]
    ImportMediaFile { name: String, payload: String },
}

impl protocol::OpBinary for Grid2dEditorCommand {
    /// 🎯️ The typed tool ids this command channel generates. WITHOUT this the trait default
    /// (`["typed-command"]`) makes `validate_tool_job_rows` compute an EMPTY expected set, every
    /// bounded-first-step proof below is dropped, and `qualified_tool_proof` then refuses every UI
    /// dispatch with `interactive-job.missing-factory` — a complete, correctly classified, completely
    /// dead action roster.
    const TOOL_JOB_IDS: &'static [&'static str] = GRID2D_TOOL_IDS;
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}

/// 🏷️ Every manifest action id this editor dispatches, in `Grid2dEditorCommand` row order. The
/// `#[dsl(key)]` spelling IS the manifest action id for every document verb; the camelCase rows are
/// framework/host-owned ids (the navbar picker and `Canvas2dHost` dispatch those exact strings).
pub const GRID2D_TOOL_IDS: &[&str] = &[
    "change-seed",
    "resize-grid",
    "change-cell-size",
    "change-periodicity",
    "create-tile",
    "delete-tile",
    "change-tile-weight",
    "change-tile-media",
    "change-tile-label",
    "change-solver",
    "change-tile-symmetry",
    "change-rule",
    "create-rule",
    "delete-rule",
    "pin-cell",
    "unpin-cell",
    "mask-cell",
    "unmask-cell",
    "assign-cells",
    "pick-cell",
    "set-active-tile",
    "set-camera",
    "set-grid-visible",
    "set-grid-snap-enabled",
    "set-grid-factor",
    "solve",
    "commit-fill",
    "setActiveExample",
    "canvasPointerDown",
    "canvasPointerMove",
    "canvasPointerUp",
    "canvasDoubleClick",
    "setCamera",
    "pin-cells",
    "restrict-cells",
    "release-cells",
    "keep-preview",
    "collapse-selected",
    "toggle-mask-cells",
    "pin-candidate-1",
    "pin-candidate-2",
    "pin-candidate-3",
    "pin-candidate-4",
    "pin-candidate-5",
    "pin-candidate-6",
    "pin-candidate-7",
    "pin-candidate-8",
    "pin-candidate-9",
    "select-left",
    "select-right",
    "select-up",
    "select-down",
    "extend-left",
    "extend-right",
    "extend-up",
    "extend-down",
    "select-all-cells",
    "exportMedia",
    "loadMediaRequest",
    "importMediaFile",
];

/// 🏷️ The manifest action id one command was declared under — command-log labelling and the
/// registry's kind-discipline lookup both read it. A raw canvas gesture carries its own host id, so
/// three inert verbs share one command variant without losing their identity.
pub fn grid2d_command_id(command: &Grid2dEditorCommand) -> &'static str {
    match command {
        Grid2dEditorCommand::ChangeSeed { .. } => "change-seed",
        Grid2dEditorCommand::ResizeGrid { .. } => "resize-grid",
        Grid2dEditorCommand::ChangeCellSize { .. } => "change-cell-size",
        Grid2dEditorCommand::ChangePeriodicity { .. } => "change-periodicity",
        Grid2dEditorCommand::CreateTile { .. } => "create-tile",
        Grid2dEditorCommand::DeleteTile { .. } => "delete-tile",
        Grid2dEditorCommand::ChangeTileWeight { .. } => "change-tile-weight",
        Grid2dEditorCommand::ChangeTileMedia { .. } => "change-tile-media",
        Grid2dEditorCommand::ChangeTileLabel { .. } => "change-tile-label",
        Grid2dEditorCommand::ChangeSolver { .. } => "change-solver",
        Grid2dEditorCommand::ChangeTileSymmetry { .. } => "change-tile-symmetry",
        Grid2dEditorCommand::ChangeRule { .. } => "change-rule",
        Grid2dEditorCommand::CreateRule { .. } => "create-rule",
        Grid2dEditorCommand::DeleteRule { .. } => "delete-rule",
        Grid2dEditorCommand::PinCell { .. } => "pin-cell",
        Grid2dEditorCommand::UnpinCell { .. } => "unpin-cell",
        Grid2dEditorCommand::MaskCell { .. } => "mask-cell",
        Grid2dEditorCommand::UnmaskCell { .. } => "unmask-cell",
        Grid2dEditorCommand::AssignCells { .. } => "assign-cells",
        Grid2dEditorCommand::PickCell { .. } => "pick-cell",
        Grid2dEditorCommand::SetActiveTile { .. } => "set-active-tile",
        Grid2dEditorCommand::SetCamera { .. } => "set-camera",
        Grid2dEditorCommand::SetGridVisible { .. } => "set-grid-visible",
        Grid2dEditorCommand::SetGridSnapEnabled { .. } => "set-grid-snap-enabled",
        Grid2dEditorCommand::SetGridFactor { .. } => "set-grid-factor",
        Grid2dEditorCommand::Solve => "solve",
        Grid2dEditorCommand::CommitFill { .. } => "commit-fill",
        Grid2dEditorCommand::SetActiveExample { .. } => "setActiveExample",
        Grid2dEditorCommand::CanvasPointerDown { .. } => "canvasPointerDown",
        Grid2dEditorCommand::CanvasGesture { action } => match action.as_str() {
            "canvasDoubleClick" => "canvasDoubleClick",
            _ => "canvasPointerMove",
        },
        Grid2dEditorCommand::SyncCamera { .. } => "setCamera",
        Grid2dEditorCommand::CanvasPointerUp { .. } => "canvasPointerUp",
        Grid2dEditorCommand::PinCells { .. } => "pin-cells",
        Grid2dEditorCommand::RestrictCells { .. } => "restrict-cells",
        Grid2dEditorCommand::ReleaseCells => "release-cells",
        Grid2dEditorCommand::KeepPreview => "keep-preview",
        Grid2dEditorCommand::CollapseSelected => "collapse-selected",
        Grid2dEditorCommand::ToggleMaskCells => "toggle-mask-cells",
        Grid2dEditorCommand::PinCandidate { slot } => CANDIDATE_IDS[(slot.clamp(&1, &9) - 1) as usize],
        Grid2dEditorCommand::SelectStep { direction, extend } => STEP_IDS.iter().find(|(_, token, extends)| token == direction && extends == extend).map_or(STEP_IDS[0].0, |(id, ..)| id),
        Grid2dEditorCommand::SelectAllCells => "select-all-cells",
        Grid2dEditorCommand::ExportMedia { .. } => "exportMedia",
        Grid2dEditorCommand::LoadMediaRequest => "loadMediaRequest",
        Grid2dEditorCommand::ImportMediaFile { .. } => "importMediaFile",
    }
}

/// 🔢️ One action id per number key, since a keybinding carries no argument.
pub const CANDIDATE_IDS: [&str; 9] = ["pin-candidate-1", "pin-candidate-2", "pin-candidate-3", "pin-candidate-4", "pin-candidate-5", "pin-candidate-6", "pin-candidate-7", "pin-candidate-8", "pin-candidate-9"];
/// ⌨️ The arrow-key actions as `(action id, direction token, extends)`.
pub const STEP_IDS: [(&str, &str, bool); 8] = [
    ("select-left", "LEFT", false),
    ("select-right", "RIGHT", false),
    ("select-up", "TOP", false),
    ("select-down", "BOTTOM", false),
    ("extend-left", "LEFT", true),
    ("extend-right", "RIGHT", true),
    ("extend-up", "TOP", true),
    ("extend-down", "BOTTOM", true),
];
//#endregion 🔖️Command

//#region 🧵️RetainedCommands
/// 🧬️ The payload schema id every 2D-grid retained command job is admitted under.
const GRID2D_RETAINED_COMMAND_SCHEMA: &str = "s.wfc.grid2d/v1.tool-command.v1";
/// 🎒️ Dispatch ceiling covers tile media and escaped solve caches admitted by the tick protocol.
const GRID2D_RETAINED_RAW_BYTES: usize = 1 << 20;
/// 📬️ Publication ceiling covers authored media, revision-bound solve caches and one exported picture.
const GRID2D_ARTIFACT_MUTATION_MAXIMUM_BYTES: usize = 1 << 25;

const fn artifact_route(tool_id: &'static str) -> ArtifactToolPublicationContract {
    ArtifactToolPublicationContract { tool_id, lanes: &[ArtifactToolPublicationLane::Artifact] }
}

const fn window_config_route(tool_id: &'static str) -> ArtifactToolPublicationContract {
    ArtifactToolPublicationContract { tool_id, lanes: &[ArtifactToolPublicationLane::WindowConfig] }
}

const fn interaction_route(tool_id: &'static str) -> ArtifactToolPublicationContract {
    ArtifactToolPublicationContract { tool_id, lanes: &[ArtifactToolPublicationLane::Interaction] }
}

const fn host_only_route(tool_id: &'static str) -> ArtifactToolPublicationContract {
    ArtifactToolPublicationContract { tool_id, lanes: &[ArtifactToolPublicationLane::HostOnly] }
}

/// 🚦️ Per-tool publication lanes, read straight off each command's own emit: the sixteen mutation
/// verbs and the two click routes publish document edits, the camera/grid/active-tile/solve verbs
/// publish this pane's window config, the example switch publishes its mutation batch, and the inert gestures publish nothing.
const GRID2D_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    artifact_route("change-seed"),
    artifact_route("resize-grid"),
    artifact_route("change-cell-size"),
    artifact_route("change-periodicity"),
    artifact_route("create-tile"),
    artifact_route("delete-tile"),
    artifact_route("change-tile-weight"),
    artifact_route("change-tile-media"),
    artifact_route("change-tile-label"),
    artifact_route("change-solver"),
    artifact_route("change-tile-symmetry"),
    artifact_route("change-rule"),
    artifact_route("create-rule"),
    artifact_route("delete-rule"),
    artifact_route("pin-cell"),
    artifact_route("unpin-cell"),
    artifact_route("mask-cell"),
    artifact_route("unmask-cell"),
    artifact_route("assign-cells"),
    artifact_route("pick-cell"),
    artifact_route("canvasPointerDown"),
    window_config_route("set-active-tile"),
    window_config_route("set-camera"),
    window_config_route("setCamera"),
    window_config_route("set-grid-visible"),
    window_config_route("set-grid-snap-enabled"),
    window_config_route("set-grid-factor"),
    window_config_route("solve"),
    ArtifactToolPublicationContract { tool_id: "commit-fill", lanes: &[ArtifactToolPublicationLane::Transient] },
    artifact_route("setActiveExample"),
    host_only_route("canvasPointerMove"),
    ArtifactToolPublicationContract { tool_id: "canvasPointerUp", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Interaction] },
    host_only_route("canvasDoubleClick"),
    artifact_route("pin-cells"),
    artifact_route("restrict-cells"),
    artifact_route("release-cells"),
    artifact_route("keep-preview"),
    artifact_route("toggle-mask-cells"),
    artifact_route("pin-candidate-1"),
    artifact_route("pin-candidate-2"),
    artifact_route("pin-candidate-3"),
    artifact_route("pin-candidate-4"),
    artifact_route("pin-candidate-5"),
    artifact_route("pin-candidate-6"),
    artifact_route("pin-candidate-7"),
    artifact_route("pin-candidate-8"),
    artifact_route("pin-candidate-9"),
    window_config_route("collapse-selected"),
    interaction_route("select-left"),
    interaction_route("select-right"),
    interaction_route("select-up"),
    interaction_route("select-down"),
    interaction_route("extend-left"),
    interaction_route("extend-right"),
    interaction_route("extend-up"),
    interaction_route("extend-down"),
    interaction_route("select-all-cells"),
    host_only_route("exportMedia"),
    host_only_route("loadMediaRequest"),
    artifact_route("importMediaFile"),
];

fn grid2d_retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(GRID2D_RETAINED_RAW_BYTES, 64, 1, GRID2D_ARTIFACT_MUTATION_MAXIMUM_BYTES, 7_500)
}

/// 🧵️ The one retained work every 2D-grid verb rides: one bounded first step that runs the editor's
/// own dispatch and publishes its emit.
pub(crate) fn accepted_solve(command: &Grid2dEditorCommand, current: Option<&[u8; 32]>) -> Option<SetSolve> {
    let Grid2dEditorCommand::CommitFill { solve_json } = command else { return None };
    let cache = semio_framework_pack_json::from_json_str::<fill_tool::Grid2dCachedSolve>(solve_json, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    current.is_some_and(|revision| cache.source_revision.as_slice() == revision.as_slice()).then(|| SetSolve { payload_json: solve_json.clone() })
}

struct Grid2dCommandWork {
    tool_id: &'static str,
    consumed: bool,
}

impl ArtifactCommandWork<EditorApp<Grid2dEditor>> for Grid2dCommandWork {
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn extent(
        &self,
        command: &Grid2dEditorCommand,
        _snapshot: &Grid2dSnapshot,
        _interaction: &protocol::InteractionState,
        _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Grid2dEditor>>>,
    ) -> Option<usize> {
        GRID2D_TOOL_IDS.contains(&grid2d_command_id(command)).then_some(1)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Grid2dEditor>>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Grid2dEditor>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
        if self.consumed {
            return Err(refused("wfc.grid2d.retained.work-repeated"));
        }
        self.consumed = true;
        if grid2d_command_id(input.command) != self.tool_id {
            return Err(refused("wfc.grid2d.retained.route"));
        }
        let doc = ArtifactView::with_operation(input.snapshot, input.history, input.operation.clone());
        let cfg = ConfigView { snapshot: input.config, window: input.context.and_then(|context| context.window_config.as_ref()) };
        let view_state = input.context.and_then(|context| context.view_state.as_deref());
        let situation = Situation {
            selection: input.interaction.selection.get(cells::DOMAIN),
            solve_json: input.context.map_or("", |context| context.transient.as_ref().payload_json.as_str()),
            run: preview::live_fill_payload(input.context.and_then(|context| context.original_tool_run()), Some(input.operation.canonical_base_revision)),
            revision: Some(input.operation.canonical_base_revision),
            instance: input.operation.app_instance_id,
            live: input.context.and_then(|context| context.original_tool_run()).filter(|run| run.tool_id == fill_tool::TOOL_ID && matches!(run.state, semio_framework_tool_run::ToolRunState::Running | semio_framework_tool_run::ToolRunState::Paused | semio_framework_tool_run::ToolRunState::Aborting)).map(|run| (run.identity.id.app_instance_id, run.identity.id.run, run.state)),
        };
        let emit = Grid2dEditor::dispatch(input.command, &doc, &cfg, view_state, &situation)?;
        let transient = accepted_solve(input.command, Some(&input.operation.canonical_base_revision)).into_iter().map(Into::into).collect();
        Ok(ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: semio_plugin::EphemeralEmit { presence: Vec::new(), transient, window_transient: Vec::new() } })
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

/// 🏭️ The app-owned bounded tool-job factory. `qualified_tool_proof` refuses every typed command that
/// resolves to anything else, so this registration is what makes the whole roster reachable.
pub struct Grid2dCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl Grid2dCommandJobFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: GRID2D_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }

    fn register(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Grid2dEditor>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(Self::new(&controller))
    }
}

impl semio_framework::ToolJobFactory for Grid2dCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Grid2dEditor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Grid2dEditor>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        GRID2D_RETAINED_COMMAND_SCHEMA
    }
    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> ToolExecutionContract {
        grid2d_retained_contract()
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: GRID2D_RETAINED_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for Grid2dCommandJobFactory {
    type Owner = EditorApp<Grid2dEditor>;
    const TOOL_IDS: &'static [&'static str] = GRID2D_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = WFC_GRID2D_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = GRID2D_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️RetainedCommands

//#region 🔖️Args
fn arg<'a>(args: Option<&'a semio_framework_value::DslValue>, key: &str) -> Option<&'a semio_framework_value::DslValue> {
    match args {
        Some(semio_framework_value::DslValue::Object(entries)) => entries.iter().find(|(name, _)| name == key).map(|(_, value)| value),
        _ => None,
    }
}

fn arg_f64(args: Option<&semio_framework_value::DslValue>, key: &str, fallback: f64) -> f64 {
    match arg(args, key) {
        Some(semio_framework_value::DslValue::Number(number)) => number.as_f64(),
        Some(semio_framework_value::DslValue::String(text)) => text.parse().unwrap_or(fallback),
        _ => fallback,
    }
}

fn arg_u32(args: Option<&semio_framework_value::DslValue>, key: &str, fallback: u32) -> u32 {
    let value = arg_f64(args, key, f64::from(fallback));
    if value.is_finite() && value >= 0.0 {
        value as u32
    } else {
        fallback
    }
}

fn arg_u64(args: Option<&semio_framework_value::DslValue>, key: &str, fallback: u64) -> u64 {
    let value = arg_f64(args, key, fallback as f64);
    if value.is_finite() && value >= 0.0 {
        value as u64
    } else {
        fallback
    }
}

fn arg_optional_f64(args: Option<&semio_framework_value::DslValue>, key: &str) -> Option<f64> {
    match arg(args, key)? {
        semio_framework_value::DslValue::String(text) if text.trim().is_empty() => None,
        _ => Some(arg_f64(args, key, f64::NAN)).filter(|value| value.is_finite()),
    }
}

fn arg_optional_u64(args: Option<&semio_framework_value::DslValue>, key: &str) -> Option<u64> {
    arg_optional_f64(args, key).filter(|value| *value >= 0.0).map(|value| value as u64)
}

/// 🎛️ The solver settings one `change-solver` form states: tokens are parsed, parameters the chosen restart kind does not take are dropped, and a missing base or factor falls back to `1` and `2.0`. Admissibility (`maxAttempts >= 1`, …) stays the mutation's own refusal.
pub fn solver_from_command(heuristic: &str, max_backtracks: Option<u64>, restart: &str, restart_base: Option<u64>, restart_factor: Option<f64>, max_attempts: u32) -> Result<WfcSolver2d, Fault> {
    let heuristic = WfcHeuristic2d::parse(heuristic).ok_or_else(|| refused("wfc.grid2d.value.invalid").with_param("value", heuristic.to_string()))?;
    let kind = WfcRestartKind2d::parse(restart).ok_or_else(|| refused("wfc.grid2d.value.invalid").with_param("value", restart.to_string()))?;
    let base = restart_base.unwrap_or(1);
    let restart = match kind {
        WfcRestartKind2d::Never => WfcRestart2d { kind, base: None, factor: None },
        WfcRestartKind2d::Fixed | WfcRestartKind2d::Luby => WfcRestart2d { kind, base: Some(base), factor: None },
        WfcRestartKind2d::Geometric => WfcRestart2d { kind, base: Some(base), factor: Some(restart_factor.unwrap_or(2.0)) },
    };
    Ok(WfcSolver2d { heuristic, max_backtracks, restart, max_attempts })
}

fn arg_bool(args: Option<&semio_framework_value::DslValue>, key: &str, fallback: bool) -> bool {
    match arg(args, key) {
        Some(semio_framework_value::DslValue::Bool(value)) => *value,
        Some(semio_framework_value::DslValue::String(text)) => text == "true",
        _ => fallback,
    }
}

fn arg_string(args: Option<&semio_framework_value::DslValue>, key: &str) -> String {
    match arg(args, key) {
        Some(semio_framework_value::DslValue::String(text)) => text.clone(),
        Some(other) => semio_framework_pack_json::to_json_string(other),
        None => String::new(),
    }
}

/// 🔑️ The first of several spellings that carries a non-empty string — the navbar sends
/// `exampleId`, a palette form may send `id`, an inspector row `value`.
fn arg_string_any(args: Option<&semio_framework_value::DslValue>, keys: &[&str]) -> String {
    keys.iter().map(|key| arg_string(args, key)).find(|value| !value.is_empty()).unwrap_or_default()
}
//#endregion 🔖️Args

//#region 🔖️Examples
/// 📚️ One bundled example by the id the navbar switcher sends — the same ids the subset publishes
/// through `SubsetDeclaration.examples`, so a picker row and this lookup can never drift.
pub fn example_document(example_id: &str) -> Option<Grid2dSnapshot> {
    match if example_id.is_empty() { crate::examples::grid2d::pipes::ID } else { example_id } {
        crate::examples::grid2d::pipes::ID => Some(crate::examples::grid2d::pipes::document()),
        crate::examples::grid2d::terrain::ID => Some(crate::examples::grid2d::terrain::document()),
        _ => None,
    }
}

/// 🌱️ The one operation that carries `current` onto `target`, or nothing when it already holds that content. When only pins, restrictions and
/// masks differ it assigns exactly those cells, so undo and redo leave every other cell alone.
pub fn example_load_mutations(current: &Grid2dSnapshot, target: &Grid2dSnapshot) -> Vec<Grid2dMutation> {
    let content = Grid2dContent::of(target);
    if content.is_held_by(current) {
        return Vec::new();
    }
    let apart_from_hand = Grid2dContent { pinned: current.pinned.clone(), masked: current.masked.clone(), restricted: current.restricted.clone(), ..content.clone() };
    if !apart_from_hand.is_held_by(current) {
        return vec![replace_content(content)];
    }
    let (was, now) = (cells::Hand::of(current), cells::Hand::of(target));
    let touched: std::collections::BTreeSet<(u32, u32)> = [&was, &now].into_iter().flat_map(|hand| hand.pinned.keys().chain(hand.restricted.keys()).chain(hand.masked.iter())).map(|&(x, y)| (y, x)).collect();
    let assignments = touched
        .into_iter()
        .map(|(y, x)| {
            let masked = now.masked.contains(&(x, y));
            WfcCellAssignment2d { x, y, pinned: now.pinned.get(&(x, y)).map(|tile| (*tile).to_string()), allowed: now.restricted.get(&(x, y)).copied().unwrap_or_default().to_vec(), masked: (masked != was.masked.contains(&(x, y))).then_some(masked) }
        })
        .collect();
    vec![assign_cells(hand::changes(current, assignments))]
}

/// 🎨️ The solid media a tile control authors: `vector` is one filled unit square, `bitmap` a one-pixel palette bitmap, both in `color` (`#rrggbb` or `#rrggbbaa`).
pub fn solid_media(kind: &str, color: &str) -> Result<WfcTileMedia2d, Fault> {
    let digits = color.trim().trim_start_matches('#');
    let channel = |index: usize| digits.get(index * 2..index * 2 + 2).and_then(|pair| u32::from_str_radix(pair, 16).ok());
    let (Some(r), Some(g), Some(b)) = (channel(0), channel(1), channel(2)) else { return Err(refused("wfc.grid2d.value.invalid").with_param("value", color.to_string())) };
    let fill = WfcColor { r, g, b, a: if digits.len() >= 8 { channel(3).unwrap_or(255) } else { 255 } };
    match kind {
        "vector" => {
            let corner = |x: f64, y: f64| WfcPoint2 { x, y };
            let segments = vec![WfcPathSegment::MoveTo { to: corner(0.0, 0.0) }, WfcPathSegment::LineTo { to: corner(1.0, 0.0) }, WfcPathSegment::LineTo { to: corner(1.0, 1.0) }, WfcPathSegment::LineTo { to: corner(0.0, 1.0) }, WfcPathSegment::Close];
            Ok(WfcTileMedia2d::Vector { paths: vec![WfcVectorPath { segments, fill: Some(fill), stroke: None, stroke_width: 0.0 }] })
        }
        "bitmap" => Ok(WfcTileMedia2d::Bitmap { width: 1, height: 1, palette: vec![fill], pixels: "AA==".into() }),
        other => Err(refused("wfc.grid2d.value.invalid").with_param("value", other.to_string())),
    }
}

/// 🎨️ One colour argument as `#rrggbbaa`: the host's colour control sends sRGB components in `0..=1`, a text control the hex spelling itself.
fn arg_color(args: Option<&semio_framework_value::DslValue>, key: &str) -> String {
    match arg(args, key) {
        Some(semio_framework_value::DslValue::Array(items)) if items.len() >= 3 => {
            let byte = |index: usize, fallback: f64| (items.get(index).and_then(semio_framework_value::DslValue::as_f64).unwrap_or(fallback).clamp(0.0, 1.0) * 255.0).round() as u32;
            format!("#{:02x}{:02x}{:02x}{:02x}", byte(0, 0.0), byte(1, 0.0), byte(2, 0.0), byte(3, 1.0))
        }
        Some(semio_framework_value::DslValue::String(text)) => text.clone(),
        _ => "#ffffffff".into(),
    }
}
//#endregion 🔖️Examples

//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct Grid2dEditor;

impl Grid2dEditor {
    /// 🀄️ The tile a pin gesture writes: the pane's active tile when it still exists, else the first
    /// authored tile — a cursor that has gone stale must fall back to a real entry, never render
    /// nothing (the "Empty canvas despite real data" fault class).
    fn active_tile(document: &Grid2dSnapshot, config: &Grid2dWindowConfig) -> Option<String> {
        if !config.active_tile_id.is_empty() && document.tiles.iter().any(|tile| tile.id == config.active_tile_id) {
            return Some(config.active_tile_id.clone());
        }
        document.tiles.first().map(|tile| tile.id.clone())
    }

    /// 🖱️ One resolved cell gesture run through the ARMED utility: `pin` writes the active tile,
    /// `mask` toggles the hole, `select` emits nothing. Shared by the explicit `pick-cell` verb and
    /// by a raw canvas press, so a click and a scripted pick can never diverge.
    fn armed_pick(document: &Grid2dSnapshot, config: &Grid2dWindowConfig, utility: &str, x: u32, y: u32) -> Result<Option<Grid2dMutation>, Fault> {
        Ok(match utility {
            grid::UTILITY_PIN => {
                let tile = Self::active_tile(document, config).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.grid2d.tile.none-armed"), "wfc.grid2d.tile.none-armed"))?;
                Some(pin_cell(x, y, tile))
            }
            grid::UTILITY_MASK => {
                if document.masked.iter().any(|cell| cell.x == x && cell.y == y) {
                    Some(unmask_cell(x, y))
                } else {
                    Some(mask_cell(x, y))
                }
            }
            _ => None,
        })
    }

    /// 🪪️ The editor id every cell tool transaction is scoped by: `<appId>#<utility>`.
    pub const TOOL_APP_ID: &'static str = "s.wfc.grid2d@1/*#editor";

    /// 🎯️ One cell click of the ARMED utility as the framework's one-step tool (design §22.32 of ticket
    /// 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING): ONE tool transaction `<appId>#<utility>` of the leaf the click yields, so
    /// the history lists the click as one row whose mutation stays editable; `select` yields nothing and leaves zero trace.
    fn armed_tool(doc: &ArtifactView<'_, Grid2dSnapshot>, config: &Grid2dWindowConfig, utility: &str, x: u32, y: u32) -> Result<Emit<Grid2dMutation>, Fault> {
        let leaves = Self::armed_pick(doc.snapshot, config, utility, x, y)?.map(|mutation| hand::strict(doc.snapshot, mutation)).transpose()?.into_iter().collect();
        Ok(Emit::tool_once(Self::TOOL_APP_ID, utility, doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str()), leaves))
    }

    fn config_emit(view_state: Option<&ViewModel>, mutation: window::Grid2dWindowConfigMutation) -> Result<Emit<Grid2dMutation>, Fault> {
        let view = view_state.ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.grid2d.window.required"), "wfc.grid2d.window.required"))?;
        let mutation = window::addressed_config(view, mutation)?;
        Ok(Emit { window_config_mutations: vec![mutation], ..Default::default() })
    }

    /// ▶️ Asks the document view's one fill run for `scope`: a run that is not over takes the request and resumes when
    /// paused; otherwise a run starts on the preview window and takes the plan of which cells it collapses. Nothing is
    /// written, so the request reads the same from either window.
    fn run(view_state: Option<&ViewModel>, scope: Option<Vec<u32>>, instance: u32, live: Option<(u32, u64, semio_framework_tool_run::ToolRunState)>) -> Result<Emit<Grid2dMutation>, Fault> {
        if let Some((instance, run, state)) = live {
            if state == semio_framework_tool_run::ToolRunState::Aborting {
                return Err(refused("wfc.grid2d.solve.closing"));
            }
            fill_tool::request(instance, run, scope);
            let resume = (state == semio_framework_tool_run::ToolRunState::Paused).then(fill_tool::resume_effect);
            return Ok(Emit { effects: resume.into_iter().collect(), ..Default::default() });
        }
        let window_id = view_state.and_then(|view| view.window_id.as_deref().or(view.focused_window_id.as_deref())).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.grid2d.window.required"), "wfc.grid2d.window.required"))?;
        let previews = || view_state.into_iter().flat_map(|view| view.window_instances.iter()).filter(|window| window.window_kind_id == preview::WINDOW_KIND_ID);
        let target = if previews().any(|window| window.id == window_id) { window_id } else { previews().next().map_or(window_id, |window| window.id.as_str()) };
        fill_tool::plan(instance, scope);
        Ok(Emit::effect(fill_tool::start_effect(target)))
    }

    /// ✏️ The editor's whole command behaviour, reachable from BOTH the `ArtifactEditor::handle`
    /// entry point and the retained tool job that carries a real UI dispatch.
    pub fn dispatch(command: &Grid2dEditorCommand, doc: &ArtifactView<'_, Grid2dSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: Option<&ViewModel>, situation: &Situation<'_>) -> Result<Emit<Grid2dMutation>, Fault> {
        let window_config = window::config_from_view(cfg);
        let seed = doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str());
        let selected = || situation.cells(doc.snapshot);
        let mutation = match command {
            Grid2dEditorCommand::ExportMedia { format } => {
                let commit = preview::paint_commit_from_payload(doc.snapshot, situation.solve_json, situation.run.clone(), situation.revision);
                let shown = commit.into_iter().flat_map(|commit| commit.assignments).map(|(x, y, tile)| ((x, y), tile)).collect();
                return media::export(doc.snapshot, &shown, format, view_state.map(|view| view.locale));
            }
            Grid2dEditorCommand::LoadMediaRequest => return Ok(media::request()),
            Grid2dEditorCommand::ImportMediaFile { name, payload } => return media::import(doc.snapshot, name, payload),
            Grid2dEditorCommand::ChangeSeed { seed } => change_seed(*seed),
            Grid2dEditorCommand::ResizeGrid { width, height } => resize_grid(*width, *height),
            Grid2dEditorCommand::ChangeCellSize { cell_width, cell_height } => change_cell_size(*cell_width, *cell_height),
            Grid2dEditorCommand::ChangePeriodicity { periodic_x, periodic_y } => change_periodicity(*periodic_x, *periodic_y),
            Grid2dEditorCommand::CreateTile { id, label, weight } => {
                create_tile(WfcTile2d { id: id.clone(), label: label.clone(), weight: *weight, symmetry: Default::default(), media: WfcTileMedia2d::default() })
            }
            Grid2dEditorCommand::DeleteTile { id } => delete_tile(id.clone()),
            Grid2dEditorCommand::ChangeTileWeight { id, weight } => change_tile_weight(id.clone(), *weight),
            Grid2dEditorCommand::ChangeTileMedia { id, kind, color } => change_tile_media(id.clone(), solid_media(kind, color)?),
            Grid2dEditorCommand::ChangeTileLabel { id, label } => change_tile_label(id.clone(), label.clone().filter(|label| !label.trim().is_empty())),
            Grid2dEditorCommand::ChangeSolver { heuristic, max_backtracks, restart, restart_base, restart_factor, max_attempts } => change_solver(solver_from_command(heuristic, *max_backtracks, restart, *restart_base, *restart_factor, *max_attempts)?),
            Grid2dEditorCommand::ChangeTileSymmetry { id, symmetry } => change_tile_symmetry(id.clone(), WfcTileSymmetry2d::parse(symmetry).ok_or_else(|| refused("wfc.grid2d.value.invalid").with_param("value", symmetry.to_string()))?),
            Grid2dEditorCommand::ChangeRule { id, direction, allowed } => {
                let direction = crate::standards::v1::subsets::any::io::text::snapshot::direction_from_token(direction).map_err(|_| fill_tool::Grid2dRefusal::of("wfc-internal-error").fault())?;
                change_rule(id.clone(), direction, *allowed)
            }
            Grid2dEditorCommand::CreateRule { id, tile_a_id, tile_b_id, direction, allowed } => {
                let direction = crate::standards::v1::subsets::any::io::text::snapshot::direction_from_token(direction).map_err(|_| fill_tool::Grid2dRefusal::of("wfc-internal-error").fault())?;
                create_rule(WfcAdjacencyRule2d { id: id.clone(), tile_a_id: tile_a_id.clone(), tile_b_id: tile_b_id.clone(), direction, allowed: *allowed })
            }
            Grid2dEditorCommand::DeleteRule { id } => delete_rule(id.clone()),
            Grid2dEditorCommand::PinCell { x, y, tile_id } => hand::strict(doc.snapshot, pin_cell(*x, *y, tile_id.clone()))?,
            Grid2dEditorCommand::UnpinCell { x, y } => hand::strict(doc.snapshot, unpin_cell(*x, *y))?,
            Grid2dEditorCommand::MaskCell { x, y } => hand::strict(doc.snapshot, mask_cell(*x, *y))?,
            Grid2dEditorCommand::UnmaskCell { x, y } => hand::strict(doc.snapshot, unmask_cell(*x, *y))?,
            Grid2dEditorCommand::AssignCells { x, y, tile_id, allowed } => assign_cells(hand::assignable(doc.snapshot, vec![WfcCellAssignment2d { x: *x, y: *y, pinned: (!tile_id.is_empty()).then(|| tile_id.clone()), allowed: allowed.split(',').map(str::trim).filter(|tile| !tile.is_empty()).map(str::to_owned).collect(), masked: None }])?),
            Grid2dEditorCommand::PickCell { x, y } => {
                let utility = view_state.map_or(grid::UTILITY_SELECT, grid2d_active_utility);
                return Self::armed_tool(doc, &window_config, utility, *x, *y);
            }
            Grid2dEditorCommand::CanvasPointerDown { surface_id, x, y, width, height } => {
                if !grid::owns_surface(surface_id) {
                    return Ok(Emit::default());
                }
                let utility = view_state.map_or(grid::UTILITY_SELECT, grid2d_active_utility);
                let Some((column, row)) = grid::cell_at(doc.snapshot, &window_config, *x, *y, *width, *height) else {
                    return Ok(Emit::default());
                };
                return Self::armed_tool(doc, &window_config, utility, column, row);
            }
            Grid2dEditorCommand::CanvasGesture { .. } => return Ok(Emit::default()),
            Grid2dEditorCommand::SetActiveExample { example_id } => {
                let next = example_document(example_id).ok_or_else(|| refused("wfc.grid2d.example.unknown").with_param("example", example_id.to_string()))?;
                let leaves = if *doc.snapshot == next { Vec::new() } else { example_load_mutations(doc.snapshot, &next) };
                return Ok(Emit::tool_once(Self::TOOL_APP_ID, "load-example", doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str()), leaves));
            }
            Grid2dEditorCommand::SetActiveTile { tile_id } => {
                return Self::config_emit(view_state, window::Grid2dWindowConfigMutation::SetActiveTile(window::Grid2dWindowConfigSetActiveTile { tile_id: tile_id.clone() }));
            }
            Grid2dEditorCommand::SetCamera { x, y, zoom } | Grid2dEditorCommand::SyncCamera { x, y, zoom } => {
                return Self::config_emit(view_state, window::Grid2dWindowConfigMutation::SetCamera(window::Grid2dWindowConfigSetCamera { x: *x, y: *y, zoom: if *zoom > 0.0 { *zoom } else { 1.0 } }));
            }
            Grid2dEditorCommand::SetGridVisible { visible } => {
                return Self::config_emit(view_state, window::Grid2dWindowConfigMutation::SetGridVisible(window::Grid2dWindowConfigSetGridVisible { visible: *visible }));
            }
            Grid2dEditorCommand::SetGridSnapEnabled { enabled } => {
                return Self::config_emit(view_state, window::Grid2dWindowConfigMutation::SetGridSnapEnabled(window::Grid2dWindowConfigSetGridSnapEnabled { enabled: *enabled }));
            }
            Grid2dEditorCommand::SetGridFactor { factor } => {
                return Self::config_emit(view_state, window::Grid2dWindowConfigMutation::SetGridFactor(window::Grid2dWindowConfigSetGridFactor { factor: if *factor > 0.0 { *factor } else { 1.0 } }));
            }
            Grid2dEditorCommand::Solve => return Self::run(view_state, None, situation.instance, situation.live),
            Grid2dEditorCommand::CollapseSelected => {
                let scope = hand::scope(doc.snapshot, situation)?;
                return Self::run(view_state, Some(scope), situation.instance, situation.live);
            }
            Grid2dEditorCommand::CanvasPointerUp { surface_id, start_x, start_y, x, y, width, height, shift, ctrl, alt, cancelled } => {
                let on_preview = surface_id == preview::SURFACE_ID || surface_id.ends_with(preview::WINDOW_KIND_ID);
                let utility = view_state.map_or(grid::UTILITY_SELECT, grid2d_active_utility);
                if *cancelled || !(on_preview || grid::owns_surface(surface_id) && utility != grid::UTILITY_PIN && utility != grid::UTILITY_MASK) {
                    return Ok(Emit::default());
                }
                let up = hand::PointerUp { start: (*start_x, *start_y), end: (*x, *y), size: (*width, *height), shift: *shift, ctrl: *ctrl, alt: *alt };
                return hand::pointer_up(doc.snapshot, &window_config, on_preview, up, situation, seed);
            }
            Grid2dEditorCommand::PinCells { tile_id } => return hand::pin(doc.snapshot, &selected(), tile_id, seed),
            Grid2dEditorCommand::RestrictCells { tile_id } => return hand::restrict(doc.snapshot, &selected(), tile_id, seed),
            Grid2dEditorCommand::ReleaseCells => return Ok(hand::release(doc.snapshot, &selected(), seed)),
            Grid2dEditorCommand::KeepPreview => return hand::keep(doc.snapshot, situation, seed),
            Grid2dEditorCommand::ToggleMaskCells => return Ok(hand::toggle_mask(doc.snapshot, &selected(), seed)),
            Grid2dEditorCommand::PinCandidate { slot } => return hand::pin_candidate(doc.snapshot, situation, *slot, seed),
            Grid2dEditorCommand::SelectStep { direction, extend } => {
                let direction = crate::standards::v1::subsets::any::io::text::snapshot::direction_from_token(direction).map_err(|_| fill_tool::Grid2dRefusal::of("wfc-internal-error").fault())?;
                return Ok(hand::step(doc.snapshot, situation, direction, *extend));
            }
            Grid2dEditorCommand::SelectAllCells => return Ok(hand::select_all(doc.snapshot)),
            Grid2dEditorCommand::CommitFill { .. } => {
                let revision = doc.operation_optional().map(|operation| operation.canonical_base_revision);
                if revision.is_some_and(|revision| accepted_solve(command, Some(&revision)).is_none()) {
                    return Err(fill_tool::Grid2dRefusal::of("wfc-job-superseded").fault());
                }
                return Ok(Emit::default());
            }
        };
        Ok(Emit::mutations(vec![mutation]))
    }
}

/// 🚫️ A refusal the shell words by its notice.
fn refused(code: &'static str) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), code)
}

/// 📏️ The most bytes the wire of one command may take: an opened file with its name, a finished solve up to what the route admits; everything else keeps the runtime's bound.
pub fn grid2d_command_wire_maximum(command: &Grid2dEditorCommand) -> usize {
    match command {
        Grid2dEditorCommand::ImportMediaFile { .. } => semio_s_plugin_wfc_engine::file_command_wire_bytes(media::WFC_GRID2D_FILE_BYTES as usize),
        Grid2dEditorCommand::CommitFill { .. } => GRID2D_RETAINED_RAW_BYTES,
        _ => semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM,
    }
}

impl ArtifactEditor for Grid2dEditor {
    /// 📢️ The localized notices of this editor's user-reachable refusals (design §20.12).
    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        use semio_ui_locale::LocalizedLabel;
        static NOTICES: std::sync::LazyLock<Vec<(&str, LocalizedLabel)>> = std::sync::LazyLock::new(|| {
            let mut notices = vec![
            ("wfc.grid2d.retained.work-repeated", LocalizedLabel::native("This step already ran. Repeat the action.", "Dieser Schritt lief bereits. Die Aktion wiederholen.")),
            ("wfc.grid2d.retained.route", LocalizedLabel::native("This step belongs to another action. Repeat the action.", "Dieser Schritt gehört zu einer anderen Aktion. Die Aktion wiederholen.")),
            ("wfc.grid2d.value.invalid", LocalizedLabel::native("{value} is not a valid value here.", "{value} ist hier kein gültiger Wert.")),
            ("wfc.grid2d.example.unknown", LocalizedLabel::native("There is no example named {example}.", "Es gibt kein Beispiel namens {example}.")),
            ("wfc.grid2d.action.unknown", LocalizedLabel::native("This editor has no action named {action}.", "Dieser Editor hat keine Aktion namens {action}.")),
            ("wfc.grid2d.window.required", LocalizedLabel::native("This action needs an open grid window.", "Diese Aktion braucht ein geöffnetes Rasterfenster.")),
            ("wfc.grid2d.window.kind-required", LocalizedLabel::native("This action is not available in this window.", "Diese Aktion ist in diesem Fenster nicht verfügbar.")),
            ("wfc.grid2d.tile.none-armed", LocalizedLabel::native("Arm a tile before pinning a cell.", "Vor dem Anheften einer Zelle eine Kachel wählen.")),
            ("wfc.grid2d.tile.unknown", LocalizedLabel::native("That tile is not part of this tile set.", "Diese Kachel gehört nicht zu diesem Kachelsatz.")),
            ("wfc.grid2d.cell.unassignable", LocalizedLabel::native("{count} cell(s) cannot take this state: outside the grid, masked, or naming a tile that is missing or excluded.", "{count} Zelle(n) können diesen Stand nicht annehmen: außerhalb des Rasters, ausgeblendet oder mit fehlender oder ausgeschlossener Kachel.")),
            ("wfc.grid2d.cell.not-pinned", LocalizedLabel::native("This cell is not pinned.", "Diese Zelle ist nicht angeheftet.")),
            ("wfc.grid2d.cell.not-masked", LocalizedLabel::native("This cell is not masked.", "Diese Zelle ist nicht ausgeblendet.")),
            ("wfc.grid2d.cell.no-candidate", LocalizedLabel::native("A cell must keep at least one candidate.", "Eine Zelle muss mindestens einen Kandidaten behalten.")),
            ("wfc.grid2d.cell.tile-excluded", LocalizedLabel::native("{count} cell(s) do not allow this tile. Change or lift the restriction first.", "{count} Zelle(n) erlauben diese Kachel nicht. Zuerst die Einschränkung ändern oder aufheben.")),
            ("wfc.grid2d.selection.empty", LocalizedLabel::native("Select at least one cell that is not masked.", "Mindestens eine nicht ausgeblendete Zelle auswählen.")),
            ("wfc.grid2d.solve.closing", LocalizedLabel::native("The cancelled run is still closing. Try again in a moment.", "Der abgebrochene Lauf wird noch beendet. Gleich noch einmal versuchen.")),
            ("wfc.grid2d.solve.none", LocalizedLabel::native("Solve the grid before keeping its result.", "Das Raster lösen, bevor das Ergebnis übernommen wird.")),
            (fill_tool::TOOL_TOO_LARGE_FAULT, LocalizedLabel::native("This grid is too large to solve; reduce its width, height or number of tiles.", "Dieses Raster ist zum Lösen zu groß; Breite, Höhe oder Anzahl der Kacheln verringern.")),
            ];
            notices.extend(crate::standards::v1::subsets::any::io::exchange::REFUSALS.iter().map(|(code, en, de)| (*code, LocalizedLabel::native(*en, *de))));
            notices.extend(fill_tool::WFC_GRID2D_REFUSALS.iter().map(|refusal| (refusal.notice, refusal.label())));
            notices
        });
        &*NOTICES
    }

    type Snapshot = Grid2dSnapshot;
    type Mutation = Grid2dMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = Grid2dTransient;
    type TransientMutation = Grid2dTransientMutation;
    type Command = Grid2dEditorCommand;

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(
        grant: semio_plugin::__value::retained_clone::RetainedCloneGrant,
    ) -> Option<Result<
        (store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress),
        store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>,
    >> {
        Some(semio_plugin::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant).map(|(mut owners, progress)| {
            owners.operation_wire = owners.operation_wire.with_original_target(|operation| Some(operation)).with_original_receiving();
            (owners, progress)
        }))
    }

    const DIALECT: Dialect = WFC_GRID2D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = WFC_GRID2D_DOCUMENT_SCHEMA;

    /// 👥️🫧️ The close ladder retires the presence and transient ROOTS through installed factories and
    /// refuses to teardown without them; this editor carries no presence at all, so the `No*` factories
    /// are its exact terminal.
    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_local_root_retirement_factory())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_peer_retirement_factory())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Transient>())
    }

    /// 🗃️ The bounded retirement catalog every store lane is released THROUGH: a store built without
    /// owners answers `artifact store has no owner-supplied bounded disposer` the moment the close
    /// ladder reaches it, so the owners and the disposer below are one declaration in two halves.



    /// ♻️ The instance close ladder walks one owned store lane per stage and faults the whole close
    /// with `interactive-job.close-owned-disposer-missing` the moment a lane answers `None`, so an
    /// editor must declare how EVERY store it types is released, not only the ones it edits.
    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(semio_plugin::bounded_document_store_disposer::<Self::Snapshot, Self::Mutation>())
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
    }

    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(semio_plugin::no_draft_store_disposer())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(semio_plugin::no_presence_store_disposer())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::bounded_transient_store_disposer::<Self::Transient, Self::TransientMutation>())
    }

    fn build_transient_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Transient, Self::TransientMutation>>> { Some(semio_plugin::bounded_transient_preparation_factory::<Self::Transient, Self::TransientMutation>()) }

    fn reference_birth()->Option<fn()->Result<Grid2dSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::examples::grid2d::pipes::document())
    })}

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        Grid2dCommandJobFactory::register(registry)
    }

    fn build_tool_run_job(request: ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<ToolRunJob>, Fault> {
        if request.tool_id != fill_tool::TOOL_ID || request.purpose != ToolRunJobPurpose::Run {
            return Ok(None);
        }
        let window_id = request.window_id.ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.grid2d.window.required"), "wfc.grid2d.window.required"))?;
        Ok(Some(Box::new(fill_tool::Grid2dFillRunJob::new(request.identity, window_id, request.snapshot, None, request.port))))
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Grid2dEditor>,
        owner_file: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.wfc.grid2d@1/*#editor",
        artifact_schema: "s.wfc.grid2d",
        factory: "Grid2dCommandJobFactory",
        factory_type: Grid2dCommandJobFactory,
        contract: ToolExecutionContract::bounded_first_step(GRID2D_RETAINED_RAW_BYTES, 64, 1, GRID2D_ARTIFACT_MUTATION_MAXIMUM_BYTES, 7_500),
        tools: [
            "change-seed",
            "resize-grid",
            "change-cell-size",
            "change-periodicity",
            "create-tile",
            "delete-tile",
            "change-tile-weight",
            "change-tile-media",
            "change-tile-label",
            "change-solver",
    "change-tile-symmetry",
    "change-rule",
            "create-rule",
            "delete-rule",
            "pin-cell",
            "unpin-cell",
            "mask-cell",
            "unmask-cell",
            "assign-cells",
            "pick-cell",
            "set-active-tile",
            "set-camera",
            "set-grid-visible",
            "set-grid-snap-enabled",
            "set-grid-factor",
            "solve",
            "commit-fill",
            "setActiveExample",
            "canvasPointerDown",
            "canvasPointerMove",
            "canvasPointerUp",
            "canvasDoubleClick",
            "setCamera",
            "pin-cells",
            "restrict-cells",
            "release-cells",
            "keep-preview",
            "collapse-selected",
            "toggle-mask-cells",
            "pin-candidate-1",
            "pin-candidate-2",
            "pin-candidate-3",
            "pin-candidate-4",
            "pin-candidate-5",
            "pin-candidate-6",
            "pin-candidate-7",
            "pin-candidate-8",
            "pin-candidate-9",
            "select-left",
            "select-right",
            "select-up",
            "select-down",
            "extend-left",
            "extend-right",
            "extend-up",
            "extend-down",
            "select-all-cells",
            "exportMedia",
            "loadMediaRequest",
            "importMediaFile"
        ]
    }

    /// 📬️ Publication authority for the document lane. Without it every `Artifact`-lane verb is
    /// refused closed with `interactive-job.publication-authority-missing`.
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !GRID2D_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        let tool_id = grid2d_command_id(&original.command);
        if tool_id != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "WFC grid 2D command does not match its exact registered tool").into());
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, grid2d_command_id, GRID2D_RETAINED_RAW_BYTES, 1, false, |request| Grid2dCommandWork { tool_id, consumed: false })
    }

    fn command_id(command: &Self::Command) -> &'static str {
        grid2d_command_id(command)
    }

    /// 🕹️ The `artifact` domain's addressable ids — the very row ids the artifact panel renders.
    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<protocol::InteractionTopology, semio_framework_value::ValueError> {
        Ok(artifact_panel::interaction_topology(doc.snapshot))
    }

    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<Grid2dEditorCommand>> {
        Some(&semio_plugin::OriginalActionCommandBridge(<Self as ArtifactEditor>::command_from_action, grid2d_command_wire_maximum))
    }

    fn import_maximum_bytes(action: &str) -> usize {
        if action == "importMediaFile" { media::WFC_GRID2D_FILE_BYTES as usize } else { semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES }
    }

    /// 🎥️ The canvas host syncs its own camera as one nested `camera` object; the palette's
    /// `set-camera` form states the three scalars flat. Both reach the same command.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        Ok(match action {
            "change-seed" => Grid2dEditorCommand::ChangeSeed { seed: arg_u64(args, "seed", 0) },
            "resize-grid" => Grid2dEditorCommand::ResizeGrid { width: arg_u32(args, "width", 1), height: arg_u32(args, "height", 1) },
            "change-cell-size" => Grid2dEditorCommand::ChangeCellSize { cell_width: arg_f64(args, "cellWidth", 1.0), cell_height: arg_f64(args, "cellHeight", 1.0) },
            "change-periodicity" => Grid2dEditorCommand::ChangePeriodicity { periodic_x: arg_bool(args, "periodicX", false), periodic_y: arg_bool(args, "periodicY", false) },
            "create-tile" => Grid2dEditorCommand::CreateTile { id: arg_string(args, "id"), label: None, weight: arg_f64(args, "weight", 1.0) },
            "delete-tile" => Grid2dEditorCommand::DeleteTile { id: arg_string(args, "id") },
            "change-tile-weight" => Grid2dEditorCommand::ChangeTileWeight { id: arg_string(args, "id"), weight: arg_f64(args, "weight", 1.0) },
            "change-tile-media" => Grid2dEditorCommand::ChangeTileMedia { id: arg_string(args, "id"), kind: arg_string_any(args, &["kind"]), color: arg_color(args, "color") },
            "change-tile-label" => Grid2dEditorCommand::ChangeTileLabel { id: arg_string(args, "id"), label: Some(arg_string(args, "label")).filter(|label| !label.is_empty()) },
            "change-solver" => Grid2dEditorCommand::ChangeSolver { heuristic: arg_string_any(args, &["heuristic"]), max_backtracks: arg_optional_u64(args, "maxBacktracks"), restart: arg_string_any(args, &["restart"]), restart_base: arg_optional_u64(args, "restartBase"), restart_factor: arg_optional_f64(args, "restartFactor"), max_attempts: arg_u32(args, "maxAttempts", 1) },
            "change-tile-symmetry" => Grid2dEditorCommand::ChangeTileSymmetry { id: arg_string(args, "id"), symmetry: arg_string(args, "symmetry") },
            "change-rule" => Grid2dEditorCommand::ChangeRule { id: arg_string(args, "id"), direction: arg_string(args, "direction"), allowed: arg_bool(args, "allowed", true) },
            "create-rule" => Grid2dEditorCommand::CreateRule {
                id: arg_string(args, "id"),
                tile_a_id: arg_string(args, "tileAId"),
                tile_b_id: arg_string(args, "tileBId"),
                direction: arg_string(args, "direction"),
                allowed: arg_bool(args, "allowed", true),
            },
            "delete-rule" => Grid2dEditorCommand::DeleteRule { id: arg_string(args, "id") },
            "pin-cell" => Grid2dEditorCommand::PinCell { x: arg_u32(args, "x", 0), y: arg_u32(args, "y", 0), tile_id: arg_string(args, "tileId") },
            "unpin-cell" => Grid2dEditorCommand::UnpinCell { x: arg_u32(args, "x", 0), y: arg_u32(args, "y", 0) },
            "mask-cell" => Grid2dEditorCommand::MaskCell { x: arg_u32(args, "x", 0), y: arg_u32(args, "y", 0) },
            "unmask-cell" => Grid2dEditorCommand::UnmaskCell { x: arg_u32(args, "x", 0), y: arg_u32(args, "y", 0) },
            "assign-cells" => Grid2dEditorCommand::AssignCells { x: arg_u32(args, "x", 0), y: arg_u32(args, "y", 0), tile_id: arg_string(args, "tileId"), allowed: arg_string(args, "allowed") },
            "pick-cell" => Grid2dEditorCommand::PickCell { x: arg_u32(args, "x", 0), y: arg_u32(args, "y", 0) },
            "set-active-tile" => Grid2dEditorCommand::SetActiveTile { tile_id: arg_string(args, "tileId") },
            "set-camera" => Grid2dEditorCommand::SetCamera { x: arg_f64(args, "x", 0.0), y: arg_f64(args, "y", 0.0), zoom: arg_f64(args, "zoom", 1.0) },
            "set-grid-visible" => Grid2dEditorCommand::SetGridVisible { visible: arg_bool(args, "visible", true) },
            "set-grid-snap-enabled" => Grid2dEditorCommand::SetGridSnapEnabled { enabled: arg_bool(args, "enabled", true) },
            "set-grid-factor" => Grid2dEditorCommand::SetGridFactor { factor: arg_f64(args, "factor", 1.0) },
            "solve" => Grid2dEditorCommand::Solve,
            "commit-fill" => Grid2dEditorCommand::CommitFill { solve_json: arg_string(args, "solveJson") },
            "setActiveExample" => Grid2dEditorCommand::SetActiveExample { example_id: arg_string_any(args, &["exampleId", "id", "value"]) },
            "setCamera" => {
                let camera = arg(args, "camera");
                Grid2dEditorCommand::SyncCamera { x: arg_f64(camera, "x", 0.0), y: arg_f64(camera, "y", 0.0), zoom: arg_f64(camera, "zoom", 1.0) }
            }
            "canvasPointerDown" => Grid2dEditorCommand::CanvasPointerDown {
                surface_id: arg_string(args, "surfaceId"),
                x: arg_f64(args, "x", -1.0),
                y: arg_f64(args, "y", -1.0),
                width: arg_f64(args, "width", 0.0),
                height: arg_f64(args, "height", 0.0),
            },
            "canvasPointerUp" => {
                let (x, y) = (arg_f64(args, "x", -1.0), arg_f64(args, "y", -1.0));
                let start = match arg(args, "path") {
                    Some(semio_framework_value::DslValue::Array(points)) => match points.first() {
                        Some(semio_framework_value::DslValue::Array(point)) if point.len() >= 2 => point[0].as_f64().zip(point[1].as_f64()),
                        _ => None,
                    },
                    _ => None,
                };
                let (start_x, start_y) = start.unwrap_or((x, y));
                Grid2dEditorCommand::CanvasPointerUp { surface_id: arg_string(args, "surfaceId"), start_x, start_y, x, y, width: arg_f64(args, "width", 0.0), height: arg_f64(args, "height", 0.0), shift: arg_bool(args, "shift", false), ctrl: arg_bool(args, "ctrl", false) || arg_bool(args, "meta", false), alt: arg_bool(args, "alt", false), cancelled: arg_bool(args, "cancelled", false) }
            }
            "pin-cells" => Grid2dEditorCommand::PinCells { tile_id: arg_string(args, "tileId") },
            "restrict-cells" => Grid2dEditorCommand::RestrictCells { tile_id: arg_string(args, "tileId") },
            "release-cells" => Grid2dEditorCommand::ReleaseCells,
            "keep-preview" => Grid2dEditorCommand::KeepPreview,
            "collapse-selected" => Grid2dEditorCommand::CollapseSelected,
            "toggle-mask-cells" => Grid2dEditorCommand::ToggleMaskCells,
            "select-all-cells" => Grid2dEditorCommand::SelectAllCells,
            "exportMedia" => Grid2dEditorCommand::ExportMedia { format: arg_string(args, "format") },
            "loadMediaRequest" => Grid2dEditorCommand::LoadMediaRequest,
            "importMediaFile" => Grid2dEditorCommand::ImportMediaFile { name: arg_string(args, "name"), payload: arg_string(args, "payload") },
            id if CANDIDATE_IDS.contains(&id) => Grid2dEditorCommand::PinCandidate { slot: CANDIDATE_IDS.iter().position(|candidate| *candidate == id).map_or(1, |index| index as u32 + 1) },
            id if STEP_IDS.iter().any(|(step, ..)| *step == id) => STEP_IDS.iter().find(|(step, ..)| *step == id).map(|(_, direction, extend)| Grid2dEditorCommand::SelectStep { direction: (*direction).to_string(), extend: *extend }).expect("listed step action"),
            "canvasPointerMove" | "canvasDoubleClick" => Grid2dEditorCommand::CanvasGesture { action: action.to_string() },
            other => return Err(refused("wfc.grid2d.action.unknown").with_param("action", other.to_string())),
        })
    }

    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        view_state: Option<&ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Self::Mutation>, Fault> {
        let situation = Situation { selection: interaction.state.selection.get(cells::DOMAIN), instance: doc.operation_optional().map_or(0, |operation| operation.app_instance_id), ..Default::default() };
        Self::dispatch(command, doc, cfg, view_state, &situation)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        Self::render_bodies(body_key, doc, cfg, view_state, &Grid2dTransient::default(), None)
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel, transient: &semio_plugin::TransientView<'_, Self::Transient>, interaction: &semio_plugin::app::InteractionView<'_>, _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        Self::render_bodies(body_key, doc, cfg, view_state, transient.snapshot, interaction.state.selection.get(cells::DOMAIN)).map(Some).map_err(Into::into)
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        window::register_config(registry)
    }

    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        window::register_transient(registry)
    }
}

impl Grid2dEditor {
    fn render_bodies(body_key: &str, doc: &ArtifactView<'_, Grid2dSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &ViewModel, transient: &Grid2dTransient, selection: Option<&protocol::DomainSelection>) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let config = window::config_from_view(cfg);
        let revision = doc.render_operation_ref().map(|operation| operation.canonical_base_revision);
        let ids = selection.map_or(&[][..], |selection| selection.ids.as_slice());
        let selected = || cells::selected_cells(doc.snapshot, ids).into_iter().collect();
        match body_key {
            artifact_panel::WFC_GRID2D_BODY_ARTIFACT => artifact_panel::render(doc.snapshot, view_state).map(semio_plugin::built_to_component_tree),
            inspection_panel::BODY_KEY => {
                let live = preview::live_fill_payload(doc.original_tool_run(), revision);
                let whole_grid = live.is_none() || cells::selected_cells(doc.snapshot, ids).is_empty();
                let commit = whole_grid.then(|| preview::paint_commit_from_payload(doc.snapshot, &transient.payload_json, live.clone(), revision)).flatten();
                inspection_panel::render(doc.snapshot, view_state, ids, commit.as_ref(), live.as_ref()).map(semio_plugin::built_to_component_tree)
            }
            grid::BODY_KEY => grid::render(doc.snapshot, &config, grid2d_active_utility(view_state), selected(), view_state.locale).map(semio_plugin::built_to_component_tree),
            preview::BODY_KEY => preview::render(doc.snapshot, &config, &transient.payload_json, doc.original_tool_run(), revision, selected(), view_state.locale).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }

}
//#endregion 🔖️Editor

//#region 🔖️Manifest
fn commit_fill_action() -> semio_plugin::ActionDefinition {
    let mut action = semio_plugin::ActionDefinition { in_palette: false, ..semio_plugin::ActionDefinition::bounded_catalog("commit-fill", LocalizedLabel::native("Commit Fill", "Füllen übernehmen"), semio_plugin::ActionKind::Mutation) };
    action.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    action
}

/// 📎️ One file command of the document category.
fn grid2d_file_command(id: &'static str, en: &'static str, de: &'static str, kind: semio_plugin::ActionKind) -> semio_plugin::CommandDefinition {
    semio_plugin::CommandDefinition::bounded_catalog(id, semio_ui_locale::LocalizedLabel::native(en, de), "document", kind)
}

/// 🗂️ The export picker: one option per declared export kind, svg first.
fn grid2d_format_arg() -> Vec<semio_plugin::ActionArgDef> {
    use semio_ui_locale::LocalizedLabel;
    let label = |format: &str| match format {
        "svg" => LocalizedLabel::native("SVG picture", "SVG-Bild"),
        "png" => LocalizedLabel::native("PNG picture", "PNG-Bild"),
        "pdf" => LocalizedLabel::native("PDF page", "PDF-Seite"),
        "dxf" => LocalizedLabel::native("DXF drawing", "DXF-Zeichnung"),
        "dwg" => LocalizedLabel::native("DWG drawing", "DWG-Zeichnung"),
        "json" => LocalizedLabel::native("JSON problem", "JSON-Problem"),
        _ => LocalizedLabel::native("Text problem", "Text-Problem"),
    };
    vec![semio_plugin::ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), crate::standards::v1::subsets::any::io::exchange::EXPORT_FORMATS.iter().map(|format| semio_plugin::ActionArgOption::new(*format, label(format))).collect()).required().default_value(&"svg")]
}

pub fn create_grid2d_editor() -> semio_plugin::AppDefinition {
    let mut builder = Editor::builder(WFC_GRID2D_DIALECT)
        .document(["semio", "wfc", "grid2d"])
        .artifact_kind(crate::artifact_kind())
        .action_with(commit_fill_action())
        .icon_id("puzzle")
        .mode_def(edit::definition())
        .default_mode_id(edit::GRID2D_EDIT_MODE_ID)
        .window_kind_def(grid::definition())
        .window_kind_def(preview::definition())
        .tool(fill_tool::definition())
        .mode_tools(edit::GRID2D_EDIT_MODE_ID, vec![::semio_framework_async::poll::resolve_ready(ToolRef::new(fill_tool::TOOL_ID))])
        .default_layout(edit::layout());
    for utility in edit::utilities() {
        builder = builder.utility(utility);
    }
    builder = grid::commands().into_iter().fold(builder, |builder, command| builder.command(command));
    builder = builder.keybinding("1", "pin-candidate-1");
    builder = builder.keybinding("2", "pin-candidate-2");
    builder = builder.keybinding("3", "pin-candidate-3");
    builder = builder.keybinding("4", "pin-candidate-4");
    builder = builder.keybinding("5", "pin-candidate-5");
    builder = builder.keybinding("6", "pin-candidate-6");
    builder = builder.keybinding("7", "pin-candidate-7");
    builder = builder.keybinding("8", "pin-candidate-8");
    builder = builder.keybinding("9", "pin-candidate-9");
    builder = builder.keybinding("arrowleft", "select-left");
    builder = builder.keybinding("arrowright", "select-right");
    builder = builder.keybinding("arrowup", "select-up");
    builder = builder.keybinding("arrowdown", "select-down");
    builder = builder.keybinding("shift+arrowleft", "extend-left");
    builder = builder.keybinding("shift+arrowright", "extend-right");
    builder = builder.keybinding("shift+arrowup", "extend-up");
    builder = builder.keybinding("shift+arrowdown", "extend-down");
    builder = builder.keybinding("mod+a", "select-all-cells");
    builder = builder.keybinding("shift+u,delete,backspace", "release-cells");
    builder = builder.keybinding("shift+enter", "collapse-selected");
    builder = builder.keybinding("shift+k", "keep-preview");
    builder = builder.keybinding("shift+m", "toggle-mask-cells");
    builder = builder.command(grid2d_file_command("exportMedia", "Export Grid", "Raster exportieren", semio_plugin::ActionKind::View));
    builder = builder.command_args("exportMedia", grid2d_format_arg());
    builder = builder.command(grid2d_file_command("loadMediaRequest", "Import Grid…", "Raster importieren …", semio_plugin::ActionKind::View));
    builder = builder.command(semio_plugin::CommandDefinition { in_palette: false, ..grid2d_file_command("importMediaFile", "Import Grid File", "Rasterdatei importieren", semio_plugin::ActionKind::Mutation) });
    builder
        .action_interactive_job("exportMedia", InteractiveJobClassification::Migrated)
        .action_interactive_job("loadMediaRequest", InteractiveJobClassification::Migrated)
        .action_interactive_job("importMediaFile", InteractiveJobClassification::Migrated)
        .action_destructive("importMediaFile")
        .panel_tab_def(artifact_panel::definition())
        .panel_tab_def(inspection_panel::definition())
        .interaction(artifact_panel::interaction())
        .window_kind_utilities(grid::WINDOW_KIND_ID, vec![grid::UTILITY_SELECT.into(), grid::UTILITY_PIN.into(), grid::UTILITY_MASK.into()])
        .action_destructive("delete-tile")
        .action_destructive("delete-rule")
        .action_destructive("setActiveExample")
        .action_describe("change-seed", semio_ui_locale::LocalizedLabel::native("Sets the random seed the solve starts from; the same seed, tiles and rules always produce the same tiling.", "Legt den Zufallsstartwert des Lösers fest; derselbe Startwert mit denselben Kacheln und Regeln ergibt immer dieselbe Kachelung."))
        .action_describe("resize-grid", semio_ui_locale::LocalizedLabel::native("Sets the grid to the given number of columns and rows; pins and masks on cells outside the new extent are removed.", "Setzt das Raster auf die angegebene Anzahl Spalten und Zeilen; Anheftungen und Ausblendungen außerhalb der neuen Ausdehnung werden entfernt."))
        .action_describe("change-cell-size", semio_ui_locale::LocalizedLabel::native("Sets the world width and height of one grid cell, the box each tile's image is scaled into and the spacing the grid window snaps to.", "Legt Breite und Höhe einer Rasterzelle in Weltmaßen fest, das Feld, in das jedes Kachelbild skaliert wird, und den Abstand, an dem das Rasterfenster fängt."))
        .action_describe("change-periodicity", semio_ui_locale::LocalizedLabel::native("Sets whether the grid wraps around horizontally and vertically, so tiles on one edge must fit the tiles on the opposite edge.", "Legt fest, ob das Raster horizontal und vertikal umläuft, sodass Kacheln am einen Rand zu denen am gegenüberliegenden Rand passen müssen."))
        .action_describe("create-tile", semio_ui_locale::LocalizedLabel::native("Adds a new tile with the given id and sampling weight to the tile set the solve may place.", "Fügt dem Kachelsatz, den der Löser setzen darf, eine neue Kachel mit der angegebenen Id und Gewichtung hinzu."))
        .action_describe("delete-tile", semio_ui_locale::LocalizedLabel::native("Removes a tile from the tile set together with every adjacency rule that names it and every cell pinned to it.", "Entfernt eine Kachel aus dem Kachelsatz samt aller Nachbarschaftsregeln, die sie nennen, und aller Zellen, die auf sie angeheftet sind."))
        .action_describe("change-tile-weight", semio_ui_locale::LocalizedLabel::native("Sets how strongly the solve favours one tile when several fit; a higher weight makes it more frequent.", "Legt fest, wie stark der Löser eine Kachel bevorzugt, wenn mehrere passen; ein höheres Gewicht macht sie häufiger."))
        .action_describe("change-tile-symmetry", semio_ui_locale::LocalizedLabel::native("Sets the symmetry class of one tile, given its id and the class; the solve then treats rotations and mirrorings the class allows as the same look.", "Legt die Symmetrieklasse einer Kachel fest, anhand ihrer Kennung und der Klasse; der Löser behandelt dann die von der Klasse erlaubten Drehungen und Spiegelungen als dasselbe Aussehen."))
        .action_describe("change-tile-media", semio_ui_locale::LocalizedLabel::native("Redraws one tile as a solid colour, either a filled vector square or a one-pixel bitmap; its id, weight, rules and pins stay unchanged.", "Zeichnet eine Kachel als einfarbige Fläche neu, entweder als gefülltes Vektorquadrat oder als Ein-Pixel-Bitmap; Id, Gewicht, Regeln und Anheftungen bleiben unverändert."))
        .action_describe("change-tile-label", semio_ui_locale::LocalizedLabel::native("Renames the display label of one tile; leave the label empty to clear it. Its id, weight, rules and pins stay unchanged.", "Benennt die Bezeichnung einer Kachel um; eine leere Bezeichnung entfernt sie. Id, Gewicht, Regeln und Anheftungen bleiben unverändert."))
        .action_describe("change-rule", semio_ui_locale::LocalizedLabel::native("Edits one existing adjacency rule: moves it to another direction and/or allows or forbids the pair; the rule id and tile pair stay.", "Bearbeitet eine bestehende Nachbarschaftsregel: legt sie auf eine andere Richtung und/oder erlaubt bzw. verbietet das Paar; Regel-Id und Kachelpaar bleiben."))
        .action_describe("create-rule", semio_ui_locale::LocalizedLabel::native("Allows or forbids tile B next to tile A in one direction; pairs without a rule are forbidden, so the rules are the complete whitelist.", "Erlaubt oder verbietet Kachel B in einer Richtung neben Kachel A; Paare ohne Regel sind verboten, die Regeln bilden also die vollständige Positivliste."))
        .action_describe("delete-rule", semio_ui_locale::LocalizedLabel::native("Removes one adjacency rule by id; the tile pair falls back to forbidden in that direction.", "Entfernt eine Nachbarschaftsregel anhand ihrer Id; das Kachelpaar gilt in dieser Richtung wieder als verboten."))
        .action_describe("pin-cell", semio_ui_locale::LocalizedLabel::native("Pins the cell at column x, row y to the given tile before solving; the solve must keep it.", "Heftet die Zelle in Spalte x, Zeile y vor dem Lösen an die angegebene Kachel an; der Löser muss sie beibehalten."))
        .action_describe("unpin-cell", semio_ui_locale::LocalizedLabel::native("Releases the pin on the cell at column x, row y so the solve chooses its tile again.", "Gibt die Anheftung der Zelle in Spalte x, Zeile y frei, sodass der Löser deren Kachel wieder selbst wählt."))
        .action_describe("mask-cell", semio_ui_locale::LocalizedLabel::native("Cuts the cell at column x, row y out of the problem: it gets no tile, and any pin it held is removed.", "Nimmt die Zelle in Spalte x, Zeile y aus dem Problem heraus: Sie erhält keine Kachel, eine vorhandene Anheftung wird entfernt."))
        .action_describe("unmask-cell", semio_ui_locale::LocalizedLabel::native("Puts the masked cell at column x, row y back into the problem so the solve fills it again.", "Nimmt die ausgeblendete Zelle in Spalte x, Zeile y wieder ins Problem auf, sodass der Löser sie wieder füllt."))
        .action_describe("assign-cells", semio_ui_locale::LocalizedLabel::native("Sets the cell at column x, row y: pinned to one tile, restricted to a comma-separated candidate list, or left open when both are empty.", "Legt die Zelle in Spalte x, Zeile y fest: auf eine Kachel angeheftet, auf eine kommagetrennte Kandidatenliste eingeschränkt oder offen, wenn beides leer ist."))
        .action_describe("pick-cell", semio_ui_locale::LocalizedLabel::native("Applies the grid window's armed utility to the cell at column x, row y: Pin fixes the armed tile there, Mask cuts the cell out, Select changes nothing.", "Wendet das gewählte Hilfsmittel des Rasterfensters auf die Zelle in Spalte x, Zeile y an: Anheften heftet dort die gewählte Kachel an, Ausblenden nimmt die Zelle heraus, Auswählen ändert nichts."))
        .action_describe("set-active-tile", semio_ui_locale::LocalizedLabel::native("Arms the tile the grid window's Pin utility places; only this window's state changes, not the document.", "Wählt die Kachel, die das Hilfsmittel Anheften im Rasterfenster setzt; nur der Zustand dieses Fensters ändert sich, nicht das Dokument."))
        .action_describe("set-grid-visible", semio_ui_locale::LocalizedLabel::native("Shows or hides the cell grid lines in the grid window; a view setting that leaves the document unchanged.", "Blendet die Rasterlinien im Rasterfenster ein oder aus; eine Ansichtseinstellung, die das Dokument nicht ändert."))
        .action_describe("set-grid-snap-enabled", semio_ui_locale::LocalizedLabel::native("Turns snapping to the grid on or off for pointer gestures in the grid window; the document is not changed.", "Schaltet das Fangen am Raster für Zeigergesten im Rasterfenster ein oder aus; das Dokument ändert sich nicht."))
        .action_describe("set-grid-factor", semio_ui_locale::LocalizedLabel::native("Sets the spacing factor of the grid window's snap grid relative to the cell size; the document is not changed.", "Legt den Abstandsfaktor des Fangrasters im Rasterfenster relativ zur Zellgröße fest; das Dokument ändert sich nicht."))
        .action_describe("solve", semio_ui_locale::LocalizedLabel::native("Starts the fill tool run that tiles the grid from its tiles, rules, pins and masks; the tiling is shown as a preview and does not change the document.", "Startet den Füll-Werkzeuglauf, der das Raster aus Kacheln, Regeln, Anheftungen und Ausblendungen kachelt; die Kachelung wird als Vorschau gezeigt und ändert das Dokument nicht."))
        .action_describe("commit-fill", semio_ui_locale::LocalizedLabel::native("A fill run delivers its result through this verb itself; do not call it. Run Fill, then keep the shown result with keep-preview. The document is not changed.", "Ein Füll-Lauf liefert sein Ergebnis selbst über dieses Verb; nicht aufrufen. Füllen ausführen und das angezeigte Ergebnis mit keep-preview übernehmen. Das Dokument ändert sich nicht."))
        .action_describe("setActiveExample", semio_ui_locale::LocalizedLabel::native("Replaces the whole document (grid, tiles, rules, pins and seed) with one of the plugin's bundled 2D grid examples, by example id, as one undoable step.", "Ersetzt das gesamte Dokument (Raster, Kacheln, Regeln, Anheftungen und Startwert) durch eines der mitgelieferten 2D-Raster-Beispiele, anhand der Beispiel-Id, als ein rückgängig machbarer Schritt."))
        .action_describe("pin-cells", semio_ui_locale::LocalizedLabel::native("Collapses every selected cell to the given tile.", "Kollabiert jede ausgewählte Zelle auf die angegebene Kachel."))
        .action_describe("restrict-cells", semio_ui_locale::LocalizedLabel::native("Toggles one tile as a candidate of the selected cells, so the solve may only choose among the remaining ones.", "Schaltet eine Kachel als Kandidaten der ausgewählten Zellen um, sodass der Löser nur unter den verbleibenden wählt."))
        .action_describe("release-cells", semio_ui_locale::LocalizedLabel::native("Removes pins and candidate restrictions from the selected cells.", "Entfernt Anheftungen und Kandidateneinschränkungen der ausgewählten Zellen."))
        .action_describe("keep-preview", semio_ui_locale::LocalizedLabel::native("Pins the tiles the preview shows, on the selected cells or on the whole grid.", "Heftet die in der Vorschau gezeigten Kacheln an, auf den ausgewählten Zellen oder im ganzen Raster."))
        .action_describe("collapse-selected", semio_ui_locale::LocalizedLabel::native("Runs the solver for the selected cells only; the rest stays open.", "Löst nur die ausgewählten Zellen; der Rest bleibt offen."))
        .action_describe("toggle-mask-cells", semio_ui_locale::LocalizedLabel::native("Cuts the selected cells out of the problem, or puts them back.", "Nimmt die ausgewählten Zellen aus dem Problem heraus oder wieder hinein."))
        .action_describe("select-all-cells", semio_ui_locale::LocalizedLabel::native("Selects every cell of the grid.", "Wählt jede Zelle des Rasters aus."))
        .action_describe("pin-candidate-1", semio_ui_locale::LocalizedLabel::native("Pins candidate 1 of the cursor cell on the selection.", "Heftet Kandidat 1 der Cursorzelle auf der Auswahl an."))
        .action_describe("pin-candidate-2", semio_ui_locale::LocalizedLabel::native("Pins candidate 2 of the cursor cell on the selection.", "Heftet Kandidat 2 der Cursorzelle auf der Auswahl an."))
        .action_describe("pin-candidate-3", semio_ui_locale::LocalizedLabel::native("Pins candidate 3 of the cursor cell on the selection.", "Heftet Kandidat 3 der Cursorzelle auf der Auswahl an."))
        .action_describe("pin-candidate-4", semio_ui_locale::LocalizedLabel::native("Pins candidate 4 of the cursor cell on the selection.", "Heftet Kandidat 4 der Cursorzelle auf der Auswahl an."))
        .action_describe("pin-candidate-5", semio_ui_locale::LocalizedLabel::native("Pins candidate 5 of the cursor cell on the selection.", "Heftet Kandidat 5 der Cursorzelle auf der Auswahl an."))
        .action_describe("pin-candidate-6", semio_ui_locale::LocalizedLabel::native("Pins candidate 6 of the cursor cell on the selection.", "Heftet Kandidat 6 der Cursorzelle auf der Auswahl an."))
        .action_describe("pin-candidate-7", semio_ui_locale::LocalizedLabel::native("Pins candidate 7 of the cursor cell on the selection.", "Heftet Kandidat 7 der Cursorzelle auf der Auswahl an."))
        .action_describe("pin-candidate-8", semio_ui_locale::LocalizedLabel::native("Pins candidate 8 of the cursor cell on the selection.", "Heftet Kandidat 8 der Cursorzelle auf der Auswahl an."))
        .action_describe("pin-candidate-9", semio_ui_locale::LocalizedLabel::native("Pins candidate 9 of the cursor cell on the selection.", "Heftet Kandidat 9 der Cursorzelle auf der Auswahl an."))
        .action_describe("select-left", semio_ui_locale::LocalizedLabel::native("Selects the neighbouring cell left.", "Wählt die Nachbarzelle links."))
        .action_describe("extend-left", semio_ui_locale::LocalizedLabel::native("Adds the neighbouring cell left to the selection.", "Nimmt die Nachbarzelle links zur Auswahl hinzu."))
        .action_describe("select-right", semio_ui_locale::LocalizedLabel::native("Selects the neighbouring cell right.", "Wählt die Nachbarzelle rechts."))
        .action_describe("extend-right", semio_ui_locale::LocalizedLabel::native("Adds the neighbouring cell right to the selection.", "Nimmt die Nachbarzelle rechts zur Auswahl hinzu."))
        .action_describe("select-up", semio_ui_locale::LocalizedLabel::native("Selects the neighbouring cell up.", "Wählt die Nachbarzelle oben."))
        .action_describe("extend-up", semio_ui_locale::LocalizedLabel::native("Adds the neighbouring cell up to the selection.", "Nimmt die Nachbarzelle oben zur Auswahl hinzu."))
        .action_describe("select-down", semio_ui_locale::LocalizedLabel::native("Selects the neighbouring cell down.", "Wählt die Nachbarzelle unten."))
        .action_describe("extend-down", semio_ui_locale::LocalizedLabel::native("Adds the neighbouring cell down to the selection.", "Nimmt die Nachbarzelle unten zur Auswahl hinzu."))
        .action_describe("exportMedia", semio_ui_locale::LocalizedLabel::native("Downloads the grid as the preview shows it (svg, png, pdf, dxf, dwg; unsolved cells as outlines) or the whole problem (json, text); the document does not change.", "Lädt das Raster so herunter, wie die Vorschau es zeigt (svg, png, pdf, dxf, dwg; ungelöste Zellen als Umriss), oder das ganze Problem (json, Text); das Dokument ändert sich nicht."))
        .action_describe("loadMediaRequest", semio_ui_locale::LocalizedLabel::native("Opens a file picker for a json or wfcgrid2d text grid, which then replaces this document.", "Öffnet die Dateiauswahl für ein JSON- oder wfcgrid2d-Textraster, das dann dieses Dokument ersetzt."))
        .action_describe("importMediaFile", semio_ui_locale::LocalizedLabel::native("Takes the opened grid file and replaces the whole document with it as one undoable step; svg, pdf, dxf and dwg are pictures and are not read.", "Übernimmt die geöffnete Rasterdatei und ersetzt damit das ganze Dokument in einem rückgängig machbaren Schritt; svg, pdf, dxf und dwg sind Bilder und werden nicht gelesen."))
        .action_audience("set-camera", semio_plugin::CapabilityAudience::Chrome)
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
