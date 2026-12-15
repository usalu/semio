//! ✏️ 2D-grid editor — the authored `ArtifactEditor` surface for `s.wfc.grid2d@1/*`. Two panes:
//! `🔲️grid` (the interactive Canvas2d over the authored grid) and `👁️preview` (the Canvas2d render of
//! the SOLVED assignment). Every document command maps 1:1 onto a real `Grid2dMutation` builder
//! from the schema tree — no synthetic "set field" indirection, because the domain's own mutations
//! are already exactly that granular. Camera, grid and active-tile commands write the pane configuration; the solve result belongs to app transient state.

use crate::editor::grid2d::modes::edit;
use crate::editor::grid2d::panels::artifact as artifact_panel;
use crate::editor::grid2d::modes::edit::tools::fill as fill_tool;
use crate::editor::grid2d::modes::edit::windows::{grid, preview};
use crate::editor::grid2d::window::{self, Grid2dWindowConfig};
use crate::mutations::{
    change_cell_size, change_periodicity, change_rule, change_seed, change_solver, change_tile_label, change_tile_media, change_tile_weight, create_rule, create_tile, delete_rule, delete_tile, mask_cell, pin_cell, resize_grid, unmask_cell, unpin_cell,
};
use crate::schema::snapshot::{WfcAdjacencyRule2d, WfcColor, WfcHeuristic2d, WfcPathSegment, WfcPoint2, WfcRestart2d, WfcRestartKind2d, WfcSolver2d, WfcTile2d, WfcTileMedia2d, WfcVectorPath};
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
    #[dsl(key = "change-rule")]
    ChangeRule { id: String, direction: String, allowed: bool },
    #[dsl(key = "change-solver")]
    ChangeSolver { heuristic: String, max_backtracks: Option<u64>, restart: String, restart_base: Option<u64>, restart_factor: Option<f64>, max_attempts: u32 },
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
    "change-rule",
    "change-solver",
    "create-rule",
    "delete-rule",
    "pin-cell",
    "unpin-cell",
    "mask-cell",
    "unmask-cell",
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
        Grid2dEditorCommand::ChangeRule { .. } => "change-rule",
        Grid2dEditorCommand::ChangeSolver { .. } => "change-solver",
        Grid2dEditorCommand::CreateRule { .. } => "create-rule",
        Grid2dEditorCommand::DeleteRule { .. } => "delete-rule",
        Grid2dEditorCommand::PinCell { .. } => "pin-cell",
        Grid2dEditorCommand::UnpinCell { .. } => "unpin-cell",
        Grid2dEditorCommand::MaskCell { .. } => "mask-cell",
        Grid2dEditorCommand::UnmaskCell { .. } => "unmask-cell",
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
            "canvasPointerUp" => "canvasPointerUp",
            "canvasDoubleClick" => "canvasDoubleClick",
            _ => "canvasPointerMove",
        },
        Grid2dEditorCommand::SyncCamera { .. } => "setCamera",
    }
}
//#endregion 🔖️Command

//#region 🧵️RetainedCommands
/// 🧬️ The payload schema id every 2D-grid retained command job is admitted under.
const GRID2D_RETAINED_COMMAND_SCHEMA: &str = "s.wfc.grid2d/v1.tool-command.v1";
/// 🎒️ Dispatch ceiling covers tile media and escaped solve caches admitted by the tick protocol.
const GRID2D_RETAINED_RAW_BYTES: usize = 1 << 20;
/// 📬️ Publication ceiling covers both authored media and revision-bound solve caches.
const GRID2D_ARTIFACT_MUTATION_MAXIMUM_BYTES: usize = 1 << 20;

const fn artifact_route(tool_id: &'static str) -> ArtifactToolPublicationContract {
    ArtifactToolPublicationContract { tool_id, lanes: &[ArtifactToolPublicationLane::Artifact] }
}

