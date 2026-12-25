//! ✏️ `avi` editor (any) — `ArtifactEditor` surface built on the frozen
//! `MediaWindowKit` window kit (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.6).
//! Keeps the native media preview while retained Details actions publish typed artifact mutations; playback position remains ephemeral host state.
//! MUST NOT be reached by the sibling `viewer` module (`policyViewerPurityBreaches`).

use crate::editor::avi::modes::edit;
use crate::editor::avi::modes::edit::windows::main;
use crate::standards::v1_0::subsets::any::schema::mutations::{remove_chunk, AviMutation};

use crate::standards::v1_0::subsets::any::schema::snapshot::AviSnapshot;
use crate::{AVI_DIALECT, STDIO_AVI_DOCUMENT_SCHEMA};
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
pub enum AviEditCommand {
    /// 🎬️ Navbar example picker payload.
    SetActiveExample {
        example_id: String,
    },
    /// ✂️ Cuts the whole units of a half-open `start-end` range as one revision-guarded history step.
    CutFrames {
        revision: String,
        value: String,
    },
    EditSnapshot {
        event: editing::SnapshotEditEvent,
    },
}

impl protocol::OpBinary for AviEditCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = STDIO_AVI_DOCUMENT_SCHEMA_COMMAND_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(semio_framework_pack_json::to_json_string(self).into_bytes())
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let parsed = semio_framework_pack_json::parse_bytes(bytes, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| protocol::ProtocolError::Malformed { what: "avi-edit-command", offset: 0, detail: error.to_string() })?;
        <Self as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(&parsed)).map_err(|error| protocol::ProtocolError::Malformed { what: "avi-edit-command", offset: 0, detail: error.to_string() })
    }
}
//#endregion 🔖️Command

