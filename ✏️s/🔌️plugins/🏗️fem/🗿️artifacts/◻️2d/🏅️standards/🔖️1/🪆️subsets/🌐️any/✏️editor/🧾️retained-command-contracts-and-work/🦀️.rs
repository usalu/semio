//! 🧾️ Retained command contracts and work: the retained tool ids, the publication contracts, the document item reducers and the retained command work. See [`super`].

use super::*;

//#region 🧵️RetainedCommands
/// 🧵️ Every `Fem2dCommand` row, without exception — fem2d declares no host-only verb, so the retained
/// route table and `create_fem2d_app`'s `Migrated` classification list are the same nineteen ids
/// (pinned by `retained_routes_cover_every_command_exactly_once`).
pub(super) const FEM2D_RETAINED_TOOL_IDS: &[&str] = &[
    "addNode",
    "addBar",
    "addBeam",
    "addMaterial",
    "addSection",
    "addSupport",
    "addNodalLoad",
    "addMemberUdl",
    "addAreaLoad",
    "addEdgeLoad",
    "addPointLoad",
    "addThermalLoad",
    "addPrescribedDisplacement",
    "addEdgeSupport",
    "addRegion",
    "addLoadCase",
    "addCombination",
    "setSelfWeight",
    "setAnalysisSettings",
    "removeSelection",
    "setActiveExample",
    "setCamera",
    "setResultDisplay",
    "canvasPointerDown",
    "canvasPointerMove",
    "canvasPointerUp",
    "patchNode",
    "patchElement",
    "patchMaterial",
    "patchSection",
    "patchSupport",
    "patchRegion",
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
    "setMeshSettings",
    "addMeshSize",
    "patchMeshSize",
    "removeMeshSize",
    "resetWindowSettings",
    "setSupportNodePair",
    "requestSupportNodePair",
    "requestEdgeLoad",
    "requestEntityLoad",
    "requestNodeSupport",
    "requestEdgeSupport",
    "commitCanvasBoundary",
    "exportMedia",
    "loadMediaRequest",
    "importMediaFile",
];

pub(super) const FEM2D_RETAINED_PAYLOAD_SCHEMA: &str = "fem.2d.tool-command.v1";

pub(super) const FEM2D_RETAINED_RAW_BYTES: usize = 65_536;

pub(super) const FEM2D_RETAINED_WORK_ITEMS: usize = 4_096;

/// 🧮️ The largest document a retained fem2d route will reduce over in one bounded first step — the
/// same number the artifact-lane store preparation admits, so a document too large for the reducer is
/// rejected before any authority is claimed rather than mid-publication.
pub(super) const FEM2D_MAXIMUM_DOCUMENT_ITEMS: usize = 4_096;

/// 🛣️ Structural commands publish artifact mutations; example loading emits a host effect.
/// Camera and result display publish only to the addressed window's configuration.
pub(super) const FEM2D_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: "addNode", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addBar", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addBeam", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addMaterial", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addSection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addSupport", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addNodalLoad", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addMemberUdl", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addAreaLoad", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addEdgeLoad", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addPointLoad", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addThermalLoad", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addPrescribedDisplacement", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addEdgeSupport", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addRegion", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addLoadCase", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addCombination", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setSelfWeight", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setAnalysisSettings", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "removeSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "setCamera", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setResultDisplay", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "canvasPointerDown", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "canvasPointerMove", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "canvasPointerUp", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "patchNode", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchElement", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchMaterial", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchSection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchSupport", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchRegion", lanes: &[ArtifactToolPublicationLane::Artifact] },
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
    ArtifactToolPublicationContract { tool_id: "setMeshSettings", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addMeshSize", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchMeshSize", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "removeMeshSize", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "resetWindowSettings", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setSupportNodePair", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "requestSupportNodePair", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "requestEdgeLoad", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "requestEntityLoad", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "requestNodeSupport", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "requestEdgeSupport", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "commitCanvasBoundary", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "exportMedia", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "loadMediaRequest", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "importMediaFile", lanes: &[ArtifactToolPublicationLane::HostOnly] },
];

pub(super) fn fem2d_retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(FEM2D_RETAINED_RAW_BYTES, FEM2D_RETAINED_WORK_ITEMS, 1, 262_144, 7_500)
}

