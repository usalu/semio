//! ✏️ `wav` editor (any) — `ArtifactEditor` surface built on the frozen
//! `MediaWindowKit` window kit (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.6).
//! MUST NOT be reached by the sibling `viewer` module (`policyViewerPurityBreaches`).

use crate::editor::wav::modes::edit;
use crate::editor::wav::modes::edit::windows::main;
use crate::standards::riff_pcm::subsets::any::schema::mutations::{patch_data,set_data,WavMutation};

use crate::standards::riff_pcm::subsets::any::schema::snapshot::{WavData, WavSnapshot};
use crate::{STDIO_WAV_DOCUMENT_SCHEMA, WAV_DIALECT};
use semio_framework_2d_compute::EngineHandles;
use semio_plugin::retained_command::{ArtifactRetainedCommandInputs, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactBoundedFirstStepProof;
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

#[path = "🎮️commands/🔊️edit-audio/🦀️.rs"]
pub(crate) mod edit_audio;

//#region 🔖️Command
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
pub enum WavEditCommand {
    /// 🎬️ Navbar example picker payload.
    SetActiveExample {
        example_id: String,
    },
    EditAudio(edit_audio::EditAudio),
    EditSnapshot {
        event: editing::SnapshotEditEvent,
    },
}

impl protocol::OpBinary for WavEditCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = STDIO_WAV_DOCUMENT_SCHEMA_COMMAND_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(semio_framework_pack_json::to_json_string(self).into_bytes())
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let parsed = semio_framework_pack_json::parse_bytes(bytes, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| protocol::ProtocolError::Malformed { what: "wav-edit-command", offset: 0, detail: error.to_string() })?;
        <Self as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(&parsed)).map_err(|error| protocol::ProtocolError::Malformed { what: "wav-edit-command", offset: 0, detail: error.to_string() })
    }
}
//#endregion 🔖️Command

