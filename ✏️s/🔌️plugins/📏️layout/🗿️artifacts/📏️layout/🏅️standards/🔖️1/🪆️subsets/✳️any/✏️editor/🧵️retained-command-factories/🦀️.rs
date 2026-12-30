//! 🧵️ Retained command factories of the layout play app: the retained tool ids and contract, the window work record, the retained command job factory with its owned tool job factory implementation and the retained and export proof catalogues. See [`super`].

use super::*;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::{blueprint::config::LayoutWindowSet, config_record::LayoutFraming, zoom};
use semio_s_artifact_layout_layout_editor_commands::canvas::gesture;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::tools::draw;
use semio_s_artifact_layout_layout_engine::text_edit::TextEditSession;
use semio_s_artifact_layout_layout_editor_commands::text_edit;
use semio_s_artifact_layout_layout_editor_commands::find_text;
use semio_s_artifact_layout_layout_engine::frame_holding::{FrameHolding, FrameHoldingWork};
use semio_s_artifact_layout_layout_editor_commands::presence;
use semio_s_artifact_layout_layout_editor_commands::{group_selection as grouping, selection_scope};
#[path="🖼️page-drawing/🦀️.rs"]mod page_drawing;

//#region 🧵️RetainedCommands
/// 🧵️ Every shell-reachable verb is a bounded first-step tool (ticket 26/09/16/LAYOUT-PLUGIN-END-TO-END):
/// the framework refuses UI dispatch of any command not classified `Migrated`, so the six content verbs
/// that stayed `BatchOnlyPendingRewrite` (`addFrame`/`addPage`/`patchPage`/`patchFrame` and the pointer
/// down/move gestures) were dead in the running app. Exports keep their own resumable factory.
pub const LAYOUT_RETAINED_TOOL_IDS: &[&str] = &[
    "setActivePage", "focusPreflightIssue", "canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDragOver", "canvasDragLeave", "setCamera", "addFrame", "addPage", "patchPage", "patchFrame", "deleteSelection", "canvasDrop", "translateSelection", "rotateSelection", "scaleSelection", "patchDocument", "streamTranslateSelection", "streamRotateSelection", "streamScaleSelection", "abortTransform", "zoomToPage", "zoomToSelection", "setWindowOption", "setTransformHandle", "clearPageDrawing", "createPageDrawing", "nudgeSelection", "duplicateSelection", "alignSelection", "distributeSelection", "orderSelection", "flagSelection", "arrangePage", "zoomIn", "zoomOut", "zoomActual", "selectNextFrame", "selectPreviousFrame", "pickImportFile", "canvasDoubleClick", "editText", "textEditInput", "textEditCommit", "textEditCancel", "styleTextSelection", "importDocumentRequest", "toggleBold", "toggleItalic", "setPageFormat", "setPageOrientation", "findNext", "findPrevious", "replaceText", "replaceAllText", "setFind", "groupSelection", "ungroupSelection", "leaveGroup", "renamePageGroup", "insertPageNumber", "insertPageCount",
];

const LAYOUT_RETAINED_PAYLOAD_SCHEMA: &str = "layout.layout.tool-command.v1";

/// 🧭 The canvas gestures, drops and transform streams: bound to a mounted Blueprint even when the payload names a different surface or no window is addressed.
pub(super) const CANVAS_VERBS: &[&str] = &["canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDragOver", "canvasDragLeave", "canvasDrop", "streamTranslateSelection", "streamRotateSelection", "streamScaleSelection", "abortTransform", "canvasDoubleClick", "textEditInput", "textEditCommit", "textEditCancel"];

/// ✍️ The authoring verbs: app-wide commands that change the document and are refused when addressed to a read-only Preview window.
pub(super) const AUTHORING_VERBS: &[&str] = &["addPage", "importFile", "pickImportFile", "addFrame", "patchPage", "patchFrame", "patchDocument", "deleteSelection", "translateSelection", "rotateSelection", "scaleSelection", "clearPageDrawing", "createPageDrawing", "nudgeSelection", "duplicateSelection", "alignSelection", "distributeSelection", "orderSelection", "flagSelection", "arrangePage", "groupSelection", "ungroupSelection", "renamePageGroup", "textEditInput", "styleTextSelection", "toggleBold", "toggleItalic", "importDocument", "importDocumentRequest", "setPageFormat", "setPageOrientation", "replaceText", "replaceAllText", "insertPageNumber", "insertPageCount"];

