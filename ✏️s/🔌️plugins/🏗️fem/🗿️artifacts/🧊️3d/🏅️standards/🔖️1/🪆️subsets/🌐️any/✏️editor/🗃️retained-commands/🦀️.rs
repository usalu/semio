//! 🗃️ Retained commands of the FEM 3D editor: the tool ids, the publication contracts, the command work and the retained command job factory. See [`super`].

use super::*;

//#region 🧵️RetainedCommands
/// 🧾️ Every fem3d tool id, in `Fem3dCommand` declaration order — a bijection with the enum's rows,
/// with `FEM3D_RETAINED_PUBLICATION_CONTRACTS`, and with the `.action_interactive_job(…, Migrated)` set
/// `create_fem3d_app` declares. `AppActionRegistry::tool_job_registration` enforces exactly that set
/// equality at construction time: a row missing here, or an action left `BatchOnlyPendingRewrite`,
/// faults the whole app with `interactive-job.catalog-incomplete` instead of silently going
/// dispatch-dead at the UI gate — which is what the pre-migration two-row list did to the other 16.
pub const FEM3D_RETAINED_TOOL_IDS: &[&str] = &[
    "addNode",
    "addBar",
    "addFrame",
    "addMaterial",
    "addSection",
    "addSupport",
    "addNodalLoad",
    "addMemberUdl",
    "addAreaLoad",
    "addSolid",
    "addLoadCase",
    "addCombination",
    "setSelfWeight",
    "setAnalysisSettings",
    "removeSelection",
    "setActiveExample",
    "setCamera",
    "setResultDisplay",
    "patchNode",
    "patchElement",
    "patchMaterial",
    "patchSection",
    "patchSupport",
    "patchSolid",
    "patchLoad",
    "patchLoadCase",
    "patchCombination",
    "setResultAnimation",
    "resultAnimationTick",
    "focusEntity",
    "translateSelection",
    "rotateSelection",
    "scaleSelection",
    "setTransformGumballFlag",
    "addFaceLoad",
    "addFaceSupport",
    "addPointLoad",
    "addThermalLoad",
    "addPrescribedDisplacement",
    "setMeshSettings",
    "addMeshSize",
    "patchMeshSize",
    "removeMeshSize",
    "resetWindowSettings",
    "requestFaceLoad",
    "requestNodalLoad",
    "requestMemberUdl",
    "requestPointLoad",
    "requestThermalLoad",
    "requestMemberThermalLoad",
    "requestPrescribedDisplacement",
    "requestNodeSupport",
    "requestAreaLoad",
    "requestFaceSupport",
    "worldPointerDown",
    "worldPointerCancel",
    "finishSolidRing",
    "finishDrawnSolid",
    "setSolidDraftPlane",
    "exportMedia",
    "loadMediaRequest",
    "importMediaFile",
];

const FEM3D_RETAINED_PAYLOAD_SCHEMA: &str = "fem.3d.tool-command.v1";

pub const FEM3D_RETAINED_RAW_BYTES: usize = 65_536;

pub const FEM3D_RETAINED_DECODED_ITEMS: usize = 4_096;

pub const FEM3D_RETAINED_OUTPUT_BYTES: usize = 262_144;

const FEM3D_RETAINED_STEP_MICROS: u32 = 7_500;

/// 🎒️ Semantic work ceiling for one retained fem3d command: the document's own id-keyed collections
/// (`removeSelection` walks every one of them), so a model beyond this size falls out of the retained
/// path with `fem3d-command-payload-too-large` rather than blocking the interactive step budget.
pub const FEM3D_RETAINED_WORK_ITEMS: usize = 4_096;

pub const FEM3D_WINDOW_COMMAND_VALUE_BYTES: usize = 512;

