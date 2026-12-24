//! 🧾️ Command enum and retained routes: the wfc2d editor command with its op binary and ids, the retained tool ids and publication contracts, the command work and the retained job factory. See [`super`].

use super::*;

//#region 🔖️Command
/// ✏️ The editor's typed command channel — one variant per real `Wfc2dMutation` kind a UI can
/// trigger, plus the three non-document verbs (camera, armed tile, solve result).
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned)]
pub enum Wfc2dEditorCommand {
    #[dsl(key = "change-seed")]
    ChangeSeed { seed: u64 },
    #[dsl(key = "change-solver")]
    ChangeSolver { heuristic: String, max_backtracks: Option<u64>, restart: String, restart_base: Option<u64>, restart_factor: Option<f64>, max_attempts: u64 },
    #[dsl(key = "create-slot")]
    CreateSlot { id: String, x: f64, y: f64, width: f64, height: f64 },
    #[dsl(key = "delete-slot")]
    DeleteSlot { id: String },
    #[dsl(key = "move-slot")]
    MoveSlot { id: String, x: f64, y: f64 },
    #[dsl(key = "resize-slot")]
    ResizeSlot { id: String, width: f64, height: f64 },
    #[dsl(key = "connect-slots")]
    ConnectSlots { id: String, from_slot_id: String, to_slot_id: String, relation: String },
    #[dsl(key = "disconnect-slots")]
    DisconnectSlots { id: String },
    #[dsl(key = "pin-slot")]
    PinSlot { id: String, tile_id: String },
    #[dsl(key = "unpin-slot")]
    UnpinSlot { id: String },
    #[dsl(key = "create-tile")]
    CreateTile { id: String, label: Option<String>, weight: f64, shape: String, color: String },
    #[dsl(key = "delete-tile")]
    DeleteTile { id: String },
    #[dsl(key = "change-tile-weight")]
    ChangeTileWeight { tile_id: String, weight: f64 },
    #[dsl(key = "change-tile-label")]
    ChangeTileLabel { tile_id: String, label: Option<String> },
    #[dsl(key = "change-tile-media")]
    ChangeTileMedia { tile_id: String, shape: String, color: String },
    #[dsl(key = "create-rule")]
    CreateRule { id: String, tile_a_id: String, tile_b_id: String, relation: Option<String>, allowed: bool },
    #[dsl(key = "change-rule")]
    ChangeRule { id: String, tile_a_id: String, tile_b_id: String, relation: Option<String>, allowed: bool },
    #[dsl(key = "delete-rule")]
    DeleteRule { id: String },
    #[dsl(key = "change-edge-relation")]
    ChangeEdgeRelation { id: String, relation: String },
    #[dsl(key = "change-camera")]
    ChangeCamera { x: f64, y: f64, zoom: f64 },
    #[dsl(key = "change-active-tile")]
    ChangeActiveTile { tile_id: String },
    #[dsl(key = "solve")]
    Solve,
    #[dsl(key = "pin-slots")]
    PinSlots { ids: Vec<String>, tile_id: String },
    #[dsl(key = "restrict-slots")]
    RestrictSlots { ids: Vec<String>, tile_ids: Vec<String> },
    #[dsl(key = "release-slots")]
    ReleaseSlots { ids: Vec<String> },
    #[dsl(key = "keep-preview")]
    KeepPreview { ids: Vec<String> },
    #[dsl(key = "collapse-selected-slots")]
    CollapseSelectedSlots { ids: Vec<String> },
    #[dsl(key = "canvasPointerDown")]
    CanvasPointerDown {},
    #[dsl(key = "canvasPointerMove")]
    CanvasPointerMove {},
    #[dsl(key = "canvasPointerUp")]
    CanvasPointerUp { x: f64, y: f64, merge: String, cancelled: bool },
    #[dsl(key = "select-neighbours")]
    SelectNeighbours { ids: Vec<String> },
    #[dsl(key = "select-connected")]
    SelectConnected { ids: Vec<String> },
    #[dsl(key = "commit-fill")]
    CommitFill { payload_json: String },
    #[dsl(key = "set-active-example")]
    SetActiveExample { example_id: String },
    /// 🕹️ The NodeGraph canvas' OWN gesture channel: a released node drag (the node-graph gesture record), a completed,
    /// cut or deleted wire and a deleted node all arrive as `nodeGraphEdit` rows, never as
    /// `move-slot`/`connect-slots` directly. One release is ONE drag-tool transaction of relative `drag-slots` leaves.
    #[dsl(key = "node-graph-edit")]
    NodeGraphEdit { operations_json: String },
    #[dsl(key = "exportMedia")]
    ExportMedia { format: String },
    #[dsl(key = "loadMediaRequest")]
    LoadMediaRequest {},
    #[dsl(key = "importMediaFile")]
    ImportMediaFile { name: String, payload: String },
}