const STDIO_WAV_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS: &[&str] = &[semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID];
const STDIO_WAV_DOCUMENT_SCHEMA_COMMAND_TOOL_IDS: &[&str] = &[
    semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
    edit_audio::SET_SAMPLE_ACTION_ID,
    semio_s_artifact_stdio_contract::ADD_TABLE_ROW_ACTION_ID,
    edit_audio::INSERT_FRAME_ACTION_ID,
    semio_s_artifact_stdio_contract::REMOVE_TABLE_ROW_ACTION_ID,
    semio_s_artifact_stdio_contract::ADD_TABLE_COLUMN_ACTION_ID,
    edit_audio::INSERT_CHANNEL_ACTION_ID,
    semio_s_artifact_stdio_contract::REMOVE_TABLE_COLUMN_ACTION_ID,
    edit_audio::SET_SAMPLE_RATE_ACTION_ID,
    edit_audio::CUT_FRAMES_ACTION_ID,
    editing::SET_SNAPSHOT_VALUE_ACTION_ID,
    editing::INSERT_SNAPSHOT_VALUE_ACTION_ID,
    editing::REMOVE_SNAPSHOT_VALUE_ACTION_ID,
    editing::MOVE_SNAPSHOT_VALUE_ACTION_ID,
    editing::RENAME_SNAPSHOT_KEY_ACTION_ID,
    editing::REPLACE_SNAPSHOT_SOURCE_ACTION_ID,
];
const STDIO_WAV_DOCUMENT_SCHEMA_EXAMPLE_SCHEMA: &str = "stdio.wav.tool-command.v1";
const STDIO_WAV_DOCUMENT_SCHEMA_EXAMPLE_BYTES: usize = 8_192;
const STDIO_WAV_DOCUMENT_SCHEMA_EXAMPLE_CONTRACT: ArtifactToolPublicationContract = ArtifactToolPublicationContract { tool_id: semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::HostOnly] };
fn wav_editor_example_snapshot(example_id: &str) -> WavSnapshot {
    if example_id == crate::examples::demo::ID {
        <WavSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(crate::examples::demo::PRIMARY_TEXT).unwrap_or_default()
    } else {
        WavSnapshot::default()
    }
}
fn wav_editor_command_id(command: &WavEditCommand) -> &'static str {
    match command {
        WavEditCommand::SetActiveExample { .. } => semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
        WavEditCommand::EditAudio(command) => edit_audio::action_id(command),
        WavEditCommand::EditSnapshot { event } => event.action_id(),
    }
}
fn wav_editor_command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<WavEditCommand, Fault> {
    if editing::is_snapshot_edit_action(action) {
        return editing::snapshot_edit_event_from_action(action, args).and_then(|event| event.map(|event| WavEditCommand::EditSnapshot { event }).ok_or_else(|| Fault::from(format!("action '{action}' is not a snapshot edit"))));
    }
    match action {
        semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID => Ok(WavEditCommand::SetActiveExample { example_id: semio_s_artifact_stdio_contract::example_id_argument(args, "") }),
        action if edit_audio::TOOL_IDS.contains(&action) => Ok(WavEditCommand::EditAudio(edit_audio::from_action(action, args)?)),
        _ => Err(Fault::from(format!("action '{action}' is not setActiveExample"))),
    }
}
fn wav_editor_retained_extent(command: &WavEditCommand, _snapshot: &WavSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    matches!(command, WavEditCommand::SetActiveExample { .. }).then_some(1)
}
fn wav_editor_retained_reduce(
    command: &WavEditCommand,
    _snapshot: &WavSnapshot,
    _config: &NoConfig,
    _history: &semio_plugin::HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<WavEditor>>>,
    _operation: &AppOperationContext,
) -> Result<Emit<WavMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    match command {
        WavEditCommand::SetActiveExample { example_id } => Ok(Emit { effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&wav_editor_example_snapshot(example_id), STDIO_WAV_DOCUMENT_SCHEMA)], ..Default::default() }),
        _ => Err(Fault::from("stdio-example-retained-route-mismatch")),
    }
}
fn wav_editor_edit_fault(code: &'static str, message: impl Into<String>) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message)
}
fn wav_editor_sample_index(segment: &str, len: usize, insertion: bool) -> Result<usize, Fault> {
    if insertion && segment == "-" {
        return Ok(len);
    }
    if segment.is_empty() || (segment.len() > 1 && segment.starts_with('0')) || !segment.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(wav_editor_edit_fault("stdio.wav.invalid-sample-path", format!("sample index '{segment}' is not canonical")));
    }
    let index = segment.parse::<usize>().map_err(|error| wav_editor_edit_fault("stdio.wav.invalid-sample-path", error.to_string()))?;
    if index > len || (!insertion && index == len) {
        return Err(wav_editor_edit_fault("stdio.wav.sample-index-out-of-range", format!("sample index {index} is outside 0..{len}")));
    }
    Ok(index)
}
fn wav_editor_set_sample(data: &mut WavData, index: usize, value: &semio_framework_value::DslValue) -> Result<(), Fault> {
    let semio_framework_value::DslValue::Number(number) = value else {
        return Err(wav_editor_edit_fault("stdio.wav.invalid-sample", "sample must be numeric"));
    };
    match data {
        WavData::Pcm16(values) => {
            values[index] =
                i16::try_from(number.as_i64().ok_or_else(|| wav_editor_edit_fault("stdio.wav.invalid-sample", "PCM16 sample must be an integer"))?).map_err(|_| wav_editor_edit_fault("stdio.wav.invalid-sample", "PCM16 sample is outside i16"))?
        }
        WavData::Pcm8(values) | WavData::Raw(values) => {
            values[index] =
                u8::try_from(number.as_u64().ok_or_else(|| wav_editor_edit_fault("stdio.wav.invalid-sample", "byte sample must be an unsigned integer"))?).map_err(|_| wav_editor_edit_fault("stdio.wav.invalid-sample", "byte sample is outside u8"))?
        }
        WavData::Float32(values) => {
            let sample = number.as_f64();
            if !sample.is_finite() || sample < f32::MIN as f64 || sample > f32::MAX as f64 {
                return Err(wav_editor_edit_fault("stdio.wav.invalid-sample", "float sample is outside finite f32"));
            }
            values[index] = sample as f32;
        }
    }
    Ok(())
}
fn wav_editor_insert_sample(data: &mut WavData, index: usize, value: &semio_framework_value::DslValue) -> Result<(), Fault> {
    match data {
        WavData::Pcm16(values) => values.insert(index, 0),
        WavData::Pcm8(values) | WavData::Raw(values) => values.insert(index, 0),
        WavData::Float32(values) => values.insert(index, 0.0),
    }
    wav_editor_set_sample(data, index, value)
}
fn wav_editor_sample_len(data: &WavData) -> usize {
    match data {
        WavData::Pcm16(values) => values.len(),
        WavData::Pcm8(values) | WavData::Raw(values) => values.len(),
        WavData::Float32(values) => values.len(),
    }
}
fn wav_editor_empty_data(data: &WavData) -> WavData {
    match data {
        WavData::Pcm16(_) => WavData::Pcm16(Vec::new()),
        WavData::Pcm8(_) => WavData::Pcm8(Vec::new()),
        WavData::Float32(_) => WavData::Float32(Vec::new()),
        WavData::Raw(_) => WavData::Raw(Vec::new()),
    }
}
fn wav_editor_single_sample(data: &WavData, value: &semio_framework_value::DslValue) -> Result<WavData, Fault> {
    let mut sample = wav_editor_empty_data(data);
    wav_editor_insert_sample(&mut sample, 0, value)?;
    Ok(sample)
}
fn wav_editor_direct_patch(event: &editing::SnapshotEditEvent, snapshot: &WavSnapshot) -> Result<Option<patch_data::PatchData>, Fault> {
    use editing::SnapshotEditEvent;
    let patch = match event {
        SnapshotEditEvent::SetValue { path, value } if path.starts_with("/data/value/") => {
            let index = wav_editor_sample_index(path.trim_start_matches("/data/value/"), wav_editor_sample_len(&snapshot.data), false)?;
            patch_data::PatchData { index: index as u64, remove_count: 1, data: wav_editor_single_sample(&snapshot.data, value)?, move_to: None }
        }
        SnapshotEditEvent::InsertValue { path, value } if path.starts_with("/data/value/") => {
            let index = wav_editor_sample_index(path.trim_start_matches("/data/value/"), wav_editor_sample_len(&snapshot.data), true)?;
            patch_data::PatchData { index: index as u64, remove_count: 0, data: wav_editor_single_sample(&snapshot.data, value)?, move_to: None }
        }
        SnapshotEditEvent::RemoveValue { path } if path.starts_with("/data/value/") => {
            let index = wav_editor_sample_index(path.trim_start_matches("/data/value/"), wav_editor_sample_len(&snapshot.data), false)?;
            patch_data::PatchData { index: index as u64, remove_count: 1, data: wav_editor_empty_data(&snapshot.data), move_to: None }
        }
        SnapshotEditEvent::MoveValue { from, path } if from.starts_with("/data/value/") && path.starts_with("/data/value/") => {
            let from = wav_editor_sample_index(from.trim_start_matches("/data/value/"), wav_editor_sample_len(&snapshot.data), false)?;
            let path = wav_editor_sample_index(path.trim_start_matches("/data/value/"), wav_editor_sample_len(&snapshot.data) - 1, true)?;
            patch_data::PatchData { index: from as u64, remove_count: 0, data: wav_editor_empty_data(&snapshot.data), move_to: Some(path as u64) }
        }
        _ => return Ok(None),
    };
    Ok(Some(patch))
}
/// 🏷️ A `kind` edit switches the sample format: `{kind, value}` is rebuilt from the current samples and decoded as the requested
/// kind, so each sample must fit it — the generic in-place path editor refuses an enum tag by design.
fn wav_editor_retag_data(data: &WavData, kind: &semio_framework_value::DslValue) -> Result<WavData, Fault> {
    let samples = match data {
        WavData::Pcm16(samples) => semio_framework_value::ToValue::to_value(samples),
        WavData::Pcm8(samples) | WavData::Raw(samples) => semio_framework_value::ToValue::to_value(samples),
        WavData::Float32(samples) => semio_framework_value::ToValue::to_value(samples),
    };
    <WavData as semio_framework_value::FromValue>::from_value(semio_framework_value::DslValue::Object(vec![("kind".into(), kind.clone()), ("value".into(), samples)])).map_err(|error| wav_editor_edit_fault("stdio.wav.invalid-data", error.to_string()))
}