/// 🎒️ Real bound for one Artifact-lane edit: the largest single `Fem3dMutation` any of the 15 document
/// tools emits is `CreateSolid` (outline + holes polygons) — 64 KiB is a genuine ceiling for that
/// encoded op, not a rubber stamp.
pub const FEM3D_ARTIFACT_STORE_MAXIMUM_BYTES: usize = 65_536;

/// 🧾️ Document commands publish artifact mutations; example loading emits a host effect.
/// Camera and result display publish only to the addressed window's configuration. The gumball verbs
/// publish a committed transaction into the artifact and the dispatching window's open gesture into the
/// FEM gumball transient.
pub const FEM3D_RETAINED_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: "addNode", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addBar", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addFrame", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addMaterial", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addSection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addSupport", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addNodalLoad", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addMemberUdl", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addAreaLoad", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addSolid", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addLoadCase", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addCombination", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setSelfWeight", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setAnalysisSettings", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "removeSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "setCamera", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setResultDisplay", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "patchNode", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchElement", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchMaterial", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchSection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchSupport", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchSolid", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchLoad", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchLoadCase", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchCombination", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setResultAnimation", lanes: &[ArtifactToolPublicationLane::WindowConfig, ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "resultAnimationTick", lanes: &[ArtifactToolPublicationLane::WindowConfig, ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "focusEntity", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "translateSelection", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Transient] },
    ArtifactToolPublicationContract { tool_id: "rotateSelection", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Transient] },
    ArtifactToolPublicationContract { tool_id: "scaleSelection", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Transient] },
    ArtifactToolPublicationContract { tool_id: "setTransformGumballFlag", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "addFaceLoad", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addFaceSupport", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addPointLoad", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addThermalLoad", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addPrescribedDisplacement", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setMeshSettings", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addMeshSize", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchMeshSize", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "removeMeshSize", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "resetWindowSettings", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "requestFaceLoad", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "requestNodalLoad", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "requestMemberUdl", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "requestPointLoad", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "requestThermalLoad", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "requestMemberThermalLoad", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "requestPrescribedDisplacement", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "requestNodeSupport", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "requestAreaLoad", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "requestFaceSupport", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "worldPointerDown", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "worldPointerCancel", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "finishSolidRing", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "finishDrawnSolid", lanes: &[ArtifactToolPublicationLane::WindowTransient, ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "setSolidDraftPlane", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "exportMedia", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "loadMediaRequest", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "importMediaFile", lanes: &[ArtifactToolPublicationLane::HostOnly] },
];

/// 🎯️ The document and window config tools whose work is one bounded reducer pass over one entity or one window record: the typed `ToolExecutionShape::BoundedOneShot` declaration the host runs inline and publishes as a direct emission instead of a worker job.
pub const FEM3D_ONE_SHOT_TOOL_IDS: &[&str] = &[
    "addNode",
    "addBar",
    "addFrame",
    "addMaterial",
    "addSection",
    "addSupport",
    "addNodalLoad",
    "addMemberUdl",
    "addAreaLoad",
    "addSolid",
    "addLoadCase",
    "addCombination",
    "setSelfWeight",
    "setAnalysisSettings",
    "removeSelection",
    "patchNode",
    "patchElement",
    "patchMaterial",
    "patchSection",
    "patchSupport",
    "patchSolid",
    "patchLoad",
    "patchLoadCase",
    "patchCombination",
    "setCamera",
    "setResultDisplay",
    "focusEntity",
    "setTransformGumballFlag",
    "addFaceLoad",
    "addFaceSupport",
    "addPointLoad",
    "addThermalLoad",
    "addPrescribedDisplacement",
    "setMeshSettings",
    "addMeshSize",
    "patchMeshSize",
    "removeMeshSize",
    "resetWindowSettings",
];

