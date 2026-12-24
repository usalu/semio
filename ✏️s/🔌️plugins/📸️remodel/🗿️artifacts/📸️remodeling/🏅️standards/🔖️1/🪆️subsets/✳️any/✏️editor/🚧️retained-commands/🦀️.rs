//! 🚧️ Retained commands of the remodeling editor: the retained tool ids and publication contracts, the routes and the window-config command work with its job factory. See [`super`].

use super::*;

//#region 🔖️RemodelingPlayApp
//#region 🧵️RetainedCommands
/// 🧵️ Every `RemodelingCommand` row, in `app_commands!` declaration order. The framework demands set
/// EQUALITY between this list, the `Migrated` classification list in `🔖️Manifest` and the
/// `bounded_first_step_tool_proofs!` rows (`validate_tool_job_rows`: `expected = TOOL_JOB_IDS ∩ migrated`
/// must equal the proof set, else `interactive-job.catalog-incomplete`), so all three are kept in one
/// order and asserted equal by `retained_route_dispositions_are_exact_and_exhaustive`.
pub(super) const REMODELING_RETAINED_TOOL_IDS: &[&str] = &[
    "importFramePayload",
    "importVideoFramePayload",
    "importVideoDone",
    "importVideoBytesPayload",
    "addStream",
    "removeStream",
    "setStreamSync",
    "editCalibration",
    "calibrateCameras",
    "addGcp",
    "removeGcp",
    "placeGcpObservation",
    "setIngestParams",
    "setFeatureParams",
    "setMatchParams",
    "setSfmParams",
    "setDenseParams",
    "setMeshParams",
    "setMotionParams",
    "setGeoParams",
    "resetPlaceholderMesh",
    "clearSparse",
    "clearDense",
    "clearMeshResult",
    "clearTracks",
    "clearGeoProducts",
    "clearResult",
    "setCamera",
    "setLayerVisibility",
    "setFrameCursor",
    "setReportTable",
    "importFrames",
    "importVideo",
    "exportQcReport",
    "setActiveExample",
    "importAbort",
    "playFrames",
    "importModel",
    "importModelFile",
    "exportModel",
];

const REMODELING_RETAINED_PAYLOAD_SCHEMA: &str = "remodeling.scene.tool-command.v1";

/// 📦️ Largest encoded command one retained route admits: a reassembled import carries a whole photo or video as its
/// data URL, plus the command's framing.
pub(super) const REMODELING_RETAINED_RAW_BYTES: usize = semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES + 65_536;

pub(super) const REMODELING_RETAINED_WORK_ITEMS: usize = 4_096;

/// 🛣️ The publication lanes per route, read off each handler's own `Emit` in `🎮️commands/*/🦀️.rs`:
/// every ingestion, calibration, parameter and clear verb builds
/// `Emit::mutations(..)`/`Emit { artifact_mutations, .. }` over `RemodelingMutation`
/// (`Artifact`); the four streamed-import verbs (`importFramePayload`, `importVideoFramePayload`, `importVideoDone`,
/// `importAbort`) also write the importing window's tool state (`WindowTransient`); the four view verbs publish to their
/// exact concrete `WindowConfig` owner; the shell verbs build `Emit::effect(..)` only — `RequestFileOpen`,
/// `RequestMediaFrames`, `DownloadMediaExport` — and never touch a store (`HostOnly`). No remodeling
/// handler emits a draft, a presence or an app transient mutation.
const REMODELING_PUBLICATION_CONTRACTS: &[semio_plugin::ArtifactToolPublicationContract] = &[
    import_route("importFramePayload"),
    import_route("importVideoFramePayload"),
    import_route("importVideoDone"),
    artifact_route("importVideoBytesPayload"),
    artifact_route("addStream"),
    artifact_route("removeStream"),
    artifact_route("setStreamSync"),
    artifact_route("editCalibration"),
    artifact_route("calibrateCameras"),
    artifact_route("addGcp"),
    artifact_route("removeGcp"),
    artifact_route("placeGcpObservation"),
    artifact_route("setIngestParams"),
    artifact_route("setFeatureParams"),
    artifact_route("setMatchParams"),
    artifact_route("setSfmParams"),
    artifact_route("setDenseParams"),
    artifact_route("setMeshParams"),
    artifact_route("setMotionParams"),
    artifact_route("setGeoParams"),
    artifact_route("resetPlaceholderMesh"),
    artifact_route("clearSparse"),
    artifact_route("clearDense"),
    artifact_route("clearMeshResult"),
    artifact_route("clearTracks"),
    artifact_route("clearGeoProducts"),
    artifact_route("clearResult"),
    window_config_route("setCamera"),
    window_config_route("setLayerVisibility"),
    time_cursor_route("setFrameCursor"),
    time_cursor_route("playFrames"),
    window_config_route("setReportTable"),
    host_route("importFrames"),
    host_route("importVideo"),
    host_route("exportQcReport"),
    artifact_route("setActiveExample"),
    import_route("importAbort"),
    host_route("importModel"),
    artifact_route("importModelFile"),
    host_route("exportModel"),
];