/// 🎯️ The document and window config tools whose work is one bounded reducer pass over one entity or one window record: the typed `ToolExecutionShape::BoundedOneShot` declaration the host runs inline and publishes as a direct emission instead of a worker job.
pub(super) const FEM2D_ONE_SHOT_TOOL_IDS: &[&str] = &[
    "addNode",
    "addBar",
    "addBeam",
    "addMaterial",
    "addSection",
    "addSupport",
    "addNodalLoad",
    "addMemberUdl",
    "addAreaLoad",
    "addEdgeLoad",
    "addPointLoad",
    "addThermalLoad",
    "addPrescribedDisplacement",
    "addEdgeSupport",
    "addRegion",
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
    "patchRegion",
    "patchLoad",
    "patchLoadCase",
    "patchCombination",
    "setCamera",
    "setResultDisplay",
    "focusEntity",
    "setTransformGumballFlag",
    "setMeshSettings",
    "addMeshSize",
    "patchMeshSize",
    "removeMeshSize",
    "resetWindowSettings",
    "setSupportNodePair",
    "commitCanvasBoundary",
];

/// 📥️ The largest `importMediaFile` command: the file as a data url beside its name.
pub(super) const FEM2D_IMPORT_RAW_BYTES: usize = semio_s_artifact_fem_2d_io::files::IMPORT_FILE_BYTES + 4_096;
/// 📤️ The largest answer of a media tool: a whole exported file or an imported document.
const FEM2D_MEDIA_OUTPUT_BYTES: usize = 32 * 1024 * 1024;

/// 🎯️ The declared contract of one fem2d tool: the one-shot shape for the bounded document edits, the first-step worker shape for every other row.
pub(super) fn fem2d_tool_contract(tool_id: &str) -> ToolExecutionContract {
    if matches!(tool_id, "exportMedia" | "loadMediaRequest" | "importMediaFile") {
        let raw = if tool_id == "importMediaFile" { FEM2D_IMPORT_RAW_BYTES } else { FEM2D_RETAINED_RAW_BYTES };
        return ToolExecutionContract::bounded_first_step(raw, FEM2D_RETAINED_WORK_ITEMS, 1, FEM2D_MEDIA_OUTPUT_BYTES, 7_500);
    }
    if FEM2D_ONE_SHOT_TOOL_IDS.contains(&tool_id) {
        ToolExecutionContract::bounded_one_shot(FEM2D_RETAINED_RAW_BYTES, FEM2D_RETAINED_WORK_ITEMS, 1, 262_144, 7_500)
    } else {
        fem2d_retained_contract()
    }
}

/// 🧮️ Every fem2d route reduces in exactly one bounded step, admitted only while the live document
/// stays inside `FEM2D_MAXIMUM_DOCUMENT_ITEMS` — an oversized document faults as "exceeds semantic
/// work capacity" instead of silently blowing the step budget.
pub(super) fn fem2d_document_items(snapshot: &Fem2dSnapshot) -> Option<usize> {
    [snapshot.nodes.len(), snapshot.elements.len(), snapshot.regions.len(), snapshot.materials.len(), snapshot.sections.len(), snapshot.supports.len(), snapshot.load_cases.len(), snapshot.combinations.len()]
        .into_iter()
        .try_fold(1usize, |total, count| total.checked_add(count))
}

fn fem2d_interaction_selection_ids(interaction: &protocol::InteractionState) -> Vec<String> {
    interaction.selection.get(FEM2D_INTERACTION_DOMAIN).map(|selection| selection.ids.clone()).unwrap_or_default()
}

fn fem2d_retained_extent(command: &Fem2dCommand, snapshot: &Fem2dSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    if !FEM2D_RETAINED_TOOL_IDS.contains(&command.command_id()) {
        return None;
    }
    fem2d_document_items(snapshot).filter(|items| *items <= FEM2D_MAXIMUM_DOCUMENT_ITEMS).map(|_| 1)
}

