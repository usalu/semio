//! 🎮️ The typed command channel of the DWG editor: one action with a JSON payload, its declared actions and the retained work
//! that runs the [engine](super::interaction) over the window session.

use crate::editor::dwg_ac1024::export::{DwgExportJob, DwgExportKind};
use crate::editor::dwg_ac1024::interaction::{self, DwgArgs, DwgEditorFault, DwgHostRequest, DwgMerge, DwgOutcome, DwgToolContext};
use crate::editor::dwg_ac1024::labels::{self, label};
use crate::editor::dwg_ac1024::panels;
use crate::editor::dwg_ac1024::session::DwgSession;
use crate::editor::dwg_ac1024::transient;
use crate::viewer::dwg_ac1024::canvas;
use semio_framework_value::DslValue;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::{
    ActionArgDef, ActionDefinition, ActionKind, ArtifactEditor, ArtifactToolPublicationContract, ArtifactToolPublicationLane, CommandDefinition, EditorApp, Effect, Emit, EphemeralEmit, Fault, FaultCode, FaultOrigin,
    InteractionWrite, InteractiveJobClassification,
};
use semio_s_artifact_stdio_dwg_edits::DwgEditFault;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;
use std::marker::PhantomData;
use std::task::Poll;

/// 👣️ Scene items one export step paints.
const EXPORT_SLICE: usize = 2000;

/// 🪟️ The canvas window kind and body.
pub const WINDOW_KIND_ID: &str = "dwg-canvas";
/// 🕹️ The framework selection domain of drawing objects.
pub const DOMAIN: &str = "dwg-object";
/// 🔬️ The granularity of [`DOMAIN`].
pub const GRANULARITY: &str = "object";
/// 📨️ The payload schema of a command.
pub const PAYLOAD_SCHEMA: &str = "semio.stdio.dwg.editor-command.v1";

/// 🎬️ The one native command: an action id and its arguments as JSON.
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
pub struct DwgEditorCommand {
    pub action: String,
    pub payload: String,
}

impl DwgEditorCommand {
    pub fn new(action: &str, args: Option<&DslValue>) -> Result<Self, Fault> {
        let id = action_id(action).ok_or_else(|| refuse(&DwgEditorFault::Action(action.into())))?;
        Ok(Self { action: id.into(), payload: args.map(|args| semio_framework_pack_json::to_json_string(args)).unwrap_or_default() })
    }

    /// 🧾️ The arguments of this command.
    pub fn arguments(&self) -> Option<DslValue> {
        semio_framework_pack_json::parse_bytes(self.payload.as_bytes(), semio_framework_pack_json::JsonMemberPolicy::Reject).ok().map(|parsed| semio_framework_pack_json::to_dsl_value(&parsed))
    }
}

impl semio_s_artifact_stdio_contract::editing::SnapshotEditingNativeCommand for DwgEditorCommand {
    const ALL_TOOL_JOB_IDS: &'static [&'static str] = ALL_TOOL_IDS;
}

impl protocol::OpBinary for DwgEditorCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(semio_framework_pack_json::to_json_string(self).into_bytes())
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let malformed = |detail: String| protocol::ProtocolError::Malformed { what: "DwgEditorCommand", offset: 0, detail };
        let parsed = semio_framework_pack_json::parse_bytes(bytes, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| malformed(error.to_string()))?;
        <Self as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(&parsed)).map_err(|error| malformed(error.to_string()))
    }
}

/// ✏️ Commands that change the drawing.
pub const DOCUMENT_ACTIONS: &[&str] = &["erase-selection", "duplicate-selection", "explode-selection", "join-selection", "reverse-selection", "bring-to-front", "send-to-back", "hide-selection", "match-properties", "array-rectangular", "array-polar", "set-selection-layer", "set-selection-color", "set-selection-linetype", "set-selection-linetype-scale", "set-selection-lineweight", "set-selection-property", "add-layer", "rename-layer", "delete-layer", "set-current-layer", "set-layer-color", "set-layer-linetype", "set-layer-lineweight", "toggle-layer-on", "toggle-layer-frozen", "toggle-layer-locked", "toggle-layer-plottable", "create-block", "rename-block", "delete-block", "purge-unused", "add-layout", "rename-layout", "delete-layout", "enter-input", "move-layout", "show-all-hidden", "isolate-selection"];

/// 📜️ Declares the tool ids and their publication lanes from one list.
macro_rules! tools {
    (writing: [$($writing:literal),+ $(,)?], viewing: [$($viewing:literal),+ $(,)?]) => {
        /// 🪪️ Every tool id of the native route.
        pub const TOOL_IDS: &[&str] = &[$($writing,)+ $($viewing,)+ "setActiveExample"];
        /// 🪪️ Every tool id including the shared snapshot edits.
        pub const ALL_TOOL_IDS: &[&str] = &[$($writing,)+ $($viewing,)+ "setActiveExample",
            semio_s_artifact_stdio_contract::editing::SET_SNAPSHOT_VALUE_ACTION_ID, semio_s_artifact_stdio_contract::editing::INSERT_SNAPSHOT_VALUE_ACTION_ID,
            semio_s_artifact_stdio_contract::editing::REMOVE_SNAPSHOT_VALUE_ACTION_ID, semio_s_artifact_stdio_contract::editing::MOVE_SNAPSHOT_VALUE_ACTION_ID,
            semio_s_artifact_stdio_contract::editing::RENAME_SNAPSHOT_KEY_ACTION_ID, semio_s_artifact_stdio_contract::editing::REPLACE_SNAPSHOT_SOURCE_ACTION_ID];
        /// 📜️ The publication contract of every tool id.
        pub const PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
            $(ArtifactToolPublicationContract { tool_id: $writing, lanes: DOCUMENT_LANES },)+
            $(ArtifactToolPublicationContract { tool_id: $viewing, lanes: VIEW_LANES },)+
            ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: VIEW_LANES },
        ];
    };
}