/// 🎯️ The verbs that act on a selection and are refused when addressed to a Preview window, which has none.
pub(super) const SELECTION_VERBS: &[&str] = &["zoomToSelection", "selectNextFrame", "selectPreviousFrame", "editText", "findNext", "findPrevious", "leaveGroup"];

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
        LayoutCommand::ArrangePage(payload) if shown.is_some() => arrange_page::handle(&on_shown_page(payload, shown.as_deref().unwrap_or_default()), doc, cfg),
        LayoutCommand::SetPageFormat(payload) if shown.is_some() && unnamed(&payload.page_id) => set_page_format::handle(&set_page_format::SetPageFormat { page_id: shown, ..payload.clone() }, doc, cfg),
        LayoutCommand::SetPageOrientation(payload) if shown.is_some() && unnamed(&payload.page_id) => set_page_orientation::handle(&set_page_orientation::SetPageOrientation { page_id: shown, ..payload.clone() }, doc, cfg),
        _ => command.dispatch(doc, cfg),
    }
}

/// 🖐️ Runs a canvas pointer command through the window's pointer gesture; `None` leaves the command to its app-wide handler
/// (a hover at rest, or a press on another surface).
fn pointer_step(command: &LayoutCommand, doc: &ArtifactView<'_, LayoutSnapshot>, config: &blueprint::config::LayoutWindowConfig, page_id: &str, selected: &[String], resizable: bool, tool: &str, transient: &blueprint::transient::LayoutWindowTransient) -> Result<Option<gesture::GestureStep>, Fault> {
    if tool == semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::pan::UTILITY_ID {
        return Ok(matches!(command, LayoutCommand::CanvasPointerDown(_) | LayoutCommand::CanvasPointerMove(_) | LayoutCommand::CanvasPointerUp(_)).then(gesture::GestureStep::default));
    }
    let open = transient.pointer.as_deref();
    let (phase, sample) = match command {
        LayoutCommand::CanvasPointerDown(payload) => match payload.sample(config) {
            Some(sample) => (gesture::PointerPhase::Press, sample),
            None => return Ok(None),
        },
        LayoutCommand::CanvasPointerMove(payload) => match (open, payload.sample(config)) {
            (Some(_), Some(sample)) => (gesture::PointerPhase::Drag, sample),
            _ => return Ok(None),
        },
        LayoutCommand::CanvasPointerUp(payload) => (if payload.cancelled { gesture::PointerPhase::Cancel } else { gesture::PointerPhase::Release }, payload.sample(config)),
        _ => return Ok(None),
    };
    let Some(page) = semio_s_artifact_layout_layout_editor_commands::canvas::page_or_first(doc.snapshot, page_id) else { return Ok(None) };
    let operation = doc.operation_optional();
    let revision = operation.map(|operation| operation.canonical_base_revision.iter().map(|byte| format!("{byte:02x}")).collect::<String>()).unwrap_or_default();
    let serial = operation.map(|operation| format!("{}/{}", operation.authoring_seed, operation.operation_id)).unwrap_or_default();
    let kind = draw::kind_of(tool);
    if kind.is_some() && phase == gesture::PointerPhase::Cancel && open.is_none() {
        let effect = semio_framework::kernel::Effect::SetActiveTool { tool_id: semio_s_artifact_layout_layout_editor_commands::modes::edit::tools::select::TOOL_ID.into() };
        return Ok(Some(gesture::GestureStep { effects: vec![effect], ..Default::default() }));
    }
    let ids = match kind {
        Some(kind) => {
            if phase == gesture::PointerPhase::Press {
                if kind == "image" && doc.snapshot.links.is_empty() {
                    return Err(semio_s_artifact_layout_layout_editor_commands::faults::LINK_REQUIRED.fault());
                }
                if !page.layers.is_empty() && page.layers.iter().all(|layer| layer.locked) {
                    return Err(semio_s_artifact_layout_layout_editor_commands::faults::LAYER_LOCKED.fault());
                }
            }
            let operation = doc.operation()?;
            Some((kind, operation.entity_id("frame", "draw-frame")?, operation.entity_id("story", "draw-frame")?))
        }
        None => None,
    };
    let draw = ids.as_ref().map(|(kind, frame_id, story_id)| gesture::FrameDraw { kind, frame_id, story_id });
    let context = gesture::GestureContext { document: doc.snapshot, page, config, selected, serial: &serial, revision: &revision, resizable, draw };
    Ok(Some(gesture::with_cache(|cache| gesture::step(&context, phase, sample, open, cache))))
}