const fn window_config_route(tool_id: &'static str) -> ArtifactToolPublicationContract {
    ArtifactToolPublicationContract { tool_id, lanes: &[ArtifactToolPublicationLane::WindowConfig] }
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
    artifact_route("change-rule"),
    artifact_route("change-solver"),
    artifact_route("create-rule"),
    artifact_route("delete-rule"),
    artifact_route("pin-cell"),
    artifact_route("unpin-cell"),
    artifact_route("mask-cell"),
    artifact_route("unmask-cell"),
    artifact_route("pick-cell"),
    artifact_route("canvasPointerDown"),
    window_config_route("set-active-tile"),
    window_config_route("set-camera"),
    window_config_route("setCamera"),
    window_config_route("set-grid-visible"),
    window_config_route("set-grid-snap-enabled"),
    window_config_route("set-grid-factor"),
    host_only_route("solve"),
    ArtifactToolPublicationContract { tool_id: "commit-fill", lanes: &[ArtifactToolPublicationLane::Transient] },
    artifact_route("setActiveExample"),
    host_only_route("canvasPointerMove"),
    host_only_route("canvasPointerUp"),
    host_only_route("canvasDoubleClick"),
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
            return Err(Fault::from("wfc-grid2d-retained-work-repeated"));
        }
        self.consumed = true;
        if grid2d_command_id(input.command) != self.tool_id {
            return Err(Fault::from("wfc-grid2d-retained-route-mismatch"));
        }
        let doc = ArtifactView::with_operation(input.snapshot, input.history, input.operation.clone());
        let cfg = ConfigView { snapshot: input.config, window: input.context.and_then(|context| context.window_config.as_ref()) };
        let view_state = input.context.and_then(|context| context.view_state.as_deref());
        let emit = Grid2dEditor::dispatch(input.command, &doc, &cfg, view_state)?;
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
    let heuristic = WfcHeuristic2d::parse(heuristic).ok_or_else(|| Fault::from(format!("wfc-grid2d-invalid-solver-heuristic:{heuristic}")))?;
    let kind = WfcRestartKind2d::parse(restart).ok_or_else(|| Fault::from(format!("wfc-grid2d-invalid-solver-restart:{restart}")))?;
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

/// 🌱️ The mutation batch that turns `current` into `target`: unmask, drop every tile (cascading its rules and pins), set the scalars that differ, then create the example's tiles, rules, pins and masks. Applied as ONE tool transaction it is one undoable history row.
pub fn example_load_mutations(current: &Grid2dSnapshot, target: &Grid2dSnapshot) -> Vec<Grid2dMutation> {
    let mut steps: Vec<Grid2dMutation> = Vec::new();
    steps.extend(current.masked.iter().map(|cell| unmask_cell(cell.x, cell.y)));
    steps.extend(current.tiles.iter().map(|tile| delete_tile(tile.id.clone())));
    if (current.width, current.height) != (target.width, target.height) {
        steps.push(resize_grid(target.width, target.height));
    }
    if current.seed != target.seed {
        steps.push(change_seed(target.seed));
    }
    if current.solver != target.solver {
        steps.push(change_solver(target.solver));
    }
    if (current.cell_width, current.cell_height) != (target.cell_width, target.cell_height) {
        steps.push(change_cell_size(target.cell_width, target.cell_height));
    }
    if (current.periodic_x, current.periodic_y) != (target.periodic_x, target.periodic_y) {
        steps.push(change_periodicity(target.periodic_x, target.periodic_y));
    }
    steps.extend(target.tiles.iter().cloned().map(create_tile));
    steps.extend(target.rules.iter().cloned().map(create_rule));
    steps.extend(target.pinned.iter().map(|cell| pin_cell(cell.x, cell.y, cell.tile_id.clone())));
    steps.extend(target.masked.iter().map(|cell| mask_cell(cell.x, cell.y)));
    steps
}