const DOCUMENT_LANES: &[ArtifactToolPublicationLane] = &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowTransient, ArtifactToolPublicationLane::Interaction, ArtifactToolPublicationLane::HostOnly];
const VIEW_LANES: &[ArtifactToolPublicationLane] = &[ArtifactToolPublicationLane::WindowTransient, ArtifactToolPublicationLane::Interaction, ArtifactToolPublicationLane::HostOnly];

tools! {
    writing: ["canvasPointerDown", "canvasPointerUp", "canvasDoubleClick", "canvasEscape", "canvasCommitDraft", "canvasDraftBackspace", "engagementSubmit", "enter-input", "erase-selection", "duplicate-selection", "explode-selection", "join-selection", "reverse-selection", "bring-to-front", "send-to-back", "hide-selection", "match-properties", "array-rectangular", "array-polar", "set-selection-layer", "set-selection-color", "set-selection-linetype", "set-selection-linetype-scale", "set-selection-lineweight", "set-selection-property", "add-layer", "rename-layer", "delete-layer", "set-current-layer", "set-layer-color", "set-layer-linetype", "set-layer-lineweight", "toggle-layer-on", "toggle-layer-frozen", "toggle-layer-locked", "toggle-layer-plottable", "create-block", "rename-block", "delete-block", "purge-unused", "add-layout", "rename-layout", "delete-layout", "move-layout", "show-all-hidden", "isolate-selection"],
    viewing: ["canvasPointerMove", "engagementInput", "setCamera", "invert-selection", "select-similar", "find-text", "zoom-extents", "zoom-selection", "toggle-ortho", "toggle-polar", "toggle-object-snap", "toggle-grid-snap", "toggle-grid", "toggle-lineweights", "cycle-background", "switch-space", "open-input", "select-all-objects", "set-tool-option", "insert-block", "export-svg", "export-png", "export-pdf", "export-dxf", "save-copy-without-missing-content", "find-next", "find-previous", "zoom-in", "zoom-out", "set-current-color", "set-current-linetype", "set-current-lineweight", "set-dimension-style", "set-dimension-text", "gestureBack", "gestureType"]
}

/// 🪪️ The static id of `action`.
pub fn action_id(action: &str) -> Option<&'static str> {
    TOOL_IDS.iter().find(|id| **id == action).copied()
}

/// 🚨️ The fault of a refused step, keyed for its localized notice.
pub fn refuse(fault: &DwgEditorFault) -> Fault {
    let (code, message) = match fault {
        DwgEditorFault::Edit(edit) => (edit_code(edit), edit.label().resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).to_string()),
        DwgEditorFault::Input => ("stdio.dwg.input", "the typed value cannot be read".to_string()),
        DwgEditorFault::Export(reason) => ("stdio.dwg.export", reason.clone()),
        DwgEditorFault::Action(action) => ("stdio.dwg.action", format!("unknown DWG editor action '{action}'")),
        DwgEditorFault::Refused(key) => labels::REFUSALS.iter().find(|refusal| refusal.0 == *key).map_or(("stdio.dwg.edit", (*key).to_string()), |refusal| (refusal.1, refusal.2.to_string())),
    };
    Fault::new(FaultOrigin::App, FaultCode::new(code), message)
}

const EDIT_FAULTS: &[DwgEditFault] = &[
    DwgEditFault::NonFinite, DwgEditFault::Degenerate, DwgEditFault::OutOfRange, DwgEditFault::EmptySelection, DwgEditFault::MissingObject, DwgEditFault::NotAnEntity, DwgEditFault::Unsupported, DwgEditFault::LockedLayer,
    DwgEditFault::NoIntersection, DwgEditFault::InvalidName, DwgEditFault::DuplicateName, DwgEditFault::LayerZero, DwgEditFault::CurrentLayer, DwgEditFault::InUse, DwgEditFault::BrokenDocument, DwgEditFault::InvalidClipboard,
];

/// 🔑️ The fault code of an edit refusal.
pub fn edit_code(fault: &DwgEditFault) -> &'static str {
    static CODES: std::sync::LazyLock<Vec<(&'static str, &'static str)>> = std::sync::LazyLock::new(|| EDIT_FAULTS.iter().map(|fault| (fault.code(), &*format!("stdio.dwg.{}", fault.code()).leak())).collect());
    CODES.iter().find(|(code, _)| *code == fault.code()).map_or("stdio.dwg.edit", |(_, full)| full)
}

/// 🌐️ Every refusal in both languages.
pub fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<Vec<(&'static str, semio_ui_locale::LocalizedLabel)>> = std::sync::LazyLock::new(|| {
        let mut notices: Vec<_> = EDIT_FAULTS.iter().map(|fault| (edit_code(fault), fault.label())).collect();
        notices.extend(labels::REFUSALS.iter().map(|&(_, code, en, de)| (code, label(en, de))));
        notices.push(("stdio.dwg.input", label("The typed value cannot be read.", "Der eingegebene Wert kann nicht gelesen werden.")));
        notices.push(("stdio.dwg.export", label("The picture could not be written.", "Das Bild konnte nicht geschrieben werden.")));
        notices.push(("stdio.dwg.action", label("This command is not available.", "Dieser Befehl ist nicht verfügbar.")));
        notices
    });
    &NOTICES
}