impl protocol::OpBinary for Wfc2dEditorCommand {
    /// 🧵️ The list `validate_tool_job_rows` joins against: `TOOL_JOB_IDS ∩ migrated` must EQUAL the
    /// `bounded_first_step_tool_proofs!` rows, or the app boots with `interactive-job.catalog-incomplete`.
    const TOOL_JOB_IDS: &'static [&'static str] = WFC_2D_RETAINED_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}

/// 🪪️ The exact tool id one command dispatches as — `dispatch_typed_command_inner` rejects a command
/// whose id does not equal the admitted action, so this is the single naming authority for the
/// manifest actions, the retained roster and the publication contracts alike.
pub fn wfc2d_command_id(command: &Wfc2dEditorCommand) -> &'static str {
    match command {
        Wfc2dEditorCommand::ChangeSeed { .. } => "change-seed",
        Wfc2dEditorCommand::ChangeSolver { .. } => "change-solver",
        Wfc2dEditorCommand::CreateSlot { .. } => "create-slot",
        Wfc2dEditorCommand::DeleteSlot { .. } => "delete-slot",
        Wfc2dEditorCommand::MoveSlot { .. } => "move-slot",
        Wfc2dEditorCommand::ResizeSlot { .. } => "resize-slot",
        Wfc2dEditorCommand::ConnectSlots { .. } => "connect-slots",
        Wfc2dEditorCommand::DisconnectSlots { .. } => "disconnect-slots",
        Wfc2dEditorCommand::PinSlot { .. } => "pin-slot",
        Wfc2dEditorCommand::UnpinSlot { .. } => "unpin-slot",
        Wfc2dEditorCommand::CreateTile { .. } => "create-tile",
        Wfc2dEditorCommand::DeleteTile { .. } => "delete-tile",
        Wfc2dEditorCommand::ChangeTileWeight { .. } => "change-tile-weight",
        Wfc2dEditorCommand::ChangeTileLabel { .. } => "change-tile-label",
        Wfc2dEditorCommand::ChangeTileMedia { .. } => "change-tile-media",
        Wfc2dEditorCommand::CreateRule { .. } => "create-rule",
        Wfc2dEditorCommand::ChangeRule { .. } => "change-rule",
        Wfc2dEditorCommand::DeleteRule { .. } => "delete-rule",
        Wfc2dEditorCommand::ChangeEdgeRelation { .. } => "change-edge-relation",
        Wfc2dEditorCommand::ChangeCamera { .. } => "change-camera",
        Wfc2dEditorCommand::ChangeActiveTile { .. } => "change-active-tile",
        Wfc2dEditorCommand::Solve => "solve",
        Wfc2dEditorCommand::PinSlots { .. } => "pin-slots",
        Wfc2dEditorCommand::RestrictSlots { .. } => "restrict-slots",
        Wfc2dEditorCommand::ReleaseSlots { .. } => "release-slots",
        Wfc2dEditorCommand::KeepPreview { .. } => "keep-preview",
        Wfc2dEditorCommand::CollapseSelectedSlots { .. } => "collapse-selected-slots",
        Wfc2dEditorCommand::CanvasPointerDown {} => "canvasPointerDown",
        Wfc2dEditorCommand::CanvasPointerMove {} => "canvasPointerMove",
        Wfc2dEditorCommand::CanvasPointerUp { .. } => "canvasPointerUp",
        Wfc2dEditorCommand::SelectNeighbours { .. } => "select-neighbours",
        Wfc2dEditorCommand::SelectConnected { .. } => "select-connected",
        Wfc2dEditorCommand::CommitFill { .. } => fill::COMMIT_FILL_ACTION_ID,
        Wfc2dEditorCommand::SetActiveExample { .. } => WFC_2D_SET_ACTIVE_EXAMPLE,
        Wfc2dEditorCommand::NodeGraphEdit { .. } => WFC_2D_NODE_GRAPH_EDIT,
        Wfc2dEditorCommand::ExportMedia { .. } => "exportMedia",
        Wfc2dEditorCommand::LoadMediaRequest {} => "loadMediaRequest",
        Wfc2dEditorCommand::ImportMediaFile { .. } => "importMediaFile",
    }
}
//#endregion 🔖️Command

