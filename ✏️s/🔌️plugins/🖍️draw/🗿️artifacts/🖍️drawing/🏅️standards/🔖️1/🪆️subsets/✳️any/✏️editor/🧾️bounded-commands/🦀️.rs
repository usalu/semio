//! 🧾️ Drawing bounded commands: the bounded, export, image and path tool ids, their publication contracts and the bounded command job factory.

use super::*;
use semio_s_artifact_draw_drawing_editor_store_preparation::DRAWING_BOUNDED_WORK_ITEMS;
pub use semio_s_artifact_draw_drawing_editor_io_commands::{DRAWING_BOUNDED_PAYLOAD_SCHEMA, DRAWING_EXPORT_PUBLICATION_CONTRACTS, DRAWING_EXPORT_TOOL_IDS, DRAWING_IMPORT_PUBLICATION_CONTRACTS, DRAWING_IMPORT_RAW_BYTES, DRAWING_IMPORT_TOOL_IDS};

//#region 🧵️BoundedCommands
/// 🧵️ Every non-gesture `DrawingCommand` row, each reducing in one bounded first step through
/// [`DrawingBoundedCommandJobFactory`]. Together with [`DRAWING_GESTURE_TOOL_IDS`] this covers the
/// command enum exactly (pinned by `retained_route_dispositions_are_exact_and_exhaustive`): an id
/// missing from both lists is unreachable from the client, because `validate_tool_job_rows` demands
/// one proof row per `Migrated` generated id and `validate_ui_dispatch_classification` rejects
/// anything that is not `Migrated`.
pub const DRAWING_ADD_LAYER_TOOL_IDS:&[&str]=&["addLayer"];
pub const DRAWING_BOUNDED_TOOL_IDS: &[&str] = &[
    "deleteSelection",
    "nudgeSelectionLeft",
    "nudgeSelectionLeftFast",
    "nudgeSelectionRight",
    "nudgeSelectionRightFast",
    "nudgeSelectionUp",
    "nudgeSelectionUpFast",
    "nudgeSelectionDown",
    "nudgeSelectionDownFast",
    "gestureNext",
    "gesturePrevious",
    "replaceDocument",
    "commitDocument",
    "loadDocumentJson",
    "setActiveExample",
    "setSelectedOpacity",
    "engagementSubmit",
    "dropLayerKind",
    "moveLayer",
    "dropOnLayerTree",
    "deleteLayer",
    "duplicateLayer",
    "toggleLayerVisible",
    "toggleLayerLocked",
    "newDrawing",
    "newDrawingAnswer",
    "combineBoolean",
    "patchLayer",
    "patchLayers",
    "setCamera",
    "setCameraZoom",
    "engagementInput",
    "canvasViewport",
    "editFill",
    "editStrokePaint",
    "editPath",
    "copyStyle",
    "pasteStyle",
    "setSnapObjects",
    "setSnapGrid",
    "zoomIn",
    "zoomOut",
    "zoomActual",
    "fitArtboard",
    "fitDrawing",
    "fitSelection",
    "setGridVisible",
    "setRulersVisible",
    "setGridSpacing",
    "setToolOption",
    "setKeepToolActive",
    "editText",
    "textEditInput",
    "textEditCommit",
    "textEditCancel",
];

pub(super) const DRAWING_CLIPBOARD_RESERVED_IDS: &[&str] = &["copy","cut","paste"];

pub const DRAWING_IMAGE_RAW_BYTES:usize=89_481_584;

pub const DRAWING_IMAGE_TOOL_IDS: &[&str] = &["importImage"];

pub const DRAWING_IMAGE_PUBLICATION_CONTRACTS: &[semio_plugin::ArtifactToolPublicationContract] = &[
    semio_plugin::ArtifactToolPublicationContract { tool_id: "importImage", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Interaction] },
];

pub use semio_s_artifact_draw_drawing_editor_region_jobs::{DRAWING_REGION_PUBLICATION_CONTRACTS, DRAWING_REGION_TOOL_IDS};

const DRAWING_BOUNDED_RAW_BYTES: usize = 65_536;