/// 🧷️ The single source of truth for this app's tool execution contract — `bounded_first_step_tool_proofs!`
/// calls this same fn, so the declared proof row and the registered factory can never disagree (they did
/// before: the proof declared `bounded_first_step` while the factory returned `resumable`, which made
/// `validate_tool_job_rows`' `registration.contract == row.contract` check reject even `setCamera`).
pub fn fem3d_retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(FEM3D_RETAINED_RAW_BYTES, FEM3D_RETAINED_DECODED_ITEMS, 1, FEM3D_RETAINED_OUTPUT_BYTES, FEM3D_RETAINED_STEP_MICROS)
}

/// 📥️ The largest `importMediaFile` command: the file as a data url beside its name.
pub const FEM3D_IMPORT_RAW_BYTES: usize = semio_s_artifact_fem_3d_io::files::IMPORT_FILE_BYTES + 4_096;
/// 📤️ The largest answer of a media tool: a whole exported file or an imported document.
const FEM3D_MEDIA_OUTPUT_BYTES: usize = 32 * 1024 * 1024;

/// 🎯️ The declared contract of one fem3d tool: the one-shot shape for the bounded document edits, the first-step worker shape for every other row.
pub fn fem3d_tool_contract(tool_id: &str) -> ToolExecutionContract {
    if matches!(tool_id, "exportMedia" | "loadMediaRequest" | "importMediaFile") {
        let raw = if tool_id == "importMediaFile" { FEM3D_IMPORT_RAW_BYTES } else { FEM3D_RETAINED_RAW_BYTES };
        return ToolExecutionContract::bounded_first_step(raw, FEM3D_RETAINED_DECODED_ITEMS, 1, FEM3D_MEDIA_OUTPUT_BYTES, 7_500);
    }
    if FEM3D_ONE_SHOT_TOOL_IDS.contains(&tool_id) {
        ToolExecutionContract::bounded_one_shot(FEM3D_RETAINED_RAW_BYTES, FEM3D_RETAINED_DECODED_ITEMS, 1, FEM3D_RETAINED_OUTPUT_BYTES, FEM3D_RETAINED_STEP_MICROS)
    } else {
        fem3d_retained_contract()
    }
}

/// 📏️ Fixed orbit pose bytes or result-selection text carried by exact-window commands.
fn fem3d_retained_window_value_bytes(command: &Fem3dCommand) -> usize {
    match command {
        Fem3dCommand::SetCamera(payload) => size_of_val(&payload.camera),
        Fem3dCommand::SetResultDisplay(payload) => payload.mode.len().saturating_add(payload.source_id.as_ref().map_or(0, String::len)).saturating_add(payload.value.as_ref().map_or(0, String::len)),
        Fem3dCommand::SetResultAnimation(payload) => payload.value.as_ref().map_or(0, String::len).saturating_add(payload.loop_mode.as_ref().map_or(0, String::len)).saturating_add(payload.waveform.as_ref().map_or(0, String::len)),
        Fem3dCommand::SetTransformGumballFlag(payload) => payload.flag.len(),
        Fem3dCommand::ResultAnimationTick(payload) => payload.window_id.len(),
        _ => 0,
    }
}

/// 🕹️ The live framework-owned `fem3d` selection a transform or delete falls back to when its payload
/// names no ids of its own — the host's gumball and the delete keybinding both speak for "what is selected".
fn fem3d_interaction_selection_ids(interaction: &protocol::InteractionState) -> Vec<String> {
    interaction.selection.get(FEM3D_INTERACTION_DOMAIN).map(|selection| selection.ids.clone()).unwrap_or_default()
}