fn wav_artifact_address(document_id: Option<&str>) -> Option<String> {
    use semio_framework_artifact_reference::{ArtifactRef, io::text::artifact_reference::ArtifactReferenceText};
    let id = document_id.filter(|id| !id.is_empty())?;
    let reference = ArtifactRef { artifact_id: id.into(), dialect: WAV_DIALECT.into() };
    let uri = reference.to_uri();
    (ArtifactRef::parse_uri(&uri).ok().as_ref() == Some(&reference) && semio_ui_contract::UiText::try_from_str(&uri).is_some()).then_some(uri)
}

fn wav_address_field(document_id: Option<&str>, locale: semio_ui_locale::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    use semio_ui_contract::{self as ui, Buildable, HasBase, HasChildren, InputKind, Label, UiText};
    let Some(address) = wav_artifact_address(document_id) else {
        let message = semio_plugin::surface_name(locale, "WAV artifact address is unavailable for this document.", "Für dieses Dokument ist keine WAV-Artefaktadresse verfügbar.");
        return ui::text(Label(UiText::clipped(message))).try_id("wav-artifact-address-status")
            .map_err(|_| semio_plugin::ui_assembly_error("wav.address.id"))?.try_build().map_err(|_| semio_plugin::ui_assembly_error("wav.address.status"));
    };
    let label = semio_plugin::surface_name(locale, "WAV artifact address (select and copy)", "WAV-Artefaktadresse (markieren und kopieren)");
    let mut input = ui::input(InputKind::Text).value(UiText::try_from_str(&address).ok_or_else(|| semio_plugin::ui_assembly_error("wav.address.value"))?)
        .try_id("wav-artifact-address").map_err(|_| semio_plugin::ui_assembly_error("wav.address.id"))?
        .try_build().map_err(|_| semio_plugin::ui_assembly_error("wav.address.input"))?;
    input.accessibility.label = Some(Label(UiText::clipped(label)));
    ui::field(Label(UiText::clipped(label))).try_id("wav-artifact-address-field").map_err(|_| semio_plugin::ui_assembly_error("wav.address.id"))?
        .try_child(input).map_err(|_| semio_plugin::ui_assembly_error("wav.address.field"))?
        .try_build().map_err(|_| semio_plugin::ui_assembly_error("wav.address.field"))
}