/// 🛣️ One publication lane row per bounded route, read off each handler's real `Emit` construction
/// (`🎮️commands/*/🦀️.rs`). Example switches also clear local selection, layer routes emit
/// `DrawingMutation`s, and view routes emit exact Canvas window mutations.
const DRAWING_BOUNDED_PUBLICATION_CONTRACTS: &[semio_plugin::ArtifactToolPublicationContract] = &[
    semio_plugin::ArtifactToolPublicationContract { tool_id: "deleteSelection", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "nudgeSelectionLeft", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "nudgeSelectionLeftFast", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "nudgeSelectionRight", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "nudgeSelectionRightFast", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "nudgeSelectionUp", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "nudgeSelectionUpFast", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "nudgeSelectionDown", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "nudgeSelectionDownFast", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "gestureNext", lanes: &[semio_plugin::ArtifactToolPublicationLane::Interaction] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "gesturePrevious", lanes: &[semio_plugin::ArtifactToolPublicationLane::Interaction] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "replaceDocument", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "commitDocument", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "loadDocumentJson", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[semio_plugin::ArtifactToolPublicationLane::Interaction] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "setSelectedOpacity", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "engagementSubmit", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "newDrawing", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "newDrawingAnswer", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "dropLayerKind", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "moveLayer", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "dropOnLayerTree", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "deleteLayer", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "duplicateLayer", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "toggleLayerVisible", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "toggleLayerLocked", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "editFill", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "editStrokePaint", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "editPath", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "copyStyle", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowTransient] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "pasteStyle", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "combineBoolean", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "patchLayer", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "patchLayers", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "setCamera", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "setCameraZoom", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "engagementInput", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowTransient] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "canvasViewport", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowTransient] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "setSnapObjects", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "setSnapGrid", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "zoomIn", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "zoomOut", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "zoomActual", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "fitArtboard", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "fitDrawing", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "fitSelection", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "setGridVisible", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "setRulersVisible", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "setGridSpacing", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "editText", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowTransient] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "textEditInput", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowTransient] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "textEditCommit", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::WindowTransient] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "textEditCancel", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowTransient] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "setToolOption", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] },
    semio_plugin::ArtifactToolPublicationContract { tool_id: "setKeepToolActive", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] },
];

fn drawing_bounded_contract() -> semio_framework::ToolExecutionContract {
    semio_framework::ToolExecutionContract::bounded_first_step(DRAWING_BOUNDED_RAW_BYTES, DRAWING_BOUNDED_WORK_ITEMS, 1, 262_144, 7_500)
}

/// 📏️ One work item per bounded dispatch, admitted only while the live document still fits the
/// declared envelope — a gesture id or an oversized document answers `None`, which fails the route
/// closed instead of publishing an unbounded step.
fn drawing_bounded_extent(command: &DrawingCommand, snapshot: &DrawingSnapshot, _interaction: &::protocol::InteractionState) -> Option<usize> {
    if !DRAWING_BOUNDED_TOOL_IDS.contains(&command.command_id()) && !DRAWING_ADD_LAYER_TOOL_IDS.contains(&command.command_id()) {
        return None;
    }
    let items = [snapshot.layers.len(), snapshot.assets.len()].into_iter().try_fold(1usize, |total, count| total.checked_add(count))?;
    (items <= DRAWING_BOUNDED_WORK_ITEMS).then_some(1)
}

pub struct DrawingWindowCommandWork {
    pub(super) tool_id: &'static str,
    pub(super) completed: bool,
    pub(super) picker_custody: bool,
}