/// 🕹️ Routes the window-scoped and selection-scoped rows, and every other row to its own handler —
/// the ONE dispatch table `handle` and the retained reducer share, so the two paths cannot drift.
pub fn fem3d_route(command: &Fem3dCommand, doc: &ArtifactView<'_, Fem3dSnapshot>, cfg: &ConfigView<'_, NoConfig>, selection: impl FnOnce() -> Vec<String>, view: Option<&ViewModel>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    let window = |fault: &str| view.ok_or_else(|| Fault::from(format!("fem3d.{fault}.window-context-required")));
    match command {
        Fem3dCommand::ExportMedia(payload) => export_media::handle_in_view(payload, doc, view),
        Fem3dCommand::ImportMediaFile(payload) => import_media_file::handle_in_view(payload, doc, view),
        Fem3dCommand::SetCamera(payload) => set_camera::handle_window(payload, cfg, window("camera")?),
        Fem3dCommand::ResetWindowSettings(payload) => reset_window_settings::handle_window(payload, view),
        Fem3dCommand::SetResultDisplay(payload) => set_result_display::handle_window(&set_result_display::resolved(payload, doc), cfg, window("results")?),
        Fem3dCommand::SetResultAnimation(payload) => set_result_animation::handle_window(payload, doc, cfg, window("results")?),
        Fem3dCommand::ResultAnimationTick(payload) => result_animation_tick::handle_window(payload, doc, cfg, window("results")?),
        Fem3dCommand::FocusEntity(payload) => focus_entity::handle_window(payload, doc, cfg, window("focus-entity")?),
        Fem3dCommand::SetTransformGumballFlag(payload) => set_transform_gumball_flag::handle_window(payload, cfg, window("gumball-flag")?),
        Fem3dCommand::RemoveSelection(payload) if payload.ids.is_empty() => remove_selection::handle(&remove_selection::RemoveSelection { ids: selection() }, doc, cfg),
        Fem3dCommand::TranslateSelection(payload) if payload.ids.is_empty() => translate_selection::handle(&translate_selection::TranslateSelection { ids: selection(), ..payload.clone() }, doc, cfg),
        Fem3dCommand::RotateSelection(payload) if payload.ids.is_empty() => rotate_selection::handle(&rotate_selection::RotateSelection { ids: selection(), ..payload.clone() }, doc, cfg),
        Fem3dCommand::ScaleSelection(payload) if payload.ids.is_empty() => scale_selection::handle(&scale_selection::ScaleSelection { ids: selection(), ..payload.clone() }, doc, cfg),
        _ => command.dispatch(doc, cfg),
    }
}

/// ✏️ The drawing gesture a command carries; these reduce against the window draft instead of the document.
pub(crate) fn draft_edit(command: &Fem3dCommand) -> Option<draw_solid_command::Edit<'_>> {
    match command {
        Fem3dCommand::DrawSolidPoint(payload) => Some(draw_solid_command::Edit::Point(payload)),
        Fem3dCommand::CancelSolidDraft(payload) => Some(draw_solid_command::Edit::Cancel(payload)),
        Fem3dCommand::FinishSolidRing(payload) => Some(draw_solid_command::Edit::Ring(payload)),
        Fem3dCommand::FinishDrawnSolid(payload) => Some(draw_solid_command::Edit::Solid(payload)),
        Fem3dCommand::SetSolidDraftPlane(payload) => Some(draw_solid_command::Edit::Plane(payload)),
        _ => None,
    }
}

pub(super) fn fem3d_retained_extent(command: &Fem3dCommand, snapshot: &Fem3dSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    if !FEM3D_RETAINED_TOOL_IDS.contains(&command.command_id()) || fem3d_retained_window_value_bytes(command) > FEM3D_WINDOW_COMMAND_VALUE_BYTES {
        return None;
    }
    let collections = [snapshot.nodes.len(), snapshot.elements.len(), snapshot.materials.len(), snapshot.sections.len(), snapshot.solids.len(), snapshot.supports.len(), snapshot.load_cases.len(), snapshot.combinations.len()];
    let items = collections.into_iter().try_fold(1usize, |total, count| total.checked_add(count))?;
    (items <= FEM3D_RETAINED_WORK_ITEMS).then_some(1)
}

