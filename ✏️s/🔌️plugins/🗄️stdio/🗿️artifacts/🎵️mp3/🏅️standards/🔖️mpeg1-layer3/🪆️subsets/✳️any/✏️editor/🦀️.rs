//! ✏️ `mp3` editor (any) — `ArtifactEditor` surface built on the frozen
//! `MediaWindowKit` window kit (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.6).
//! Keeps the native media preview while retained Details actions publish typed artifact mutations; playback position remains ephemeral host state.
//! MUST NOT be reached by the sibling `viewer` module (`policyViewerPurityBreaches`).

use crate::editor::mp3::modes::edit;
use crate::editor::mp3::modes::edit::windows::main;
use crate::standards::mpeg1_layer3::subsets::any::schema::mutations::{patch_frames, Mp3Mutation};

use crate::standards::mpeg1_layer3::subsets::any::schema::snapshot::Mp3Snapshot;
use crate::{MP3_DIALECT, STDIO_MP3_DOCUMENT_SCHEMA};
use semio_framework_2d_compute::EngineHandles;
use semio_plugin::retained_command::{ArtifactRetainedCommandInputs, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::AppOperationContext;
use semio_plugin::ActionArgDef;
use semio_plugin::ActionKind;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactOwnedToolJobFactory;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactStoreInitializationJob;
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
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
use semio_plugin::ToolExecutionContract;
use semio_plugin::ToolFactoryKey;
use semio_plugin::ToolJobFactory;
use semio_plugin::ToolJobFactoryError;
use semio_plugin::ToolOperationSpec;
use semio_ui_locale::Label;
use semio_s_artifact_stdio_contract::editing;

//#region 🔖️Command
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
pub enum Mp3EditCommand {
    /// 🎬️ Navbar example picker payload.
    SetActiveExample {
        example_id: String,
    },
    /// ✂️ Cuts the whole frames of a half-open `start-end` range as one revision-guarded history step.
    CutFrames {
        revision: String,
        value: String,
    },
    EditSnapshot {
        event: editing::SnapshotEditEvent,
    },
}

impl protocol::OpBinary for Mp3EditCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = STDIO_MP3_DOCUMENT_SCHEMA_COMMAND_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(semio_framework_pack_json::to_json_string(self).into_bytes())
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let parsed = semio_framework_pack_json::parse_bytes(bytes, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| protocol::ProtocolError::Malformed { what: "mp3-edit-command", offset: 0, detail: error.to_string() })?;
        <Self as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(&parsed)).map_err(|error| protocol::ProtocolError::Malformed { what: "mp3-edit-command", offset: 0, detail: error.to_string() })
    }
}
//#endregion 🔖️Command