pub const CUT_FRAMES_ACTION_ID: &str = "cut-frames";
const STDIO_AVI_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS: &[&str] = &[semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, CUT_FRAMES_ACTION_ID];
const STDIO_AVI_DOCUMENT_SCHEMA_COMMAND_TOOL_IDS: &[&str] = &[
    semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
    CUT_FRAMES_ACTION_ID,
    editing::SET_SNAPSHOT_VALUE_ACTION_ID,
    editing::INSERT_SNAPSHOT_VALUE_ACTION_ID,
    editing::REMOVE_SNAPSHOT_VALUE_ACTION_ID,
    editing::MOVE_SNAPSHOT_VALUE_ACTION_ID,
    editing::RENAME_SNAPSHOT_KEY_ACTION_ID,
    editing::REPLACE_SNAPSHOT_SOURCE_ACTION_ID,
];
const STDIO_AVI_DOCUMENT_SCHEMA_EXAMPLE_SCHEMA: &str = "stdio.avi.tool-command.v1";
const STDIO_AVI_DOCUMENT_SCHEMA_EXAMPLE_BYTES: usize = 8_192;
const STDIO_AVI_DOCUMENT_SCHEMA_EXAMPLE_CONTRACT: ArtifactToolPublicationContract = ArtifactToolPublicationContract { tool_id: semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::HostOnly] };
const STDIO_AVI_CUT_FRAMES_CONTRACT: ArtifactToolPublicationContract = ArtifactToolPublicationContract { tool_id: CUT_FRAMES_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] };
fn avi_editor_example_snapshot(example_id: &str) -> AviSnapshot {
    if example_id == crate::examples::demo::ID {
        <AviSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(crate::examples::demo::PRIMARY_TEXT).unwrap_or_default()
    } else {
        AviSnapshot::default()
    }
}
fn avi_editor_command_id(command: &AviEditCommand) -> &'static str {
    if let AviEditCommand::EditSnapshot { event } = command {
        return event.action_id();
    }
    match command {
        AviEditCommand::SetActiveExample { .. } => semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
        AviEditCommand::CutFrames { .. } => CUT_FRAMES_ACTION_ID,
        _ => "other",
    }
}
fn avi_editor_command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<AviEditCommand, Fault> {
    if editing::is_snapshot_edit_action(action) {
        return editing::snapshot_edit_event_from_action(action, args).and_then(|event| event.map(|event| AviEditCommand::EditSnapshot { event }).ok_or_else(|| Fault::from(format!("action '{action}' is not a snapshot edit"))));
    }
    match action {
        CUT_FRAMES_ACTION_ID => Ok(AviEditCommand::CutFrames { revision: semio_s_artifact_stdio_contract::window_kit_required_text_argument(args, "revision")?, value: semio_s_artifact_stdio_contract::window_kit_required_text_argument(args, "value")? }),
        semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID => Ok(AviEditCommand::SetActiveExample { example_id: semio_s_artifact_stdio_contract::example_id_argument(args, "") }),
        _ => Err(Fault::from(format!("action '{action}' is not setActiveExample"))),
    }
}
fn avi_editor_retained_extent(command: &AviEditCommand, _snapshot: &AviSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    matches!(command, AviEditCommand::SetActiveExample { .. } | AviEditCommand::CutFrames { .. }).then_some(1)
}
/// ✂️ Parses a half-open range written `start-end`, both counted in whole units.
pub(crate) fn parse_cut_range(value: &str) -> Result<(usize, usize), Fault> {
    let invalid = || Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.avi.cut-range"), "Range must be written start-end with whole numbers. / Der Bereich muss als Start-Ende mit ganzen Zahlen geschrieben werden.");
    let whole = |text: &str| Some(text.trim()).filter(|text| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())).and_then(|text| text.parse::<usize>().ok());
    let (start, end) = value.trim().split_once('-').ok_or_else(invalid)?;
    Ok((whole(start).ok_or_else(invalid)?, whole(end).ok_or_else(invalid)?))
}
/// ✂️ The removals of the chunks `start-end` of the first stream as one run at one stable index, or why the range is refused.
pub(crate) fn cut_range_mutations(snapshot: &AviSnapshot, value: &str) -> Result<Vec<AviMutation>, Fault> {
    let (start, end) = parse_cut_range(value)?;
    let chunks = snapshot.streams.first().map_or(0, |stream| stream.chunks.len());
    if start >= end || end > chunks {
        return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.avi.cut-range"), format!("Chunk range {start}-{end} must satisfy 0 <= start < end <= {chunks}. / Der Chunkbereich {start}-{end} muss 0 <= Start < Ende <= {chunks} erfüllen.")));
    }
    Ok((start..end).map(|_| AviMutation::RemoveChunk(remove_chunk::RemoveChunk { stream_index: 0, index: start })).collect())
}
/// ✂️ The localized `cut-frames` command: a revision-guarded range cut dispatched by the transport trim.
pub(crate) fn cut_frames_command() -> semio_plugin::CommandDefinition {
    let mut action = semio_plugin::CommandDefinition::bounded_catalog(CUT_FRAMES_ACTION_ID, semio_ui_locale::LocalizedLabel::native("Cut range", "Bereich ausschneiden"), "document", ActionKind::Mutation).destructive().describe(semio_ui_locale::LocalizedLabel::native("Cuts the video to the given frame range, written as start-end, and discards all frames outside that range.", "Schneidet das Video auf den angegebenen, als Start-Ende notierten Framebereich zu und verwirft alle Frames außerhalb.")).with_args([
        ActionArgDef::document_revision("revision", semio_ui_locale::LocalizedLabel::native("Document revision", "Dokumentrevision")),
        ActionArgDef::text("value", semio_ui_locale::LocalizedLabel::native("Range (start-end)", "Bereich (Start-Ende)")).required(),
    ]);
    action.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    action
}
fn avi_editor_retained_reduce(
    command: &AviEditCommand,
    _snapshot: &AviSnapshot,
    _config: &NoConfig,
    _history: &semio_plugin::HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<AviEditor>>>,
    operation: &AppOperationContext,
) -> Result<Emit<AviMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    match command {
        AviEditCommand::CutFrames { revision, value } => {
            if *revision != semio_s_artifact_stdio_contract::window_kit_canonical_revision(operation.canonical_base_revision) {
                return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.avi.cut-conflict"), "The document changed before this cut was applied. / Das Dokument wurde vor dem Schnitt geändert."));
            }
            Ok(Emit { artifact_mutations: cut_range_mutations(_snapshot, value)?, ..Default::default() })
        }
        AviEditCommand::SetActiveExample { example_id } => Ok(Emit { effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&avi_editor_example_snapshot(example_id), STDIO_AVI_DOCUMENT_SCHEMA)], ..Default::default() }),
        _ => Err(Fault::from("stdio-example-retained-route-mismatch")),
    }
}
struct AviEditorExampleFactory {
    keys: Vec<ToolFactoryKey>,
}
impl AviEditorExampleFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: STDIO_AVI_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}
impl ToolJobFactory for AviEditorExampleFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<AviEditor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<AviEditor>>;
    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        STDIO_AVI_DOCUMENT_SCHEMA_EXAMPLE_SCHEMA
    }
    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> ToolExecutionContract {
        ToolExecutionContract::bounded_first_step(STDIO_AVI_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 64, 1, 65_536, 7_500)
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: STDIO_AVI_DOCUMENT_SCHEMA_EXAMPLE_BYTES, checkpoint_resume: false);
}
impl ArtifactOwnedToolJobFactory for AviEditorExampleFactory {
    type Owner = EditorApp<AviEditor>;
    const TOOL_IDS: &'static [&'static str] = STDIO_AVI_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = STDIO_AVI_DOCUMENT_SCHEMA;

    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[STDIO_AVI_DOCUMENT_SCHEMA_EXAMPLE_CONTRACT, STDIO_AVI_CUT_FRAMES_CONTRACT];
}
//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct AviEditor;