pub struct WavDetailsProvider<'a> {
    snapshot: &'a WavSnapshot,
    metadata: editing::DslSnapshotDetailsProvider<'static, WavSnapshot>,
    data: &'a WavData,
}
impl<'a> WavDetailsProvider<'a> {
    fn new(snapshot: &'a WavSnapshot) -> Self {
        let mut metadata = snapshot.clone();
        metadata.data = wav_editor_empty_data(&snapshot.data);
        Self { snapshot, metadata: editing::DslSnapshotDetailsProvider::from_value(semio_framework_value::ToValue::to_value(&metadata)), data: &snapshot.data }
    }
}
impl editing::SnapshotDetailsProvider for WavDetailsProvider<'_> {
    fn value(&self, path: &[editing::SnapshotDetailPathSegment]) -> Option<editing::SnapshotDetailValue> {
        match path {
            [editing::SnapshotDetailPathSegment::Key(data), editing::SnapshotDetailPathSegment::Key(value), editing::SnapshotDetailPathSegment::Index(index)] if data == "data" && value == "value" => match self.data {
                WavData::Pcm16(values) => values.get(*index).map(|value| editing::SnapshotDetailValue::Number(semio_framework_value::Number::Int(i64::from(*value)))),
                WavData::Pcm8(values) | WavData::Raw(values) => values.get(*index).map(|value| editing::SnapshotDetailValue::Number(semio_framework_value::Number::UInt(u64::from(*value)))),
                WavData::Float32(values) => values.get(*index).map(|value| editing::SnapshotDetailValue::Number(semio_framework_value::Number::Float(f64::from(*value)))),
            },
            _ => editing::SnapshotDetailsProvider::value(&self.metadata, path),
        }
    }
    fn child_count(&self, path: &[editing::SnapshotDetailPathSegment]) -> usize {
        match path {
            [editing::SnapshotDetailPathSegment::Key(data), editing::SnapshotDetailPathSegment::Key(value)] if data == "data" && value == "value" => wav_editor_sample_len(self.data),
            _ => editing::SnapshotDetailsProvider::child_count(&self.metadata, path),
        }
    }
    fn object_key(&self, path: &[editing::SnapshotDetailPathSegment], index: usize) -> Option<String> {
        editing::SnapshotDetailsProvider::object_key(&self.metadata, path, index)
    }
    fn creation_template(&self, path: &[editing::SnapshotDetailPathSegment], collection_item: bool) -> Option<semio_framework_value::DslValue> {
        editing::SnapshotDetailsProvider::creation_template(&self.metadata, path, collection_item)
    }
    fn missing_property_templates(&self, path: &[editing::SnapshotDetailPathSegment]) -> Vec<(String, semio_framework_value::DslValue)> {
        editing::SnapshotDetailsProvider::missing_property_templates(&self.metadata, path)
    }
    fn allows_untyped_creation(&self, path: &[editing::SnapshotDetailPathSegment]) -> bool {
        editing::SnapshotDetailsProvider::allows_untyped_creation(&self.metadata, path)
    }
    fn enum_values(&self, path: &[editing::SnapshotDetailPathSegment]) -> Vec<semio_framework_value::DslValue> {
        editing::SnapshotDetailsProvider::enum_values(&self.metadata, path)
    }
    fn has_source(&self) -> bool {
        wav_editor_sample_len(self.data) <= 512 * 1_024
    }
    fn source(&self) -> Option<String> {
        let source = editing::snapshot_edit_source(self.snapshot);
        editing::snapshot_edit_source_is_admitted(&source).then_some(source)
    }
}
struct WavEditorExampleFactory {
    keys: Vec<ToolFactoryKey>,
}
impl WavEditorExampleFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: STDIO_WAV_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}
impl ToolJobFactory for WavEditorExampleFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<WavEditor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<WavEditor>>;
    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        STDIO_WAV_DOCUMENT_SCHEMA_EXAMPLE_SCHEMA
    }
    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> ToolExecutionContract {
        ToolExecutionContract::bounded_first_step(STDIO_WAV_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 64, 1, 65_536, 7_500)
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: STDIO_WAV_DOCUMENT_SCHEMA_EXAMPLE_BYTES, checkpoint_resume: false);
}
impl ArtifactOwnedToolJobFactory for WavEditorExampleFactory {
    type Owner = EditorApp<WavEditor>;
    const TOOL_IDS: &'static [&'static str] = STDIO_WAV_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = STDIO_WAV_DOCUMENT_SCHEMA;

    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[STDIO_WAV_DOCUMENT_SCHEMA_EXAMPLE_CONTRACT];
}
const WAV_AUDIO_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: edit_audio::SET_SAMPLE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: semio_s_artifact_stdio_contract::ADD_TABLE_ROW_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: edit_audio::INSERT_FRAME_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: semio_s_artifact_stdio_contract::REMOVE_TABLE_ROW_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: semio_s_artifact_stdio_contract::ADD_TABLE_COLUMN_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: edit_audio::INSERT_CHANNEL_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: semio_s_artifact_stdio_contract::REMOVE_TABLE_COLUMN_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: edit_audio::SET_SAMPLE_RATE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: edit_audio::CUT_FRAMES_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact] },
];
const fn wav_editor_audio_execution_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(edit_audio::MAXIMUM_RAW_BYTES, 64, edit_audio::CAPACITY.work_items() as u64, 65_536, 7_500)
}
struct WavAudioFactory {
    keys: Vec<ToolFactoryKey>,
}
impl WavAudioFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: edit_audio::TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}
impl ToolJobFactory for WavAudioFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<WavEditor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<WavEditor>>;
    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        edit_audio::PAYLOAD_SCHEMA
    }
    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> ToolExecutionContract {
        wav_editor_audio_execution_contract()
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: edit_audio::MAXIMUM_RAW_BYTES, checkpoint_resume: false);
}
impl ArtifactOwnedToolJobFactory for WavAudioFactory {
    type Owner = EditorApp<WavEditor>;
    const TOOL_IDS: &'static [&'static str] = edit_audio::TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = STDIO_WAV_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = WAV_AUDIO_PUBLICATION_CONTRACTS;
}
//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct WavEditor;