/// 🎨️ The solid media a tile control authors: `vector` is one filled unit square, `bitmap` a one-pixel palette bitmap, both in `color` (`#rrggbb` or `#rrggbbaa`).
pub fn solid_media(kind: &str, color: &str) -> Result<WfcTileMedia2d, Fault> {
    let digits = color.trim().trim_start_matches('#');
    let channel = |index: usize| digits.get(index * 2..index * 2 + 2).and_then(|pair| u32::from_str_radix(pair, 16).ok());
    let (Some(r), Some(g), Some(b)) = (channel(0), channel(1), channel(2)) else { return Err(Fault::from(format!("wfc-grid2d-invalid-color:{color}"))) };
    let fill = WfcColor { r, g, b, a: if digits.len() >= 8 { channel(3).unwrap_or(255) } else { 255 } };
    match kind {
        "vector" => {
            let corner = |x: f64, y: f64| WfcPoint2 { x, y };
            let segments = vec![WfcPathSegment::MoveTo { to: corner(0.0, 0.0) }, WfcPathSegment::LineTo { to: corner(1.0, 0.0) }, WfcPathSegment::LineTo { to: corner(1.0, 1.0) }, WfcPathSegment::LineTo { to: corner(0.0, 1.0) }, WfcPathSegment::Close];
            Ok(WfcTileMedia2d::Vector { paths: vec![WfcVectorPath { segments, fill: Some(fill), stroke: None, stroke_width: 0.0 }] })
        }
        "bitmap" => Ok(WfcTileMedia2d::Bitmap { width: 1, height: 1, palette: vec![fill], pixels: "AA==".into() }),
        other => Err(Fault::from(format!("wfc-grid2d-invalid-media-kind:{other}"))),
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
        let leaves = Self::armed_pick(doc.snapshot, config, utility, x, y)?.into_iter().collect();
        Ok(Emit::tool_once(Self::TOOL_APP_ID, utility, doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str()), leaves))
    }

    fn config_emit(view_state: Option<&ViewModel>, mutation: window::Grid2dWindowConfigMutation) -> Result<Emit<Grid2dMutation>, Fault> {
        let view = view_state.ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.grid2d.window.required"), "wfc.grid2d.window.required"))?;
        let mutation = window::addressed_config(view, mutation)?;
        Ok(Emit { window_config_mutations: vec![mutation], ..Default::default() })
    }

    /// ✏️ The editor's whole command behaviour, reachable from BOTH the `ArtifactEditor::handle`
    /// entry point and the retained tool job that carries a real UI dispatch.
    pub fn dispatch(command: &Grid2dEditorCommand, doc: &ArtifactView<'_, Grid2dSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: Option<&ViewModel>) -> Result<Emit<Grid2dMutation>, Fault> {
        let window_config = window::config_from_view(cfg);
        let mutation = match command {
            Grid2dEditorCommand::ChangeSeed { seed } => change_seed(*seed),
            Grid2dEditorCommand::ResizeGrid { width, height } => resize_grid(*width, *height),
            Grid2dEditorCommand::ChangeCellSize { cell_width, cell_height } => change_cell_size(*cell_width, *cell_height),
            Grid2dEditorCommand::ChangePeriodicity { periodic_x, periodic_y } => change_periodicity(*periodic_x, *periodic_y),
            Grid2dEditorCommand::CreateTile { id, label, weight } => {
                create_tile(WfcTile2d { id: id.clone(), label: label.clone(), weight: *weight, media: WfcTileMedia2d::default() })
            }
            Grid2dEditorCommand::DeleteTile { id } => delete_tile(id.clone()),
            Grid2dEditorCommand::ChangeTileWeight { id, weight } => change_tile_weight(id.clone(), *weight),
            Grid2dEditorCommand::ChangeTileMedia { id, kind, color } => change_tile_media(id.clone(), solid_media(kind, color)?),
            Grid2dEditorCommand::ChangeTileLabel { id, label } => change_tile_label(id.clone(), label.clone().filter(|label| !label.trim().is_empty())),
            Grid2dEditorCommand::ChangeRule { id, direction, allowed } => {
                let direction = crate::standards::v1::subsets::any::io::text::snapshot::direction_from_token(direction).map_err(|error| Fault::from(format!("wfc-grid2d-invalid-direction:{error}")))?;
                change_rule(id.clone(), direction, *allowed)
            }
            Grid2dEditorCommand::ChangeSolver { heuristic, max_backtracks, restart, restart_base, restart_factor, max_attempts } => change_solver(solver_from_command(heuristic, *max_backtracks, restart, *restart_base, *restart_factor, *max_attempts)?),
            Grid2dEditorCommand::CreateRule { id, tile_a_id, tile_b_id, direction, allowed } => {
                let direction = crate::standards::v1::subsets::any::io::text::snapshot::direction_from_token(direction).map_err(|error| Fault::from(format!("wfc-grid2d-invalid-direction:{error}")))?;
                create_rule(WfcAdjacencyRule2d { id: id.clone(), tile_a_id: tile_a_id.clone(), tile_b_id: tile_b_id.clone(), direction, allowed: *allowed })
            }
            Grid2dEditorCommand::DeleteRule { id } => delete_rule(id.clone()),
            Grid2dEditorCommand::PinCell { x, y, tile_id } => pin_cell(*x, *y, tile_id.clone()),
            Grid2dEditorCommand::UnpinCell { x, y } => unpin_cell(*x, *y),
            Grid2dEditorCommand::MaskCell { x, y } => mask_cell(*x, *y),
            Grid2dEditorCommand::UnmaskCell { x, y } => unmask_cell(*x, *y),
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
                let next = example_document(example_id).ok_or_else(|| Fault::from(format!("wfc-grid2d-unknown-example:{example_id}")))?;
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
            Grid2dEditorCommand::Solve => {
                let window_id = view_state.and_then(|view| view.window_id.as_deref()).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.grid2d.window.required"), "wfc.grid2d.window.required"))?;
                return Ok(Emit::effect(fill_tool::start_effect(window_id)));
            }
            Grid2dEditorCommand::CommitFill { .. } => return Ok(Emit::default()),
        };
        Ok(Emit::mutations(vec![mutation]))
    }
}

