//! 🧵️ Retained command factories of the layout play app: the retained tool ids and contract, the window work record, the retained command job factory with its owned tool job factory implementation and the retained and export proof catalogues. See [`super`].

use super::*;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::{blueprint::config::LayoutWindowSet, config_record::LayoutFraming, zoom};
#[path="🖼️page-drawing/🦀️.rs"]mod page_drawing;

//#region 🧵️RetainedCommands
/// 🧵️ Every shell-reachable verb is a bounded first-step tool (ticket 26/09/16/LAYOUT-PLUGIN-END-TO-END):
/// the framework refuses UI dispatch of any command not classified `Migrated`, so the six content verbs
/// that stayed `BatchOnlyPendingRewrite` (`addFrame`/`addPage`/`patchPage`/`patchFrame` and the pointer
/// down/move gestures) were dead in the running app. Exports keep their own resumable factory.
pub const LAYOUT_RETAINED_TOOL_IDS: &[&str] = &[
    "setActivePage", "focusPreflightIssue", "canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDragOver", "canvasDragLeave", "setCamera", "addFrame", "addPage", "patchPage", "patchFrame", "deleteSelection", "canvasDrop", "translateSelection", "rotateSelection", "scaleSelection", "patchDocument", "streamTranslateSelection", "streamRotateSelection", "streamScaleSelection", "abortTransform", "zoomToPage", "zoomToSelection", "setWindowOption", "setTransformHandle", "clearPageDrawing", "createPageDrawing", "importDocumentRequest", "exportJson",
];

const LAYOUT_RETAINED_PAYLOAD_SCHEMA: &str = "layout.layout.tool-command.v1";

/// 🧭 The canvas gestures, drops and transform streams: bound to a mounted Blueprint even when the payload names a different surface or no window is addressed.
pub(super) const CANVAS_VERBS: &[&str] = &["canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDragOver", "canvasDragLeave", "canvasDrop", "streamTranslateSelection", "streamRotateSelection", "streamScaleSelection", "abortTransform"];

/// ✍️ The authoring verbs: app-wide commands that change the document and are refused when addressed to a read-only Preview window.
pub(super) const AUTHORING_VERBS: &[&str] = &["addPage", "importFile", "importDocument", "importDocumentRequest", "addFrame", "patchPage", "patchFrame", "patchDocument", "deleteSelection", "translateSelection", "rotateSelection", "scaleSelection", "clearPageDrawing", "createPageDrawing"];

/// 🎯️ The verbs that act on a selection and are refused when addressed to a Preview window, which has none.
pub(super) const SELECTION_VERBS: &[&str] = &["zoomToSelection"];

/// 🪟️ The kind id of the window a dispatch is addressed to; `None` when it names no mounted window.
pub(super) fn addressed_window_kind(view: Option<&semio_plugin::ViewModel>) -> Option<&str> {
    let view = view?;
    let id = view.window_id.as_deref()?;
    view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str())
}

/// 🚦️ Whether the verb `command_id` addressed to a window of kind `window_kind` is refused: canvas verbs need a Blueprint, authoring and selection verbs refuse a Preview, an unaddressed dispatch of an authoring verb is an app-wide command and passes.
pub fn window_refuses(command_id: &str, window_kind: Option<&str>) -> bool {
    match window_kind {
        Some(LAYOUT_PLAY_WINDOW_BLUEPRINT) => false,
        Some(semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::LAYOUT_PLAY_WINDOW_PREVIEW) => CANVAS_VERBS.contains(&command_id) || AUTHORING_VERBS.contains(&command_id) || SELECTION_VERBS.contains(&command_id),
        _ => CANVAS_VERBS.contains(&command_id),
    }
}

/// 🚫️ The coded refusal of a verb whose addressed window does not admit it.
pub fn blueprint_required_fault() -> Fault {
    semio_s_artifact_layout_layout_editor_commands::faults::BLUEPRINT_REQUIRED.fault()
}