impl ArtifactEditor for WavEditor {
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![crate::examples::demo::source()]
    }
    type Snapshot = WavSnapshot;
    type Mutation = WavMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = WavEditCommand;

    const DIALECT: Dialect = WAV_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = STDIO_WAV_DOCUMENT_SCHEMA;

    fn natural_file_codec() -> Option<semio_plugin::NaturalFileCodec> {
        Some(semio_plugin::NaturalFileCodec { format_kind: "s.stdio.wav@riff-pcm", extension: ".wav", media_type: "audio/wav", binary: true })
    }

    fn encode_natural_file(snapshot: &Self::Snapshot) -> Result<Vec<u8>, semio_plugin::MediaError> {
        crate::standards::riff_pcm::subsets::any::io::try_encode_wav(snapshot).map_err(|error| semio_plugin::MediaError::Payload("artifact:natural".into(), error))
    }

    fn decode_natural_file(bytes: &[u8]) -> Result<Self::Snapshot, semio_plugin::MediaError> {
        let snapshot = crate::standards::riff_pcm::subsets::any::io::decode_wav(bytes).map_err(|error| semio_plugin::MediaError::Payload("artifact:natural".into(), error))?;
        let encoded = crate::standards::riff_pcm::subsets::any::io::try_encode_wav(&snapshot).map_err(|error| semio_plugin::MediaError::Payload("artifact:natural".into(), error))?;
        if encoded.as_slice() == bytes {
            Ok(snapshot)
        } else {
            Err(semio_plugin::MediaError::Payload("artifact:natural".into(), "WAV input is outside the exact RIFF PCM subset".into()))
        }
    }

    fn import_media(port: &str, media: &semio_plugin::app::Media, _doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, semio_plugin::MediaError> {
        semio_s_artifact_stdio_contract::import_media_as_load::<Self>(port, media)
    }

    fn bounded_first_step_tool_proofs() -> Vec<ArtifactBoundedFirstStepProof> {
        const OWNER_FILE: &str = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/🏅️standards/🔖️riff-pcm/🪆️subsets/✳️any/✏️editor/🦀️.rs";
        const CONTROLLER: &str = "s.stdio.wav@riff-pcm/*#editor";
        let mut proofs = vec![ArtifactBoundedFirstStepProof::new::<EditorApp<WavEditor>>(
            OWNER_FILE,
            CONTROLLER,
            "WavEditorExampleFactory",
            semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
            "stdio.wav",
            ToolExecutionContract::bounded_first_step(STDIO_WAV_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 64, 1, 65_536, 7_500),
        )
        .with_factory_type::<EditorApp<WavEditor>, WavEditorExampleFactory>()];
        proofs.extend(edit_audio::TOOL_IDS.iter().map(|tool_id| {
            ArtifactBoundedFirstStepProof::new::<EditorApp<WavEditor>>(OWNER_FILE, CONTROLLER, "WavAudioFactory", *tool_id, "stdio.wav", wav_editor_audio_execution_contract()).with_factory_type::<EditorApp<WavEditor>, WavAudioFactory>()
        }));
        proofs.extend(editing::snapshot_edit_bounded_first_step_proofs::<Self>(OWNER_FILE, CONTROLLER, "stdio.wav"));
        proofs
    }
    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        registry.register(WavEditorExampleFactory::new(registry.controller_id()))?;
        registry.register(WavAudioFactory::new(registry.controller_id()))?;
        editing::register_snapshot_edit_tool_factory::<Self>(registry)?;
        let controller = registry.controller_id().to_string();
        registry.register(semio_plugin::native_snapshot_export::NativeSnapshotPackExportFactory::<EditorApp<Self>>::new(&controller))
    }
    fn io() -> Option<semio_plugin::AppIo> { Some(snapshot_io()) }
    fn build_media_export_job(request: &mut Option<semio_plugin::ArtifactMediaExportJobRequest<EditorApp<Self>>>, output: &mut Option<Box<dyn semio_plugin::ArtifactReservedJob + Send>>, construction: &mut semio_plugin::MediaConstruction, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        if request.as_ref().is_some_and(|request| request.port != semio_plugin::native_snapshot_export::SNAPSHOT_PACK_PORT) {
            return Err(semio_framework_value::ValueError::invariant("WAV media port has no producer").into());
        }
        semio_plugin::native_snapshot_export::NativeSnapshotPackExportJob::<EditorApp<Self>>::admit_original(request, output, construction, cx)
    }
    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if editing::is_snapshot_edit_action(&original.tool_id) {
            return editing::build_snapshot_edit_tool_job::<Self>(request, output, cx);
        }
        if edit_audio::TOOL_IDS.contains(&original.tool_id.as_str()) {
            if wav_editor_command_id(&original.command) != original.tool_id {
                return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "stdio-wav-audio-tool-mismatch").into());
            }
            
            let tool_id = wav_editor_command_id(&original.command);
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, wav_editor_command_id, edit_audio::MAXIMUM_RAW_BYTES, edit_audio::CAPACITY.work_items(), false, |request| edit_audio::EditAudioWork::new(tool_id));
        }
        if !STDIO_WAV_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if wav_editor_command_id(&original.command) != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "stdio-example-tool-mismatch").into());
        }
        
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, wav_editor_command_id, STDIO_WAV_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 1, false, |request| BoundedArtifactCommandWork::new(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, wav_editor_retained_reduce, wav_editor_retained_extent))
    }
    fn build_document_store_initialization_job(
        envelope: store::os_store::store_schema::ArtifactEnvelope<Self::Snapshot, Self::Mutation>,
        operation: semio_framework_job::OperationId,
        generation: semio_framework_job::Generation,
        actor: protocol::ActorId,
    ) -> Result<ArtifactStoreInitializationJob<Self::Snapshot, Self::Mutation>, store::os_store::store_schema::ArtifactEnvelope<Self::Snapshot, Self::Mutation>> {
        Ok(semio_plugin::bounded_document_store_initialization_job::<_,_,::semio_os_kernel::os_store::document_store_owners::BoundedDocumentStoreOwnerProducer>(envelope, STDIO_WAV_DOCUMENT_SCHEMA, operation, generation, actor))
    }
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }
    fn command_id(command: &Self::Command) -> &'static str {
        wav_editor_command_id(command)
    }
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        wav_editor_command_from_action(action, args)
    }

    fn reference_birth()->Option<fn()->Result<Self::Snapshot,semio_plugin::Fault>>{Some(||{
        Ok(WavSnapshot::default())
    })}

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
            WavEditCommand::SetActiveExample { example_id } => Ok(Emit { effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&wav_editor_example_snapshot(example_id), STDIO_WAV_DOCUMENT_SCHEMA)], ..Default::default() }),
            WavEditCommand::EditAudio(_) => Err(Fault::from("WAV natural audio editing requires the cancellable retained route")),
            WavEditCommand::EditSnapshot { event } => <Self as editing::SnapshotEditingEditor>::snapshot_edit_emit(event, _doc.snapshot),
        }
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        match body_key {
            main::BODY_KEY => {
                let revision = doc
                    .render_operation()
                    .map(|operation| semio_s_artifact_stdio_contract::window_kit_canonical_revision(operation.canonical_base_revision))
                    .unwrap_or_else(|| semio_s_artifact_stdio_contract::window_kit_snapshot_revision(doc.snapshot));
                let publication_revision = semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc)?;
                use semio_ui_contract::{Buildable, HasBase, HasChildren};
                let address = wav_address_field(doc.parent_document_id(), view_state.locale)?;
                let windows = semio_plugin::TreeWindows::for_body(view_state, main::BODY_KEY);
                let content = windows.with_sibling_row_reserve(&address, || main::render_revisioned(doc.snapshot, &revision, publication_revision, view_state.locale, &windows))?;
                let body = semio_ui_contract::column().try_id("wav-editor-content").map_err(|_| semio_plugin::ui_assembly_error("wav.address.body"))?
                    .try_children([address, content]).map_err(|_| semio_plugin::ui_assembly_error("wav.address.body"))?
                    .try_build().map_err(|_| semio_plugin::ui_assembly_error("wav.address.body"))?;
                Ok(semio_plugin::built_to_component_tree(body))
            }
            editing::ARTIFACT_TREE_BODY_KEY => editing::render_artifact_tree_provider(&WavDetailsProvider::new(doc.snapshot), view_state, "s.stdio.wav@riff-pcm/*#editor").map(semio_plugin::built_to_component_tree),
            editing::SNAPSHOT_DETAILS_BODY_KEY => editing::render_snapshot_details_provider_revisioned(
                &WavDetailsProvider::new(doc.snapshot),
                semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc)?,
                view_state.locale,
                "s.stdio.wav@riff-pcm/*#editor",
                &semio_plugin::TreeWindows::for_body(view_state, editing::SNAPSHOT_DETAILS_BODY_KEY),
            )
            .map(semio_plugin::built_to_component_tree),
            editing::SNAPSHOT_SOURCE_BODY_KEY => editing::render_snapshot_source_provider_revisioned(
                &WavDetailsProvider::new(doc.snapshot),
                semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc)?,
                view_state.locale
            )
            .map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Editor