impl ArtifactEditor for Grid2dEditor {
    /// 📢️ The localized notices of this editor's user-reachable refusals (design §20.12).
    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        use semio_ui_locale::LocalizedLabel;
        static NOTICES: std::sync::LazyLock<[(&str, LocalizedLabel); 4]> = std::sync::LazyLock::new(|| {
            [
            ("wfc.grid2d.window.required", LocalizedLabel::native("This action needs an open grid window.", "Diese Aktion braucht ein geöffnetes Rasterfenster.")),
            ("wfc.grid2d.window.kind-required", LocalizedLabel::native("This action is not available in this window.", "Diese Aktion ist in diesem Fenster nicht verfügbar.")),
            ("wfc.grid2d.tile.none-armed", LocalizedLabel::native("Arm a tile before pinning a cell.", "Vor dem Fixieren einer Zelle eine Kachel wählen.")),
            (fill_tool::TOOL_TOO_LARGE_FAULT, LocalizedLabel::native("This grid is too large to solve in one step; reduce its width or height (at most 128 cells each).", "Dieses Raster ist zu groß für einen Lösungsschritt; Breite oder Höhe verkleinern (höchstens 128 Zellen je Achse).")),
            ]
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
        Ok(Some(Box::new(fill_tool::Grid2dFillRunJob::new(request.identity, window_id, request.snapshot, request.port))))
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
            "change-rule",
            "change-solver",
            "create-rule",
            "delete-rule",
            "pin-cell",
            "unpin-cell",
            "mask-cell",
            "unmask-cell",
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
            "setCamera"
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
            "change-rule" => Grid2dEditorCommand::ChangeRule { id: arg_string(args, "id"), direction: arg_string(args, "direction"), allowed: arg_bool(args, "allowed", true) },
            "change-solver" => Grid2dEditorCommand::ChangeSolver {
                heuristic: arg_string_any(args, &["heuristic"]),
                max_backtracks: arg_optional_u64(args, "maxBacktracks"),
                restart: arg_string_any(args, &["restart"]),
                restart_base: arg_optional_u64(args, "restartBase"),
                restart_factor: arg_optional_f64(args, "restartFactor"),
                max_attempts: arg_u32(args, "maxAttempts", 1),
            },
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
            "canvasPointerMove" | "canvasPointerUp" | "canvasDoubleClick" => Grid2dEditorCommand::CanvasGesture { action: action.to_string() },
            other => return Err(Fault::from(format!("wfc-grid2d-unknown-action:{other}"))),
        })
    }

    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        view_state: Option<&ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Self::Mutation>, Fault> {
        Self::dispatch(command, doc, cfg, view_state)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        Self::render_bodies(body_key, doc, cfg, view_state, &Grid2dTransient::default())
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel, transient: &semio_plugin::TransientView<'_, Self::Transient>, _interaction: &semio_plugin::app::InteractionView<'_>, _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        Self::render_bodies(body_key, doc, cfg, view_state, transient.snapshot).map(Some).map_err(Into::into)
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        window::register_config(registry)
    }

    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        window::register_transient(registry)
    }
}