/// ⚙️ Runs one command over a drawing, its selection and a window session.
pub fn run(snapshot: &DwgSnapshot, selection: &[u64], session: &mut DwgSession, active_tool: Option<&str>, command: &DwgEditorCommand) -> Result<DwgOutcome, DwgEditorFault> {
    let document = document_of(snapshot);
    let replaced = session.document != 0 && session.document != document;
    if replaced { session.reset(document); }
    session.document = document;
    let switched = active_tool.and_then(|tool| interaction::TOOLS.iter().copied().find(|known| *known == tool)).is_some_and(|tool| session.adopt_tool(tool));
    if session.space != 0 && !panels::layouts(snapshot).iter().any(|(layout, _)| *layout == session.space) { session.space = 0; }
    let scene = canvas::scene(snapshot, session.space);
    let live = canvas::live_selection(snapshot, &scene, if replaced { &[] } else { selection });
    let selection: &[u64] = &live;
    let context = DwgToolContext { snapshot, scene: &scene, selection };
    let args = command.arguments();
    let args = DwgArgs(args.as_ref());
    let origin = scene.origin();
    let at = || Ok::<_, DwgEditorFault>(canvas::to_world(origin, [args.number("worldX").ok_or(DwgEditorFault::Input)?, args.number("worldY").ok_or(DwgEditorFault::Input)?]));
    if let (Some(width), Some(height)) = (args.number("width"), args.number("height")) {
        if width > 0.0 && height > 0.0 { session.viewport = [width, height]; }
    }
    let mut outcome = match command.action.as_str() {
        "canvasPointerDown" if args.flag("context") => {
            let screen = [args.number("x").ok_or(DwgEditorFault::Input)?, args.number("y").ok_or(DwgEditorFault::Input)?];
            let size = [args.number("width").ok_or(DwgEditorFault::Input)?, args.number("height").ok_or(DwgEditorFault::Input)?];
            let zoom = session.zoom();
            let world = canvas::to_world(origin, [session.camera[0] + (screen[0] - size[0] / 2.0) / zoom, session.camera[1] + (screen[1] - size[1] / 2.0) / zoom]);
            Ok(DwgOutcome { selection: scene.pick(world, interaction::tolerance(session, interaction::PICK_PIXELS)).filter(|handle| *handle != 0 && !selection.contains(handle)).map(|handle| (DwgMerge::Replace, vec![handle])), ..DwgOutcome::default() })
        }
        "canvasPointerDown" if args.number("button").is_some_and(|button| button == 2.0) && interaction::busy(session) => interaction::finish(&context, session),
        "canvasPointerDown" if args.number("button").is_some_and(|button| button != 0.0) => Ok(DwgOutcome::default()),
        "canvasPointerDown" => interaction::pointer_down(&context, session, at()?),
        "canvasPointerMove" => interaction::pointer_move(&context, session, at()?),
        "canvasPointerUp" => interaction::pointer_up(&context, session, if args.flag("cancelled") { [0.0, 0.0] } else { at()? }, args.flag("shift"), args.flag("cancelled")),
        "canvasDoubleClick" => interaction::double_click(&context, session),
        "canvasCommitDraft" => interaction::enter(&context, session),
        "canvasEscape" => interaction::escape(session),
        "canvasDraftBackspace" => interaction::backspace(&context, session),
        "gestureBack" => {
            if session.points.is_empty() { Ok(DwgOutcome::default()) } else { interaction::backspace(&context, session) }
        }
        "gestureType" => interaction::command(&context, session, "open-input", &args),
        "engagementInput" => { session.typed = args.text("value").unwrap_or_default().into(); Ok(DwgOutcome::default()) }
        "engagementSubmit" => {
            let text = args.text("value").map_or_else(|| session.typed.clone(), str::to_string);
            interaction::enter_input(&context, session, &text)
        }
        "enter-input" => interaction::enter_input(&context, session, args.text("text").ok_or(DwgEditorFault::Input)?),
        "setCamera" => interaction::command(&context, session, "set-camera", &args),
        other => interaction::command(&context, session, other, &args),
    }?;
    if replaced && outcome.selection.is_none() { outcome.selection = Some((DwgMerge::Replace, Vec::new())); }
    if switched { outcome.requests.push(DwgHostRequest::ArmTool("polyline")); }
    Ok(outcome)
}

/// 🪪️ What tells one document from another: its version stamp and the identifiers of its header, which edits never change.
pub fn document_of(snapshot: &DwgSnapshot) -> u64 {
    let strings = &snapshot.header.strings;
    snapshot.version.bytes().chain(strings.fingerprint_guid.bytes()).chain(strings.version_guid.bytes()).fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3))
}

/// 🪟️ The attached caller canvas, then the focused canvas, then the first canvas.
pub fn canvas_window(view: &semio_plugin::ViewModel) -> Option<&str> {
    let canvases = || view.window_instances.iter().filter(|window| window.window_kind_id == WINDOW_KIND_ID).map(|window| window.id.as_str());
    if view.window_id.as_deref().is_some_and(|id| !view.window_instances.iter().any(|window| window.id == id)) { return None; }
    view.window_id.as_deref().and_then(|id| canvases().find(|canvas| *canvas == id))
        .or_else(|| view.focused_window_id.as_deref().and_then(|id| canvases().find(|canvas| *canvas == id)))
        .or_else(|| canvases().next())
}

/// 🧰️ The canvas utility, or the shared app tool when the window has none.
pub fn active_gesture(view: &semio_plugin::ViewModel) -> Option<String> {
    let id = canvas_window(view)?;
    let utility = match view.active_utility_by_window_id.get(id) {
        Some(utility) => utility.clone(),
        None if view.window_id.as_deref() == Some(id) || (view.window_id.is_none() && view.focused_window_id.as_deref() == Some(id)) => view.active_utility_id.clone(),
        None => None,
    };
    utility.filter(|id| UTILITY_IDS.contains(&id.as_str())).or_else(|| view.active_tool_id.clone().filter(|id| is_app_tool(id)))
}