/// 📥️ One import-lane publication row: the streamed document edit plus the importing window's tool state.
const fn import_route(tool_id: &'static str) -> semio_plugin::ArtifactToolPublicationContract {
    semio_plugin::ArtifactToolPublicationContract { tool_id, lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::WindowTransient] }
}

/// 📄️ One document-lane publication row.
const fn artifact_route(tool_id: &'static str) -> semio_plugin::ArtifactToolPublicationContract {
    semio_plugin::ArtifactToolPublicationContract { tool_id, lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] }
}

/// 👁️ One exact window-config publication row.
const fn window_config_route(tool_id: &'static str) -> semio_plugin::ArtifactToolPublicationContract {
    semio_plugin::ArtifactToolPublicationContract { tool_id, lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] }
}

/// 🕰️ One row of a route that moves the time cursor: the Frames window's cursor and the cursor every window reads.
const fn time_cursor_route(tool_id: &'static str) -> semio_plugin::ArtifactToolPublicationContract {
    semio_plugin::ArtifactToolPublicationContract { tool_id, lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig, semio_plugin::ArtifactToolPublicationLane::Transient] }
}

/// 🐚️ One shell-effect-only publication row.
const fn host_route(tool_id: &'static str) -> semio_plugin::ArtifactToolPublicationContract {
    semio_plugin::ArtifactToolPublicationContract { tool_id, lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] }
}

pub(super) fn remodeling_retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(REMODELING_RETAINED_RAW_BYTES, REMODELING_RETAINED_WORK_ITEMS, 1, 262_144, 7_500)
}

/// 📏️ One bounded first step per retained route, admitted only while the WHOLE addressable document
/// (streams and their frames, embedded assets, ground control points and their observations, calibrated
/// cameras) plus this edit fit inside `REMODELING_RETAINED_WORK_ITEMS`. `streams.len()` alone would
/// understate a document whose single stream carries a thousand frames, so the frames are counted too.
pub(super) fn remodeling_retained_extent(command: &RemodelingCommand, snapshot: &RemodelingSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    if !REMODELING_RETAINED_TOOL_IDS.contains(&command.command_id()) {
        return None;
    }
    let frames: usize = snapshot.streams.iter().map(|stream| stream.frames.len()).sum();
    let observations: usize = snapshot.gcps.iter().map(|gcp| gcp.observations.len()).sum();
    let items = snapshot.streams.len().checked_add(frames)?.checked_add(snapshot.assets.len())?.checked_add(snapshot.gcps.len())?.checked_add(observations)?.checked_add(snapshot.calibration.cameras.len())?.checked_add(1)?;
    (items <= REMODELING_RETAINED_WORK_ITEMS).then_some(1)
}

/// 📊️ The tables the Report window offers.
const REMODELING_REPORT_TABLES: [&str; 5] = ["frames", "cameras", "tracks", "gcps", "qcStages"];

pub(super) fn remodeling_window_config_mutation(
    command: &RemodelingCommand,
    snapshot: Option<&semio_plugin::WindowConfigSnapshot>,
    view: &semio_plugin::ViewModel,
) -> Result<Option<semio_plugin::WindowConfigMutation>, Fault> {
    match command {
        RemodelingCommand::SetCamera(payload) => {
            model::windows::model::config::addressed_camera(view, payload.camera.clone()).map(Some)
        }
        RemodelingCommand::SetLayerVisibility(payload) => {
            let mut config = model::windows::model::config::from_snapshot(snapshot);
            match payload.layer.as_str() {
                "mesh" => config.layers.mesh = payload.visible,
                "dense" => config.layers.dense = payload.visible,
                "sparse" => config.layers.sparse = payload.visible,
                "cameras" => config.layers.cameras = payload.visible,
                "gcps" => config.layers.gcps = payload.visible,
                "motion" => config.layers.motion = payload.visible,
                layer => return Err(Fault::new(FaultOrigin::App, FaultCode::new("remodeling.view.unknown-layer"), format!("no model layer \"{layer}\""))),
            }
            model::windows::model::config::addressed_layers(view, config.layers).map(Some)
        }
        RemodelingCommand::SetReportTable(payload) => {
            if !REMODELING_REPORT_TABLES.contains(&payload.table.as_str()) {
                return Err(Fault::new(FaultOrigin::App, FaultCode::new("remodeling.view.unknown-table"), format!("no report table \"{}\"", payload.table)));
            }
            let mut config = analyze::windows::report::config::from_snapshot(snapshot);
            config.report_table = payload.table.clone();
            analyze::windows::report::config::addressed(view, config).map(Some)
        }
        _ => Ok(None),
    }
}