//#region 🧵️Retained
/// 🎨️ The action id the shell's own navbar example picker dispatches — fixed by
/// `SET_ACTIVE_EXAMPLE_ACTION_ID` in `🛠️ShellHelpers`, so it is camelCase where every wfc verb is
/// kebab-case. Declaring it is what keeps the picker alive: an action no window kind of this app
/// declares is dropped as `undeclared-action` before it ever reaches a guest.
pub const WFC_2D_SET_ACTIVE_EXAMPLE: &str = "setActiveExample";

/// 🕹️ The action id the NodeGraph canvas host dispatches every node drag and every completed wire
/// under (`nodeGraphActions.edit`) — likewise fixed by the renderer, likewise camelCase.
pub const WFC_2D_NODE_GRAPH_EDIT: &str = "nodeGraphEdit";

/// 🧵️ Every verb a pane may dispatch. An id absent here carries NO app-owned retained factory, and a
/// bare bounded proof faults in `typed-command-reducer` with "generic bounded proof has no resumable
/// app-owned reducer job" — the verb is then dead in the running app however it is classified.
pub const WFC_2D_RETAINED_TOOL_IDS: &[&str] = &[
    "change-seed",
    "change-solver",
    "create-slot",
    "delete-slot",
    "move-slot",
    "resize-slot",
    "connect-slots",
    "disconnect-slots",
    "pin-slot",
    "unpin-slot",
    "create-tile",
    "delete-tile",
    "change-tile-weight",
    "change-tile-label",
    "change-tile-media",
    "create-rule",
    "change-rule",
    "delete-rule",
    "change-edge-relation",
    "change-camera",
    "change-active-tile",
    "solve",
    "pin-slots",
    "restrict-slots",
    "release-slots",
    "keep-preview",
    "collapse-selected-slots",
    "canvasPointerDown",
    "canvasPointerMove",
    "canvasPointerUp",
    "select-neighbours",
    "select-connected",
    fill::COMMIT_FILL_ACTION_ID,
    WFC_2D_SET_ACTIVE_EXAMPLE,
    WFC_2D_NODE_GRAPH_EDIT,
    "exportMedia",
    "loadMediaRequest",
    "importMediaFile",
];

const WFC_2D_RETAINED_PAYLOAD_SCHEMA: &str = "wfc.wfc2d.tool-command.v1";

pub const WFC_2D_RETAINED_RAW_BYTES: usize = 2 * semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX + 16_384;

/// 📬️ A stored solve of the largest admitted result, its inverse and their diff fit the framework's output cap of 32 MiB.
pub const WFC_2D_RETAINED_OUTPUT_BYTES: usize = 1 << 25;

/// 🧮️ Decoded items one command carries — a command names one entity, never the document, so the document size is not bounded here.
pub(super) const WFC_2D_RETAINED_WORK_ITEMS: usize = 4_096;

/// 📄️ One document-lane publication row.
const fn artifact_route(tool_id: &'static str) -> ArtifactToolPublicationContract {
    ArtifactToolPublicationContract { tool_id, lanes: &[ArtifactToolPublicationLane::Artifact] }
}

/// 🧮️ One pane-config publication row — camera and armed tile are view state, never document state.
const fn config_route(tool_id: &'static str) -> ArtifactToolPublicationContract {
    ArtifactToolPublicationContract { tool_id, lanes: &[ArtifactToolPublicationLane::Config] }
}

/// 🛣️ One lane per route, declared by the retained command routes. `solve` is the one
/// TRANSIENT route: the assignment is inferred, so it must never reach the document lanes. The example
/// picker replaces the document content in one artifact mutation, so loading is one undo step.
const WFC_2D_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    artifact_route("change-seed"),
    artifact_route("change-solver"),
    artifact_route("create-slot"),
    artifact_route("delete-slot"),
    artifact_route("move-slot"),
    artifact_route("resize-slot"),
    artifact_route("connect-slots"),
    artifact_route("disconnect-slots"),
    artifact_route("pin-slot"),
    artifact_route("unpin-slot"),
    artifact_route("create-tile"),
    artifact_route("delete-tile"),
    artifact_route("change-tile-weight"),
    artifact_route("change-tile-label"),
    artifact_route("change-tile-media"),
    artifact_route("create-rule"),
    artifact_route("change-rule"),
    artifact_route("delete-rule"),
    artifact_route("change-edge-relation"),
    config_route("change-camera"),
    config_route("change-active-tile"),
    ArtifactToolPublicationContract { tool_id: "solve", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    artifact_route("pin-slots"),
    artifact_route("restrict-slots"),
    artifact_route("release-slots"),
    artifact_route("keep-preview"),
    ArtifactToolPublicationContract { tool_id: "collapse-selected-slots", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "canvasPointerDown", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "canvasPointerMove", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "canvasPointerUp", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "select-neighbours", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "select-connected", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: fill::COMMIT_FILL_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Transient] },
    artifact_route(WFC_2D_SET_ACTIVE_EXAMPLE),
    artifact_route(WFC_2D_NODE_GRAPH_EDIT),
    ArtifactToolPublicationContract { tool_id: "exportMedia", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "loadMediaRequest", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    artifact_route("importMediaFile"),
];