/// 🪟️ Dispatches `command` as the invoking window sent it: a page-less `addFrame` or `addPage` (palette, shortcut) is addressed to the page the invoking window shows, so the commands stay window-independent; without a window they keep their document defaults.
pub(super) fn dispatch_from_window(command: &LayoutCommand, doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    let shown = cfg.window.and_then(semio_s_artifact_layout_layout_editor_commands::canvas::window_active_page_id).filter(|id| doc.snapshot.pages.iter().any(|page| page.id == *id)).map(str::to_owned);
    let unnamed = |id: &Option<String>| id.as_deref().is_none_or(str::is_empty);
    match command {
        LayoutCommand::AddFrame(payload) if shown.is_some() && unnamed(&payload.page_id) => add_frame::handle(&add_frame::AddFrame { page_id: shown, ..payload.clone() }, doc, cfg),
        LayoutCommand::AddPage(payload) if shown.is_some() && unnamed(&payload.after_page_id) => add_page::handle(&add_page::AddPage { after_page_id: shown }, doc, cfg),
        _ => command.dispatch(doc, cfg),
    }
}

pub(super) const LAYOUT_RETAINED_RAW_BYTES: usize = 8_192;

pub(super) const LAYOUT_RETAINED_WORK_ITEMS: usize = 1;

pub(super) const LAYOUT_FILE_TOOL: &str = "importFile";

pub(super) const LAYOUT_DOCUMENT_FILE_TOOL: &str = "importDocument";

/// 📦️ A staged file command: the data URL of the largest admitted file beside its name and drop point.
pub(super) const LAYOUT_FILE_RAW_BYTES: usize = import_file::MAX_PAYLOAD_BYTES + 65_536;

fn layout_file_contract() -> ToolExecutionContract {
    ToolExecutionContract::resumable(LAYOUT_FILE_RAW_BYTES, 131_072, 16, 33_554_432, 2_000, 64, 1)
}

fn layout_retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::resumable(LAYOUT_RETAINED_RAW_BYTES, 131_072, 16, 33_554_432, 2_000, 64, 1)
}

pub(super) struct LayoutWindowWork {
    pub(super) tool_id: &'static str,
    pub(super) completed: bool,
    page_drawing:page_drawing::PageDrawingWork,
    document_bytes:Option<Vec<u8>>,
}