/// 🎯️ One reducer for every row: `Fem3dCommand::dispatch` already routes each row to its own
/// `🎮️commands/*` handler, so the retained job reuses the exact same owned reducers the batch path
/// used — no second, drifting copy of any command body.
#[expect(clippy::too_many_arguments, reason = "The retained command reducer implements the framework's eight-argument callback contract.")]
fn fem3d_retained_reduce(
    command: &Fem3dCommand,
    snapshot: &Fem3dSnapshot,
    config: &NoConfig,
    history: &semio_plugin::HistoryView,
    interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    window: Option<&semio_plugin::WindowConfigSnapshot>,
    view: Option<&ViewModel>,
    operation: &AppOperationContext,
) -> Result<Emit<Fem3dMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    let doc = ArtifactView::with_operation(snapshot, history, operation.clone());
    let cfg = ConfigView { snapshot: config, window };
    fem3d_route(command, &doc, &cfg, || fem3d_interaction_selection_ids(interaction), view)
}

/// 🎯️ The one reducer pass of a `BoundedOneShot` fem3d tool: the same extent gate and the same owned reducer the worker route runs, over the window config partition and view roster the dispatch captured.
pub(super) fn fem3d_one_shot_reduce(input: &semio_plugin::ArtifactBoundedOneShotInputs<'_, EditorApp<Fem3dPlayApp>>) -> Result<Emit<Fem3dMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    if fem3d_retained_extent(input.command, input.snapshot, input.interaction).is_none() {
        return Err(Fault::from("fem3d-command-payload-too-large"));
    }
    fem3d_retained_reduce(input.command, input.snapshot, input.config, input.history, input.interaction, input.hover, input.window_config, input.view, input.operation)
}

/// 🧵️ The one retained work every fem3d row runs: the shared reducer for every command; for the
/// two playback commands the results window's TRANSIENT lane on top — the running clock the
/// runtime captured from the command's own `window_id` (`retained_window_transient_target`) is
/// read here and the frame is published as `CompleteWithEphemeral`; and the gumball verbs drive the
/// gumball tool, committing a transaction and publishing the window's next FEM gumball transient.
pub(super) struct Fem3dCommandWork {
    pub(super) tool_id: &'static str,
    pub(super) consumed: bool,
}

impl Fem3dCommandWork {
    pub(super) fn new(tool_id: &'static str) -> Self {
        Self { tool_id, consumed: false }
    }
}