impl ArtifactEditor for AviEditor {
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![crate::examples::demo::source()]
    }
    type Snapshot = AviSnapshot;
    type Mutation = AviMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = AviEditCommand;

    const DIALECT: Dialect = AVI_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = STDIO_AVI_DOCUMENT_SCHEMA;

    fn natural_file_codec() -> Option<semio_plugin::NaturalFileCodec> {
        Some(semio_plugin::NaturalFileCodec { format_kind: "s.stdio.avi@1.0", extension: ".avi", media_type: "video/x-msvideo", binary: true })
    }

    fn encode_natural_file(snapshot: &Self::Snapshot) -> Result<Vec<u8>, semio_plugin::MediaError> {
        let bytes = crate::standards::v1_0::subsets::any::io::encode_avi(snapshot);
        let reopened = crate::standards::v1_0::subsets::any::io::decode_avi(&bytes).map_err(|error| semio_plugin::MediaError::Payload("artifact:natural".into(), error))?;
        if reopened == *snapshot {
            Ok(bytes)
        } else {
            Err(semio_plugin::MediaError::Payload("artifact:natural".into(), "AVI snapshot is not exactly representable".into()))
        }
    }

    fn decode_natural_file(bytes: &[u8]) -> Result<Self::Snapshot, semio_plugin::MediaError> {
        let snapshot = crate::standards::v1_0::subsets::any::io::decode_avi(bytes).map_err(|error| semio_plugin::MediaError::Payload("artifact:natural".into(), error))?;
        if crate::standards::v1_0::subsets::any::io::encode_avi(&snapshot).as_slice() == bytes {
            Ok(snapshot)
        } else {
            Err(semio_plugin::MediaError::Payload("artifact:natural".into(), "AVI input is outside the exact RIFF AVI subset".into()))
        }
    }

    fn import_media(port: &str, media: &semio_plugin::app::Media, _doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, semio_plugin::MediaError> {
        semio_s_artifact_stdio_contract::import_media_as_load::<Self>(port, media)
    }

    semio_s_artifact_stdio_contract::snapshot_editing_bounded_first_step_tool_proofs! {
        owner: EditorApp<AviEditor>,
        owner_file: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/✏️editor/🦀️.rs",
        controller: "s.stdio.avi@1.0/*#editor",
        artifact_schema: "stdio.avi",
        factory: "AviEditorExampleFactory",
        factory_type: AviEditorExampleFactory,
        contract: ToolExecutionContract::bounded_first_step(STDIO_AVI_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 64, 1, 65_536, 7_500),
        tools: ["setActiveExample", "cut-frames"]
    }
    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        registry.register(AviEditorExampleFactory::new(registry.controller_id()))?;
        editing::register_snapshot_edit_tool_factory::<Self>(registry)?;
        registry.register(crate::standards::v1_0::subsets::any::io::playback::AviMediaExportJobFactory::<EditorApp<Self>>::new(registry.controller_id()))
    }
    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if editing::is_snapshot_edit_action(&original.tool_id) {
            return editing::build_snapshot_edit_tool_job::<Self>(request, output, cx);
        }
        if !STDIO_AVI_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if avi_editor_command_id(&original.command) != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "stdio-example-tool-mismatch").into());
        }
        let tool: &'static str = STDIO_AVI_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS.iter().copied().find(|id| *id == original.tool_id).ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "stdio-example-tool-unknown"))?;
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, avi_editor_command_id, STDIO_AVI_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 1, false, |request| BoundedArtifactCommandWork::new(tool, avi_editor_retained_reduce, avi_editor_retained_extent))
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
        Ok(semio_plugin::bounded_document_store_initialization_job::<_,_,::semio_os_kernel::os_store::document_store_owners::BoundedDocumentStoreOwnerProducer>(envelope, STDIO_AVI_DOCUMENT_SCHEMA, operation, generation, actor))
    }
    fn command_id(command: &Self::Command) -> &'static str {
        avi_editor_command_id(command)
    }
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        avi_editor_command_from_action(action, args)
    }

    fn reference_birth()->Option<fn()->Result<Self::Snapshot,semio_plugin::Fault>>{Some(||{
        Ok(AviSnapshot::default())
    })}

    fn io() -> Option<semio_plugin::AppIo> {
        Some(semio_s_artifact_stdio_contract::media_export::playback_app_io::<crate::standards::v1_0::subsets::any::io::playback::AviPlaybackExport>())
    }

    fn build_media_export_job(request:&mut Option<semio_plugin::ArtifactMediaExportJobRequest<EditorApp<Self>>>,body:&mut Option<Box<dyn semio_plugin::ArtifactReservedJob+Send>>,construction:&mut semio_plugin::MediaConstruction,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if request.as_ref().is_some_and(|source|source.port!=semio_s_artifact_stdio_contract::media_export::PLAYBACK_PORT_ID||source.tool_id!=semio_s_artifact_stdio_contract::media_export::PLAYBACK_TOOL_ID){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"Stdio media source requires its exact published output port").into())}
        crate::standards::v1_0::subsets::any::io::playback::AviPlaybackExportJob::admit_original(request,body,construction,cx)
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
            AviEditCommand::EditSnapshot { event } => <Self as editing::SnapshotEditingEditor>::snapshot_edit_emit(event, _doc.snapshot),
            AviEditCommand::CutFrames { .. } => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.avi.cut-conflict"), "A cut is revision-guarded and only runs through its retained command route. / Ein Schnitt ist revisionsgebunden und läuft nur über seine Befehlsroute.")),
            AviEditCommand::SetActiveExample { example_id } => Ok(Emit { effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&avi_editor_example_snapshot(example_id), STDIO_AVI_DOCUMENT_SCHEMA)], ..Default::default() }),
        }
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        match body_key {
            main::BODY_KEY => main::render(doc.snapshot, view_state.locale, semio_s_artifact_stdio_contract::media_transport_resource(doc, "s.stdio.avi@1.0/*#editor"), doc.render_operation().map(|operation| semio_s_artifact_stdio_contract::window_kit_canonical_revision(operation.canonical_base_revision))).map(semio_plugin::built_to_component_tree),
            editing::ARTIFACT_TREE_BODY_KEY => editing::render_artifact_tree_snapshot(doc, view_state, "s.stdio.avi@1.0/*#editor").map(semio_plugin::built_to_component_tree),
            editing::SNAPSHOT_DETAILS_BODY_KEY => {
                editing::render_snapshot_details(doc, view_state.locale, "s.stdio.avi@1.0/*#editor", &semio_plugin::TreeWindows::for_body(view_state, editing::SNAPSHOT_DETAILS_BODY_KEY)).map(semio_plugin::built_to_component_tree)
            }
            editing::SNAPSHOT_SOURCE_BODY_KEY => {
                editing::render_snapshot_source(doc, view_state.locale).map(semio_plugin::built_to_component_tree)
            }
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Editor

impl editing::SnapshotEditingEditor for AviEditor {
    fn snapshot_edit_event(command: &Self::Command) -> Option<&editing::SnapshotEditEvent> {
        match command {
            AviEditCommand::EditSnapshot { event } => Some(event),
            _ => None,
        }
    }
    fn snapshot_edit_rules() -> &'static editing::EditRules {
        &crate::editor::avi::edit_rules::EDIT_RULES
    }
    fn snapshot_edit_special(event: &editing::SnapshotEditEvent, snapshot: &Self::Snapshot) -> Result<Option<Vec<Self::Mutation>>, Fault> {
        use crate::standards::v1_0::subsets::any::schema::mutations::{add_unknown_chunk, insert_chunk, remove_chunk, remove_unknown_chunk};
        use crate::standards::v1_0::subsets::any::schema::snapshot::{AviChunk, RiffChunk};
        let editing::SnapshotEditEvent::SetValue { path, .. } = event else { return Ok(None) };
        let fail = |message: String| Fault::from(message);
        let segments: Vec<&str> = path.split('/').skip(1).collect();
        match segments.as_slice() {
            ["streams", stream, "chunks", chunk, field, ..] if *field != "keyframe" => {
                let (stream, chunk) = (stream.parse::<usize>().map_err(|e| fail(e.to_string()))?, chunk.parse::<usize>().map_err(|e| fail(e.to_string()))?);
                let current = snapshot.streams.get(stream).and_then(|stream| stream.chunks.get(chunk)).ok_or_else(|| fail(format!("chunk {chunk} of stream {stream} does not exist")))?;
                let edited = editing::edited_subtree(&semio_framework_value::ToValue::to_value(current), &format!("/streams/{stream}/chunks/{chunk}"), event).map_err(|error| fail(error.to_string()))?;
                let chunk_value = <AviChunk as semio_framework_value::FromValue>::from_value(edited).map_err(|error| fail(error.to_string()))?;
                Ok(Some(vec![AviMutation::RemoveChunk(remove_chunk::RemoveChunk { stream_index: stream, index: chunk }), AviMutation::InsertChunk(insert_chunk::InsertChunk { stream_index: stream, index: chunk, chunk: chunk_value })]))
            }
            ["unknownChunks", index, ..] => {
                let index = index.parse::<usize>().map_err(|e| fail(e.to_string()))?;
                let current = snapshot.unknown_chunks.get(index).ok_or_else(|| fail(format!("unknown chunk {index} does not exist")))?;
                let edited = editing::edited_subtree(&semio_framework_value::ToValue::to_value(current), &format!("/unknownChunks/{index}"), event).map_err(|error| fail(error.to_string()))?;
                let item = <RiffChunk as semio_framework_value::FromValue>::from_value(edited).map_err(|error| fail(error.to_string()))?;
                Ok(Some(vec![AviMutation::RemoveUnknownChunk(remove_unknown_chunk::RemoveUnknownChunk { index }), AviMutation::AddUnknownChunk(add_unknown_chunk::AddUnknownChunk { index, item })]))
            }
            _ => Ok(None),
        }
    }
}

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_avi_editor() -> semio_plugin::AppDefinition {
    let builder = Editor::builder(AVI_DIALECT)
        .document(["semio", "avi"])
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
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🧩️ArtifactItems
pub mod artifact_items {
/// 🏷️ Document schema / DSL envelope id.
pub const STDIO_AVI_DOCUMENT_SCHEMA: &str = "stdio.avi";
}
//#endregion 🧩️ArtifactItems

//#region 🧩️ArtifactItems4
pub mod artifact_items_4 {
use crate::{STDIO_AVI_DOCUMENT_SCHEMA};
use semio_plugin::{ArtifactKindSpec, MediaClass, MediaForm, MediaType, OsMediaCapability};

//#region 🔖️ArtifactKind
/// 🗂️ This artifact's `ArtifactKindSpec`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn artifact_kind() -> ArtifactKindSpec {
    ArtifactKindSpec {
        id: "s.stdio.avi".into(),
        label: semio_ui_locale::LocalizedLabel::native("Avi", "Avi"),
        source_format: STDIO_AVI_DOCUMENT_SCHEMA.into(),
        component_kind: "stdio".into(),
        dimension: "data".into(),
        media_capability: OsMediaCapability::MeshOnly,
        media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value },
        schema: STDIO_AVI_DOCUMENT_SCHEMA.into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: vec![],
        import_stdio_kinds: vec![],
    }
}
//#endregion 🔖️ArtifactKind
}
//#endregion 🧩️ArtifactItems4