#[expect(clippy::too_many_arguments, reason = "Implements the framework ArtifactCommandReducer callback signature.")]
fn fem2d_retained_reduce(
    command: &Fem2dCommand,
    snapshot: &Fem2dSnapshot,
    config: &NoConfig,
    history: &semio_plugin::HistoryView,
    interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    window: Option<&semio_plugin::WindowConfigSnapshot>,
    view: Option<&semio_plugin::ViewModel>,
    operation: &AppOperationContext,
) -> Result<Emit<Fem2dMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    if !FEM2D_RETAINED_TOOL_IDS.contains(&command.command_id()) {
        return Err(Fault::from("fem2d-command-retained-route-rejected"));
    }
    let doc = ArtifactView::with_operation(snapshot, history, operation.clone());
    let cfg = ConfigView { snapshot: config, window };
    match command {
        Fem2dCommand::ExportMedia(payload) => export_media::handle_in_view(payload, &doc, view),
        Fem2dCommand::ImportMediaFile(payload) => import_media_file::handle_in_view(payload, &doc, view),
        Fem2dCommand::SetCamera(payload) => set_camera::handle_window(payload, &cfg, view.ok_or_else(|| Fault::from("fem2d.camera.window-context-required"))?),
        Fem2dCommand::ResetWindowSettings(payload) => reset_window_settings::handle_window(payload, view),
        Fem2dCommand::SetResultDisplay(payload) => set_result_display::handle_window(&set_result_display::resolved(payload, &doc), &cfg, view.ok_or_else(|| Fault::from("fem2d.results.window-context-required"))?),
        Fem2dCommand::SetResultAnimation(payload) => set_result_animation::handle_window(payload, &doc, &cfg, view.ok_or_else(|| Fault::from("fem2d.results.window-context-required"))?),
        Fem2dCommand::ResultAnimationTick(payload) => result_animation_tick::handle_window(payload, &doc, &cfg, view.ok_or_else(|| Fault::from("fem2d.results.window-context-required"))?),
        Fem2dCommand::RemoveSelection(payload) => remove_selection::handle(&remove_selection::with_selection(payload, &fem2d_interaction_selection_ids(interaction)), &doc, &cfg),
        Fem2dCommand::CanvasPointerDown(payload) => canvas_pointer_down::handle_window(payload, &doc, &cfg, view.ok_or_else(|| Fault::from("fem2d.pointer.window-context-required"))?),
        Fem2dCommand::CanvasPointerMove(payload) => canvas_pointer_move::handle_window(payload, &doc, &cfg, view.ok_or_else(|| Fault::from("fem2d.pointer.window-context-required"))?),
        Fem2dCommand::CanvasPointerUp(payload) => canvas_pointer_up::handle_window(payload, &doc, &cfg, view.ok_or_else(|| Fault::from("fem2d.pointer.window-context-required"))?),
        Fem2dCommand::FocusEntity(payload) => focus_entity::handle_window(payload, &doc, &cfg, view.ok_or_else(|| Fault::from("fem2d.camera.window-context-required"))?),
        Fem2dCommand::SetTransformGumballFlag(payload) => set_transform_gumball_flag::handle_window(payload, &cfg, view.ok_or_else(|| Fault::from("fem2d.gumball-flag.window-context-required"))?),
        _ => command.dispatch(&doc, &cfg),
    }
}

/// 🎯️ The one reducer pass of a `BoundedOneShot` fem2d tool: the same extent gate and the same owned reducer the worker route runs, over the window config partition and view roster the dispatch captured.
pub(super) fn fem2d_one_shot_reduce(input: &semio_plugin::ArtifactBoundedOneShotInputs<'_, EditorApp<Fem2dPlayApp>>) -> Result<Emit<Fem2dMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    if fem2d_retained_extent(input.command, input.snapshot, input.interaction).is_none() {
        return Err(Fault::from("fem2d-command-payload-too-large"));
    }
    fem2d_retained_reduce(input.command, input.snapshot, input.config, input.history, input.interaction, input.hover, input.window_config, input.view, input.operation)
}

/// 🧵️ The one bounded work every fem2d route runs: the gumball verbs drive the gumball tool (committing a transaction
/// and publishing the window's next transient); the two playback commands publish the results window's TRANSIENT lane on
/// top of the config — the running clock the runtime captured from the command's own `window_id`
/// (`retained_window_transient_target`) — as `CompleteWithEphemeral`; every other route reduces once through
/// [`fem2d_retained_reduce`].
pub(super) struct Fem2dRetainedWork {
    pub(super) tool_id: &'static str,
    pub(super) consumed: bool,
}