impl LayoutWindowWork {
    pub(super) fn new(tool_id: &'static str) -> Self { Self { tool_id, completed: false,page_drawing:page_drawing::PageDrawingWork::new(),document_bytes:None } }
}

impl LayoutWindowWork {
    /// 📂️ Opens a file in two visible steps, decoding then reading, each of which a cancellation stops before anything is published.
    fn document_import(&mut self,payload:&str,name:&str,input:&semio_plugin::retained_command::ArtifactCommandInputs<'_,EditorApp<LayoutPlayApp>>,cx:&mut StepContext<'_>)->Result<semio_plugin::retained_command::ArtifactCommandWorkStep<EditorApp<LayoutPlayApp>>,Fault>{
        use semio_plugin::retained_command::ArtifactCommandWorkStep;
        if self.completed||input.command.command_id()!=self.tool_id{return Err(Fault::from("layout-window-work-terminal"))}
        let window=input.context.and_then(|context|context.view_state.as_deref());
        if window_refuses(self.tool_id,addressed_window_kind(window)){self.completed=true;return Err(blueprint_required_fault())}
        let Some(bytes)=self.document_bytes.take()else{
            self.document_bytes=Some(import_document::payload_bytes(payload)?);
            return Ok(ArtifactCommandWorkStep::Pending{stage:"layout.import.decoded",preview:b""})
        };
        let doc=ArtifactView::with_operation(input.snapshot,input.history,input.operation.clone());
        let(mut emit,notices)=import_document::publication(name,&bytes,&doc,&mut |_,_|!cx.is_cancelled())?;
        emit.effects.extend(import_document::notice_effect(name,&notices,window));
        self.completed=true;
        Ok(ArtifactCommandWorkStep::Complete(emit))
    }
}

impl semio_plugin::retained_command::ArtifactCommandWork<EditorApp<LayoutPlayApp>> for LayoutWindowWork {
    fn receive_original_command(&mut self,command:&mut LayoutCommand,cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{self.page_drawing.receive(command,cx)}
    fn begin_close(&mut self){self.page_drawing.begin_close()}
    fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{self.page_drawing.close_step(cx)}
    fn next_close_copy_byte_demand(&self)->Result<usize,semio_framework_value::ValueError>{Ok(self.page_drawing.close_demand(0)?.copy_bytes)}
    fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,semio_framework_value::ValueError>{Ok(self.page_drawing.close_demand(body)?.capacity_bytes)}
    fn next_close_release_byte_demand(&self)->Result<usize,semio_framework_value::ValueError>{Ok(self.page_drawing.close_demand(0)?.release_bytes)}
    fn next_close_depth_demand(&self)->Result<usize,semio_framework_value::ValueError>{Ok(self.page_drawing.close_demand(0)?.depth)}
    fn terminal_is_empty(&self)->bool{self.page_drawing.owners.terminal_is_empty()}

    fn work_demands(&self, _input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, EditorApp<LayoutPlayApp>>, maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if self.page_drawing.active(){return self.page_drawing.demand(maximum_copy_bytes)}
        Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() })
    }
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        self.terminal_is_empty().then_some(size_of::<Self>())
    }
    fn tool_id(&self) -> &'static str { self.tool_id }

    fn extent(
        &self,
        command: &LayoutCommand,
        _snapshot: &LayoutSnapshot,
        _interaction: &protocol::InteractionState,
        context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<LayoutPlayApp>>>,
    ) -> Option<usize> {
        let _ = context;
        (!self.completed && command.command_id() == self.tool_id).then_some(1)
    }

    fn step(
        &mut self,
        input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, EditorApp<LayoutPlayApp>>,
    cx: &mut StepContext<'_>,
    ) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<EditorApp<LayoutPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        if self.page_drawing.active(){
            if let Some(emit)=self.page_drawing.step(input,cx)?{self.completed=true;return Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::Complete(emit))}
            return Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::Pending{stage:"layout.page.drawing.artboard",preview:b""});
        }
        let document=match input.command{
            LayoutCommand::ImportDocument(command)=>Some((&command.payload,&command.name)),
            LayoutCommand::ImportFile(command) if import_file::opens_document(&command.name,&command.payload)=>Some((&command.payload,&command.name)),
            _=>None,
        };
        if let Some((payload,name))=document{
            return self.document_import(payload,name,input,cx).map_err(semio_framework_job::OriginalTurnFailure::from)
        }
        let original: Result<_, Fault> = (|| {
        use semio_plugin::retained_command::ArtifactCommandWorkStep;
        if self.completed || input.command.command_id() != self.tool_id {
            return Err(Fault::from("layout-window-work-terminal"));
        }
        let window_config_snapshot = input.context.and_then(|context| context.window_config.as_ref());
        let window = input.context.and_then(|context| context.view_state.as_deref());
        if window_refuses(input.command.command_id(), addressed_window_kind(window)) {
            self.completed = true;
            return Err(blueprint_required_fault());
        }
        let addressed_window = || window.ok_or_else(|| semio_s_artifact_layout_layout_editor_commands::faults::WINDOW_REQUIRED.fault());
        let config = blueprint::config::from_snapshot(window_config_snapshot);
        let page_id = semio_s_artifact_layout_layout_editor_commands::canvas::window_page_id(window_config_snapshot);
        let framing_revision = window_config_snapshot.and_then(semio_s_artifact_layout_layout_editor_commands::canvas::window_framing_revision).unwrap_or_default();
        let mut transient = blueprint::transient::from_snapshot(input.context.and_then(|context| context.window_transient.as_ref()));
        let config_view = ConfigView { snapshot: input.config, window: window_config_snapshot };
        let doc = ArtifactView::with_operation(input.snapshot, input.history, input.operation.clone());
        let selected = input.interaction.selection.get(LAYOUT_INTERACTION_ELEMENTS).map(|selection| selection.ids.as_slice()).unwrap_or(&[]);
        let gumball_verb = match input.command {
            LayoutCommand::TranslateSelection(payload) => Some(gumball::command_verb(payload.verb())),
            LayoutCommand::RotateSelection(payload) => Some(gumball::command_verb(payload.verb())),
            LayoutCommand::ScaleSelection(payload) => Some(gumball::command_verb(payload.verb())),
            LayoutCommand::StreamTranslateSelection(payload) => Some(gumball::LayoutGumballVerb { phase: Some("stream"), ..payload.verb() }),
            LayoutCommand::StreamRotateSelection(payload) => Some(gumball::LayoutGumballVerb { phase: Some("stream"), ..payload.verb() }),
            LayoutCommand::StreamScaleSelection(payload) => Some(gumball::LayoutGumballVerb { phase: Some("stream"), ..payload.verb() }),
            LayoutCommand::AbortTransform(payload) => Some(gumball::LayoutGumballVerb { phase: Some("abort"), ..payload.verb() }),
            _ => None,
        };
        let mut transform_tool = None;
        let mut emit = match (input.command, gumball_verb) {
            (_, Some(verb)) => {
                let notice = window.map(|view| layout_labels(view).frames_locked.as_str());
                let dispatch = gumball::transform(verb, &doc, selected, transient.transform_tool.as_deref(), notice)?;
                transform_tool = dispatch.tool;
                dispatch.emit
            }
            (LayoutCommand::DeleteSelection(_), None) => delete_selection::apply_frame_ids(&doc, selected)?,
            (LayoutCommand::SetActivePage(_) | LayoutCommand::SetCamera(_) | LayoutCommand::SetWindowOption(_), None) => Emit::default(),
            _ => dispatch_from_window(input.command, &doc, &config_view)?,
        };
        let mut window_config = None;
        let mut window_transient = None;
        match input.command {
            LayoutCommand::SetActivePage(payload) => {
                zoom::validate_page(doc.snapshot, &payload.page_id)?;
                window_config = Some(blueprint::config::addressed_set(addressed_window()?, LayoutWindowSet { framing: Some(LayoutFraming::default()), ..LayoutWindowSet::page(payload.page_id.clone()) })?);
            }
            LayoutCommand::FocusPreflightIssue(payload) => {
                if let Some(view) = window { emit.window_config_mutations.extend(focus_preflight_issue::frame_in_blueprint_windows(payload, doc.snapshot, view, zoom::framing_revision(framing_revision, doc.operation_optional(), payload.object_id.as_deref().unwrap_or("focusPreflightIssue")))); }
            }
            LayoutCommand::SetCamera(payload) => {
                zoom::validate_camera(&payload.camera)?;
                window_config = Some(blueprint::config::addressed_set(addressed_window()?, LayoutWindowSet::camera(payload.camera.clone()))?);
            }
            LayoutCommand::ZoomToPage(_) => {
                let framing = zoom::zoom_to_page(doc.snapshot, page_id, zoom::framing_revision(framing_revision, doc.operation_optional(), zoom::ZOOM_TO_PAGE))?;
                window_config = Some(blueprint::config::addressed_set(addressed_window()?, LayoutWindowSet::framing(framing))?);
            }
            LayoutCommand::ZoomToSelection(_) => {
                let framing = zoom::zoom_to_selection(doc.snapshot, page_id, selected, zoom::framing_revision(framing_revision, doc.operation_optional(), zoom::ZOOM_TO_SELECTION))?;
                window_config = Some(blueprint::config::addressed_set(addressed_window()?, LayoutWindowSet::framing(framing))?);
            }
            LayoutCommand::SetWindowOption(payload) => {
                window_config = Some(blueprint::config::addressed_set(addressed_window()?, zoom::window_option_set(&payload.option, payload.enabled)?)?);
            }
            LayoutCommand::AddPage(_) | LayoutCommand::SetTransformHandle(_) | LayoutCommand::ClearPageDrawing(_) | LayoutCommand::CreatePageDrawing(_) => {}
            LayoutCommand::CanvasDragOver(payload) => {
                let view = addressed_window()?;
                if view.window_instances.iter().any(|window| view.window_id.as_deref() == Some(&window.id) && window.window_kind_id == LAYOUT_PLAY_WINDOW_BLUEPRINT) {
                    let camera = semio_framework_canvas::camera::Camera { x: config.camera.x, y: config.camera.y, zoom: config.camera.zoom.max(0.0001) };
                    let viewport = semio_framework_canvas::camera::Viewport { width: payload.width.max(1.0) as u32, height: payload.height.max(1.0) as u32, dpr: 1.0 };
                    let world = semio_framework_canvas::camera::screen_to_world(&camera, &viewport, semio_framework_canvas::Point::new(payload.x, payload.y));
                    transient.drop_preview = semio_s_artifact_layout_layout_model::LayoutDropPreviewState { kind: payload.kind.clone(), x: world.x, y: world.y };
                    window_transient = Some(blueprint::transient::addressed(view, transient)?);
                } else {
                    return Err(blueprint_required_fault());
                }
            }
            LayoutCommand::CanvasDragLeave(_) | LayoutCommand::CanvasDrop(_) => {
                let view = addressed_window()?;
                transient.drop_preview = semio_s_artifact_layout_layout_model::LayoutDropPreviewState::default();
                window_transient = Some(blueprint::transient::addressed(view, transient)?);
            }
            LayoutCommand::TranslateSelection(_) | LayoutCommand::RotateSelection(_) | LayoutCommand::ScaleSelection(_) | LayoutCommand::StreamTranslateSelection(_) | LayoutCommand::StreamRotateSelection(_) | LayoutCommand::StreamScaleSelection(_) | LayoutCommand::AbortTransform(_) => {
                if let Some(tool) = transform_tool {
                    transient.transform_tool = tool;
                    window_transient = Some(blueprint::transient::addressed(addressed_window()?, transient)?);
                }
            }
            LayoutCommand::AddFrame(_) | LayoutCommand::ImportFile(_) | LayoutCommand::ImportDocumentRequest(_) | LayoutCommand::ExportJson(_) | LayoutCommand::PatchPage(_) | LayoutCommand::PatchFrame(_) | LayoutCommand::PatchDocument(_) | LayoutCommand::DeleteSelection(_) | LayoutCommand::CanvasPointerDown(_) | LayoutCommand::CanvasPointerMove(_) | LayoutCommand::CanvasPointerUp(_) => {}
            _ => return Err(Fault::from("layout-window-work-route-rejected")),
        }
        if let Some(mutation) = window_config { emit.window_config_mutations.push(mutation); }
        self.completed = true;
        match window_transient {
            Some(mutation) => Ok(ArtifactCommandWorkStep::CompleteWithEphemeral {
                emit,
                ephemeral: semio_plugin::EphemeralEmit { presence: Vec::new(), transient: Vec::new(), window_transient: vec![mutation] },
            }),
            None => Ok(ArtifactCommandWorkStep::Complete(emit)),
        }
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

pub(super) struct LayoutRetainedCommandJobFactory {
    pub(super) keys: Vec<ToolFactoryKey>,
}

impl LayoutRetainedCommandJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: LAYOUT_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl semio_framework::ToolJobFactory for LayoutRetainedCommandJobFactory {
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<EditorApp<LayoutPlayApp>>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<EditorApp<LayoutPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        LAYOUT_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        layout_retained_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: LAYOUT_RETAINED_RAW_BYTES, checkpoint_resume: false);

}

impl semio_plugin::ArtifactOwnedToolJobFactory for LayoutRetainedCommandJobFactory {
    type Owner = EditorApp<LayoutPlayApp>;
    const TOOL_IDS: &'static [&'static str] = LAYOUT_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = semio_s_artifact_layout_layout_model::LAYOUT_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: "setActivePage", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "focusPreflightIssue", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "canvasPointerDown", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "canvasPointerMove", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "canvasPointerUp", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "canvasDragOver", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "canvasDragLeave", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "setCamera", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "addFrame", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "addPage", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "patchPage", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "patchFrame", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "deleteSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "canvasDrop", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "translateSelection", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "rotateSelection", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "scaleSelection", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "patchDocument", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "streamTranslateSelection", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "streamRotateSelection", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "streamScaleSelection", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "abortTransform", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "zoomToPage", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "zoomToSelection", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "setWindowOption", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "setTransformHandle", lanes: &[ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "clearPageDrawing", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "createPageDrawing", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Child] },
        ArtifactToolPublicationContract { tool_id: "importDocumentRequest", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "exportJson", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ];
}