//#region 🧩️ArtifactItems5
pub mod artifact_items_5 {
use crate::{STDIO_AVI_DOCUMENT_SCHEMA};
pub use crate::standards::v1_0::subsets::any::schema::mutations::AviMutation;
pub use crate::standards::v1_0::subsets::any::schema::snapshot::AviSnapshot;

pub fn native_codec() -> store::os_store::serialization::ArtifactCodec {
    let mut codec = store::bare_artifact_codec::<AviSnapshot, AviMutation>(STDIO_AVI_DOCUMENT_SCHEMA);
    codec.extension = "semio";
    codec
}
}
//#endregion 🧩️ArtifactItems5

//#region 🧩️ArtifactItems6
pub mod artifact_items_6 {
use crate::{artifact_kind};
use crate::{native_codec};

pub fn native_codecs() -> Vec<semio_s_artifact_stdio_contract::NativeCodecFactory> {
    vec![semio_s_artifact_stdio_contract::NativeCodecFactory { id: "stdio.native.avi.v1", artifact: "avi", kind: artifact_kind, codec: native_codec }]
}
}
//#endregion 🧩️ArtifactItems6

//#region 🧩️ArtifactItems7
pub mod artifact_items_7 {
use crate::{native_codecs};
use crate::{ARTIFACT_DEFINITION_SCHEMA};

pub fn definition() -> Result<semio_plugin::ArtifactDefinition, semio_plugin::PluginAssemblyError> {
    let factories = native_codecs();
    let executables = semio_s_artifact_stdio_contract::native_codec_executables(ARTIFACT_DEFINITION_SCHEMA, &factories)?;
    semio_s_artifact_stdio_contract::definition_from_schema_with_executables(ARTIFACT_DEFINITION_SCHEMA, executables)
}
}
//#endregion 🧩️ArtifactItems7