impl DrawingWindowCommandWork {
    pub(super) fn new(tool_id: &'static str, picker_custody:bool) -> Self { Self { tool_id, completed: false, picker_custody } }
}

impl DrawingWindowCommandWork {
    fn picker_step(&mut self,input:&semio_plugin::retained_command::ArtifactCommandInputs<'_,semio_plugin::EditorApp<DrawingPlayApp>>,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_plugin::retained_command::ArtifactCommandWorkStep<semio_plugin::EditorApp<DrawingPlayApp>>,semio_framework_job::OriginalTurnFailure>{
        use semio_plugin::original_media::{OriginalMediaLoan,RawMediaIntent,ORIGINAL_MEDIA_COMMAND_KIND,RAW_MEDIA_BYTES,issue::issue_args};
        use semio_plugin::retained_command::ArtifactCommandWorkStep;
        use semio_framework_value::{RetainedCloneProgress,ValueError};
        if !matches!(input.command,DrawingCommand::AddLayer(payload) if payload.kind=="image") || self.tool_id!="addLayer" || input.operation.operation_id!=cx.operation().0 || input.operation.generation!=cx.generation().0 {return Err(ValueError::invariant("drawing picker changed its mounted image operation").into())}
        let grant=cx.retained_grant();
        if cx.should_yield()||cx.is_cancelled()||cx.fuel_remaining()<RawMediaIntent::ISSUE_WORK+2||grant.maximum_items<3||grant.maximum_copy_bytes<8192||grant.maximum_capacity_bytes<8192||grant.maximum_depth<2{return Ok(ArtifactCommandWorkStep::Pending{stage:"drawing-image-picker",preview:b""})}
        let loan=OriginalMediaLoan{operation_id:input.operation.operation_id,generation:input.operation.generation,instance_id:input.operation.app_instance_id,document_id:&input.operation.parent_document_id,base_revision:&input.operation.canonical_base_revision};
        let mut intent=None;
        if !RawMediaIntent::issue(loan,[0;8],ORIGINAL_MEDIA_COMMAND_KIND,RAW_MEDIA_BYTES,&mut intent,cx)? {return Ok(ArtifactCommandWorkStep::Pending{stage:"drawing-image-picker",preview:b""})}
        let Some(args)=issue_args(intent.as_ref().expect("funded picker intent"),cx)? else{return Ok(ArtifactCommandWorkStep::Pending{stage:"drawing-image-picker",preview:b""})};
        let effect=semio_plugin::Effect::RequestFileOpen{req:semio_plugin::RequestId(input.operation.operation_id),accept:"image/png,image/jpeg,.png,.jpg,.jpeg".into(),read_as:None,import_action:"importImage".into(),multiple:false,args:Some(args),max_file_bytes:Some(RAW_MEDIA_BYTES as u32)};
        let emit=Emit::effect(effect);
        let (strings,copy)=match &emit.effects[0]{semio_plugin::Effect::RequestFileOpen{accept,import_action,..}=>(accept.capacity()+import_action.capacity(),accept.len()+import_action.len()),_=>unreachable!()};
        cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<semio_plugin::Effect>()+copy,retained_capacity_bytes:emit.effects.capacity()*size_of::<semio_plugin::Effect>()+strings,..Default::default()})?;cx.consume_fuel(1);
        self.completed=true;Ok(ArtifactCommandWorkStep::Complete(emit))
    }
}

fn held_nudge_ends(command:&DrawingCommand)->bool {
    match command {
        DrawingCommand::NudgeSelectionLeft(payload)=>matches!(payload.hold.as_deref(),Some("commit"|"cancel")),
        DrawingCommand::NudgeSelectionLeftFast(payload)=>matches!(payload.hold.as_deref(),Some("commit"|"cancel")),
        DrawingCommand::NudgeSelectionRight(payload)=>matches!(payload.hold.as_deref(),Some("commit"|"cancel")),
        DrawingCommand::NudgeSelectionRightFast(payload)=>matches!(payload.hold.as_deref(),Some("commit"|"cancel")),
        DrawingCommand::NudgeSelectionUp(payload)=>matches!(payload.hold.as_deref(),Some("commit"|"cancel")),
        DrawingCommand::NudgeSelectionUpFast(payload)=>matches!(payload.hold.as_deref(),Some("commit"|"cancel")),
        DrawingCommand::NudgeSelectionDown(payload)=>matches!(payload.hold.as_deref(),Some("commit"|"cancel")),
        DrawingCommand::NudgeSelectionDownFast(payload)=>matches!(payload.hold.as_deref(),Some("commit"|"cancel")),
        _=>false,
    }
}