impl editing::SnapshotEditingEditor for WavEditor {
    fn snapshot_edit_event(command: &Self::Command) -> Option<&editing::SnapshotEditEvent> {
        match command {
            WavEditCommand::EditSnapshot { event } => Some(event),
            _ => None,
        }
    }
    fn snapshot_edit_rules() -> &'static editing::EditRules {
        &crate::editor::wav::edit_rules::EDIT_RULES
    }
    fn snapshot_edit_special(event: &editing::SnapshotEditEvent, snapshot: &Self::Snapshot) -> Result<Option<Vec<Self::Mutation>>, Fault> {
        if let Some(patch) = wav_editor_direct_patch(event, snapshot)? {
            return Ok(Some(vec![WavMutation::PatchData(patch)]));
        }
        match event {
            editing::SnapshotEditEvent::SetValue { path, value } if path == "/data/kind" => Ok(Some(vec![WavMutation::SetData(set_data::SetData { data: wav_editor_retag_data(&snapshot.data, value)? })])),
            _ => Ok(None),
        }
    }
}

fn snapshot_io() -> semio_plugin::AppIo {
    semio_plugin::AppIo {
        artifact_schema: STDIO_WAV_DOCUMENT_SCHEMA.into(),
        artifact_media_type: semio_framework::MediaType { class: semio_framework::MediaClass::Data, form: semio_framework::MediaForm::Value },
        ports: vec![semio_plugin::native_snapshot_export::snapshot_pack_output_port()],
        export_formats: Vec::new(), import_formats: Vec::new(),
        artifact: semio_plugin::ArtifactPresentation { id: "data.audio".into(), name: "WAV".into(), dimension: "data".into(), component_kind: "audio".into() },
    }
}

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_wav_editor() -> semio_plugin::AppDefinition {
    let builder = Editor::builder(WAV_DIALECT)
        .document(["semio", "wav"])
        .icon_id("play")
        .mode_def(edit::definition())
        .default_mode_id(edit::MODE_ID)
        .window_kind_def(main::definition())
        .window_kind_def(editing::snapshot_details_window_definition()).window_kind_def(editing::snapshot_source_window_definition())
        .default_layout(edit::layout())
        .io(snapshot_io())
        .media_output(semio_plugin::native_snapshot_export::snapshot_pack_output_port())
        .command(semio_plugin::native_snapshot_export::snapshot_pack_export_command("wav-snapshot.pack"))
        .command(semio_s_artifact_stdio_contract::set_active_example_command())
        .command_args(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_s_artifact_stdio_contract::set_active_example_args(&[(crate::examples::demo::ID, crate::examples::demo::label())], crate::examples::demo::ID))
        .action_destructive(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID)
        .action_describe(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_s_artifact_stdio_contract::set_active_example_description())
        .action_interactive_job(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, InteractiveJobClassification::Migrated);
    let builder = edit_audio::extra_commands().into_iter().fold(builder, |builder, command| builder.command(command));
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
pub const STDIO_WAV_DOCUMENT_SCHEMA: &str = "stdio.wav";
}
//#endregion 🧩️ArtifactItems