pub(super) struct LayoutFileJobFactory {
    keys: [ToolFactoryKey; 2],
}

impl LayoutFileJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: [ToolFactoryKey::new(controller_id, LAYOUT_FILE_TOOL), ToolFactoryKey::new(controller_id, LAYOUT_DOCUMENT_FILE_TOOL)] }
    }
}

impl semio_framework::ToolJobFactory for LayoutFileJobFactory {
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<EditorApp<LayoutPlayApp>>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<EditorApp<LayoutPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        LAYOUT_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        layout_file_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: LAYOUT_FILE_RAW_BYTES, checkpoint_resume: false);
}

impl semio_plugin::ArtifactOwnedToolJobFactory for LayoutFileJobFactory {
    type Owner = EditorApp<LayoutPlayApp>;
    const TOOL_IDS: &'static [&'static str] = &[LAYOUT_FILE_TOOL, LAYOUT_DOCUMENT_FILE_TOOL];
    const DOCUMENT_SCHEMA: &'static str = semio_s_artifact_layout_layout_model::LAYOUT_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: LAYOUT_FILE_TOOL, lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Child] },
        ArtifactToolPublicationContract { tool_id: LAYOUT_DOCUMENT_FILE_TOOL, lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Child] },
    ];
}

//#region 🧾️ProofCatalogs
pub(super) struct LayoutFileProofs;