/// 📤️ A command's emission with what the presentation context adds to it: the QC export says what it did and words its fault.
pub(super) fn remodeling_dispatch(
    command: &RemodelingCommand,
    doc: &ArtifactView<'_, RemodelingSnapshot>,
    cfg: &ConfigView<'_, NoConfig>,
    view: Option<&semio_plugin::ViewModel>,
) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    match command {
        RemodelingCommand::ImportModelFile(payload) => return import_model_file::handle_viewed(payload, doc, view),
        RemodelingCommand::ExportModel(payload) => return export_model::handle_viewed(payload, doc, view),
        RemodelingCommand::ExportQcReport(_) => {}
        _ => return command.dispatch(doc, cfg),
    }
    let mut emit = command.dispatch(doc, cfg).map_err(|fault| export_qc_report::localized_fault(fault, view))?;
    emit.effects.extend(export_qc_report::notice(doc, view));
    Ok(emit)
}

/// ⏱️ The request id of the playback timer.
const REMODELING_PLAYBACK_REQUEST: u64 = 1;

/// 🕰️ Moves the Frames window's cursor for a hand-picked frame, a press of play or pause, or a due playback
/// timer: the window's cursor, the time cursor and play state the windows read, and the next timer. A timer that no
/// longer counts changes nothing.
fn remodeling_time_cursor(
    command: &RemodelingCommand,
    scene: &RemodelingSnapshot,
    snapshot: Option<&semio_plugin::WindowConfigSnapshot>,
    view: &semio_plugin::ViewModel,
    current: &transient::RemodelingTransient,
) -> Result<(Emit<RemodelingMutation, NoConfigMutation>, Vec<transient::RemodelingTransientMutation>), Fault> {
    let mut emit = Emit::default();
    let mut config = capture::windows::frames::config::from_snapshot(snapshot);
    let mut next = current.clone();
    let (window_id, delay) = match command {
        RemodelingCommand::SetFrameCursor(payload) => {
            config.frame_cursor = capture::windows::frames::config::RemodelingFrameCursor { stream_id: payload.stream_id.clone(), frame_index: payload.frame_index };
            next.playing_window = None;
            (view.window_id.clone(), None)
        }
        RemodelingCommand::PlayFrames(payload) => {
            let window_id = payload.window_id.clone().or_else(|| view.window_id.clone());
            let state = capture::windows::frames::Playback { playing: window_id.is_some() && window_id == current.playing_window, generation: current.playback };
            let Some((cursor, state, delay)) = capture::windows::frames::playback(scene, &config.frame_cursor, state, payload.playback) else { return Ok((emit, Vec::new())) };
            config.frame_cursor = cursor;
            next.playback = state.generation;
            next.playing_window = window_id.clone().filter(|_| state.playing);
            (window_id, delay)
        }
        _ => return Ok((emit, Vec::new())),
    };
    let window_id = window_id.ok_or_else(|| Fault::from("remodeling-frames-window-required"))?;
    if !view.window_instances.iter().any(|window| window.id == window_id && window.window_kind_id == capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES) {
        return Err(Fault::from("remodeling-frames-window-kind-required"));
    }
    if let Some((stream, frame_index)) = capture::windows::frames::cursored_frame(scene, &config.frame_cursor) {
        next.stream_id = Some(stream.id.clone());
        next.frame_index = frame_index;
    }
    if let (Some(delay_ms), RemodelingCommand::PlayFrames(_)) = (delay, command) {
        let args = semio_framework_value::DslValue::object([
            ("windowId".to_string(), semio_framework_value::DslValue::String(window_id.clone())),
            ("windowKindId".to_string(), semio_framework_value::DslValue::String(capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES.to_string())),
            ("playback".to_string(), semio_framework_value::DslValue::uint(u64::from(next.playback))),
        ]);
        emit.effects.push(semio_plugin::Effect::DispatchAction { req: semio_plugin::RequestId(REMODELING_PLAYBACK_REQUEST), action: "playFrames".into(), args: Some(args), delay_ms });
    }
    emit.window_config_mutations.push(capture::windows::frames::config::addressed_window(&window_id, config));
    Ok((emit, vec![transient::RemodelingTransientMutation::Snapshot { transient: next }]))
}