pub const CUT_FRAMES_ACTION_ID: &str = "cut-frames";
const STDIO_MP3_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS: &[&str] = &[semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, CUT_FRAMES_ACTION_ID];
const STDIO_MP3_DOCUMENT_SCHEMA_COMMAND_TOOL_IDS: &[&str] = &[
    semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
    CUT_FRAMES_ACTION_ID,
    editing::SET_SNAPSHOT_VALUE_ACTION_ID,
    editing::INSERT_SNAPSHOT_VALUE_ACTION_ID,
    editing::REMOVE_SNAPSHOT_VALUE_ACTION_ID,
    editing::MOVE_SNAPSHOT_VALUE_ACTION_ID,
    editing::RENAME_SNAPSHOT_KEY_ACTION_ID,
    editing::REPLACE_SNAPSHOT_SOURCE_ACTION_ID,
];
const STDIO_MP3_DOCUMENT_SCHEMA_EXAMPLE_SCHEMA: &str = "stdio.mp3.tool-command.v1";
const STDIO_MP3_DOCUMENT_SCHEMA_EXAMPLE_BYTES: usize = 8_192;
const STDIO_MP3_DOCUMENT_SCHEMA_EXAMPLE_CONTRACT: ArtifactToolPublicationContract = ArtifactToolPublicationContract { tool_id: semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::HostOnly] };
const STDIO_MP3_CUT_FRAMES_CONTRACT: ArtifactToolPublicationContract = ArtifactToolPublicationContract { tool_id: CUT_FRAMES_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] };
fn mp3_editor_example_snapshot(example_id: &str) -> Mp3Snapshot {
    if example_id == crate::examples::demo::ID {
        <Mp3Snapshot as pack::snapshot::ArtifactDsl>::parse_dsl(crate::examples::demo::PRIMARY_TEXT).unwrap_or_default()
    } else {
        Mp3Snapshot::default()
    }
}
fn mp3_editor_command_id(command: &Mp3EditCommand) -> &'static str {
    if let Mp3EditCommand::EditSnapshot { event } = command {
        return event.action_id();
    }
    match command {
        Mp3EditCommand::SetActiveExample { .. } => semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
        Mp3EditCommand::CutFrames { .. } => CUT_FRAMES_ACTION_ID,
        _ => "other",
    }
}
fn mp3_editor_command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<Mp3EditCommand, Fault> {
    if editing::is_snapshot_edit_action(action) {
        return editing::snapshot_edit_event_from_action(action, args).and_then(|event| event.map(|event| Mp3EditCommand::EditSnapshot { event }).ok_or_else(|| Fault::from(format!("action '{action}' is not a snapshot edit"))));
    }
    match action {
        CUT_FRAMES_ACTION_ID => Ok(Mp3EditCommand::CutFrames { revision: semio_s_artifact_stdio_contract::window_kit_required_text_argument(args, "revision")?, value: semio_s_artifact_stdio_contract::window_kit_required_text_argument(args, "value")? }),
        semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID => Ok(Mp3EditCommand::SetActiveExample { example_id: semio_s_artifact_stdio_contract::example_id_argument(args, "") }),
        _ => Err(Fault::from(format!("action '{action}' is not setActiveExample"))),
    }
}
fn mp3_editor_retained_extent(command: &Mp3EditCommand, _snapshot: &Mp3Snapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    matches!(command, Mp3EditCommand::SetActiveExample { .. } | Mp3EditCommand::CutFrames { .. }).then_some(1)
}
/// ✂️ Parses a half-open frame range written `start-end`, both counted in whole MPEG frames.
pub(crate) fn parse_frame_range(value: &str) -> Result<(usize, usize), Fault> {
    let invalid = || Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.mp3.frame-range"), "Frame range must be written start-end with whole frame numbers. / Der Framebereich muss als Start-Ende mit ganzen Framenummern geschrieben werden.");
    let whole = |text: &str| Some(text.trim()).filter(|text| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())).and_then(|text| text.parse::<usize>().ok());
    let (start, end) = value.trim().split_once('-').ok_or_else(invalid)?;
    Ok((whole(start).ok_or_else(invalid)?, whole(end).ok_or_else(invalid)?))
}
/// ✂️ The one patch that removes the frames `start-end` of `snapshot`, or why the range is refused.
pub(crate) fn cut_frames_mutation(snapshot: &Mp3Snapshot, value: &str) -> Result<Mp3Mutation, Fault> {
    let (start, end) = parse_frame_range(value)?;
    if start >= end || end > snapshot.frames.len() {
        return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.mp3.frame-range"), format!("Frame range {start}-{end} must satisfy 0 <= start < end <= {}", snapshot.frames.len())));
    }
    Ok(Mp3Mutation::PatchFrames(patch_frames::PatchFrames { index: start as u64, remove_count: (end - start) as u64, frames: Vec::new() }))
}
/// ✂️ The localized `cut-frames` command: a revision-guarded frame-range cut reachable from the command palette.
pub(crate) fn cut_frames_command() -> semio_plugin::CommandDefinition {
    let mut action = semio_plugin::CommandDefinition::bounded_catalog(CUT_FRAMES_ACTION_ID, semio_ui_locale::LocalizedLabel::native("Cut frames", "Frames ausschneiden"), "document", ActionKind::Mutation).destructive().describe(semio_ui_locale::LocalizedLabel::native("Removes the given range of MPEG frames, written as start-end; needs the current document revision.", "Entfernt den angegebenen Bereich von MPEG-Frames, als Start-Ende notiert; benötigt die aktuelle Dokumentrevision.")).with_args([
        ActionArgDef::document_revision("revision", semio_ui_locale::LocalizedLabel::native("Document revision", "Dokumentrevision")),
        ActionArgDef::text("value", semio_ui_locale::LocalizedLabel::native("Frame range (start-end)", "Framebereich (Start-Ende)")).required(),
    ]);
    action.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    action
}
fn mp3_editor_retained_reduce(
    command: &Mp3EditCommand,
    _snapshot: &Mp3Snapshot,
    _config: &NoConfig,
    _history: &semio_plugin::HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Mp3Editor>>>,
    operation: &AppOperationContext,
) -> Result<Emit<Mp3Mutation, NoConfigMutation, NoDraftMutation>, Fault> {
    match command {
        Mp3EditCommand::CutFrames { revision, value } => {
            if *revision != semio_s_artifact_stdio_contract::window_kit_canonical_revision(operation.canonical_base_revision) {
                return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.mp3.cut-conflict"), "The MP3 document changed before this frame cut was applied. / Das MP3-Dokument wurde vor dem Frameschnitt geändert."));
            }
            Ok(Emit { artifact_mutations: vec![cut_frames_mutation(_snapshot, value)?], ..Default::default() })
        }
        Mp3EditCommand::SetActiveExample { example_id } => Ok(Emit { effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&mp3_editor_example_snapshot(example_id), STDIO_MP3_DOCUMENT_SCHEMA)], ..Default::default() }),
        _ => Err(Fault::from("stdio-example-retained-route-mismatch")),
    }
}
struct Mp3EditorExampleFactory {
    keys: Vec<ToolFactoryKey>,
}
impl Mp3EditorExampleFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: STDIO_MP3_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}
impl ToolJobFactory for Mp3EditorExampleFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Mp3Editor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Mp3Editor>>;
    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        STDIO_MP3_DOCUMENT_SCHEMA_EXAMPLE_SCHEMA
    }
    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> ToolExecutionContract {
        ToolExecutionContract::bounded_first_step(STDIO_MP3_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 64, 1, 65_536, 7_500)
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: STDIO_MP3_DOCUMENT_SCHEMA_EXAMPLE_BYTES, checkpoint_resume: false);
}
impl ArtifactOwnedToolJobFactory for Mp3EditorExampleFactory {
    type Owner = EditorApp<Mp3Editor>;
    const TOOL_IDS: &'static [&'static str] = STDIO_MP3_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = STDIO_MP3_DOCUMENT_SCHEMA;

    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[STDIO_MP3_DOCUMENT_SCHEMA_EXAMPLE_CONTRACT, STDIO_MP3_CUT_FRAMES_CONTRACT];
}
//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct Mp3Editor;