/// 🧺️ The arrangements that need only the document, the selection and the shown page, on both dispatch routes; `None` for every other command.
pub(super) fn arrangement(command: &LayoutCommand, document: &LayoutSnapshot, selected: &[String], page_id: &str, view: Option<&semio_plugin::ViewModel>) -> Option<Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault>> {
    let arranged = match command {
        LayoutCommand::LeaveGroup(_) => return Some(Ok(grouping::leave(document, selected))),
        LayoutCommand::RenamePageGroup(payload) => return Some(grouping::rename(payload, document)),
        LayoutCommand::UngroupSelection(payload) => grouping::ungroup(document, grouping::targeted(&payload.ids, selected)),
        LayoutCommand::NudgeSelection(payload) => nudge_selection::apply(payload, document, selected),
        LayoutCommand::AlignSelection(payload) => align_selection::align(payload, document, selected),
        LayoutCommand::DistributeSelection(payload) => align_selection::distribute(payload, document, selected),
        LayoutCommand::OrderSelection(payload) => order_selection::apply(payload, document, selected),
        LayoutCommand::FlagSelection(payload) => flag_selection::apply(payload, document, selected, page_id),
        LayoutCommand::SelectNextFrame(_) => select_frame::step(document, selected, page_id, true),
        LayoutCommand::SelectPreviousFrame(_) => select_frame::step(document, selected, page_id, false),
        _ => return None,
    };
    Some(arranged.map(|arranged| arranged.emit(view.map(|view| layout_labels(view).frames_skipped.as_str()))))
}

/// 📄️ The page operation on the named page, else the one the window shows.
fn on_shown_page(payload: &arrange_page::ArrangePage, page_id: &str) -> arrange_page::ArrangePage {
    let page_id = payload.page_id.clone().filter(|id| !id.is_empty()).unwrap_or_else(|| page_id.to_string());
    arrange_page::ArrangePage { page_id: Some(page_id), ..payload.clone() }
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
    located:Option<Option<FrameHolding>>,
}