//#region 🧩️ArtifactItems3
pub mod artifact_items_3 {
/// 📜 Schema-owned package definition.
pub const ARTIFACT_DEFINITION_SCHEMA: &str = include_str!("../../../../../📜️artifact-definition.json");
}
//#endregion 🧩️ArtifactItems3

//#region 🧩️ArtifactItems4
pub mod artifact_items_4 {
use crate::{ARTIFACT_DEFINITION_SCHEMA};

use crate::{native_codecs};

pub fn definition() -> Result<semio_plugin::ArtifactDefinition, semio_plugin::PluginAssemblyError> {
    let factories = native_codecs();
    let executables = semio_s_artifact_stdio_contract::native_codec_executables(ARTIFACT_DEFINITION_SCHEMA, &factories)?;
    semio_s_artifact_stdio_contract::definition_from_schema_with_executables(ARTIFACT_DEFINITION_SCHEMA, executables)
}
}
//#endregion 🧩️ArtifactItems4

//#region 🧩️ArtifactItems6
pub mod artifact_items_6 {
use crate::{artifact_kind};
use crate::{STDIO_WAV_DOCUMENT_SCHEMA};
pub use crate::standards::riff_pcm::subsets::any::schema::mutations::WavMutation;
pub use crate::standards::riff_pcm::subsets::any::schema::snapshot::WavSnapshot;

/// 💾️ The durable native pack codec: the document persists under the shared binary-media `semio` codec key.
pub fn native_codec() -> store::os_store::serialization::ArtifactCodec {
    let mut codec = store::bare_artifact_codec::<WavSnapshot, WavMutation>(STDIO_WAV_DOCUMENT_SCHEMA);
    codec.extension = "semio";
    codec.pack_schema_hash = semio_framework_hash::Sha256::digest(include_bytes!("../🚪️io/💾️binary/📸️snapshot/📡️.protocol.semio"));
    codec
}

pub fn native_codecs() -> Vec<semio_s_artifact_stdio_contract::NativeCodecFactory> {
    vec![semio_s_artifact_stdio_contract::NativeCodecFactory { id: "stdio.native.wav.v1", artifact: "wav", kind: artifact_kind, codec: native_codec }]
}
}
//#endregion 🧩️ArtifactItems6

//#region 🧩️ArtifactItems5
pub mod artifact_items_5 {
use crate::{ARTIFACT_DEFINITION_SCHEMA};

pub fn formats() -> Result<Vec<semio_plugin::io::FormatDescriptor>, semio_plugin::ArtifactDefinitionError> {
    semio_s_artifact_stdio_contract::format_descriptors(ARTIFACT_DEFINITION_SCHEMA)
}
}
//#endregion 🧩️ArtifactItems5

//#region 🧩️ArtifactItems7
pub mod artifact_items_7 {
use crate::{definition};
use crate::{formats};
use crate::{STDIO_WAV_DOCUMENT_SCHEMA};
use {semio_plugin::ArtifactKindSpec, semio_framework_artifact_reference::Dialect, semio_plugin::MediaClass, semio_plugin::MediaForm, semio_plugin::MediaType, semio_plugin::OsMediaCapability, semio_framework_artifact_reference::StandardId, semio_framework_artifact_reference::SubsetId};
pub use crate::standards::riff_pcm::subsets::any::schema::mutations::WavMutation;
pub use crate::standards::riff_pcm::subsets::any::schema::snapshot::WavSnapshot;

//#region 🔖️ArtifactKind
/// 🗂️ This artifact's `ArtifactKindSpec`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn assembly() -> Result<semio_s_artifact_stdio_contract::ArtifactAssembly, semio_plugin::PluginAssemblyError> {
    semio_s_artifact_stdio_contract::runtime_assembly("wav", definition()?, declaration)
}