/// 📤️ The emission of an outcome.
pub fn emission<Mutation>(outcome: DwgOutcome, window_id: Option<&str>, into: impl Fn(semio_s_artifact_stdio_dwg_mutations::standards::v_ac1024::subsets::any::schema::mutations::DwgMutation) -> Mutation) -> Emit<Mutation> {
    let mut emit: Emit<Mutation> = Emit { artifact_mutations: outcome.mutations.into_iter().map(into).collect(), ..Default::default() };
    if let Some((merge, handles)) = outcome.selection {
        emit.interaction_writes.push(InteractionWrite {
            domain: DOMAIN.into(),
            targets: handles.into_iter().map(|handle| protocol::InteractionTarget { granularity: GRANULARITY.into(), id: handle.to_string() }).collect(),
            merge: match merge {
                DwgMerge::Replace => protocol::MergeMode::Replace,
                DwgMerge::Additive => protocol::MergeMode::Additive,
                DwgMerge::Toggle => protocol::MergeMode::Invertive,
            },
        });
    }
    for request in outcome.requests {
        match request {
            DwgHostRequest::ArmTool(tool) if is_app_tool(tool) => {
                emit.effects.push(Effect::SetActiveTool { tool_id: tool.into() });
                if let Some(window_id) = window_id { emit.effects.push(Effect::SetActiveUtility { window_id: window_id.into(), utility_id: String::new() }); }
            }
            DwgHostRequest::ArmTool(tool) => {
                if let Some(window_id) = window_id { emit.effects.push(Effect::SetActiveUtility { window_id: window_id.into(), utility_id: tool.into() }); }
            }
            DwgHostRequest::Download { filename, media_type, data, encoding } => emit.effects.push(Effect::DownloadMediaExport { filename: filename.into(), mime_type: media_type.into(), data, encoding: encoding.map(Into::into) }),
        }
    }
    emit
}

/// 🗺️ The interaction domain that remembers the shown space, where a paste with nothing selected lands.
pub const SPACE_DOMAIN: &str = "dwg-space";
/// 🔬️ The granularity of [`SPACE_DOMAIN`].
pub const SPACE_GRANULARITY: &str = "space";
/// 🖱️ Gestures that repaint the canvas only, so a pointer move never rebuilds the side windows.
const CANVAS_ACTIONS: &[&str] = &["canvasPointerDown", "canvasPointerMove", "setCamera", "engagementInput", "gestureBack", "gestureType"];

/// 📍️ Records `space` (`0` is model space, else the layout handle) as the shown space.
pub fn space_write(space: u64) -> InteractionWrite {
    InteractionWrite { domain: SPACE_DOMAIN.into(), targets: vec![protocol::InteractionTarget { granularity: SPACE_GRANULARITY.into(), id: space.to_string() }], merge: protocol::MergeMode::Replace }
}

fn canvas_scope() -> semio_plugin::kernel::UiDirtyScope {
    semio_plugin::kernel::UiDirtyScope::Partial { window_bodies: vec![WINDOW_KIND_ID.into()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false }
}

/// 🧵️ One command run over the window session.
pub struct DwgEditorWork<E: ArtifactEditor> {
    tool_id: &'static str,
    consumed: bool,
    export: Option<DwgExportJob>,
    editor: PhantomData<fn() -> E>,
}

impl<E: ArtifactEditor> DwgEditorWork<E> {
    pub fn new(tool_id: &'static str) -> Self {
        Self { tool_id, consumed: false, export: None, editor: PhantomData }
    }
}

/// 🔌️ How an editor's command channel carries a DWG command and its mutations.
pub trait DwgCommandCarrier: ArtifactEditor<Snapshot = DwgSnapshot> {
    fn dwg_command(command: &Self::Command) -> Option<&DwgEditorCommand>;
    fn dwg_mutation(mutation: semio_s_artifact_stdio_dwg_mutations::standards::v_ac1024::subsets::any::schema::mutations::DwgMutation) -> Self::Mutation;
    /// 🎬️ The document an example id loads.
    fn dwg_example(example_id: &str) -> Vec<Effect>;
}

impl<E> ArtifactCommandWork<EditorApp<E>> for DwgEditorWork<E>
where
    E: DwgCommandCarrier<ConfigMutation = semio_plugin::NoConfigMutation, DraftMutation = semio_plugin::NoDraftMutation, Transient = semio_plugin::NoTransient, TransientMutation = semio_plugin::NoTransientMutation> + 'static,
{
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn extent(&self, command: &E::Command, _snapshot: &E::Snapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<E>>>) -> Option<usize> {
        E::dwg_command(command).map(|_| 8)
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(std::mem::size_of::<Self>())
    }

    fn reports_progress(&self) -> bool {
        DwgExportKind::of(self.tool_id).is_some()
    }

    fn begin_close(&mut self) {
        self.export = None;
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<E>>, _cx: &mut semio_plugin::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<E>>, semio_plugin::__job::OriginalTurnFailure> {
        let settled: Result<_, Fault> = (|| {
            if self.consumed {
                return Err(Fault::from("stdio-dwg-work-repeated"));
            }
            let command = E::dwg_command(input.command).ok_or_else(|| Fault::from("stdio-dwg-route-mismatch"))?;
            let view = input.context.and_then(|context| context.view_state.as_deref());
            let window = input.context.and_then(|context| context.window_transient.as_ref())
                .filter(|window| window.get::<transient::DwgCanvasTransientOwner>().is_some());
            if view.and_then(canvas_window).is_some() && window.is_none() {
                return Err(Fault::from("stdio-dwg-canvas-transient-unavailable"));
            }
            let session_text = window.and_then(|window| window.get::<transient::DwgCanvasTransientOwner>()).map_or("", |state| state.session.as_str());
            let window_write = |session: &DwgSession| window.map(|window| semio_plugin::WindowTransientMutation::of::<transient::DwgCanvasTransientOwner>(
                window.window_id(), transient::DwgCanvasTransientMutation::Snapshot { transient: transient::DwgCanvasTransient { session: session.encode() } }
            )).into_iter().collect();
            if let Some(kind) = DwgExportKind::of(&command.action) {
                let space = DwgSession::decode(session_text).space;
                let job = self.export.get_or_insert_with(|| DwgExportJob::new(kind));
                let step = canvas::pinned(Some(input.operation.canonical_base_revision), || job.step(&canvas::scene(input.snapshot, space), EXPORT_SLICE));
                let Poll::Ready(file) = step else {
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "stdio-dwg-export", preview: r#"{"en":"Drawing the export","de":"Export wird gezeichnet"}"#.as_bytes() });
                };
                self.export = None;
                self.consumed = true;
                let file = file.map_err(|reason| refuse(&DwgEditorFault::Export(reason)))?;
                let mut emit = emission(interaction::exported(kind, file), None, E::dwg_mutation);
                emit.ui_scope = canvas_scope();
                return Ok(ArtifactCommandWorkStep::Complete(emit));
            }
            self.consumed = true;
            if command.action == "setActiveExample" {
                let id = command.arguments().and_then(|args| DwgArgs(Some(&args)).text("exampleId").map(str::to_string)).unwrap_or_default();
                let mut session = DwgSession::decode(session_text);
                session.reset(0);
                let mut emit: Emit<E::Mutation> = Emit { effects: E::dwg_example(&id), ..Default::default() };
                emit.interaction_writes = emission::<E::Mutation>(DwgOutcome { selection: Some((DwgMerge::Replace, Vec::new())), ..DwgOutcome::default() }, None, E::dwg_mutation).interaction_writes;
                emit.interaction_writes.push(space_write(0));
                return Ok(ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: EphemeralEmit { window_transient: window_write(&session), ..Default::default() } });
            }
            let window_id = window.map(|window| window.window_id());
            let active_tool = view.map(|view| active_gesture(view).unwrap_or_else(|| "select".into()));
            let mut session = DwgSession::decode(session_text);
            let selection: Vec<u64> = input.interaction.selection.get(DOMAIN).map_or_else(Vec::new, |selection| selection.ids.iter().filter_map(|id| id.parse().ok()).collect());
            let shown = session.space;
            let outcome = canvas::pinned(Some(input.operation.canonical_base_revision), || run(input.snapshot, &selection, &mut session, active_tool.as_deref(), command)).map_err(|fault| refuse(&fault))?;
            let canvas_only = CANVAS_ACTIONS.contains(&command.action.as_str()) && outcome.mutations.is_empty() && outcome.selection.is_none() && outcome.requests.is_empty();
            let mut emit = emission(outcome, window_id, E::dwg_mutation);
            if session.space != shown { emit.interaction_writes.push(space_write(session.space)); }
            emit.ui_scope = if canvas_only { canvas_scope() } else { semio_plugin::kernel::UiDirtyScope::Full };
            Ok(ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: EphemeralEmit { window_transient: window_write(&session), ..Default::default() } })
        })();
        settled.map_err(semio_plugin::__job::OriginalTurnFailure::from)
    }
}