fn wfc2d_retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(WFC_2D_RETAINED_RAW_BYTES, WFC_2D_RETAINED_WORK_ITEMS, 1, WFC_2D_RETAINED_OUTPUT_BYTES, 7_500)
}

/// 📏️ One bounded first step per registered route. The document is edited whole at any size: a command
/// reads and writes one entity, so no document-size cap applies.
pub(super) fn wfc2d_retained_extent(command: &Wfc2dEditorCommand, _snapshot: &Wfc2dSnapshot) -> Option<usize> {
    WFC_2D_RETAINED_TOOL_IDS.contains(&wfc2d_command_id(command)).then_some(1)
}

/// 🧵️ The ONE bounded work step every wfc2d route runs — the pure `dispatch` reducer, plus the
/// transient lane for `solve`.
pub(super) struct Wfc2dCommandWork {
    pub(super) tool_id: &'static str,
    completed: bool,
}

impl Wfc2dCommandWork {
    pub(super) fn new(tool_id: &'static str) -> Self {
        Self { tool_id, completed: false }
    }
}

impl ArtifactCommandWork<EditorApp<Wfc2dEditor>> for Wfc2dCommandWork {
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(::core::mem::size_of::<Self>())
    }

    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(
        &self,
        command: &Wfc2dEditorCommand,
        snapshot: &Wfc2dSnapshot,
        _interaction: &protocol::InteractionState,
        _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Wfc2dEditor>>>,
    ) -> Option<usize> {
        (!self.completed && wfc2d_command_id(command) == self.tool_id).then(|| wfc2d_retained_extent(command, snapshot)).flatten()
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Wfc2dEditor>>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Wfc2dEditor>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
        if self.completed || wfc2d_command_id(input.command) != self.tool_id {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.retained.route"), "the bounded WFC 2D work rejects an undeclared or completed route"));
        }
        let instance = input.operation.app_instance_id;
        let shown = match input.command {
            Wfc2dEditorCommand::KeepPreview { .. } | Wfc2dEditorCommand::ExportMedia { .. } => fill::Wfc2dSolveSession::shown(instance, &input.operation.canonical_base_revision),
            _ => Default::default(),
        };
        if matches!(input.command, Wfc2dEditorCommand::KeepPreview { .. }) && shown.is_empty() && fill::Wfc2dSolveSession::is_stale(instance, &input.operation.canonical_base_revision) {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.keep.stale"), "the document changed after this solve; solve again, then keep the result"));
        }
        let emit = dispatch_selected(input.command, input.snapshot, input.config, &input.operation.authoring_seed, &wfc2d_selection(input.interaction, WFC_2D_SLOT_DOMAIN), &shown, wfc2d_run_window(input.context.and_then(|context| context.view_state.as_deref())))?;
        match input.command {
            Wfc2dEditorCommand::Solve => fill::Wfc2dSolveSession::set_scope(instance, None),
            Wfc2dEditorCommand::CollapseSelectedSlots { ids } => fill::Wfc2dSolveSession::set_scope(instance, Some(wfc2d_targets(input.snapshot, ids, &wfc2d_selection(input.interaction, WFC_2D_SLOT_DOMAIN)))),
            _ => {}
        }
        let transient = match input.command {
            Wfc2dEditorCommand::CommitFill { payload_json } => {
                let solve: crate::editor::wfc2d::transient::SetSolve = semio_framework_pack_json::from_json_str(payload_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.fill.payload"), "the fill commit payload does not decode"))?;
                if !crate::editor::wfc2d::transient::source_matches(&solve.source_revision, Some(&input.operation.canonical_base_revision)) {
                    return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc2d.solve.job-superseded"), "the document changed while solving"));
                }
                let stored = crate::editor::wfc2d::transient::Wfc2dTransient { cells: solve.cells.clone(), ..Default::default() };
                let shown = crate::editor::wfc2d::transient::assignment_index(&stored, input.snapshot).into_iter().map(|(slot, tile)| (slot.to_string(), tile.to_string())).collect();
                fill::Wfc2dSolveSession::commit(instance, solve.source_revision.clone(), shown);
                vec![solve.into()]
            }
            _ => Vec::new(),
        };
        self.completed = true;
        Ok(ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: EphemeralEmit { presence: Vec::new(), transient, window_transient: Vec::new() } })
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

/// 🏭️ The app-owned retained command job factory — `factory_type:` in the proof block binds this exact
/// Rust type to `EditorApp<Wfc2dEditor>`, which is what turns a bare (and therefore dispatch-dead)
/// bounded proof into an exact-owner proof.
pub struct Wfc2dRetainedCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl Wfc2dRetainedCommandJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: WFC_2D_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for Wfc2dRetainedCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Wfc2dEditor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Wfc2dEditor>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        WFC_2D_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        wfc2d_retained_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: WFC_2D_RETAINED_RAW_BYTES, checkpoint_resume: false);

}