/// 🧾️ The runtime `wav` declares: its schema, format, inference descriptor, composers and document codec.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn declaration(definition: semio_plugin::ArtifactDefinition) -> Result<semio_plugin::ArtifactDeclaration, semio_plugin::ArtifactDefinitionError> {
    let formats = formats()?;
    semio_plugin::ArtifactDeclaration::builder(definition)
        .schema(crate::standards::riff_pcm::subsets::any::schema::wav_artifact_schema_descriptor())
        .formats(formats)
        .snapshot_inference::<crate::standards::riff_pcm::subsets::any::schema::inferences::WavInference, _>(crate::standards::riff_pcm::subsets::any::schema::inferences::wav_artifact_inference_descriptor())
        .composers(crate::standards::riff_pcm::subsets::any::io::io_registry::entries())
        .document_codec_bare::<WavSnapshot, WavMutation>(STDIO_WAV_DOCUMENT_SCHEMA, Dialect { artifact_kind: "s.stdio.wav", standard: StandardId("riff-pcm"), subset: SubsetId("*") })
        .try_build()
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn artifact_kind() -> ArtifactKindSpec {
    ArtifactKindSpec {
        id: "s.stdio.wav".into(),
        label: semio_ui_locale::LocalizedLabel::native("Wav", "Wav"),
        source_format: STDIO_WAV_DOCUMENT_SCHEMA.into(),
        component_kind: "stdio".into(),
        dimension: "data".into(),
        media_capability: OsMediaCapability::MeshOnly,
        media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value },
        schema: STDIO_WAV_DOCUMENT_SCHEMA.into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: vec![],
        import_stdio_kinds: vec![],
    }
}
//#endregion 🔖️ArtifactKind
}
//#endregion 🧩️ArtifactItems7

//#region 🧩️ArtifactItems8
pub mod artifact_items_8 {
use crate::{ARTIFACT_DEFINITION_SCHEMA};
use crate::{definition};
use crate::{assembly};
use crate::{formats};
use crate::{native_codecs};

pub fn contribution() -> semio_s_artifact_stdio_contract::ArtifactContribution {
    semio_s_artifact_stdio_contract::ArtifactContribution { definition_constraint: None, identity: "wav", schema: ARTIFACT_DEFINITION_SCHEMA, definition, assembly, formats, native_codecs }
}
}
//#endregion 🧩️ArtifactItems8

//#region 🧩️ArtifactItems9
pub mod artifact_items_9 {
use crate::{artifact_kind};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};

//#region 🔖️Dialect
/// 🪪️ Surface coordinate(s) for this artifact — `artifact_kind` matches the schema descriptor
/// id above verbatim (never guessed); `standard`/`subset` match this file's own on-disk
/// `🏅️standards/🔖️.../🪆️subsets/✳️...` location. Lives at the artifact root (not under
/// `editor`/`viewer`) so a viewer file can read it without ever importing through the
/// sibling `editor` module.
pub const WAV_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.wav", standard: StandardId("riff-pcm"), subset: SubsetId("*") };
//#endregion 🔖️Dialect
}
//#endregion 🧩️ArtifactItems9

#[cfg(test)]
mod artifact_tree_contract {
    /// 🧪️ The manifest declares the artifact tab and the editor renders its tree of entity rows.
    #[test]
    fn declares_the_artifact_tab_and_renders_a_non_empty_entity_tree() {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let definition = super::create_wav_editor();
        let tree = semio_s_artifact_stdio_contract::editing::check_artifact_tree_contract::<super::WavEditor>(&definition, &(<super::WavEditor as semio_plugin::ArtifactEditor>::reference_birth().expect("reference birth"))().expect("reference document")).unwrap_or_else(|reason| panic!("{reason}"));
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|reason| panic!("artifact tree projection: {reason}"));
        semio_plugin::artifact_app_laws::assert_artifact_panel_tree(&definition, &projection);
    }
}

#[cfg(test)]
mod address_presentation_tests {
    use super::*;

    #[test]
    fn mounted_address_is_canonical_localized_and_selectable() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("address.fixture.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let id = case["id"].as_str().unwrap();
            let expected = case["uri"].as_str().unwrap();
            assert_eq!(wav_artifact_address(Some(id)).as_deref(), Some(expected));
            for (locale, key) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
                let field = wav_address_field(Some(id), locale).unwrap();
                let semio_ui_contract::Component::Container(props) = &field.component else { panic!("expected address field") };
                assert_eq!(props.label.as_ref().unwrap().0.as_str(), fixture["labels"][key].as_str().unwrap());
                let input = &field.children[0];
                let semio_ui_contract::Component::Input(props) = &input.component else { panic!("expected selectable address") };
                assert_eq!(props.value.as_str(), expected);
                assert!(!input.disabled);
                assert!(input.bindings.is_empty());
            }
        }
        assert!(wav_artifact_address(None).is_none());
        assert!(wav_artifact_address(Some("")).is_none());
        assert!(wav_artifact_address(Some("bad!id")).is_none());
    }
}