impl semio_plugin::retained_command::ArtifactCommandWork<EditorApp<Fem2dPlayApp>> for Fem2dRetainedWork {
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(&self, command: &Fem2dCommand, snapshot: &Fem2dSnapshot, interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Fem2dPlayApp>>>) -> Option<usize> {
        fem2d_retained_extent(command, snapshot, interaction)
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(std::mem::size_of::<Self>())
    }

    fn step(&mut self, input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, EditorApp<Fem2dPlayApp>>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<EditorApp<Fem2dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        let original = (|| -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<EditorApp<Fem2dPlayApp>>, semio_framework_job::OriginalTurnFailure> {

        let original: Result<_, Fault> = (|| {
        use semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::gumball::Fem2dGumballMotion;
        if self.consumed {
            return Err(Fault::from("fem2d-retained-work-repeated"));
        }
        self.consumed = true;
        let semio_plugin::retained_command::ArtifactCommandInputs { snapshot_owner: _, snapshot_read: _, command, snapshot, config, history, interaction, hover, context, operation } = *input;
        let selected = fem2d_interaction_selection_ids(interaction);
        match command {
            Fem2dCommand::TranslateSelection(payload) => crate::editor::fem2d::commands::gumball::gumball_step("translateSelection", Fem2dGumballMotion::Translate { dx: payload.dx, dy: payload.dy }, &payload.ids, payload.phase.as_deref(), payload.reason.as_deref(), snapshot, &selected, context, operation),
            Fem2dCommand::RotateSelection(payload) => crate::editor::fem2d::commands::gumball::gumball_step("rotateSelection", Fem2dGumballMotion::Rotate { angle: payload.angle }, &payload.ids, payload.phase.as_deref(), payload.reason.as_deref(), snapshot, &selected, context, operation),
            Fem2dCommand::ScaleSelection(payload) => crate::editor::fem2d::commands::gumball::gumball_step("scaleSelection", Fem2dGumballMotion::Scale { sx: payload.sx, sy: payload.sy }, &payload.ids, payload.phase.as_deref(), payload.reason.as_deref(), snapshot, &selected, context, operation),
            Fem2dCommand::ResultAnimationTick(payload) => {
                let cfg = ConfigView { snapshot: config, window: context.and_then(|context| context.window_config.as_ref()) };
                let view = context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::from("fem2d.result-animation-tick.window-context-required"))?;
                let clock = results_window::transient::required_clock::<results_window::transient::Fem2dResultsWindowTransientOwner>(context.and_then(|context| context.window_transient.as_ref()), &payload.window_id)?;
                let step = result_animation_tick::result_animation_tick_step::<set_result_animation::Fem2dResultsPlayback>(payload, &cfg, view, clock)?;
                Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::CompleteWithEphemeral { emit: step.emit, ephemeral: semio_plugin::EphemeralEmit { presence: Vec::new(), transient: Vec::new(), window_transient: step.window_transient } })
            }
            Fem2dCommand::SetResultAnimation(payload) => {
                let cfg = ConfigView { snapshot: config, window: context.and_then(|context| context.window_config.as_ref()) };
                let view = context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::from("fem2d.result-animation.window-context-required"))?;
                let window_id = <set_result_animation::Fem2dResultsPlayback as set_result_animation::FemPlaybackTransport>::addressed_window_id(&cfg, view, payload.window_id.as_deref())?;
                let clock = results_window::transient::captured_clock::<results_window::transient::Fem2dResultsWindowTransientOwner>(context.and_then(|context| context.window_transient.as_ref()), &window_id);
                let step = set_result_animation::set_result_animation_step::<set_result_animation::Fem2dResultsPlayback>(payload, &cfg, view, clock)?;
                Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::CompleteWithEphemeral { emit: step.emit, ephemeral: semio_plugin::EphemeralEmit { presence: Vec::new(), transient: Vec::new(), window_transient: step.window_transient } })
            }
            _ => fem2d_retained_reduce(command, snapshot, config, history, interaction, hover, context.and_then(|context| context.window_config.as_ref()), context.and_then(|context| context.view_state.as_deref()), operation).map(semio_plugin::retained_command::ArtifactCommandWorkStep::Complete),
        }
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}
//#endregion 🧵️RetainedCommands