//#region 🧩️ArtifactItems9
pub mod artifact_items_9 {
use crate::{definition};
use crate::{formats};
use crate::{STDIO_AVI_DOCUMENT_SCHEMA};
use crate::{artifact_kind};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
pub use crate::standards::v1_0::subsets::any::schema::mutations::AviMutation;
pub use crate::standards::v1_0::subsets::any::schema::snapshot::AviSnapshot;

//#region 🔖️Declaration
/// 🔖️ This artifact's declaration (ticket 26/08/12/ARTIFACTS-ONLY-PLUGIN-ARCHITECTURE g5) — replaces
/// the side-effecting `crate::standards::v1_0::engine::register()` call the plugin
/// root used to make imperatively. `.composers(...)` reaches this standard's ENGINE-level
/// `io_registry` (below `⚙️engine`, distinct from this file's own `🚪️DerivedIoRegistry` shadow, whose
/// `entries()` returns `&[&ComposerEntry]` — the wrong type for `.composers()`, which wants
/// `&'static [ComposerEntry]`) by its fully qualified path, per the silent-rebind hazard this ticket
/// calls out. `.document_codec_bare::<AviSnapshot, AviMutation>(...)` folds in what
/// `subsets::any::io::register()`'s `store::os_store::codec_registry::register_document_codec(store::artifact_codec::<..>())`
/// call did — avi is a headless stdio artifact with no `ArtifactApp` to bind `.document_codec::<A>()`
/// to.
/// 🧩️ Binds this executable root to its sole schema-owned definition.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn assembly() -> Result<semio_s_artifact_stdio_contract::ArtifactAssembly, semio_plugin::PluginAssemblyError> {
    semio_s_artifact_stdio_contract::runtime_assembly("avi", definition()?, declaration)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn declaration(definition: semio_plugin::ArtifactDefinition) -> Result<semio_plugin::ArtifactDeclaration, semio_plugin::ArtifactDefinitionError> {
    let formats = formats()?;
    semio_plugin::ArtifactDeclaration::builder(definition)
        .schema(crate::standards::v1_0::subsets::any::schema::avi_artifact_schema_descriptor())
        .formats(formats)
        .snapshot_inference::<crate::standards::v1_0::subsets::any::schema::inferences::AviInference, _>(crate::standards::v1_0::subsets::any::schema::inferences::avi_artifact_inference_descriptor())
        .composers(crate::standards::v1_0::subsets::any::io::io_registry::entries())
        .document_codec_bare::<AviSnapshot, AviMutation>(STDIO_AVI_DOCUMENT_SCHEMA, Dialect { artifact_kind: "s.stdio.avi", standard: StandardId("1.0"), subset: SubsetId("*") })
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
    semio_s_artifact_stdio_contract::ArtifactContribution { definition_constraint: None, identity: "avi", schema: ARTIFACT_DEFINITION_SCHEMA, definition, assembly, formats, native_codecs }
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
pub const AVI_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.avi", standard: StandardId("1.0"), subset: SubsetId("*") };
//#endregion 🔖️Dialect
}
//#endregion 🧩️ArtifactItems11

#[cfg(test)]
mod artifact_tree_contract {
    /// 🧪️ The manifest declares the artifact tab and the editor renders its tree of entity rows.
    #[test]
    fn declares_the_artifact_tab_and_renders_a_non_empty_entity_tree() {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let definition = super::create_avi_editor();
        let tree = semio_s_artifact_stdio_contract::editing::check_artifact_tree_contract::<super::AviEditor>(&definition, &(<super::AviEditor as semio_plugin::ArtifactEditor>::reference_birth().expect("reference birth"))().expect("reference document")).unwrap_or_else(|reason| panic!("{reason}"));
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|reason| panic!("artifact tree projection: {reason}"));
        semio_plugin::artifact_app_laws::assert_artifact_panel_tree(&definition, &projection);
    }
}