impl LayoutFileProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<LayoutPlayApp>,
        owner_file: "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.layout.layout@1/*#editor",
        artifact_schema: "layout.layout",
        factory: "LayoutFileJobFactory",
        factory_type: LayoutFileJobFactory,
        contract: layout_file_contract(),
        tools: ["importFile", "importDocument"]
    }
}
pub(super) struct LayoutRetainedProofs;

impl LayoutRetainedProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<LayoutPlayApp>,
        owner_file: "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.layout.layout@1/*#editor",
        artifact_schema: "layout.layout",
        factory: "LayoutRetainedCommandJobFactory",
        factory_type: LayoutRetainedCommandJobFactory,
        contract: layout_retained_contract(),
        tools: ["setActivePage", "focusPreflightIssue", "canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDragOver", "canvasDragLeave", "setCamera", "addFrame", "addPage", "patchPage", "patchFrame", "deleteSelection", "canvasDrop", "translateSelection", "rotateSelection", "scaleSelection", "patchDocument", "streamTranslateSelection", "streamRotateSelection", "streamScaleSelection", "abortTransform", "zoomToPage", "zoomToSelection", "setWindowOption", "setTransformHandle", "clearPageDrawing", "createPageDrawing", "importDocumentRequest", "exportJson"]
    }
}

pub(super) struct LayoutExportProofs;

impl LayoutExportProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<LayoutPlayApp>,
        owner_file: "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.layout.layout@1/*#editor",
        artifact_schema: "layout.layout",
        factory: "LayoutExportJobFactory",
        factory_type: LayoutExportJobFactory,
        contract: LayoutExportJobFactory::layout_export_contract(),
        tools: ["exportPng", "exportSvg", "exportPdf", "exportPackage", "exportStep", "exportIdml", "exportDxf", "exportDwg"]
    }
}
pub(super) fn layout_bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
    LayoutRetainedProofs::bounded_first_step_tool_proofs().into_iter()
        .chain(LayoutExportProofs::bounded_first_step_tool_proofs()).chain(LayoutFileProofs::bounded_first_step_tool_proofs()).collect()
}
//#endregion 🧾️ProofCatalogs
//#endregion 🧵️RetainedCommands