impl semio_plugin::retained_command::ArtifactCommandWork<semio_plugin::EditorApp<DrawingPlayApp>> for DrawingWindowCommandWork {
    fn terminal_frame_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(size_of::<Self>())}
    fn tool_id(&self) -> &'static str { self.tool_id }

    fn work_demands(&self, _input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, semio_plugin::EditorApp<DrawingPlayApp>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(if self.picker_custody { semio_framework_value::RetirementDemand { copy_bytes:8192,capacity_bytes:8192,depth:2,..Default::default() } } else { semio_framework_value::RetirementDemand { depth:1,..Default::default() } })
    }

    fn extent(
        &self,
        command: &DrawingCommand,
        snapshot: &DrawingSnapshot,
        interaction: &protocol::InteractionState,
        context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<semio_plugin::EditorApp<DrawingPlayApp>>>,
    ) -> Option<usize> {
        if self.completed || command.command_id() != self.tool_id || drawing_bounded_extent(command, snapshot, interaction) != Some(1) { return None; }
        match command {
            DrawingCommand::CanvasViewport(_) => DrawingGestureWindows::canvas_window_id(context?.view_state.as_deref()?).map(|_| 1),
            DrawingCommand::SetCamera(_) | DrawingCommand::SetCameraZoom(_) | DrawingCommand::SetSnapObjects(_) | DrawingCommand::SetSnapGrid(_) | DrawingCommand::ZoomIn(_) | DrawingCommand::ZoomOut(_) | DrawingCommand::ZoomActual(_) | DrawingCommand::FitArtboard(_) | DrawingCommand::FitDrawing(_) | DrawingCommand::FitSelection(_) | DrawingCommand::SetGridVisible(_) | DrawingCommand::SetRulersVisible(_) | DrawingCommand::SetGridSpacing(_) | DrawingCommand::SetToolOption(_) | DrawingCommand::SetKeepToolActive(_) | DrawingCommand::EngagementInput(_) | DrawingCommand::EditText(_) | DrawingCommand::TextEditInput(_) | DrawingCommand::TextEditCommit(_) | DrawingCommand::TextEditCancel(_) => context?.view_state.as_deref().map(|_| 1),
            _ => Some(1),
        }
    }

    fn step(
        &mut self,
        input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, semio_plugin::EditorApp<DrawingPlayApp>>,
    cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<semio_plugin::EditorApp<DrawingPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        if self.picker_custody { return self.picker_step(input,cx); }
        let original: Result<_, Fault> = (|| {
        use semio_plugin::retained_command::ArtifactCommandWorkStep;
        if self.completed || input.command.command_id() != self.tool_id { return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-window-work-terminal")); }
        if let DrawingCommand::CanvasViewport(payload) = input.command {
            let view = input.context.and_then(|context| context.view_state.as_deref())
                .filter(|view| DrawingGestureWindows::canvas_window_id(view).is_some())
                .ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-canvas-window-required"))?;
            let measurement = payload.measurement()?;
            let snapshot = input.context.and_then(|context| context.window_transient.as_ref());
            let mut transient = canvas_window::transient::from_snapshot(snapshot);
            let result = if payload.sequence <= transient.viewport_sequence {
                ArtifactCommandWorkStep::Complete(Emit { ui_scope: semio_framework::kernel::UiDirtyScope::None, ..Default::default() })
            } else {
                transient.viewport_measurement = measurement;
                transient.viewport_sequence = payload.sequence;
                let mutation = canvas_window::transient::addressed(view, transient)?;
                ArtifactCommandWorkStep::CompleteWithEphemeral {
                    emit: Emit::default(),
                    ephemeral: semio_plugin::EphemeralEmit { window_transient: vec![mutation], ..Default::default() },
                }
            };
            self.completed = true;
            return Ok(result);
        }
        let doc = ArtifactView::with_operation(input.snapshot, input.history, input.operation.clone());
        let cfg = ConfigView { snapshot: input.config, window: input.context.and_then(|context| context.window_config.as_ref()) };
        let active_utility = input.context.and_then(|context| context.view_state.as_deref()).map_or(DRAWING_DEFAULT_UTILITY, drawing_active_utility);
        let mut session = DrawingSession::new(active_utility, &input.operation.authoring_seed);
        session.window_id = input.context.and_then(|context| context.view_state.as_deref()).and_then(DrawingGestureWindows::canvas_window_id).map(str::to_string);
        session.identity_cancel=Some(cx.cancel_token());
        if let Some(view) = input.context.and_then(|context| context.view_state.as_deref()) { session.labels = semio_plugin::resolve_labels::<semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels>(view); }
        session.interaction.ids = input.interaction.selection.get(DRAWING_INTERACTION_DOMAIN).map(|selection| selection.ids.clone()).unwrap_or_default();
        session.interaction.points = input.interaction.selection.get(DRAWING_POINT_DOMAIN).map(|selection| selection.ids.clone()).unwrap_or_default();
        session.interaction.options = input.interaction.selection.get(semio_s_artifact_draw_drawing_editor_interaction::DRAWING_OPTION_DOMAIN).map(|selection| selection.ids.clone()).unwrap_or_default();
        session.window_config = canvas_window::config::from_snapshot(input.context.and_then(|context| context.window_config.as_ref()));
        session.window_transient = canvas_window::transient::from_snapshot(input.context.and_then(|context| context.window_transient.as_ref()));
        let held_press = input.command.command_id().starts_with("nudgeSelection");
        let held_entry = held_press.then(||semio_s_artifact_draw_drawing_editor_tool::held_nudge(input.operation.app_instance_id, session.window_id.as_deref(), &input.snapshot.id.to_string_owner())).flatten();
        let held_turn=held_entry.as_ref().map(|(_,turn)|*turn);
        session.held_nudge=held_entry.map(|(held,_)|held);
        let held_end=held_nudge_ends(input.command);
        let editing_key = input.command.command_id() == "deleteSelection" || input.command.command_id().starts_with("nudgeSelection");
        let keys_taken = editing_key && (!session.window_transient.text_edit.is_empty() || semio_s_artifact_draw_drawing_editor_tool::draft_is_open(input.operation.app_instance_id, session.window_id.as_deref(), &input.snapshot.id.to_string_owner(), active_utility));
        let mut emit = Emit::default();
        let mut transient = None;
        match input.command {
            _ if keys_taken => {if held_end {session.drop_held_nudge();}}
            DrawingCommand::SetCamera(payload) => {
                payload.camera.validate().map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
                let view = input.context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-canvas-window-required"))?;
                let mut config = session.window_config;
                config.viewport = payload.camera;
                config.framed = true;
                emit.window_config_mutations.push(canvas_window::config::addressed(view, config)?);
            }
            DrawingCommand::SetCameraZoom(payload) => {
                let view = input.context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-canvas-window-required"))?;
                let mut config = session.window_config;
                config.viewport.zoom = payload.value;
                config.framed = true;
                config.viewport.validate().map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
                emit.window_config_mutations.push(canvas_window::config::addressed(view, config)?);
            }
            DrawingCommand::SetSnapObjects(payload) => {
                let view = input.context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-canvas-window-required"))?;
                let mut config = session.window_config;
                config.snap_to_objects = payload.pressed.unwrap_or(!config.snap_to_objects);
                emit.window_config_mutations.push(canvas_window::config::addressed(view, config)?);
            }
            DrawingCommand::SetSnapGrid(payload) => {
                let view = input.context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-canvas-window-required"))?;
                let mut config = session.window_config;
                config.snap_to_grid = payload.pressed.unwrap_or(!config.snap_to_grid);
                emit.window_config_mutations.push(canvas_window::config::addressed(view, config)?);
            }
            DrawingCommand::SetKeepToolActive(payload) => {
                let view = input.context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-canvas-window-required"))?;
                let mut config = session.window_config;
                config.keep_tool_active = payload.pressed.unwrap_or(!config.keep_tool_active);
                emit.window_config_mutations.push(canvas_window::config::addressed(view, config)?);
            }
            DrawingCommand::SetToolOption(payload) => {
                let view = input.context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-canvas-window-required"))?;
                let config = session.window_config;
                let config = match payload.pressed { Some(on) => config.with_tool_switch(&payload.option, on), None => config.with_tool_option(&payload.option, payload.value) }.ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-tool-option-invalid"))?;
                emit.window_config_mutations.push(canvas_window::config::addressed(view, config)?);
            }
            DrawingCommand::ZoomIn(_) | DrawingCommand::ZoomOut(_) | DrawingCommand::ZoomActual(_) | DrawingCommand::FitArtboard(_) | DrawingCommand::FitDrawing(_) | DrawingCommand::FitSelection(_) | DrawingCommand::SetGridVisible(_) | DrawingCommand::SetRulersVisible(_) | DrawingCommand::SetGridSpacing(_) => {
                let view = input.context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-canvas-window-required"))?;
                let (pressed, value) = match input.command {
                    DrawingCommand::SetGridVisible(payload) => (payload.pressed, None),
                    DrawingCommand::SetRulersVisible(payload) => (payload.pressed, None),
                    DrawingCommand::SetGridSpacing(payload) => (None, Some(payload.value)),
                    _ => (None, None),
                };
                let has_selection = !session.interaction.ids.is_empty();
                let mut config = session.window_config;
                if semio_s_artifact_draw_drawing_editor_commands::view_window::apply(&mut config, input.command.command_id(), pressed, value, has_selection)? {
                    emit.window_config_mutations.push(canvas_window::config::addressed(view, config)?);
                }
            }
            DrawingCommand::EngagementInput(payload) => {
                let view = input.context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-canvas-window-required"))?;
                session.window_transient.engagement_input = payload.value.clone();
                transient = Some(canvas_window::transient::addressed(view, session.window_transient)?);
            }
            DrawingCommand::CopyStyle(_) | DrawingCommand::EditText(_) | DrawingCommand::TextEditInput(_) | DrawingCommand::TextEditCommit(_) | DrawingCommand::TextEditCancel(_) => {
                let view = input.context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "drawing-canvas-window-required"))?;
                emit = input.command.dispatch(&doc, &cfg, &mut session)?;
                transient = Some(canvas_window::transient::addressed(view, session.window_transient)?);
            }
            _ => match input.command.dispatch(&doc, &cfg, &mut session) {
                Ok(result)=>emit=result,
                Err(fault)=>{
                    if held_end {if let Some(turn)=held_turn {semio_s_artifact_draw_drawing_editor_tool::clear_held_nudge_if_turn(input.operation.app_instance_id,session.window_id.as_deref(),&input.snapshot.id.to_string_owner(),turn);}}
                    return Err(fault);
                }
            },
        }
        if held_press {
            if held_end && session.held_nudge.is_none() {
                if let Some(turn)=held_turn {semio_s_artifact_draw_drawing_editor_tool::clear_held_nudge_if_turn(input.operation.app_instance_id,session.window_id.as_deref(),&input.snapshot.id.to_string_owner(),turn);}
            } else {semio_s_artifact_draw_drawing_editor_tool::keep_held_nudge(input.operation.app_instance_id,session.window_id.as_deref(),&input.snapshot.id.to_string_owner(),session.held_nudge.take());}
        }
        semio_s_artifact_draw_drawing_mutations::admit_growth(input.snapshot, &emit.artifact_mutations)?;
        cx.consume_fuel(session.identity_checkpoints.min(cx.fuel_remaining()));
        session.identity_cancel=None;
        self.completed = true;
        Ok(match transient {
            Some(mutation) => ArtifactCommandWorkStep::CompleteWithEphemeral {
                emit,
                ephemeral: semio_plugin::EphemeralEmit { window_transient: vec![mutation], ..Default::default() },
            },
            None => ArtifactCommandWorkStep::Complete(emit),
        })
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

pub const DRAWING_ADD_LAYER_CONTRACT:semio_framework::ToolExecutionContract=semio_framework::ToolExecutionContract::bounded_first_step(DRAWING_BOUNDED_RAW_BYTES,DRAWING_BOUNDED_WORK_ITEMS,1030,262_144,7_500);
pub struct DrawingAddLayerCommandJobFactory{keys:Vec<semio_framework::ToolFactoryKey>}
impl DrawingAddLayerCommandJobFactory{pub(super) fn new(controller_id:&str)->Self{Self{keys:DRAWING_ADD_LAYER_TOOL_IDS.iter().map(|tool|semio_framework::ToolFactoryKey::new(controller_id,*tool)).collect()}}}
impl semio_framework::ToolJobFactory for DrawingAddLayerCommandJobFactory{
 type Payload=semio_plugin::retained_command::ArtifactRetainedCommandPayload<semio_plugin::EditorApp<DrawingPlayApp>>;
 type Job=semio_plugin::retained_command::ArtifactRetainedCommandJob<semio_plugin::EditorApp<DrawingPlayApp>>;
 fn keys(&self)->&[semio_framework::ToolFactoryKey]{&self.keys}
 fn payload_schema_id(&self)->&str{DRAWING_BOUNDED_PAYLOAD_SCHEMA}
 fn classification(&self)->semio_framework::InteractiveJobClassification{semio_framework::InteractiveJobClassification::Migrated}
 fn execution_contract(&self)->semio_framework::ToolExecutionContract{DRAWING_ADD_LAYER_CONTRACT}
 semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes:DRAWING_BOUNDED_RAW_BYTES,checkpoint_resume:false);
}
impl semio_plugin::ArtifactOwnedToolJobFactory for DrawingAddLayerCommandJobFactory{
 type Owner=semio_plugin::EditorApp<DrawingPlayApp>;
 const TOOL_IDS:&'static [&'static str]=DRAWING_ADD_LAYER_TOOL_IDS;
 const DOCUMENT_SCHEMA:&'static str=DRAWING_DOCUMENT_SCHEMA;
 const PUBLICATION_CONTRACTS:&'static [semio_plugin::ArtifactToolPublicationContract]=&[semio_plugin::ArtifactToolPublicationContract{tool_id:"addLayer",lanes:&[semio_plugin::ArtifactToolPublicationLane::Artifact]}];
}