impl Grid2dEditor {
    fn render_bodies(body_key: &str, doc: &ArtifactView<'_, Grid2dSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &ViewModel, transient: &Grid2dTransient) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let config = window::config_from_view(cfg);
        match body_key {
            artifact_panel::WFC_GRID2D_BODY_ARTIFACT => artifact_panel::render(doc.snapshot, view_state).map(semio_plugin::built_to_component_tree),
            grid::BODY_KEY => grid::render(doc.snapshot, &config, grid2d_active_utility(view_state), view_state.locale).map(semio_plugin::built_to_component_tree),
            preview::BODY_KEY => preview::render(doc.snapshot, &config, &transient.payload_json, doc.original_tool_run(), doc.render_operation_ref().map(|operation| operation.canonical_base_revision), view_state.locale).map(semio_plugin::built_to_component_tree),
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
    builder
        .panel_tab_def(artifact_panel::definition())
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
        .action_describe("change-tile-media", semio_ui_locale::LocalizedLabel::native("Redraws one tile as a solid colour, either a filled vector square or a one-pixel bitmap; its id, weight, rules and pins stay unchanged.", "Zeichnet eine Kachel als einfarbige Fläche neu, entweder als gefülltes Vektorquadrat oder als Ein-Pixel-Bitmap; Id, Gewicht, Regeln und Anheftungen bleiben unverändert."))
        .action_describe("change-tile-label", semio_ui_locale::LocalizedLabel::native("Renames the display label of one tile; leave the label empty to clear it. Its id, weight, rules and pins stay unchanged.", "Benennt die Bezeichnung einer Kachel um; eine leere Bezeichnung entfernt sie. Id, Gewicht, Regeln und Anheftungen bleiben unverändert."))
        .action_describe("change-rule", semio_ui_locale::LocalizedLabel::native("Edits one existing adjacency rule: moves it to another direction and/or allows or forbids the pair; the rule id and tile pair stay.", "Bearbeitet eine bestehende Nachbarschaftsregel: legt sie auf eine andere Richtung und/oder erlaubt bzw. verbietet das Paar; Regel-Id und Kachelpaar bleiben."))
        .action_describe("change-solver", semio_ui_locale::LocalizedLabel::native("Sets how the solve searches: which cell it collapses next, how many backtracks it may spend (empty = unlimited), the restart schedule with its base and factor, and how many attempts it may make; the same settings, seed, tiles and rules always produce the same tiling.", "Legt fest, wie der Löser sucht: welche Zelle er als Nächstes festlegt, wie viele Rückschritte er aufwenden darf (leer = unbegrenzt), den Neustart-Plan mit Basis und Faktor und wie viele Versuche er machen darf; dieselben Einstellungen, derselbe Startwert und dieselben Kacheln und Regeln ergeben immer dieselbe Kachelung."))
        .action_describe("create-rule", semio_ui_locale::LocalizedLabel::native("Allows or forbids tile B next to tile A in one direction; pairs without a rule are forbidden, so the rules are the complete whitelist.", "Erlaubt oder verbietet Kachel B in einer Richtung neben Kachel A; Paare ohne Regel sind verboten, die Regeln bilden also die vollständige Positivliste."))
        .action_describe("delete-rule", semio_ui_locale::LocalizedLabel::native("Removes one adjacency rule by id; the tile pair falls back to forbidden in that direction.", "Entfernt eine Nachbarschaftsregel anhand ihrer Id; das Kachelpaar gilt in dieser Richtung wieder als verboten."))
        .action_describe("pin-cell", semio_ui_locale::LocalizedLabel::native("Fixes the cell at column x, row y to the given tile before solving; the solve must keep it.", "Legt die Zelle in Spalte x, Zeile y vor dem Lösen auf die angegebene Kachel fest; der Löser muss sie beibehalten."))
        .action_describe("unpin-cell", semio_ui_locale::LocalizedLabel::native("Releases the pin on the cell at column x, row y so the solve chooses its tile again.", "Löst die Anheftung der Zelle in Spalte x, Zeile y, sodass der Löser deren Kachel wieder selbst wählt."))
        .action_describe("mask-cell", semio_ui_locale::LocalizedLabel::native("Cuts the cell at column x, row y out of the problem: it gets no tile, and any pin it held is removed.", "Nimmt die Zelle in Spalte x, Zeile y aus dem Problem heraus: Sie erhält keine Kachel, eine vorhandene Anheftung wird entfernt."))
        .action_describe("unmask-cell", semio_ui_locale::LocalizedLabel::native("Puts the masked cell at column x, row y back into the problem so the solve fills it again.", "Nimmt die ausgeblendete Zelle in Spalte x, Zeile y wieder ins Problem auf, sodass der Löser sie wieder füllt."))
        .action_describe("pick-cell", semio_ui_locale::LocalizedLabel::native("Applies the grid window's armed utility to the cell at column x, row y: Pin fixes the armed tile there, Mask cuts the cell out, Select changes nothing.", "Wendet das gewählte Hilfsmittel des Rasterfensters auf die Zelle in Spalte x, Zeile y an: Anheften setzt dort die gewählte Kachel fest, Ausblenden nimmt die Zelle heraus, Auswählen ändert nichts."))
        .action_describe("set-active-tile", semio_ui_locale::LocalizedLabel::native("Arms the tile the grid window's Pin utility places; only this window's state changes, not the document.", "Wählt die Kachel, die das Hilfsmittel Anheften im Rasterfenster setzt; nur der Zustand dieses Fensters ändert sich, nicht das Dokument."))
        .action_describe("set-grid-visible", semio_ui_locale::LocalizedLabel::native("Shows or hides the cell grid lines in the grid window; a view setting that leaves the document unchanged.", "Blendet die Rasterlinien im Rasterfenster ein oder aus; eine Ansichtseinstellung, die das Dokument nicht ändert."))
        .action_describe("set-grid-snap-enabled", semio_ui_locale::LocalizedLabel::native("Turns snapping to the grid on or off for pointer gestures in the grid window; the document is not changed.", "Schaltet das Fangen am Raster für Zeigergesten im Rasterfenster ein oder aus; das Dokument ändert sich nicht."))
        .action_describe("set-grid-factor", semio_ui_locale::LocalizedLabel::native("Sets the spacing factor of the grid window's snap grid relative to the cell size; the document is not changed.", "Legt den Abstandsfaktor des Fangrasters im Rasterfenster relativ zur Zellgröße fest; das Dokument ändert sich nicht."))
        .action_describe("solve", semio_ui_locale::LocalizedLabel::native("Starts the fill tool run that tiles the grid from its tiles, rules, pins and masks; the tiling is shown as a preview and does not change the document.", "Startet den Füll-Werkzeuglauf, der das Raster aus Kacheln, Regeln, Anheftungen und Ausblendungen kachelt; die Kachelung wird als Vorschau gezeigt und ändert das Dokument nicht."))
        .action_describe("commit-fill", semio_ui_locale::LocalizedLabel::native("Keeps a finished fill run's tiling in app transient state so the preview remains visible.", "Behält die Kachelung eines fertigen Füll-Laufs im temporären App-Zustand, damit die Vorschau sichtbar bleibt."))
        .action_describe("setActiveExample", semio_ui_locale::LocalizedLabel::native("Replaces the whole document (grid, tiles, rules, pins and seed) with one of the plugin's bundled 2D grid examples, by example id, as one undoable step.", "Ersetzt das gesamte Dokument (Raster, Kacheln, Regeln, Anheftungen und Startwert) durch eines der mitgelieferten 2D-Raster-Beispiele, anhand der Beispiel-Id, als ein rückgängig machbarer Schritt."))
        .action_audience("set-camera", semio_plugin::CapabilityAudience::Chrome)
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