/// 🎬️ One canvas window action.
fn canvas_action(id: &str, en: &'static str, de: &'static str, kind: ActionKind) -> ActionDefinition {
    let mut definition = ActionDefinition::bounded_catalog(id, semio_ui_locale::LocalizedLabel::native(en, de), kind);
    definition.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    definition.in_palette = false;
    definition
}

/// 🪟️ The actions only the canvas window dispatches.
pub fn canvas_actions() -> Vec<ActionDefinition> {
    vec![
        canvas_action("canvasPointerDown", "Canvas Pointer Down", "Leinwand-Zeiger gedrückt", ActionKind::Mutation),
        canvas_action("canvasPointerMove", "Canvas Pointer Move", "Leinwand-Zeiger bewegen", ActionKind::View),
        canvas_action("canvasPointerUp", "Canvas Pointer Up", "Leinwand-Zeiger losgelassen", ActionKind::Mutation),
        canvas_action("canvasDoubleClick", "Finish Tool", "Werkzeug abschliessen", ActionKind::Mutation),
        canvas_action("canvasCommitDraft", "Finish Tool", "Werkzeug abschliessen", ActionKind::Mutation),
        canvas_action("canvasDraftBackspace", "Remove Last Point or Delete Selection", "Letzten Punkt entfernen oder Auswahl löschen", ActionKind::Mutation),
        canvas_action("canvasEscape", "Cancel", "Abbrechen", ActionKind::View),
        canvas_action("gestureBack", "Remove Last Point", "Letzten Punkt entfernen", ActionKind::View),
        canvas_action("gestureType", "Type a Value or Command", "Wert oder Befehl eingeben", ActionKind::View),
        canvas_action("engagementInput", "Typed Input", "Eingabe", ActionKind::View),
        canvas_action("engagementSubmit", "Submit Input", "Eingabe übernehmen", ActionKind::Mutation),
        canvas_action("setCamera", "Set Camera", "Kamera festlegen", ActionKind::View),
    ]
}

fn command(id: &str, en: &'static str, de: &'static str, description_en: &'static str, description_de: &'static str, args: Vec<ActionArgDef>) -> CommandDefinition {
    let document = DOCUMENT_ACTIONS.contains(&id);
    let mut definition = CommandDefinition::bounded_catalog(id, semio_ui_locale::LocalizedLabel::native(en, de), if document { "document" } else { "view" }, if document { ActionKind::Mutation } else { ActionKind::View }).with_args(args).describe(label(description_en, description_de));
    definition.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    definition
}