pub(super) struct RemodelingWindowCommandWork { pub(super) tool_id: &'static str, completed: bool }

impl RemodelingWindowCommandWork {
    pub(super) fn new(tool_id: &'static str) -> Self { Self { tool_id, completed: false } }
}

impl ArtifactCommandWork<EditorApp<RemodelingPlayApp>> for RemodelingWindowCommandWork {
    fn tool_id(&self) -> &'static str { self.tool_id }
    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }
    fn extent(
        &self,
        command: &RemodelingCommand,
        snapshot: &RemodelingSnapshot,
        interaction: &protocol::InteractionState,
        _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<RemodelingPlayApp>>>,
    ) -> Option<usize> {
        (!self.completed && command.command_id() == self.tool_id).then(|| remodeling_retained_extent(command, snapshot, interaction)).flatten()
    }
    fn step(
        &mut self,
        input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, EditorApp<RemodelingPlayApp>>,
    _cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<EditorApp<RemodelingPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
        if self.completed || input.command.command_id() != self.tool_id {
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("remodeling.retained.route"), "the bounded Remodeling work rejects an undeclared or completed route"));
        }
        let window = input.context.and_then(|context| context.window_config.as_ref());
        let config_view = ConfigView { snapshot: input.config, window };
        let document = ArtifactView::with_operation(input.snapshot, input.history, input.operation.clone());
        let resting = transient::from_snapshot(input.context.and_then(|context| context.window_transient.as_ref()));
        if let Some(imported) = input.command.import_in_window(&document, &config_view, &resting, input.context.and_then(|context| context.view_state.as_deref())) {
            let (emit, next) = imported?;
            let window_transient = match next == resting {
                true => Vec::new(),
                false => vec![transient::addressed(input.context.and_then(|context| context.view_state.as_deref()).ok_or_else(import_video_frame_payload::import_window_required)?, next)?],
            };
            self.completed = true;
            return Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: EphemeralEmit { window_transient, ..Default::default() } });
        }
        if matches!(input.command, RemodelingCommand::SetFrameCursor(_) | RemodelingCommand::PlayFrames(_)) {
            let view = input.context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::from("remodeling-window-view-required"))?;
            let current = input.context.map(|context| context.transient.as_ref()).ok_or_else(|| Fault::from("remodeling-window-view-required"))?;
            let (emit, transient) = remodeling_time_cursor(input.command, input.snapshot, window, view, current)?;
            self.completed = true;
            return Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: EphemeralEmit { transient, ..Default::default() } });
        }
        let view = input.context.and_then(|context| context.view_state.as_deref());
        let mut emit = remodeling_dispatch(input.command, &document, &config_view, view)?;
        if matches!(input.command, RemodelingCommand::SetCamera(_) | RemodelingCommand::SetLayerVisibility(_) | RemodelingCommand::SetReportTable(_)) {
            let view = input.context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::from("remodeling-window-view-required"))?;
            if let Some(mutation) = remodeling_window_config_mutation(input.command, window, view)? { emit.window_config_mutations.push(mutation); }
        }
        self.completed = true;
        Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::Complete(emit))
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

/// 🏭️ The app-owned retained command job factory — `factory_type:` in the proof block below binds this
/// exact Rust type to `EditorApp<RemodelingPlayApp>`, which is what turns a bare (and therefore
/// `interactive-job.missing-owned-reducer`) proof into an exact-owner proof.
pub(super) struct RemodelingRetainedCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl RemodelingRetainedCommandJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: REMODELING_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for RemodelingRetainedCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<RemodelingPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<RemodelingPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        REMODELING_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        remodeling_retained_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: REMODELING_RETAINED_RAW_BYTES, checkpoint_resume: false);

}

impl semio_plugin::ArtifactOwnedToolJobFactory for RemodelingRetainedCommandJobFactory {
    type Owner = EditorApp<RemodelingPlayApp>;
    const TOOL_IDS: &'static [&'static str] = REMODELING_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = REMODELING_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = REMODELING_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️RetainedCommands
//#endregion 🔖️RemodelingPlayApp