impl semio_plugin::ArtifactOwnedToolJobFactory for Wfc2dRetainedCommandJobFactory {
    type Owner = EditorApp<Wfc2dEditor>;
    const TOOL_IDS: &'static [&'static str] = WFC_2D_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = WFC_2D_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = WFC_2D_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️Retained

#[cfg(test)]
mod completion_source_tests {
    use super::*;
    use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandSnapshotRead, ArtifactCommandWork, ArtifactCommandWorkStep};
    use crate::editor::wfc2d::transient::{packed_cells, SetSolve, Wfc2dTransient};

    /// 📨️ Real retained completion work preserves an existing complete cache when a late callback is stale.
    #[test]
    fn stale_completion_emits_no_rows_and_cannot_overwrite_a_newer_cache() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../🧪️tests/🧫️preview-revisions/🔣️.json")).unwrap();
        let snapshot = crate::examples::two_room_corridor::document();
        let config = crate::editor::wfc2d::config::Wfc2dConfig::default();
        let history = semio_plugin::HistoryView::empty();
        let interaction = protocol::InteractionState::default();
        let hover = Default::default();
        let grant = semio_plugin::artifact_app_laws::fixture_retained_turn().grant;
        for case in fixture["cases"].as_array().unwrap() {
            let source_revision: Vec<u8> = serde_json::from_value(case["sourceRevision"].clone()).unwrap();
            let current: Option<[u8;32]> = serde_json::from_value(case["currentRevision"].clone()).unwrap();
            let cells = |tile: usize| packed_cells(snapshot.slots.iter().map(|slot| slot.id.as_str()), snapshot.tiles.iter().map(|tile| tile.id.as_str()), |slot| (slot == snapshot.slots[0].id).then_some(snapshot.tiles[tile].id.as_str()));
            let solve = SetSolve { cells: cells(snapshot.tiles.len() - 1), contradiction: false, source_revision };
            let Some(revision) = current else { assert!(!crate::editor::wfc2d::transient::source_matches(&solve.source_revision, None)); continue; };
            let operation = semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "wfc2d".into(), operation_id: 1, generation: 1, canonical_base_revision: revision, retained: grant, authoring_seed: "completion".into() };
            let command = Wfc2dEditorCommand::CommitFill { payload_json: semio_framework_pack_json::to_json_string(&solve) };
            let input = ArtifactCommandInputs::<semio_plugin::EditorApp<Wfc2dEditor>> { command: &command, snapshot: &snapshot, snapshot_owner: None, snapshot_read: ArtifactCommandSnapshotRead::unavailable(&operation), config: &config, history: &history, interaction: &interaction, hover: &hover, context: None, operation: &operation };
            let mut cache = Wfc2dTransient { source_revision: revision.to_vec(), cells: cells(0), contradiction: false };
            let before = cache.clone();
            let mut work = Wfc2dCommandWork::new(fill::COMMIT_FILL_ACTION_ID);
            let mut caller = semio_plugin::artifact_app_laws::OriginalWorkFixture::new();
            let step = caller.work_turn(grant, 1, |cx| { cx.consume_fuel(1); work.step(&input, cx) });
            let visible = case["visible"].as_bool().unwrap();
            assert_eq!(step.is_ok(), visible, "{}: a result for another revision is refused", case["id"]);
            let rows = match step { Ok(ArtifactCommandWorkStep::CompleteWithEphemeral { ephemeral, .. }) => ephemeral.transient, Err(_) => Vec::new(), Ok(_) => panic!("completion must settle") };
            assert_eq!(rows.len(), usize::from(visible), "{}", case["id"]);
            for row in rows { cache = protocol::apply_mutation(&cache, &row).unwrap().0; }
            assert_eq!(cache != before, visible, "{}", case["id"]);
            if !visible { assert_eq!(cache, before); }
            assert!(work.terminal_is_empty());
            caller.finish();
        }
    }
}