impl LayoutWindowWork {
    pub(super) fn new(tool_id: &'static str) -> Self { Self { tool_id, completed: false,page_drawing:page_drawing::PageDrawingWork::new(),document_bytes:None,located:None } }
}

/// 🔎️ The search a command runs, `None` for every other command.
fn search_request(command: &LayoutCommand) -> Option<find_text::FindRequest<'_>> {
    match command {
        LayoutCommand::FindNext(payload) => Some(payload.request()),
        LayoutCommand::FindPrevious(payload) => Some(payload.request()),
        LayoutCommand::ReplaceText(payload) => Some(payload.request()),
        LayoutCommand::ReplaceAllText(payload) => Some(payload.request()),
        LayoutCommand::SetFind(payload) => payload.request(),
        _ => None,
    }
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
        let probe = search_request(input.command).and_then(|request| find_text::run(request, input.snapshot, input.config.find_state().as_ref(), semio_plugin::Locale::En).ok()?.probe);
        let unlocated = probe.filter(|_| self.located.is_none());
        if let (Some((story_id, byte)), Some(owners)) = (unlocated, self.page_drawing.owners.original_mut()) {
            let Some(found) = owners.holding.get_or_insert_with(|| FrameHoldingWork::new(&story_id, byte)).advance(input.snapshot, cx)? else {
                return Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::Pending{stage:"layout.find.locate",preview:b""});
            };
            self.located = Some(found);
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
        let tool = window.map(super::layout_play_app::canvas_mode).unwrap_or_default();
        let resizable = tool.is_empty() || tool == semio_s_artifact_layout_layout_editor_commands::modes::edit::tools::select::TOOL_ID;
        let pointer = pointer_step(input.command, &doc, &config, page_id, selected, resizable, tool, &transient)?;
        let mut transform_tool = None;
        let mut duplicate_run = None;
        let mut focus = None;
        let mut ghosts = Vec::new();
        let shown = doc.snapshot.pages.iter().find(|page| page.id == page_id).or_else(|| doc.snapshot.pages.first()).map_or(page_id, |page| page.id.as_str());
        let arranged = arrangement(input.command, doc.snapshot, selected, shown, window);
        let search = search_request(input.command);
        let mut found = match search {
            Some(request) => Some(find_text::run(request, doc.snapshot, input.config.find_state().as_ref(), window.map_or(semio_plugin::Locale::En, |view| view.locale))?),
            None => None,
        };
        if let (Some(step), Some(holding)) = (found.as_mut(), self.located.as_ref()) {
            find_text::located(step, doc.snapshot, holding.as_ref(), window.map_or(semio_plugin::Locale::En, |view| view.locale));
        }
        let mut emit = match (input.command, gumball_verb) {
            (_, Some(verb)) => {
                let notice = window.map(|view| layout_labels(view).frames_locked.as_str());
                let dispatch = gumball::transform(verb, &doc, selected, transient.transform_tool.as_deref(), config.snapping.then_some(config.camera.zoom.max(0.0001)), notice)?;
                transform_tool = dispatch.tool;
                dispatch.emit
            }
            (LayoutCommand::DeleteSelection(_), None) => delete_selection::apply_frame_ids(&doc, selected)?,
            (LayoutCommand::DuplicateSelection(_), None) => {
                let operation = doc.operation()?;
                let (arranged, run) = duplicate_selection::apply(doc.snapshot, selected, transient.duplicate_run.as_deref(), |id| operation.entity_id("frame", &format!("duplicate-selection:{id}")))?;
                duplicate_run = Some(run);
                arranged.emit(window.map(|view| layout_labels(view).frames_skipped.as_str()))
            }
            (LayoutCommand::GroupSelection(payload), None) => {
                let operation = doc.operation()?;
                grouping::group(doc.snapshot, grouping::targeted(&payload.ids, selected), |page| operation.entity_id("group", &format!("group-selection:{page}")))?.emit(None)
            }
            (LayoutCommand::ArrangePage(payload), None) => {
                let operation = doc.operation()?;
                let (arranged, next) = arrange_page::apply(&on_shown_page(payload, shown), doc.snapshot, |prefix, key| operation.entity_id(prefix, &format!("arrange-page:{key}")))?;
                focus = next;
                arranged.emit(window.map(|view| layout_labels(view).page_drawing_not_copied.as_str()))
            }
            (LayoutCommand::ZoomIn(_) | LayoutCommand::ZoomOut(_) | LayoutCommand::ZoomActual(_), None) => Emit::default(),
            (LayoutCommand::CanvasPointerUp(_), None) => Emit::default(),
            (LayoutCommand::CanvasDoubleClick(_) | LayoutCommand::EditText(_) | LayoutCommand::TextEditCommit(_) | LayoutCommand::TextEditCancel(_), None) => Emit::default(),
            (LayoutCommand::TextEditInput(_) | LayoutCommand::StyleTextSelection(_) | LayoutCommand::ToggleBold(_) | LayoutCommand::ToggleItalic(_) | LayoutCommand::InsertPageNumber(_) | LayoutCommand::InsertPageCount(_), None) => Emit::default(),
            (LayoutCommand::CanvasPointerDown(_), None) if pointer.is_some() => Emit::default(),
            (LayoutCommand::CanvasPointerMove(_), None) if pointer.is_some() => Emit::default(),
            (LayoutCommand::SetActivePage(_) | LayoutCommand::SetCamera(_) | LayoutCommand::SetWindowOption(_), None) => Emit::default(),
            _ if arranged.is_some() => arranged.unwrap_or_else(|| Ok(Emit::default()))?,
            _ if found.is_some() => found.as_ref().map_or_else(Emit::default, find_text::publish),
            _ => dispatch_from_window(input.command, &doc, &config_view)?,
        };
        let shown_page = doc.snapshot.pages.iter().find(|page| page.id == shown);
        let turned = match input.command {
            LayoutCommand::SetActivePage(payload) => Some(payload.page_id.clone()),
            LayoutCommand::ArrangePage(_) => focus.clone(),
            _ => None,
        };
        let shares = matches!(input.command, LayoutCommand::SetActivePage(_) | LayoutCommand::ArrangePage(_) | LayoutCommand::CanvasPointerDown(_) | LayoutCommand::CanvasPointerMove(_) | LayoutCommand::CanvasPointerUp(_) | LayoutCommand::TranslateSelection(_) | LayoutCommand::RotateSelection(_) | LayoutCommand::ScaleSelection(_) | LayoutCommand::StreamTranslateSelection(_) | LayoutCommand::StreamRotateSelection(_) | LayoutCommand::StreamScaleSelection(_) | LayoutCommand::AbortTransform(_));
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
            LayoutCommand::FindNext(_) | LayoutCommand::FindPrevious(_) | LayoutCommand::ReplaceText(_) | LayoutCommand::ReplaceAllText(_) | LayoutCommand::SetFind(_) => {
                if let (Some(view), Some(target)) = (window, found.as_ref().and_then(|step| step.target.as_ref())) {
                    let revision = zoom::framing_revision(framing_revision, doc.operation_optional(), &target.frame_id);
                    emit.window_config_mutations.extend(find_text::framed(target, doc.snapshot, view, revision));
                }
            }
            LayoutCommand::NudgeSelection(_) | LayoutCommand::AlignSelection(_) | LayoutCommand::DistributeSelection(_) | LayoutCommand::OrderSelection(_) | LayoutCommand::FlagSelection(_) | LayoutCommand::SelectNextFrame(_) | LayoutCommand::SelectPreviousFrame(_) | LayoutCommand::GroupSelection(_) | LayoutCommand::UngroupSelection(_) | LayoutCommand::LeaveGroup(_) | LayoutCommand::RenamePageGroup(_) => {}
            LayoutCommand::DuplicateSelection(_) => {
                if let (Some(view), Some(run)) = (window, duplicate_run) {
                    transient.duplicate_run = Some(Box::new(run));
                    window_transient = Some(blueprint::transient::addressed(view, transient)?);
                }
            }
            LayoutCommand::ArrangePage(_) => {
                if let (Some(view), Some(page_id)) = (window.filter(|view| view.window_id.is_some()), focus) {
                    window_config = Some(blueprint::config::addressed_set(view, LayoutWindowSet { framing: Some(LayoutFraming::default()), ..LayoutWindowSet::page(page_id) })?);
                }
            }
            LayoutCommand::ZoomIn(_) | LayoutCommand::ZoomOut(_) | LayoutCommand::ZoomActual(_) => {
                let preview = window_config_snapshot.is_some_and(|snapshot| snapshot.window_kind_id() == semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::LAYOUT_PLAY_WINDOW_PREVIEW);
                let camera = if preview { semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::config::from_snapshot(window_config_snapshot).camera } else { config.camera.clone() };
                window_config = Some(blueprint::config::addressed_set(addressed_window()?, LayoutWindowSet::camera(zoom_view::zoomed(&camera, input.command.command_id())))?);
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
                let dropped = matches!(input.command, LayoutCommand::AbortTransform(_)) && transient.pointer.take().is_some();
                if let Some(tool) = transform_tool.or_else(|| dropped.then(|| transient.transform_tool.clone())) {
                    transient.transform_tool = tool;
                    ghosts = shown_page.map_or_else(Vec::new, |page| semio_s_artifact_layout_layout_editor_commands::canvas::shared_ghosts(doc.snapshot, page, &transient));
                    window_transient = Some(blueprint::transient::addressed(addressed_window()?, transient)?);
                }
            }
            LayoutCommand::CanvasDoubleClick(_) | LayoutCommand::EditText(_) => {
                let view = addressed_window()?;
                let id = doc.operation()?.entity_id("text-edit", "open")?;
                let label = layout_labels(view).frame_text.as_str();
                let entering = match input.command {
                    LayoutCommand::CanvasDoubleClick(payload) => text_edit::hit(payload, doc.snapshot, &config, page_id).and_then(|hit| {
                        let page = doc.snapshot.pages.iter().find(|page| page.frames.iter().any(|frame| frame.id() == hit))?;
                        selection_scope::entering(page, &hit, selected)
                    }),
                    _ => None,
                };
                let opened = match input.command {
                    _ if entering.is_some() => None,
                    LayoutCommand::CanvasDoubleClick(payload) => text_edit::open_at(payload, doc.snapshot, &config, page_id, &id, label),
                    _ => text_edit::open_selected(doc.snapshot, selected, &id, label),
                };
                emit.effects.extend(entering.as_deref().map(|inner| semio_s_artifact_layout_layout_editor_commands::layout_select_effect(inner, "replace")));
                if let Some(opened) = opened {
                    transient.text_edit = opened.write();
                    window_transient = Some(blueprint::transient::addressed(view, transient)?);
                }
            }
            LayoutCommand::TextEditInput(payload) => {
                let operation = doc.operation()?;
                let mut refused = None;
                if let Some((mutations, edit)) = text_edit::input(payload, doc.snapshot, &transient.text_edit, |at| operation.entity_id("character", &format!("emphasis:{at}")).unwrap_or_else(|fault| { refused = Some(fault); String::new() })) {
                    if let Some(fault) = refused { return Err(fault); }
                    emit.artifact_mutations.extend(mutations);
                    transient.text_edit = edit.write();
                    window_transient = Some(blueprint::transient::addressed(addressed_window()?, transient)?);
                }
            }
            LayoutCommand::TextEditCommit(payload) => {
                if let Some(edit) = text_edit::close(&transient.text_edit, &payload.id, Some(&payload.selection)) {
                    transient.text_edit = edit.write();
                    window_transient = Some(blueprint::transient::addressed(addressed_window()?, transient)?);
                }
            }
            LayoutCommand::TextEditCancel(payload) => {
                if let Some(edit) = text_edit::close(&transient.text_edit, &payload.id, None) {
                    transient.text_edit = edit.write();
                    window_transient = Some(blueprint::transient::addressed(addressed_window()?, transient)?);
                }
            }
            LayoutCommand::StyleTextSelection(payload) => emit.artifact_mutations.extend(text_edit::style(payload, doc.snapshot, &transient.text_edit)),
            LayoutCommand::ToggleBold(text_edit::ToggleBold { id, value, selection }) => {
                let operation = doc.operation()?;
                let mut refused = None;
                if let Some((mutations, edit)) = text_edit::emphasize(text_edit::TextEmphasis::Bold, id.as_deref(), value.as_deref(), selection, doc.snapshot, &transient.text_edit, |at| operation.entity_id("character", &format!("emphasis:{at}")).unwrap_or_else(|fault| { refused = Some(fault); String::new() })) {
                    if let Some(fault) = refused { return Err(fault); }
                    emit.artifact_mutations.extend(mutations);
                    transient.text_edit = edit.write();
                    window_transient = Some(blueprint::transient::addressed(addressed_window()?, transient)?);
                }
            }
            LayoutCommand::ToggleItalic(text_edit::ToggleItalic { id, value, selection }) => {
                let operation = doc.operation()?;
                let mut refused = None;
                if let Some((mutations, edit)) = text_edit::emphasize(text_edit::TextEmphasis::Italic, id.as_deref(), value.as_deref(), selection, doc.snapshot, &transient.text_edit, |at| operation.entity_id("character", &format!("emphasis:{at}")).unwrap_or_else(|fault| { refused = Some(fault); String::new() })) {
                    if let Some(fault) = refused { return Err(fault); }
                    emit.artifact_mutations.extend(mutations);
                    transient.text_edit = edit.write();
                    window_transient = Some(blueprint::transient::addressed(addressed_window()?, transient)?);
                }
            }
            LayoutCommand::InsertPageNumber(text_edit::InsertPageNumber { id, value, selection }) => {
                if let Some((mutation, edit)) = text_edit::insert_field(text_edit::PAGE_NUMBER, id.as_deref(), value.as_deref(), selection, selected, doc.snapshot, &transient.text_edit) {
                    emit.artifact_mutations.push(mutation);
                    if let Some(edit) = edit {
                        transient.text_edit = edit.write();
                        window_transient = Some(blueprint::transient::addressed(addressed_window()?, transient)?);
                    }
                }
            }
            LayoutCommand::InsertPageCount(text_edit::InsertPageCount { id, value, selection }) => {
                if let Some((mutation, edit)) = text_edit::insert_field(text_edit::PAGE_COUNT, id.as_deref(), value.as_deref(), selection, selected, doc.snapshot, &transient.text_edit) {
                    emit.artifact_mutations.push(mutation);
                    if let Some(edit) = edit {
                        transient.text_edit = edit.write();
                        window_transient = Some(blueprint::transient::addressed(addressed_window()?, transient)?);
                    }
                }
            }
            LayoutCommand::AddFrame(_) | LayoutCommand::SetPageFormat(_) | LayoutCommand::SetPageOrientation(_) | LayoutCommand::ImportFile(_) | LayoutCommand::PickImportFile(_) | LayoutCommand::ImportDocumentRequest(_) | LayoutCommand::ExportJson(_) | LayoutCommand::PatchPage(_) | LayoutCommand::PatchFrame(_) | LayoutCommand::PatchDocument(_) | LayoutCommand::DeleteSelection(_) => {}
            LayoutCommand::CanvasPointerDown(_) | LayoutCommand::CanvasPointerMove(_) | LayoutCommand::CanvasPointerUp(_) => {
                if let Some(step) = pointer {
                    emit.artifact_mutations.extend(step.mutations);
                    emit.effects.extend(step.effects);
                    let mut changed = step.gesture != transient.pointer;
                    transient.pointer = step.gesture;
                    if let Some([frame_id, story_id]) = step.edit {
                        let view = addressed_window()?;
                        let id = doc.operation()?.entity_id("text-edit", "open")?;
                        transient.text_edit = TextEditSession::new(id, &frame_id, &story_id, layout_labels(view).frame_text.as_str().into(), "").write();
                        changed = true;
                    }
                    ghosts = shown_page.map_or_else(Vec::new, |page| semio_s_artifact_layout_layout_editor_commands::canvas::shared_ghosts(doc.snapshot, page, &transient));
                    if changed {
                        window_transient = Some(blueprint::transient::addressed(addressed_window()?, transient)?);
                    }
                }
            }
            _ => return Err(Fault::from("layout-window-work-route-rejected")),
        }
        if let Some(mutation) = window_config { emit.window_config_mutations.push(mutation); }
        self.completed = true;
        let presence: Vec<_> = window.filter(|_| shares).and_then(|_| {
            let page_id = turned.unwrap_or_else(|| shown.to_string());
            let instance = doc.operation_optional().map_or(0, |operation| operation.app_instance_id);
            presence::share(instance, presence::LayoutPresence { page_id, ghosts }, semio_framework_job::default_now_ms().unwrap_or(0))
        }).into_iter().collect();
        if presence.is_empty() && window_transient.is_none() {
            return Ok(ArtifactCommandWorkStep::Complete(emit));
        }
        Ok(ArtifactCommandWorkStep::CompleteWithEphemeral {
            emit,
            ephemeral: semio_plugin::EphemeralEmit { presence, transient: Vec::new(), window_transient: window_transient.into_iter().collect() },
        })
    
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
        ArtifactToolPublicationContract { tool_id: "setActivePage", lanes: &[ArtifactToolPublicationLane::Presence, ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "focusPreflightIssue", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "canvasPointerDown", lanes: &[ArtifactToolPublicationLane::Presence, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "canvasPointerMove", lanes: &[ArtifactToolPublicationLane::Presence, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "canvasPointerUp", lanes: &[ArtifactToolPublicationLane::Presence, ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "canvasDragOver", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "canvasDragLeave", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "setCamera", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "addFrame", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "addPage", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "patchPage", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "patchFrame", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "deleteSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "canvasDrop", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "translateSelection", lanes: &[ArtifactToolPublicationLane::Presence, ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "rotateSelection", lanes: &[ArtifactToolPublicationLane::Presence, ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "scaleSelection", lanes: &[ArtifactToolPublicationLane::Presence, ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "patchDocument", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "streamTranslateSelection", lanes: &[ArtifactToolPublicationLane::Presence, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "streamRotateSelection", lanes: &[ArtifactToolPublicationLane::Presence, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "streamScaleSelection", lanes: &[ArtifactToolPublicationLane::Presence, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "abortTransform", lanes: &[ArtifactToolPublicationLane::Presence, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "zoomToPage", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "zoomToSelection", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "setWindowOption", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "setTransformHandle", lanes: &[ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: "clearPageDrawing", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "createPageDrawing", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Child] },
        ArtifactToolPublicationContract { tool_id: "nudgeSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "duplicateSelection", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "alignSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "distributeSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "orderSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "flagSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "groupSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "ungroupSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "renamePageGroup", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "leaveGroup", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "arrangePage", lanes: &[ArtifactToolPublicationLane::Presence, ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "selectNextFrame", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "selectPreviousFrame", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "zoomIn", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "zoomOut", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "zoomActual", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "canvasDoubleClick", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "editText", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "textEditInput", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "textEditCommit", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "textEditCancel", lanes: &[ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "styleTextSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "toggleBold", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "toggleItalic", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "insertPageNumber", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "insertPageCount", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient] },
        ArtifactToolPublicationContract { tool_id: "pickImportFile", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "importDocumentRequest", lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: "setPageFormat", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "setPageOrientation", lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: "findNext", lanes: &[ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "findPrevious", lanes: &[ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "replaceText", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "replaceAllText", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::WindowConfig] },
        ArtifactToolPublicationContract { tool_id: "setFind", lanes: &[ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::WindowConfig] },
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
        tools: ["setActivePage", "focusPreflightIssue", "canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDragOver", "canvasDragLeave", "setCamera", "addFrame", "addPage", "patchPage", "patchFrame", "deleteSelection", "canvasDrop", "translateSelection", "rotateSelection", "scaleSelection", "patchDocument", "streamTranslateSelection", "streamRotateSelection", "streamScaleSelection", "abortTransform", "zoomToPage", "zoomToSelection", "setWindowOption", "setTransformHandle", "clearPageDrawing", "createPageDrawing", "nudgeSelection", "duplicateSelection", "alignSelection", "distributeSelection", "orderSelection", "flagSelection", "arrangePage", "zoomIn", "zoomOut", "zoomActual", "selectNextFrame", "selectPreviousFrame", "pickImportFile", "canvasDoubleClick", "editText", "textEditInput", "textEditCommit", "textEditCancel", "styleTextSelection", "importDocumentRequest", "toggleBold", "toggleItalic", "setPageFormat", "setPageOrientation", "findNext", "findPrevious", "replaceText", "replaceAllText", "setFind", "groupSelection", "ungroupSelection", "leaveGroup", "renamePageGroup", "insertPageNumber", "insertPageCount"]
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
        tools: ["exportPng", "exportSvg", "exportPdf", "exportPackage", "exportStep", "exportIdml", "exportDxf", "exportDwg", "exportJson"]
    }
}
pub(super) fn layout_bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
    LayoutRetainedProofs::bounded_first_step_tool_proofs().into_iter()
        .chain(LayoutExportProofs::bounded_first_step_tool_proofs()).chain(LayoutFileProofs::bounded_first_step_tool_proofs()).collect()
}
//#endregion 🧾️ProofCatalogs
//#endregion 🧵️RetainedCommands