/// 📚️ Every command of the editor.
pub fn commands() -> Vec<CommandDefinition> {
    let text = |id: &str, en: &'static str, de: &'static str| ActionArgDef::text(id, semio_ui_locale::LocalizedLabel::native(en, de)).min_length(0).required();
    let number = |id: &str, en: &'static str, de: &'static str| ActionArgDef::number(id, semio_ui_locale::LocalizedLabel::native(en, de)).required();
    let layer = || text("layer", "Layer Handle", "Layer-Handle");
    let state = || text("value", "State (true or false)", "Zustand (true oder false)");
    let color = || text("color", "Colour (ACI, #rrggbb, bylayer, byblock)", "Farbe (ACI, #rrggbb, bylayer, byblock)");
    let weight = || text("lineweight", "Lineweight (mm, bylayer, byblock, default)", "Linienstärke (mm, bylayer, byblock, default)");
    let name = || text("name", "Name", "Name");
    let none = Vec::new;
    vec![
        command("erase-selection", "Delete", "Löschen", "Deletes the selected objects.", "Löscht die ausgewählten Objekte.", none()),
        command("duplicate-selection", "Duplicate", "Duplizieren", "Copies the selected objects beside themselves.", "Kopiert die ausgewählten Objekte daneben.", none()),
        command("explode-selection", "Explode", "Auflösen", "Splits blocks, polylines and dimensions into their parts.", "Zerlegt Blöcke, Polylinien und Bemaßungen in ihre Teile.", none()),
        command("join-selection", "Join", "Verbinden", "Joins touching lines and arcs into one polyline.", "Verbindet berührende Linien und Bögen zu einer Polylinie.", none()),
        command("reverse-selection", "Reverse Direction", "Richtung umkehren", "Reverses the direction of the selected curves.", "Kehrt die Richtung der ausgewählten Kurven um.", none()),
        command("bring-to-front", "Bring to Front", "Ganz nach vorne", "Draws the selection above everything.", "Zeichnet die Auswahl über allem.", none()),
        command("send-to-back", "Send to Back", "Ganz nach hinten", "Draws the selection below everything.", "Zeichnet die Auswahl unter allem.", none()),
        command("hide-selection", "Hide", "Ausblenden", "Makes the selected objects invisible.", "Blendet die ausgewählten Objekte aus.", none()),
        command("match-properties", "Match Properties", "Eigenschaften übertragen", "Gives the other selected objects the properties of the first.", "Überträgt die Eigenschaften des ersten auf die übrigen ausgewählten Objekte.", none()),
        command("array-rectangular", "Rectangular Array", "Rechteckige Anordnung", "Repeats the selection in rows and columns.", "Wiederholt die Auswahl in Zeilen und Spalten.", vec![number("rows", "Rows", "Zeilen"), number("columns", "Columns", "Spalten"), number("rowSpacing", "Row Spacing", "Zeilenabstand"), number("columnSpacing", "Column Spacing", "Spaltenabstand")]),
        command("array-polar", "Polar Array", "Runde Anordnung", "Repeats the selection around its centre.", "Wiederholt die Auswahl um ihre Mitte.", vec![number("count", "Count", "Anzahl"), number("angle", "Angle (degrees)", "Winkel (Grad)")]),
        command("set-selection-layer", "Move to Layer", "Auf Layer legen", "Moves the selection to a layer.", "Legt die Auswahl auf einen Layer.", vec![layer()]),
        command("set-selection-color", "Set Colour", "Farbe setzen", "Sets the colour of the selection.", "Setzt die Farbe der Auswahl.", vec![color()]),
        command("set-selection-linetype", "Set Linetype", "Linientyp setzen", "Sets the linetype of the selection.", "Setzt den Linientyp der Auswahl.", vec![text("linetype", "Linetype (handle, bylayer, byblock, continuous)", "Linientyp (Handle, bylayer, byblock, continuous)")]),
        command("set-selection-linetype-scale", "Set Linetype Scale", "Linientypfaktor setzen", "Sets the linetype scale of the selection.", "Setzt den Linientypfaktor der Auswahl.", vec![number("value", "Scale", "Faktor")]),
        command("set-selection-lineweight", "Set Lineweight", "Linienstärke setzen", "Sets the lineweight of the selection.", "Setzt die Linienstärke der Auswahl.", vec![weight()]),
        command("set-selection-property", "Set Geometry Value", "Geometriewert setzen", "Sets one typed geometry value of the selection.", "Setzt einen Geometriewert der Auswahl.", vec![text("property", "Property", "Eigenschaft"), text("value", "Value", "Wert")]),
        command("add-layer", "Add Layer", "Layer hinzufügen", "Adds a layer.", "Fügt einen Layer hinzu.", vec![name()]),
        command("rename-layer", "Rename Layer", "Layer umbenennen", "Renames a layer.", "Benennt einen Layer um.", vec![layer(), name()]),
        command("delete-layer", "Delete Layer", "Layer löschen", "Deletes a layer and moves its objects.", "Löscht einen Layer und verschiebt seine Objekte.", vec![layer(), text("moveTo", "Move Objects To", "Objekte verschieben nach")]),
        command("set-current-layer", "Make Layer Current", "Layer aktuell setzen", "New objects are created on this layer.", "Neue Objekte entstehen auf diesem Layer.", vec![layer()]),
        command("set-layer-color", "Set Layer Colour", "Layerfarbe setzen", "Sets the colour of a layer.", "Setzt die Farbe eines Layers.", vec![layer(), color()]),
        command("set-layer-linetype", "Set Layer Linetype", "Layer-Linientyp setzen", "Sets the linetype of a layer.", "Setzt den Linientyp eines Layers.", vec![layer(), text("linetype", "Linetype Handle", "Linientyp-Handle")]),
        command("set-layer-lineweight", "Set Layer Lineweight", "Layer-Linienstärke setzen", "Sets the lineweight of a layer.", "Setzt die Linienstärke eines Layers.", vec![layer(), weight()]),
        command("toggle-layer-on", "Switch Layer On or Off", "Layer ein- oder ausschalten", "Shows or hides a layer.", "Zeigt oder verbirgt einen Layer.", vec![layer(), state()]),
        command("toggle-layer-frozen", "Freeze or Thaw Layer", "Layer frieren oder tauen", "Freezes or thaws a layer.", "Friert oder taut einen Layer.", vec![layer(), state()]),
        command("toggle-layer-locked", "Lock or Unlock Layer", "Layer sperren oder entsperren", "Protects a layer against changes.", "Schützt einen Layer vor Änderungen.", vec![layer(), state()]),
        command("toggle-layer-plottable", "Set Layer Plottable", "Layer plotbar setzen", "Includes a layer in plots or not.", "Nimmt einen Layer in Plots auf oder nicht.", vec![layer(), state()]),
        command("create-block", "Create Block", "Block erstellen", "Turns the selection into a named block.", "Macht aus der Auswahl einen benannten Block.", vec![name()]),
        command("rename-block", "Rename Block", "Block umbenennen", "Renames a block.", "Benennt einen Block um.", vec![text("block", "Block Handle", "Block-Handle"), name()]),
        command("delete-block", "Delete Block", "Block löschen", "Deletes an unused block.", "Löscht einen unbenutzten Block.", vec![text("block", "Block Handle", "Block-Handle")]),
        command("purge-unused", "Purge Unused", "Unbenutztes entfernen", "Removes unused blocks and styles.", "Entfernt unbenutzte Blöcke und Stile.", none()),
        command("add-layout", "Add Layout", "Layout hinzufügen", "Adds a paper layout.", "Fügt ein Papierlayout hinzu.", vec![name()]),
        command("rename-layout", "Rename Layout", "Layout umbenennen", "Renames a layout.", "Benennt ein Layout um.", vec![text("layout", "Layout Handle", "Layout-Handle"), name()]),
        command("delete-layout", "Delete Layout", "Layout löschen", "Deletes a layout.", "Löscht ein Layout.", vec![text("layout", "Layout Handle", "Layout-Handle")]),
        command("select-all-objects", "Select All", "Alles auswählen", "Selects every object of the shown space.", "Wählt alle Objekte des gezeigten Bereichs aus.", none()),
        command("invert-selection", "Invert Selection", "Auswahl umkehren", "Selects everything else.", "Wählt alles andere aus.", none()),
        command("select-similar", "Select Similar", "Ähnliche auswählen", "Selects objects of the same kind and layer.", "Wählt Objekte gleicher Art und gleichen Layers aus.", none()),
        command("find-text", "Find Text", "Text suchen", "Selects and frames the texts that contain the query.", "Wählt und zeigt die Texte, die den Suchbegriff enthalten.", vec![text("query", "Search For", "Suchen nach")]),
        command("zoom-extents", "Zoom Extents", "Alles zeigen", "Frames the whole drawing.", "Zeigt die ganze Zeichnung.", none()),
        command("zoom-selection", "Zoom to Selection", "Auf Auswahl zoomen", "Frames the selection.", "Zeigt die Auswahl.", none()),
        command("toggle-ortho", "Ortho Mode", "Ortho-Modus", "Constrains drawing to horizontal and vertical.", "Beschränkt das Zeichnen auf waagrecht und senkrecht.", none()),
        command("toggle-polar", "Polar Tracking", "Polarfang", "Tracks angles in steps of 45 degrees.", "Verfolgt Winkel in Schritten von 45 Grad.", none()),
        command("toggle-object-snap", "Object Snap", "Objektfang", "Snaps to endpoints, midpoints, centres and intersections.", "Fängt Endpunkte, Mittelpunkte, Zentren und Schnittpunkte.", none()),
        command("toggle-grid-snap", "Grid Snap", "Rasterfang", "Snaps to the grid.", "Fängt das Raster.", none()),
        command("toggle-grid", "Grid", "Raster", "Shows or hides the drawing grid.", "Zeigt oder verbirgt das Zeichenraster.", none()),
        command("toggle-lineweights", "Lineweights", "Linienstärken", "Shows lineweights or crisp hairlines.", "Zeigt Linienstärken oder scharfe Haarlinien.", none()),
        command("cycle-background", "Background", "Hintergrund", "Switches between themed, dark and light background.", "Wechselt zwischen Design-, dunklem und hellem Hintergrund.", none()),
        command("switch-space", "Show Model or Layout", "Modell oder Layout zeigen", "Shows model space or a layout.", "Zeigt den Modellbereich oder ein Layout.", vec![text("space", "Layout Handle (0 = model)", "Layout-Handle (0 = Modell)")]),
        command("open-input", "Type a Value", "Wert eingeben", "Opens the entry line for coordinates and values.", "Öffnet die Eingabezeile für Koordinaten und Werte.", none()),
        command("find-next", "Find Next", "Weitersuchen", "Shows the next text that contains the query.", "Zeigt den nächsten Text mit dem Suchbegriff.", none()),
        command("find-previous", "Find Previous", "Rückwärts suchen", "Shows the previous text that contains the query.", "Zeigt den vorherigen Text mit dem Suchbegriff.", none()),
        command("zoom-in", "Zoom In", "Vergrößern", "Zooms in around the centre.", "Vergrößert um die Mitte.", none()),
        command("zoom-out", "Zoom Out", "Verkleinern", "Zooms out around the centre.", "Verkleinert um die Mitte.", none()),
        command("show-all-hidden", "Show Hidden Objects", "Ausgeblendete einblenden", "Makes every hidden object visible.", "Blendet alle ausgeblendeten Objekte ein.", none()),
        command("isolate-selection", "Isolate", "Isolieren", "Hides everything but the selection.", "Blendet alles außer der Auswahl aus.", none()),
        command("move-layout", "Move Layout Tab", "Layout-Reiter verschieben", "Moves a layout tab left or right.", "Verschiebt einen Layout-Reiter nach links oder rechts.", vec![text("layout", "Layout Handle", "Layout-Handle"), number("by", "Places (negative is left)", "Plätze (negativ ist links)")]),
        command("set-current-color", "Current Colour", "Aktuelle Farbe", "Sets the colour of new objects.", "Setzt die Farbe neuer Objekte.", vec![color()]),
        command("set-current-linetype", "Current Linetype", "Aktueller Linientyp", "Sets the linetype of new objects.", "Setzt den Linientyp neuer Objekte.", vec![text("linetype", "Linetype (handle, bylayer, byblock, continuous)", "Linientyp (Handle, bylayer, byblock, continuous)")]),
        command("set-current-lineweight", "Current Lineweight", "Aktuelle Linienstärke", "Sets the lineweight of new objects.", "Setzt die Linienstärke neuer Objekte.", vec![weight()]),
        command("set-dimension-style", "Current Dimension Style", "Aktueller Bemaßungsstil", "Sets the style of new dimensions.", "Setzt den Stil neuer Bemaßungen.", vec![text("style", "Style Handle", "Stil-Handle")]),
        command("set-dimension-text", "Dimension Text", "Bemaßungstext", "Sets the text new dimensions show instead of their measurement.", "Setzt den Text, den neue Bemaßungen statt ihres Maßes zeigen.", vec![text("value", "Text", "Text")]),
        command("enter-input", "Enter Value", "Wert übernehmen", "Enters x,y, @dx,dy, @distance<angle or a single value.", "Übernimmt x,y, @dx,dy, @Abstand<Winkel oder einen Einzelwert.", vec![text("text", "Input", "Eingabe")]),
        command("set-tool-option", "Set Tool Option", "Werkzeugoption setzen", "Sets sides, radius, distance, height, text or block of the tools.", "Setzt Seiten, Radius, Abstand, Höhe, Text oder Block der Werkzeuge.", vec![text("name", "Option", "Option"), text("value", "Value", "Wert")]),
        command("insert-block", "Insert Block", "Block einfügen", "Arms the insert tool with a block.", "Aktiviert das Einfügen eines Blocks.", vec![text("block", "Block Handle", "Block-Handle")]),
        command("export-svg", "Export as SVG", "Als SVG exportieren", "Downloads the shown space as an SVG picture.", "Lädt den gezeigten Bereich als SVG-Bild herunter.", none()),
        command("export-png", "Export as PNG", "Als PNG exportieren", "Downloads the shown space as a PNG image.", "Lädt den gezeigten Bereich als PNG-Bild herunter.", none()),
        command("export-pdf", "Export as PDF", "Als PDF exportieren", "Downloads the shown space as a one-page PDF.", "Lädt den gezeigten Bereich als einseitiges PDF herunter.", none()),
        command("export-dxf", "Export as DXF", "Als DXF exportieren", "Downloads the shown space as a DXF drawing with blocks and hatches.", "Lädt den gezeigten Bereich als DXF-Zeichnung mit Blöcken und Schraffuren herunter.", none()),
        command(interaction::SAVE_COPY_ACTION, "Save Copy Without Missing Content", "Kopie ohne fehlende Inhalte speichern", "Downloads a DWG copy without the content that could not be loaded from the file.", "Lädt eine DWG-Kopie ohne die Inhalte herunter, die nicht aus der Datei geladen werden konnten.", none()),
    ]
}