impl ArtifactCommandWork<EditorApp<Fem3dPlayApp>> for Fem3dCommandWork {
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(&self, command: &Fem3dCommand, snapshot: &Fem3dSnapshot, interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Fem3dPlayApp>>>) -> Option<usize> {
        fem3d_retained_extent(command, snapshot, interaction)
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(std::mem::size_of::<Self>())
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<Fem3dPlayApp>>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Fem3dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
        if self.consumed {
            return Err(Fault::from("retained-command-bounded-work-repeated"));
        }
        self.consumed = true;
        let ArtifactCommandInputs { snapshot_owner: _, snapshot_read: _, command, snapshot, config, history, interaction, hover, context, operation } = *input;
        let selected = || fem3d_interaction_selection_ids(interaction);
        if let Some(edit) = draft_edit(command) {
            let view = context.and_then(|context| context.view_state.as_deref());
            let reduction = draw_solid_command::reduce(edit, view, context.and_then(|context| context.window_transient.as_ref()))?;
            return Ok(ArtifactCommandWorkStep::CompleteWithEphemeral { emit: reduction.emit, ephemeral: EphemeralEmit { presence: Vec::new(), transient: Vec::new(), window_transient: reduction.transient } });
        }
        match command {
            Fem3dCommand::TranslateSelection(payload) => {
                return crate::editor::fem3d::commands::gumball::gumball_step("translateSelection", Fem3dGumballMotion::Translate { dx: payload.dx, dy: payload.dy, dz: payload.dz }, &payload.ids, payload.phase.as_deref(), payload.reason.as_deref(), snapshot, &selected(), context, operation);
            }
            Fem3dCommand::RotateSelection(payload) => {
                return crate::editor::fem3d::commands::gumball::gumball_step("rotateSelection", Fem3dGumballMotion::Rotate { axis: [payload.ax, payload.ay, payload.az], angle: payload.angle }, &payload.ids, payload.phase.as_deref(), payload.reason.as_deref(), snapshot, &selected(), context, operation);
            }
            Fem3dCommand::ScaleSelection(payload) => {
                return crate::editor::fem3d::commands::gumball::gumball_step("scaleSelection", Fem3dGumballMotion::Scale { sx: payload.sx, sy: payload.sy, sz: payload.sz }, &payload.ids, payload.phase.as_deref(), payload.reason.as_deref(), snapshot, &selected(), context, operation);
            }
            _ => {}
        }
        let playback = match command {
            Fem3dCommand::ResultAnimationTick(payload) => {
                let cfg = ConfigView { snapshot: config, window: context.and_then(|context| context.window_config.as_ref()) };
                let view = context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::from("fem3d.result-animation-tick.window-context-required"))?;
                let clock = semio_s_artifact_fem_2d_results_state::transient::required_clock::<window_results::transient::Fem3dResultsWindowTransientOwner>(context.and_then(|context| context.window_transient.as_ref()), &payload.window_id)?;
                Some(result_animation_tick::result_animation_tick_step::<set_result_animation::Fem3dResultsPlayback>(payload, &cfg, view, clock)?)
            }
            Fem3dCommand::SetResultAnimation(payload) => {
                let cfg = ConfigView { snapshot: config, window: context.and_then(|context| context.window_config.as_ref()) };
                let view = context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::from("fem3d.result-animation.window-context-required"))?;
                let window_id = <set_result_animation::Fem3dResultsPlayback as set_result_animation::FemPlaybackTransport>::addressed_window_id(&cfg, view, payload.window_id.as_deref())?;
                let clock = semio_s_artifact_fem_2d_results_state::transient::captured_clock::<window_results::transient::Fem3dResultsWindowTransientOwner>(context.and_then(|context| context.window_transient.as_ref()), &window_id);
                Some(set_result_animation::set_result_animation_step::<set_result_animation::Fem3dResultsPlayback>(payload, &cfg, view, clock)?)
            }
            _ => None,
        };
        match playback {
            Some(step) => Ok(ArtifactCommandWorkStep::CompleteWithEphemeral { emit: step.emit, ephemeral: EphemeralEmit { presence: Vec::new(), transient: Vec::new(), window_transient: step.window_transient } }),
            None => fem3d_retained_reduce(command, snapshot, config, history, interaction, hover, context.and_then(|context| context.window_config.as_ref()), context.and_then(|context| context.view_state.as_deref()), operation).map(ArtifactCommandWorkStep::Complete),
        }
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

pub struct Fem3dRetainedCommandJobFactory {
    pub(super) keys: Vec<ToolFactoryKey>,
}

impl Fem3dRetainedCommandJobFactory {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: FEM3D_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for Fem3dRetainedCommandJobFactory {
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<EditorApp<Fem3dPlayApp>>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<EditorApp<Fem3dPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        FEM3D_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        fem3d_retained_contract()
    }

    fn execution_contract_of(&self, key: &ToolFactoryKey) -> ToolExecutionContract {
        fem3d_tool_contract(&key.tool_id)
    }

    semio_plugin_retained_command::retained_command_factory_admission!(maximum_raw_bytes: FEM3D_IMPORT_RAW_BYTES, checkpoint_resume: true);

    
}

impl ArtifactOwnedToolJobFactory for Fem3dRetainedCommandJobFactory {
    type Owner = EditorApp<Fem3dPlayApp>;
    const TOOL_IDS: &'static [&'static str] = FEM3D_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FEM_3D_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = FEM3D_RETAINED_PUBLICATION_CONTRACTS;
}
//#endregion 🧵️RetainedCommands