impl ArtifactEditor for Mp3Editor {
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![crate::examples::demo::source()]
    }
    type Snapshot = Mp3Snapshot;
    type Mutation = Mp3Mutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = Mp3EditCommand;

    const DIALECT: Dialect = MP3_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = STDIO_MP3_DOCUMENT_SCHEMA;

    fn natural_file_codec() -> Option<semio_plugin::NaturalFileCodec> {
        Some(semio_plugin::NaturalFileCodec { format_kind: "s.stdio.mp3@mpeg1-layer3", extension: ".mp3", media_type: "audio/mpeg", binary: true })
    }

    fn encode_natural_file(snapshot: &Self::Snapshot) -> Result<Vec<u8>, semio_plugin::MediaError> {
        if snapshot.frames.is_empty() {
            return Err(semio_plugin::MediaError::Payload("artifact:natural".into(), "MPEG-1 Layer III requires at least one audio frame".into()));
        }
        let bytes = crate::standards::mpeg1_layer3::subsets::any::io::encode_mp3(snapshot).map_err(|error|semio_plugin::MediaError::Payload("artifact:natural".into(),error))?;
        let reopened = crate::standards::mpeg1_layer3::subsets::any::io::decode_mp3(&bytes).map_err(|error| semio_plugin::MediaError::Payload("artifact:natural".into(), error))?;
        if reopened == *snapshot {
            Ok(bytes)
        } else {
            Err(semio_plugin::MediaError::Payload("artifact:natural".into(), "MP3 snapshot is not exactly representable".into()))
        }
    }

    fn decode_natural_file(bytes: &[u8]) -> Result<Self::Snapshot, semio_plugin::MediaError> {
        let snapshot = crate::standards::mpeg1_layer3::subsets::any::io::decode_mp3(bytes).map_err(|error| semio_plugin::MediaError::Payload("artifact:natural".into(), error))?;
        if snapshot.frames.is_empty() {
            Err(semio_plugin::MediaError::Payload("artifact:natural".into(), "MPEG-1 Layer III requires at least one audio frame".into()))
        } else {
            Ok(snapshot)
        }
    }

    fn import_media(port: &str, media: &semio_plugin::app::Media, _doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, semio_plugin::MediaError> {
        semio_s_artifact_stdio_contract::import_media_as_load::<Self>(port, media)
    }

    semio_s_artifact_stdio_contract::snapshot_editing_bounded_first_step_tool_proofs! {
        owner: EditorApp<Mp3Editor>,
        owner_file: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/🏅️standards/🔖️mpeg1-layer3/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.stdio.mp3@mpeg1-layer3/*#editor",
        artifact_schema: "stdio.mp3",
        factory: "Mp3EditorExampleFactory",
        factory_type: Mp3EditorExampleFactory,
        contract: ToolExecutionContract::bounded_first_step(STDIO_MP3_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 64, 1, 65_536, 7_500),
        tools: ["setActiveExample", "cut-frames"]
    }
    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        registry.register(Mp3EditorExampleFactory::new(registry.controller_id()))?;
        editing::register_snapshot_edit_tool_factory::<Self>(registry)?;
        registry.register(crate::standards::mpeg1_layer3::subsets::any::io::playback::Mp3MediaExportJobFactory::<EditorApp<Self>>::new(registry.controller_id()))
    }
    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if editing::is_snapshot_edit_action(&original.tool_id) {
            return editing::build_snapshot_edit_tool_job::<Self>(request, output, cx);
        }
        if !STDIO_MP3_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if mp3_editor_command_id(&original.command) != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "stdio-example-tool-mismatch").into());
        }
        let tool: &'static str = STDIO_MP3_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS.iter().copied().find(|id| *id == original.tool_id).ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "stdio-example-tool-unknown"))?;
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, mp3_editor_command_id, STDIO_MP3_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 1, false, |request| BoundedArtifactCommandWork::new(tool, mp3_editor_retained_reduce, mp3_editor_retained_extent))
    }
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }
    fn build_document_store_initialization_job(
        envelope: store::os_store::store_schema::ArtifactEnvelope<Self::Snapshot, Self::Mutation>,
        operation: semio_framework_job::OperationId,
        generation: semio_framework_job::Generation,
        actor: protocol::ActorId,
    ) -> Result<ArtifactStoreInitializationJob<Self::Snapshot, Self::Mutation>, store::os_store::store_schema::ArtifactEnvelope<Self::Snapshot, Self::Mutation>> {
        Ok(semio_plugin::bounded_document_store_initialization_job::<_,_,::semio_os_kernel::os_store::document_store_owners::BoundedDocumentStoreOwnerProducer>(envelope, STDIO_MP3_DOCUMENT_SCHEMA, operation, generation, actor))
    }
    fn command_id(command: &Self::Command) -> &'static str {
        mp3_editor_command_id(command)
    }
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        mp3_editor_command_from_action(action, args)
    }

    fn reference_birth()->Option<fn()->Result<Self::Snapshot,semio_plugin::Fault>>{Some(||{
        Ok(Mp3Snapshot::default())
    })}

    fn io() -> Option<semio_plugin::AppIo> {
        Some(crate::standards::mpeg1_layer3::subsets::any::io::playback::app_io())
    }

    fn build_media_export_job(request:&mut Option<semio_plugin::ArtifactMediaExportJobRequest<EditorApp<Self>>>,body:&mut Option<Box<dyn semio_plugin::ArtifactReservedJob+Send>>,construction:&mut semio_plugin::MediaConstruction,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        use crate::standards::mpeg1_layer3::subsets::any::io::playback;
        if request.as_ref().is_some_and(|source|source.port!=playback::PORT_ID||source.tool_id!=playback::TOOL_ID){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"Stdio media source requires its exact published output port").into())}
        playback::Mp3PlaybackExportJob::admit_original(request,body,construction,cx)
    }



    fn handle(
        command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, Fault> {
        match command {
            Mp3EditCommand::EditSnapshot { event } => <Self as editing::SnapshotEditingEditor>::snapshot_edit_emit(event, _doc.snapshot),
            Mp3EditCommand::CutFrames { .. } => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.mp3.cut-conflict"), "A frame cut is revision-guarded and only runs through its retained command route. / Ein Frameschnitt ist revisionsgebunden und läuft nur über seine Befehlsroute.")),
            Mp3EditCommand::SetActiveExample { example_id } => Ok(Emit { effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&mp3_editor_example_snapshot(example_id), STDIO_MP3_DOCUMENT_SCHEMA)], ..Default::default() }),
        }
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        match body_key {
            main::BODY_KEY => main::render(doc.snapshot, view_state.locale, semio_s_artifact_stdio_contract::media_transport_resource(doc, "s.stdio.mp3@mpeg1-layer3/*#editor"), doc.render_operation().map(|operation| semio_s_artifact_stdio_contract::window_kit_canonical_revision(operation.canonical_base_revision))).map(semio_plugin::built_to_component_tree),
            editing::ARTIFACT_TREE_BODY_KEY => editing::render_artifact_tree_snapshot(doc, view_state, "s.stdio.mp3@mpeg1-layer3/*#editor").map(semio_plugin::built_to_component_tree),
            editing::SNAPSHOT_DETAILS_BODY_KEY => editing::render_snapshot_details(doc, view_state.locale, "s.stdio.mp3@mpeg1-layer3/*#editor", &semio_plugin::TreeWindows::for_body(view_state, editing::SNAPSHOT_DETAILS_BODY_KEY))
                .map(semio_plugin::built_to_component_tree),
            editing::SNAPSHOT_SOURCE_BODY_KEY => editing::render_snapshot_source(doc, view_state.locale)
                .map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Editor

impl editing::SnapshotEditingEditor for Mp3Editor {
    fn snapshot_edit_event(command: &Self::Command) -> Option<&editing::SnapshotEditEvent> {
        match command {
            Mp3EditCommand::EditSnapshot { event } => Some(event),
            _ => None,
        }
    }
    fn snapshot_edit_rules() -> &'static editing::EditRules {
        &crate::editor::mp3::edit_rules::EDIT_RULES
    }
}

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_mp3_editor() -> semio_plugin::AppDefinition {
    let builder = Editor::builder(MP3_DIALECT)
        .document(["semio", "mp3"])
        .icon_id("play")
        .mode_def(edit::definition())
        .default_mode_id(edit::MODE_ID)
        .window_kind_def(main::definition())
        .window_kind_def(editing::snapshot_details_window_definition()).window_kind_def(editing::snapshot_source_window_definition())
        .default_layout(semio_s_artifact_stdio_contract::editing::snapshot_details_split_layout(main::WINDOW_KIND_ID))
        .command(semio_s_artifact_stdio_contract::set_active_example_command())
        .command_args(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_s_artifact_stdio_contract::set_active_example_args(&[(crate::examples::demo::ID, crate::examples::demo::label())], crate::examples::demo::ID))
        .action_destructive(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID)
        .action_describe(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_s_artifact_stdio_contract::set_active_example_description())
        .action_interactive_job(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, InteractiveJobClassification::Migrated)
        .command(cut_frames_command());
    editing::snapshot_edit_commands_with(builder).build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests

//#endregion 🧪️Tests

//#region 🧩️ArtifactItems9
pub mod artifact_items_9 {
use crate::{definition};
use crate::{formats};
use crate::{STDIO_MP3_DOCUMENT_SCHEMA};
use crate::{artifact_kind};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
pub use crate::standards::mpeg1_layer3::subsets::any::schema::mutations::Mp3Mutation;
pub use crate::standards::mpeg1_layer3::subsets::any::schema::snapshot::Mp3Snapshot;

//#region 🔖️Declaration
/// 🔖️ This artifact's declaration (ticket 26/08/12/ARTIFACTS-ONLY-PLUGIN-ARCHITECTURE g5) — replaces
/// the side-effecting `crate::standards::mpeg1_layer3::engine::register()` call the
/// plugin root used to make imperatively. `.composers(...)` reaches this subset's `🚪️io`-level
/// `io_registry` (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES dissolved the old
/// `⚙️engine`; the registry moved to `🚪️io`, distinct from this file's own `🚪️DerivedIoRegistry`
/// shadow, whose `entries()` returns `&[&ComposerEntry]` — the wrong type for `.composers()`, which
/// wants `&'static [ComposerEntry]`) by its fully qualified path, per the silent-rebind hazard this
/// ticket calls out. `.document_codec_bare::<Mp3Snapshot, Mp3Mutation>(...)` folds in what
/// `subsets::any::io::register()`'s `store::os_store::codec_registry::register_document_codec(store::artifact_codec::<..>())`
/// call did — mp3 is a headless stdio artifact with no `ArtifactApp` to bind `.document_codec::<A>()`
/// to.
/// 🧩️ Binds this executable root to its sole schema-owned definition.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn assembly() -> Result<semio_s_artifact_stdio_contract::ArtifactAssembly, semio_plugin::PluginAssemblyError> {
    semio_s_artifact_stdio_contract::runtime_assembly("mp3", definition()?, declaration)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn declaration(definition: semio_plugin::ArtifactDefinition) -> Result<semio_plugin::ArtifactDeclaration, semio_plugin::ArtifactDefinitionError> {
    let formats = formats()?;
    semio_plugin::ArtifactDeclaration::builder(definition)
        .schema(crate::standards::mpeg1_layer3::subsets::any::schema::mp3_artifact_schema_descriptor())
        .formats(formats)
        .snapshot_inference::<crate::standards::mpeg1_layer3::subsets::any::schema::inferences::Mp3Inference, _>(crate::standards::mpeg1_layer3::subsets::any::schema::inferences::mp3_artifact_inference_descriptor())
        .composers(crate::standards::mpeg1_layer3::subsets::any::io::io_registry::entries())
        .document_codec_bare::<Mp3Snapshot, Mp3Mutation>(STDIO_MP3_DOCUMENT_SCHEMA, Dialect { artifact_kind: "s.stdio.mp3", standard: StandardId("mpeg1-layer3"), subset: SubsetId("*") })
        .try_build()
}
//#endregion 🔖️Declaration
}
//#endregion 🧩️ArtifactItems9

//#region 🧩️ArtifactItems10
pub mod artifact_items_10 {
use crate::{ARTIFACT_DEFINITION_SCHEMA};
use crate::{definition};
use crate::{assembly};
use crate::{formats};
use crate::{native_codecs};

pub fn contribution() -> semio_s_artifact_stdio_contract::ArtifactContribution {
    semio_s_artifact_stdio_contract::ArtifactContribution { definition_constraint: None, identity: "mp3", schema: ARTIFACT_DEFINITION_SCHEMA, definition, assembly, formats, native_codecs }
}
}
//#endregion 🧩️ArtifactItems10

//#region 🧩️ArtifactItems11
pub mod artifact_items_11 {
use crate::{artifact_kind};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};

//#region 🔖️Dialect
/// 🪪️ Surface coordinate(s) for this artifact — `artifact_kind` matches the schema descriptor
/// id above verbatim (never guessed); `standard`/`subset` match this file's own on-disk
/// `🏅️standards/🔖️.../🪆️subsets/✳️...` location. Lives at the artifact root (not under
/// `editor`/`viewer`) so a viewer file can read it without ever importing through the
/// sibling `editor` module.
pub const MP3_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.mp3", standard: StandardId("mpeg1-layer3"), subset: SubsetId("*") };
//#endregion 🔖️Dialect
}
//#endregion 🧩️ArtifactItems11

#[cfg(test)]
mod artifact_tree_contract {
    /// 🧪️ The manifest declares the artifact tab and the editor renders its tree of entity rows.
    #[test]
    fn declares_the_artifact_tab_and_renders_a_non_empty_entity_tree() {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let definition = super::create_mp3_editor();
        let tree = semio_s_artifact_stdio_contract::editing::check_artifact_tree_contract::<super::Mp3Editor>(&definition, &(<super::Mp3Editor as semio_plugin::ArtifactEditor>::reference_birth().expect("reference birth"))().expect("reference document")).unwrap_or_else(|reason| panic!("{reason}"));
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|reason| panic!("artifact tree projection: {reason}"));
        semio_plugin::artifact_app_laws::assert_artifact_panel_tree(&definition, &projection);
    }
}