pub struct DrawingBoundedCommandJobFactory {
    pub(super) keys: Vec<semio_framework::ToolFactoryKey>,
}

impl DrawingBoundedCommandJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: DRAWING_BOUNDED_TOOL_IDS.iter().map(|tool| semio_framework::ToolFactoryKey::new(controller_id, *tool)).collect() }
    }
}

impl semio_framework::ToolJobFactory for DrawingBoundedCommandJobFactory {
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<semio_plugin::EditorApp<DrawingPlayApp>>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<semio_plugin::EditorApp<DrawingPlayApp>>;

    fn keys(&self) -> &[semio_framework::ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        DRAWING_BOUNDED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> semio_framework::InteractiveJobClassification {
        semio_framework::InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> semio_framework::ToolExecutionContract {
        drawing_bounded_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: DRAWING_BOUNDED_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for DrawingBoundedCommandJobFactory {
    type Owner = semio_plugin::EditorApp<DrawingPlayApp>;
    const TOOL_IDS: &'static [&'static str] = DRAWING_BOUNDED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = DRAWING_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = DRAWING_BOUNDED_PUBLICATION_CONTRACTS;
}

/// 🏗️ The bounded half of `DrawingPlayApp::build_tool_job` — one `BoundedArtifactCommandWork` per
/// non-gesture route, refused outright when the id, the typed command and the live extent disagree.
pub(super) fn drawing_bounded_tool_job(request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<semio_plugin::EditorApp<DrawingPlayApp>>>, output: &mut Option<semio_plugin::ErasedToolJob>, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
    let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
    if original.command.command_id() != original.tool_id || drawing_bounded_extent(&original.command, &original.snapshot, &original.interaction_state) != Some(1) {
        return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "bounded Drawing command does not match its exact registered tool or exceeds its declared extent").into());
    }
    let tool_id = original.command.command_id();
    semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, DrawingCommand::command_id, DRAWING_BOUNDED_RAW_BYTES, DRAWING_BOUNDED_WORK_ITEMS, false, |input| DrawingWindowCommandWork::new(tool_id,input.picker_custody))
}
//#endregion 🧵️BoundedCommands