/// 🧰️ Window-local navigation and measurement modes.
pub const UTILITY_IDS: &[&str] = &["select", "pan", "zoom-window", "measure-distance", "measure-area", "measure-angle"];

/// 🛠️ Drawing and modification tools belong to the app.
pub fn is_app_tool(id: &str) -> bool {
    interaction::TOOLS.contains(&id) && !UTILITY_IDS.contains(&id)
}

/// 🛠️ App tools in rail order.
pub fn tools() -> Vec<semio_plugin::ToolDefinition> {
    interaction::TOOLS.iter().copied().filter(|id| is_app_tool(id)).map(|id| {
        let (en, de, icon, keys) = labels::tool(id);
        semio_plugin::ToolDefinition { id: id.into(), label: label(en, de), icon_id: icon.into(), keys: keys.map(str::to_string), run: None }
    }).collect()
}

/// 🧰️ The canvas utilities in rail order.
pub fn utilities() -> Vec<semio_plugin::UtilityDefinition> {
    UTILITY_IDS.iter().map(|&id| {
        let (en, de, icon, keys) = labels::tool(id);
        let (group, category) = match id {
            "select" | "pan" | "zoom-window" => ("Select", semio_plugin::UtilityCategory::Selection),
            "move" | "copy" | "rotate" | "scale" | "mirror" | "offset" | "trim" | "extend" | "fillet" | "chamfer" | "break" | "align" => ("Modify", semio_plugin::UtilityCategory::Utilities),
            "measure-distance" | "measure-area" | "measure-angle" => ("Measure", semio_plugin::UtilityCategory::Utilities),
            _ => ("Draw", semio_plugin::UtilityCategory::Utilities),
        };
        semio_plugin::UtilityDefinition { keys: keys.map(str::to_string), group: Some(group.into()), category: Some(category), allows_actions_while_active: true, ..semio_plugin::UtilityDefinition::new(id, label(en, de), icon) }
    }).collect()
}

/// ⌨️ Keyboard shortcuts beyond the framework's undo, redo and clipboard.
pub const KEYBINDINGS: &[(&str, &str)] = &[
    ("escape", "canvasEscape"), ("enter", "canvasCommitDraft"), ("delete", "erase-selection"), ("backspace", "canvasDraftBackspace"), ("space", "gestureType"), ("=", "zoom-in"), ("-", "zoom-out"),
    ("mod+a", "select-all-objects"), ("mod+d", "duplicate-selection"), ("mod+i", "invert-selection"), ("mod+shift+s", "select-similar"), ("mod+e", "explode-selection"), ("mod+j", "join-selection"),
    ("shift+1", "zoom-extents"), ("shift+2", "zoom-selection"), ("f3", "toggle-object-snap"), ("f7", "toggle-grid"), ("f8", "toggle-ortho"), ("f9", "toggle-grid-snap"), ("f10", "toggle-polar"),
    ("mod+shift+]", "bring-to-front"), ("mod+shift+[", "send-to-back"),
];

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
