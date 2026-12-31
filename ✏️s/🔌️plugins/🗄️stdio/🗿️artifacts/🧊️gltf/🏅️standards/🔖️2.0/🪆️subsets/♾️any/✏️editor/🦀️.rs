//! ✏️ glTF editor: viewport, outliner, inspector, findings and the stdio details and source windows over one glTF document.

use crate::editor::gltf::modes::edit;
use crate::editor::gltf::modes::edit::windows::main;
use crate::editor::gltf::commands;
use crate::editor::gltf::panels::inspection;
use crate::viewer::gltf::surface::faults::refuse;
use crate::viewer::gltf::surface::config::{GltfViewConfig, GltfViewConfigMutation};
use crate::viewer::gltf::surface::{cache, lineage, panels, viewport, DOMAIN};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::GltfMutation;
use semio_plugin::app::InteractionView;
use semio_plugin::retained_command::{ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactOwnedToolJobFactory;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactToolPublicationContract;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_ui_locale::{Label, LocalizedLabel};
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
use {semio_framework_artifact_reference::StandardId};
use {semio_framework_artifact_reference::SubsetId};
use semio_plugin::ToolExecutionContract;
use semio_plugin::ToolFactoryKey;
use semio_plugin::ToolJobFactory;
use semio_plugin::EditorApp;
use semio_plugin::InteractiveJobClassification;
use semio_framework_2d_compute::EngineHandles;
use semio_s_artifact_stdio_contract::editing;

//#region 🔖️Dialect
pub const GLTF_ANY_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.gltf", standard: StandardId("2.0"), subset: SubsetId::ANY };
pub const GLTF_ANY_DOCUMENT_SCHEMA: &str = "stdio.gltf";
/// 💾️ What Save writes: one self-contained binary glTF file.
const GLTF_ANY_NATURAL_FILE: semio_plugin::NaturalFileCodec = semio_plugin::NaturalFileCodec { format_kind: "s.stdio.gltf@2.0", extension: ".glb", media_type: "model/gltf-binary", binary: true };
//#endregion 🔖️Dialect

//#region 🔖️Command
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
pub enum GltfAnyEditCommand {
    /// 🎬️ Navbar example picker payload.
    SetActiveExample { example_id: String },
    EditSnapshot { event: editing::SnapshotEditEvent },
    /// 🎮️ One of [`commands::COMMANDS`] with its host arguments.
    Run { tool: String, args: semio_framework_value::DslValue },
}

impl protocol::OpBinary for GltfAnyEditCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = GLTF_ANY_DOCUMENT_SCHEMA_COMMAND_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(semio_framework_pack_json::to_json_string(self).into_bytes())
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let parsed = semio_framework_pack_json::parse_bytes(bytes, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| protocol::ProtocolError::Malformed { what: "GltfAnyEditCommand", offset: 0, detail: error.to_string() })?;
        <Self as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(&parsed)).map_err(|error| protocol::ProtocolError::Malformed { what: "GltfAnyEditCommand", offset: 0, detail: error.to_string() })
    }
}
//#endregion 🔖️Command

const GLTF_ANY_DOCUMENT_SCHEMA_EXAMPLE_CONTRACT: ArtifactToolPublicationContract = ArtifactToolPublicationContract { tool_id: semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Config] };

const fn artifact_publication(tool_id: &'static str) -> ArtifactToolPublicationContract { ArtifactToolPublicationContract { tool_id, lanes: &[ArtifactToolPublicationLane::Artifact] } }
const fn artifact_interaction_publication(tool_id: &'static str) -> ArtifactToolPublicationContract { ArtifactToolPublicationContract { tool_id, lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Interaction] } }

const GLTF_ANY_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    GLTF_ANY_DOCUMENT_SCHEMA_EXAMPLE_CONTRACT,
    artifact_publication("gltfRenameEntity"),
    artifact_publication("gltfSetTransform"),
    artifact_publication("translateSelection"),
    artifact_publication("rotateSelection"),
    artifact_publication("scaleSelection"),
    ArtifactToolPublicationContract { tool_id: "gltfDeleteSelection", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Interaction] },
    ArtifactToolPublicationContract { tool_id: "gltfDuplicateSelection", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Interaction] },
    ArtifactToolPublicationContract { tool_id: "gltfGroupSelection", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Interaction] },
    artifact_publication("gltfReparentNode"),
    artifact_publication("gltfSetDefaultScene"),
    artifact_interaction_publication("gltfAddScene"),
    ArtifactToolPublicationContract { tool_id: "gltfAddNode", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Interaction] },
    ArtifactToolPublicationContract { tool_id: "gltfAddShape", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Interaction] },
    ArtifactToolPublicationContract { tool_id: "gltfAddLight", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Interaction] },
    artifact_interaction_publication("gltfAddTranslationAnimation"),
    artifact_interaction_publication("gltfAddRotationAnimation"),
    artifact_interaction_publication("gltfAddScaleAnimation"),
    artifact_interaction_publication("gltfAddWeightsAnimation"),
    artifact_publication("gltfAppendTranslationTrack"),
    artifact_publication("gltfAppendRotationTrack"),
    artifact_publication("gltfAppendScaleTrack"),
    artifact_publication("gltfAppendWeightsTrack"),
    artifact_interaction_publication("gltfDeleteAnimation"),
    ArtifactToolPublicationContract { tool_id: "gltfAddCamera", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Interaction] },
    artifact_interaction_publication("gltfAddMaterial"),
    artifact_interaction_publication("gltfDuplicateMaterial"),
    artifact_publication("gltfAssignMaterial"),
    artifact_publication("gltfSetMaterial"),
    artifact_publication("gltfSetTexture"),
    artifact_publication("gltfSetProperty"),
    artifact_publication("gltfCleanUnused"),
    ArtifactToolPublicationContract { tool_id: commands::SPLICE_SOURCE_ID, lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "importAbort", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "gltfOpenFiles", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "gltfExportFile", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "gltfExportCopy", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "gltfToggleHidden", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfShowAll", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfToggleIsolate", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfToggleFold", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfCollapseAll", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfExpandAll", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfSetViewOption", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfSearch", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfFrameSelection", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfViewPreset", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "gltfExportPicture", lanes: &[ArtifactToolPublicationLane::Config] },
    ArtifactToolPublicationContract { tool_id: "setCamera", lanes: &[ArtifactToolPublicationLane::Config] },
];
const GLTF_ANY_IMPORT_CONTRACTS: &[ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: GLTF_ANY_IMPORT_TOOL_ID, lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config, ArtifactToolPublicationLane::Interaction] }];
const GLTF_ANY_IMPORT_TOOL_ID: &str = "gltfImportFiles";
const GLTF_ANY_IMPORT_TOOL_IDS: &[&str] = &[GLTF_ANY_IMPORT_TOOL_ID];
/// 📏️ One file of [`commands::import::MAXIMUM_FILE_BYTES`] as base64 beside its envelope.
const GLTF_ANY_IMPORT_BYTES: usize = commands::import::MAXIMUM_FILE_BYTES / 3 * 4 + 16_384;

const GLTF_ANY_RETAINED_TOOL_IDS: &[&str] = &[
    semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
    "gltfRenameEntity",
    "gltfSetTransform",
    "translateSelection",
    "rotateSelection",
    "scaleSelection",
    "gltfDeleteSelection",
    "gltfDuplicateSelection",
    "gltfGroupSelection",
    "gltfReparentNode",
    "gltfSetDefaultScene",
    "gltfAddScene",
    "gltfAddNode",
    "gltfAddShape",
    "gltfAddLight",
    "gltfAddCamera",
    "gltfAddTranslationAnimation",
    "gltfAddRotationAnimation",
    "gltfAddScaleAnimation",
    "gltfAddWeightsAnimation",
    "gltfAppendTranslationTrack",
    "gltfAppendRotationTrack",
    "gltfAppendScaleTrack",
    "gltfAppendWeightsTrack",
    "gltfDeleteAnimation",
    "gltfAddMaterial",
    "gltfDuplicateMaterial",
    "gltfAssignMaterial",
    "gltfSetMaterial",
    "gltfSetTexture",
    "gltfSetProperty",
    "gltfCleanUnused",
    commands::SPLICE_SOURCE_ID,
    "importAbort",
    "gltfOpenFiles",
    "gltfExportFile",
    "gltfExportCopy",
    "gltfToggleHidden",
    "gltfShowAll",
    "gltfToggleIsolate",
    "gltfToggleFold",
    "gltfCollapseAll",
    "gltfExpandAll",
    "gltfSetViewOption",
    "gltfSearch",
    "gltfFrameSelection",
    "gltfViewPreset",
    "gltfExportPicture",
    "setCamera",
];
const fn gltf_document_tool_ids() -> [&'static str; GLTF_ANY_RETAINED_TOOL_IDS.len() + 7] {
    let extra = [
        editing::SET_SNAPSHOT_VALUE_ACTION_ID,
        editing::INSERT_SNAPSHOT_VALUE_ACTION_ID,
        editing::REMOVE_SNAPSHOT_VALUE_ACTION_ID,
        editing::MOVE_SNAPSHOT_VALUE_ACTION_ID,
        editing::RENAME_SNAPSHOT_KEY_ACTION_ID,
        editing::REPLACE_SNAPSHOT_SOURCE_ACTION_ID,
        GLTF_ANY_IMPORT_TOOL_ID,
    ];
    let mut ids = [""; GLTF_ANY_RETAINED_TOOL_IDS.len() + 7];
    ids[0] = GLTF_ANY_RETAINED_TOOL_IDS[0];
    let mut index = 0;
    while index < extra.len() {
        ids[index + 1] = extra[index];
        index += 1;
    }
    index = 1;
    while index < GLTF_ANY_RETAINED_TOOL_IDS.len() {
        ids[index + extra.len()] = GLTF_ANY_RETAINED_TOOL_IDS[index];
        index += 1;
    }
    ids
}
const GLTF_ANY_DOCUMENT_SCHEMA_COMMAND_TOOL_IDS: &[&str] = &gltf_document_tool_ids();
const GLTF_ANY_DOCUMENT_SCHEMA_EXAMPLE_SCHEMA: &str = "stdio.gltf.tool-command.v1";
const GLTF_ANY_DOCUMENT_SCHEMA_EXAMPLE_BYTES: usize = semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM;

fn gltf_any_editor_example_snapshot(example_id: &str) -> GltfSnapshot {
    match example_id {
        crate::examples::demo::ID => crate::examples::demo::decoded_snapshot(),
        crate::examples::material_balls::ID => crate::examples::material_balls::decoded_snapshot(),
        crate::examples::figure_skin::ID => crate::examples::figure_skin::decoded_snapshot(),
        crate::examples::morph_weight::ID => crate::examples::morph_weight::decoded_snapshot(),
        crate::examples::lights_cameras::ID => crate::examples::lights_cameras::decoded_snapshot(),
        crate::examples::furnished_room::ID => crate::examples::furnished_room::decoded_snapshot(),
        _ => GltfSnapshot::default(),
    }
}

fn gltf_any_editor_rows() -> impl Iterator<Item = &'static commands::CommandRow> {
    commands::COMMANDS.iter().chain(commands::VIEW_COMMANDS)
}

fn gltf_any_editor_maximum_raw_bytes(command: &GltfAnyEditCommand) -> usize {
    if gltf_any_editor_command_id(command) == GLTF_ANY_IMPORT_TOOL_ID { GLTF_ANY_IMPORT_BYTES } else { GLTF_ANY_DOCUMENT_SCHEMA_EXAMPLE_BYTES }
}

fn gltf_any_editor_command_id(command: &GltfAnyEditCommand) -> &'static str {
    match command {
        GltfAnyEditCommand::EditSnapshot { event } => event.action_id(),
        GltfAnyEditCommand::SetActiveExample { .. } => semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
        GltfAnyEditCommand::Run { tool, .. } => gltf_any_editor_rows().find(|row| row.id == tool).map_or("other", |row| row.id),
    }
}

fn gltf_any_editor_command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<GltfAnyEditCommand, Fault> {
    if editing::is_snapshot_edit_action(action) { return editing::snapshot_edit_event_from_action(action, args).and_then(|event| event.map(|event| GltfAnyEditCommand::EditSnapshot { event }).ok_or_else(|| refuse("unknown command"))); }
    if gltf_any_editor_rows().any(|row| row.id == action) {
        return Ok(GltfAnyEditCommand::Run { tool: action.to_string(), args: args.cloned().unwrap_or(semio_framework_value::DslValue::Null) });
    }
    match action {
        semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID => Ok(GltfAnyEditCommand::SetActiveExample { example_id: semio_s_artifact_stdio_contract::example_id_argument(args, "") }),
        _ => Err(refuse("unknown command")),
    }
}

fn gltf_any_editor_retained_extent(command: &GltfAnyEditCommand, _snapshot: &GltfSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    (!matches!(command, GltfAnyEditCommand::EditSnapshot { .. })).then_some(1)
}

fn gltf_any_editor_run(tool: &str, args: &semio_framework_value::DslValue, snapshot: &GltfSnapshot, config: &GltfViewConfig, selected: &[String], operation: Option<&AppOperationContext>, document_id: &str) -> Result<Emit<GltfMutation, GltfViewConfigMutation, NoDraftMutation>, Fault> {
    let instance = operation.map_or(0, |operation| operation.app_instance_id);
    let plan = match tool {
        GLTF_ANY_IMPORT_TOOL_ID => {
            commands::import::verify_picture_owner(args, operation)?;
            commands::plan_import(args, snapshot, config, instance, document_id)?
        }
        "gltfOpenFiles" => commands::Plan { effects: vec![commands::import::request(args, operation)], ..Default::default() },
        commands::SPLICE_SOURCE_ID => {
            let spliced = spliced_source_snapshot(args, snapshot)?;
            commands::Plan { effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&spliced, GLTF_ANY_DOCUMENT_SCHEMA)], config: commands::import::fresh_view(Some(config), document_id, Some(&spliced)), ..Default::default() }
        }
        "importPickBegin" => {
            let sequence = args.get("pickSequence").and_then(semio_framework_value::DslValue::as_str).ok_or_else(|| refuse("a pick sequence is required"))?;
            if !commands::import::begin_pick(instance, sequence) { return Err(refuse("the pick could not begin")); }
            commands::Plan::default()
        }
        "importPickFinish" => {
            let sequence = args.get("pickSequence").and_then(semio_framework_value::DslValue::as_str).ok_or_else(|| refuse("a pick sequence is required"))?;
            if !commands::import::retire_pick(instance, sequence, "finish") { return Err(refuse("the pick could not finish")); }
            commands::Plan::default()
        }
        "importAbort" => {
            if let Some(sequence) = args.get("pickSequence").and_then(semio_framework_value::DslValue::as_str) {
                if !commands::import::retire_pick(instance, sequence, "abort") { return Err(refuse("the pick could not abort")); }
            } else { commands::import::discard(instance); }
            commands::Plan::default()
        }
        _ => commands::plan(tool, args, snapshot, config, selected, document_id)?,
    };
    Ok(Emit { artifact_mutations: plan.mutations, config_mutations: plan.config, effects: plan.effects, interaction_writes: plan.select.map(commands::selection_write).into_iter().collect(), ..Default::default() })
}

/// 📏️ Rejects sources already known to exceed the text limit without building a snapshot value.
fn gltf_source_preflight(snapshot: &GltfSnapshot) -> bool {
    let limit = editing::SNAPSHOT_SOURCE_TEXT_MAXIMUM_BYTES;
    let buffers = snapshot.buffers.iter().try_fold(0usize, |total, buffer| total.checked_add(buffer.len()).filter(|size| *size < limit / 2));
    let document = &snapshot.document;
    let strings = document.nodes.iter().filter_map(|node| node.name.as_ref())
        .chain(document.images.iter().filter_map(|image| image.uri.as_ref()))
        .chain(document.buffers.iter().filter_map(|buffer| buffer.uri.as_ref()));
    buffers.is_some() && strings.map(String::len).try_fold(0usize, |total, bytes| total.checked_add(bytes).filter(|size| *size <= limit)).is_some()
}

/// 📐 The authoritative pretty source shared by the Source window and its Apply command.
fn gltf_source_text(snapshot: &GltfSnapshot) -> Option<String> {
    if !gltf_source_preflight(snapshot) { return None; }
    editing::snapshot_edit_source_bounded(snapshot, editing::SNAPSHOT_SOURCE_TEXT_MAXIMUM_BYTES)
}

/// ✂️ The document the Source window's change ranges describe.
fn spliced_source_snapshot(args: &semio_framework_value::DslValue, snapshot: &GltfSnapshot) -> Result<GltfSnapshot, Fault> {
    let changes = args.get("splices").and_then(semio_framework_value::DslValue::as_str).ok_or_else(|| refuse("the source changes do not fit the document"))?;
    let before = gltf_source_text(snapshot).ok_or_else(|| refuse("the document is too large to edit as text"))?;
    let source = editing::snapshot_source_with_changes(&before, changes).ok_or_else(|| refuse("the source changes do not fit the document"))?;
    let mut edited = editing::snapshot_from_edit_source::<GltfSnapshot>(&source).map_err(editing::snapshot_edit_fault)?;
    edited.omitted_opaque_glb_chunks |= snapshot.omitted_opaque_glb_chunks;
    semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::validate_document(&edited.document).map_err(|error| refuse(&error))?;
    Ok(edited)
}

/// 📜️ The Source window: the document as text, or why it is too large to edit as text.
fn gltf_source_window(doc: &ArtifactView<'_, GltfSnapshot>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let requests = semio_plugin::WindowResourceRequests::scene(view_state, editing::SNAPSHOT_SOURCE_BODY_KEY);
    editing::render_snapshot_source_changes(gltf_source_text(doc.snapshot), commands::SPLICE_SOURCE_ID, semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc)?, view_state.locale, requests.as_ref())
}

fn gltf_any_editor_retained_reduce(
    command: &GltfAnyEditCommand,
    snapshot: &GltfSnapshot,
    config: &GltfViewConfig,
    _history: &semio_plugin::HistoryView,
    interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<GltfAnyEditor>>>,
    operation: &AppOperationContext,
    keep_going: &mut dyn FnMut() -> bool,
) -> Result<Emit<GltfMutation, GltfViewConfigMutation, NoDraftMutation>, Fault> {
    match command {
        GltfAnyEditCommand::SetActiveExample { example_id } => {
            let example = gltf_any_editor_example_snapshot(example_id);
            Ok(Emit {
                effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&example, GLTF_ANY_DOCUMENT_SCHEMA)],
                config_mutations: commands::import::fresh_view(Some(config), &operation.parent_document_id, Some(&example)),
                ..Default::default()
            })
        }
        GltfAnyEditCommand::Run { tool, args } if tool == GLTF_ANY_IMPORT_TOOL_ID => {
            commands::import::verify_picture_owner(args, Some(operation))?;
            let plan = commands::import::receive_controlled(args, snapshot, operation.app_instance_id, config, &operation.parent_document_id, keep_going)?;
            Ok(Emit { artifact_mutations: plan.mutations, config_mutations: plan.config, effects: plan.effects, interaction_writes: plan.select.map(commands::selection_write).into_iter().collect(), ..Default::default() })
        }
        GltfAnyEditCommand::Run { tool, args } => gltf_any_editor_run(tool, args, snapshot, config, interaction.selection.get(DOMAIN).map_or(&[][..], |selection| selection.ids.as_slice()), Some(operation), &operation.parent_document_id),
        GltfAnyEditCommand::EditSnapshot { .. } => Err(refuse("unknown command")),
    }
}

struct GltfAnyEditorExampleFactory {
    keys: Vec<ToolFactoryKey>,
}

impl GltfAnyEditorExampleFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: GLTF_ANY_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for GltfAnyEditorExampleFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<GltfAnyEditor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<GltfAnyEditor>>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { GLTF_ANY_DOCUMENT_SCHEMA_EXAMPLE_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { ToolExecutionContract::bounded_first_step(GLTF_ANY_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 64, 1, 65_536, 7_500) }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: GLTF_ANY_DOCUMENT_SCHEMA_EXAMPLE_BYTES, checkpoint_resume: false);
}

impl ArtifactOwnedToolJobFactory for GltfAnyEditorExampleFactory {
    type Owner = EditorApp<GltfAnyEditor>;
    const TOOL_IDS: &'static [&'static str] = GLTF_ANY_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = GLTF_ANY_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = GLTF_ANY_PUBLICATION_CONTRACTS;
}
struct GltfAnyImportFactory {
    keys: Vec<ToolFactoryKey>,
}

impl ToolJobFactory for GltfAnyImportFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<GltfAnyEditor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<GltfAnyEditor>>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { GLTF_ANY_DOCUMENT_SCHEMA_EXAMPLE_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { gltf_any_import_contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: GLTF_ANY_IMPORT_BYTES, checkpoint_resume: false);
}

impl ArtifactOwnedToolJobFactory for GltfAnyImportFactory {
    type Owner = EditorApp<GltfAnyEditor>;
    const TOOL_IDS: &'static [&'static str] = GLTF_ANY_IMPORT_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = GLTF_ANY_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = GLTF_ANY_IMPORT_CONTRACTS;
}

fn gltf_any_import_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(GLTF_ANY_IMPORT_BYTES, 64, 1, 4 * commands::import::MAXIMUM_FILE_BYTES, 7_500)
}

//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct GltfAnyEditor;

impl ArtifactEditor for GltfAnyEditor {
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![
            crate::examples::demo::source(),
            crate::examples::material_balls::source(),
            crate::examples::figure_skin::source(),
            crate::examples::morph_weight::source(),
            crate::examples::lights_cameras::source(),
            crate::examples::furnished_room::source(),
        ]
    }
    type Snapshot = GltfSnapshot;
    type Mutation = GltfMutation;
    type Config = GltfViewConfig;
    type ConfigMutation = GltfViewConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = GltfAnyEditCommand;

    const DIALECT: Dialect = GLTF_ANY_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = GLTF_ANY_DOCUMENT_SCHEMA;

    fn natural_file_codec() -> Option<semio_plugin::NaturalFileCodec> {
        Some(GLTF_ANY_NATURAL_FILE)
    }

    fn encode_natural_file(snapshot: &Self::Snapshot) -> Result<Vec<u8>, semio_plugin::MediaError> {
        if snapshot.omitted_opaque_glb_chunks {
            return Err(semio_plugin::MediaError::Payload("artifact:native".into(), "Saving this model would omit unrecognized GLB chunks. Export a copy from the 3D view.".into()));
        }
        semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::export_self_contained(snapshot, semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSourceForm::Glb).map_err(|error| semio_plugin::MediaError::Payload("artifact:native".into(), error))
    }

    fn decode_natural_file(bytes: &[u8]) -> Result<Self::Snapshot, semio_plugin::MediaError> {
        let decoded = if bytes.starts_with(b"glTF") { semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::decode_glb(bytes) } else { semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document(bytes) };
        decoded.map_err(|error| semio_plugin::MediaError::Payload("artifact:native".into(), error))
    }

    fn import_media(port: &str, media: &semio_plugin::app::Media, _doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, semio_plugin::MediaError> {
        semio_s_artifact_stdio_contract::import_media_as_load::<Self>(port, media).map(|emit| Emit { config_mutations: commands::import::fresh_view(None, "", None), ..emit })
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        const FILE: &str = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🦀️.rs";
        const CONTROLLER: &str = "s.stdio.gltf@2.0/*#editor";
        let mut proofs: Vec<_> = GLTF_ANY_RETAINED_TOOL_IDS
            .iter()
            .map(|tool| semio_plugin::ArtifactBoundedFirstStepProof::new::<EditorApp<Self>>(FILE, CONTROLLER, "GltfAnyEditorExampleFactory", tool, "stdio.gltf", ToolExecutionContract::bounded_first_step(GLTF_ANY_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 64, 1, 65_536, 7_500)).with_factory_type::<EditorApp<Self>, GltfAnyEditorExampleFactory>())
            .collect();
        proofs.push(semio_plugin::ArtifactBoundedFirstStepProof::new::<EditorApp<Self>>(FILE, CONTROLLER, "GltfAnyImportFactory", GLTF_ANY_IMPORT_TOOL_ID, "stdio.gltf", gltf_any_import_contract()).with_factory_type::<EditorApp<Self>, GltfAnyImportFactory>());
        proofs.extend(editing::snapshot_edit_bounded_first_step_proofs::<Self>(FILE, CONTROLLER, "stdio.gltf"));
        proofs
    }

    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        crate::viewer::gltf::surface::faults::notices()
    }

    fn import_maximum_bytes(action: &str) -> usize {
        if action == GLTF_ANY_IMPORT_TOOL_ID { GLTF_ANY_IMPORT_BYTES } else { semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES }
    }

    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<GltfAnyEditCommand>> {
        Some(&semio_plugin::OriginalActionCommandBridge(<Self as ArtifactEditor>::command_from_action, gltf_any_editor_maximum_raw_bytes))
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        registry.register(GltfAnyEditorExampleFactory::new(registry.controller_id()))?;
        let keys = vec![ToolFactoryKey::new(registry.controller_id(), GLTF_ANY_IMPORT_TOOL_ID)];
        registry.register(GltfAnyImportFactory { keys })?;
        editing::register_snapshot_edit_tool_factory::<Self>(registry)
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if editing::is_snapshot_edit_action(&original.tool_id) { return editing::build_snapshot_edit_tool_job::<Self>(request, output, cx); }
        if !GLTF_ANY_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) && original.tool_id != GLTF_ANY_IMPORT_TOOL_ID {
            return Ok(false);
        }
        if gltf_any_editor_command_id(&original.command) != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "stdio-example-tool-mismatch").into());
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, gltf_any_editor_command_id, gltf_any_editor_maximum_raw_bytes(&original.command), 1, false, |request| BoundedArtifactCommandWork::new_controlled(gltf_any_editor_command_id(&request.command), gltf_any_editor_retained_reduce, gltf_any_editor_retained_extent))
    }

    semio_s_artifact_stdio_contract::snapshot_editing_publication_authority!();

    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Config, Self::ConfigMutation>())
    }

    fn command_id(command: &Self::Command) -> &'static str { gltf_any_editor_command_id(command) }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        if action == GLTF_ANY_IMPORT_TOOL_ID { return Ok(GltfAnyEditCommand::Run { tool: action.to_owned(), args: args.take().unwrap_or(semio_framework_value::DslValue::Null) }); }
        let args = args.as_ref(); gltf_any_editor_command_from_action(action, args) }

    fn reference_birth()->Option<fn()->Result<GltfSnapshot, Fault>>{Some(||{
        Ok(GltfSnapshot::default())
    })}

    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, Fault> {
        let document_id = doc.operation_optional().map(|operation| operation.parent_document_id.as_str()).or(doc.parent_document_id()).unwrap_or_default();
        match command {
            GltfAnyEditCommand::EditSnapshot { event } => {
                let emit = <Self as editing::SnapshotEditingEditor>::snapshot_edit_emit(event, doc.snapshot)?;
                <Self as editing::SnapshotEditingEditor>::finalize_snapshot_view(emit, event, cfg.snapshot, document_id)
            },
            GltfAnyEditCommand::SetActiveExample { example_id } => {
                let example = gltf_any_editor_example_snapshot(example_id);
                Ok(Emit {
                    effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&example, GLTF_ANY_DOCUMENT_SCHEMA)],
                    config_mutations: commands::import::fresh_view(Some(cfg.snapshot), document_id, Some(&example)),
                    ..Default::default()
                })
            }
            GltfAnyEditCommand::Run { tool, args } => gltf_any_editor_run(tool, args, doc.snapshot, cfg.snapshot, interaction.selection(DOMAIN).ids.as_slice(), doc.operation_optional(), document_id),
        }
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        gltf_any_editor_render(body_key, doc, cfg.snapshot, view_state, &[], None)
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        _transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        gltf_any_editor_render(body_key, doc, cfg.snapshot, view_state, interaction.selection(DOMAIN).ids.as_slice(), interaction.hover(DOMAIN, "pointer").ids.first().map(String::as_str)).map(Some).map_err(Into::into)
    }

    fn config_follows_document_edit(_verb: &str) -> bool {
        true
    }

    fn config_following_edit<'a>(snapshot: &Self::Snapshot, mutations: &mut dyn Iterator<Item = &'a Self::Mutation>, config: &Self::Config, document_id: &str) -> Vec<Self::ConfigMutation> {
        lineage::follow_edits(snapshot, mutations, config, document_id)
    }

    fn clipboard_media_type() -> Option<semio_plugin::MediaType> {
        Some(commands::clipboard::media_type())
    }

    fn copy_fragment(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, interaction: &InteractionView<'_>) -> Result<semio_framework::kernel::ClipboardFragment, semio_framework::kernel::ClipboardError> {
        commands::clipboard::copy(doc.snapshot, &interaction.selection(DOMAIN).ids, GLTF_ANY_DOCUMENT_SCHEMA)
    }

    fn cut_fragment(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, interaction: &InteractionView<'_>) -> Result<semio_framework::kernel::ClipboardFragment, semio_framework::kernel::ClipboardError> {
        commands::clipboard::cut_copy(doc.snapshot, &interaction.selection(DOMAIN).ids, GLTF_ANY_DOCUMENT_SCHEMA)
    }

    fn cut_emit(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, interaction: &InteractionView<'_>) -> Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation> {
        commands::clipboard::cut(doc.snapshot, &interaction.selection(DOMAIN).ids)
    }

    fn paste_emit(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, fragment: &semio_framework::kernel::ClipboardFragment, _placement: &semio_framework::kernel::PastePlacement) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, semio_framework::kernel::ClipboardError> {
        commands::clipboard::paste(doc.snapshot, fragment)
    }

    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
        Ok(crate::viewer::gltf::surface::view::topology(&doc.snapshot.document))
    }

    fn interaction_select_all_with_config(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, _view: Option<&semio_plugin::ViewModel>, domain_id: &str, _selected: &[String]) -> Option<Vec<String>> {
        let document_id = doc.operation_optional().map(|operation| operation.parent_document_id.as_str()).or(doc.parent_document_id()).unwrap_or_default();
        (domain_id == DOMAIN).then(|| crate::viewer::gltf::surface::view::shown_node_ids(cfg.snapshot, &doc.snapshot.document, document_id))
    }

    fn context_menu_with_request_context(_request: &semio_plugin::ContextMenuRequest, _doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel, interaction: &InteractionView<'_>, registry: &semio_plugin::AppActionRegistry) -> Vec<semio_plugin::ContextMenuItemSpec> {
        let mut menu = semio_plugin::Menu::of(registry, view_state);
        let selected = &interaction.selection(DOMAIN).ids;
        if !selected.is_empty() {
            menu = menu.command("cut").command("copy");
        }
        menu = menu.command("paste").separator();
        if !selected.is_empty() {
            if selected.len() == 1 {
                menu = menu.command("gltfRenameEntity");
            }
            menu = menu.command("gltfDuplicateSelection").command("gltfGroupSelection").command("gltfToggleHidden").command("gltfToggleIsolate").command("gltfToggleFold").destructive_command("gltfDeleteSelection").separator();
        }
        menu = menu.action("selectAll");
        if !selected.is_empty() {
            menu = menu.action("clearSelection");
        }
        menu.separator().command("gltfAddShape").command("gltfAddLight").command("gltfAddCamera").command("gltfAddNode").command("gltfAddScene").separator().command("gltfFrameSelection").command("gltfShowAll").command("gltfOpenFiles").command("gltfExportFile").build()
    }
}

fn gltf_any_editor_render(body_key: &str, doc: &ArtifactView<'_, GltfSnapshot>, config: &GltfViewConfig, view_state: &semio_plugin::ViewModel, selected: &[String], hovered: Option<&str>) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let controller = "s.stdio.gltf@2.0/*#editor";
    let locale = view_state.locale;
    let windows = semio_plugin::TreeWindows::for_body(view_state, body_key);
    match body_key {
        main::BODY_KEY => {
            let surface = viewport::render(doc.snapshot, cache::revision(doc), doc.parent_document_id(), config, selected, hovered, view_state.window_utility(None), true, view_state, main::SURFACE_ID, main::BODY_KEY)?;
            if doc.snapshot.omitted_opaque_glb_chunks {
                viewport::opaque_glb_export_controls(surface, locale, controller)
            } else {
                Ok(surface)
            }
        }
        main::OUTLINER_BODY_KEY => panels::outliner(doc.snapshot, doc.parent_document_id().unwrap_or_default(), config, &windows, locale, controller, true),
        main::FINDINGS_BODY_KEY => panels::findings(doc.snapshot, cache::revision(doc), &windows, locale, controller),
        main::INSPECTOR_BODY_KEY => inspection::render(doc.snapshot, selected, &windows, locale, controller),
        editing::ARTIFACT_TREE_BODY_KEY => editing::render_artifact_tree_snapshot(doc, view_state, controller),
        editing::SNAPSHOT_DETAILS_BODY_KEY => editing::render_snapshot_details(doc, locale, controller, &windows),
        editing::SNAPSHOT_SOURCE_BODY_KEY => gltf_source_window(doc, view_state),
        _ => return semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
    }
    .map(semio_plugin::built_to_component_tree)
}
//#endregion 🔖️Editor


/// 🧽️ A rewritten source is another document: its view starts over. Node edits are followed by the lineage.
fn snapshot_view_changes(event: &editing::SnapshotEditEvent, config: &GltfViewConfig, document_id: &str) -> Vec<GltfViewConfigMutation> {
    if !matches!(event, editing::SnapshotEditEvent::ReplaceSource { .. }) {
        return Vec::new();
    }
    commands::import::fresh_view(Some(config), document_id, None)
}

impl editing::SnapshotEditingEditor for GltfAnyEditor {
    const SNAPSHOT_PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: editing::SET_SNAPSHOT_VALUE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: editing::INSERT_SNAPSHOT_VALUE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: editing::REMOVE_SNAPSHOT_VALUE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: editing::MOVE_SNAPSHOT_VALUE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: editing::RENAME_SNAPSHOT_KEY_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
        ArtifactToolPublicationContract { tool_id: editing::REPLACE_SNAPSHOT_SOURCE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Config] },
    ];
    fn finalize_snapshot_view(mut emit: Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, event: &editing::SnapshotEditEvent, config: &Self::Config, document_id: &str) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, Fault> {
        emit.config_mutations.extend(snapshot_view_changes(event, config, document_id));
        Ok(emit)
    }

    fn snapshot_edit_event(command: &Self::Command) -> Option<&editing::SnapshotEditEvent> {
        match command { GltfAnyEditCommand::EditSnapshot { event } => Some(event), _ => None }
    }
    fn snapshot_edit_rules() -> &'static editing::EditRules {
        &edit_rules::RULES
    }
    fn snapshot_edit_special(event: &editing::SnapshotEditEvent, snapshot: &Self::Snapshot) -> Result<Option<Vec<Self::Mutation>>, Fault> {
        edit_rules::resolve_special(snapshot, event)
    }
}


//#region 🔖️EditRules
#[path = "🧭️edit-rules/🦀️.rs"]
mod edit_rules;
//#endregion 🔖️EditRules

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_gltf_any_editor() -> semio_plugin::AppDefinition {
    let mut builder = Editor::builder(GLTF_ANY_DIALECT)
        .document(["stdio", "gltf"])
        .icon_id("box")
        .mode_def(edit::definition())
        .default_mode_id(edit::GLTF_ANY_EDIT_MODE_ID)
        .window_kind_def(main::definition())
        .window_kind_def(main::outliner_definition())
        .window_kind_def(main::inspector_definition())
        .window_kind_def(main::findings_definition())
        .window_kind_def(editing::snapshot_details_window_definition())
        .window_kind_def(editing::snapshot_source_window_definition())
        .default_layout(edit::layout())
        .interaction(main::interaction())
        .command(semio_s_artifact_stdio_contract::set_active_example_command())
        .command_args(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_s_artifact_stdio_contract::set_active_example_args(&[(crate::examples::demo::ID, crate::examples::demo::label()), (crate::examples::material_balls::ID, crate::examples::material_balls::label()), (crate::examples::figure_skin::ID, crate::examples::figure_skin::label()), (crate::examples::morph_weight::ID, crate::examples::morph_weight::label()), (crate::examples::lights_cameras::ID, crate::examples::lights_cameras::label()), (crate::examples::furnished_room::ID, crate::examples::furnished_room::label())], crate::examples::demo::ID))
        .action_destructive(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID)
        .action_describe(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_s_artifact_stdio_contract::set_active_example_description())
        .action_interactive_job(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, InteractiveJobClassification::Migrated);
    for (id, en, de, icon) in [("move", "Move", "Verschieben", "move"), ("rotate", "Rotate", "Drehen", "rotate-cw"), ("scale", "Scale", "Skalieren", "scaling")] {
        builder = builder.utility(semio_plugin::UtilityDefinition { group: Some("transform".into()), category: Some(semio_plugin::UtilityCategory::Utilities), ..semio_plugin::UtilityDefinition::new(id, LocalizedLabel::native(en, de), icon) });
    }
    for (id, en, de, icon) in [("selectMarquee", "Box Select", "Rahmenauswahl", "square-dashed"), ("selectLasso", "Lasso Select", "Lassoauswahl", "lasso")] {
        builder = builder.utility(semio_plugin::UtilityDefinition { group: Some("selection".into()), category: Some(semio_plugin::UtilityCategory::Selection), ..semio_plugin::UtilityDefinition::new(id, LocalizedLabel::native(en, de), icon) });
    }
    for (key, utility) in [("b", "selectMarquee"), ("l", "selectLasso"), ("g", "move"), ("r", "rotate"), ("s", "scale")] {
        builder = builder.keybinding_with_args(key, "setActiveUtility", semio_framework_value::DslValue::object([("utilityId".to_string(), semio_framework_value::DslValue::String(utility.to_string()))]));
    }
    for row in gltf_any_editor_rows() {
        let kind = if row.edits { semio_plugin::ActionKind::Mutation } else { semio_plugin::ActionKind::View };
        builder = builder
            .command(semio_plugin::CommandDefinition::new(row.id, LocalizedLabel::native(row.name.0, row.name.1), if row.edits { "document" } else { "view" }, "box", kind).with_in_palette(![GLTF_ANY_IMPORT_TOOL_ID, "importAbort", commands::SPLICE_SOURCE_ID].contains(&row.id)))
            .action_describe(row.id, LocalizedLabel::native(row.description.0, row.description.1))
            .action_interactive_job(row.id, InteractiveJobClassification::Migrated);
        if row.destructive {
            builder = builder.action_destructive(row.id);
        }
        for (keys, name, value) in row.shortcuts {
            builder = if name.is_empty() {
                builder.keybinding(*keys, row.id)
            } else {
                builder.keybinding_with_args(*keys, row.id, semio_framework_value::DslValue::object([(name.to_string(), semio_framework_value::DslValue::String(value.to_string()))]))
            };
        }
    }
    let choice = |id: &str, en: &'static str, de: &'static str, options: &[(&str, &'static str, &'static str)]| {
        semio_plugin::ActionArgDef::select(id, LocalizedLabel::native(en, de), options.iter().map(|(value, en, de)| semio_plugin::ActionArgOption::new(*value, LocalizedLabel::native(*en, *de))).collect()).default_value(&options[0].0.to_string())
    };
    let animation_args = |axes: [(&'static str, &'static str); 3]| {
        ["x", "y", "z"].into_iter().zip(axes).map(|(axis, (en, de))| (axis, en, de))
            .chain([("duration", "Duration (seconds)", "Dauer (Sekunden)")])
            .map(|(id, en, de)| semio_plugin::ActionArgDef::number(id, LocalizedLabel::native(en, de)))
            .collect::<Vec<_>>()
    };
    builder = builder
        .command_args("gltfRenameEntity", vec![semio_plugin::ActionArgDef::text("value", LocalizedLabel::native("Name", "Name"))])
        .command_args("gltfSetViewOption", crate::viewer::gltf::surface::view::view_option_args())
        .command_args("gltfViewPreset", crate::viewer::gltf::surface::view::preset_args())
        .command_args("gltfExportPicture", crate::viewer::gltf::surface::view::picture_args())
        .command_args("gltfAddShape", vec![choice("shape", "Shape", "Form", &[("box", "Box", "Quader"), ("plane", "Plane", "Ebene"), ("sphere", "Sphere", "Kugel"), ("cylinder", "Cylinder", "Zylinder"), ("cone", "Cone", "Kegel"), ("torus", "Torus", "Torus")])])
        .command_args("gltfAddLight", vec![choice("kind", "Kind", "Art", &[("point", "Point", "Punkt"), ("spot", "Spot", "Spot"), ("directional", "Directional", "Richtung")])])
        .command_args("gltfAddTranslationAnimation", animation_args([("End X", "Ende X"), ("End Y", "Ende Y"), ("End Z", "Ende Z")]))
        .command_args("gltfAddRotationAnimation", animation_args([("End X (degrees)", "Ende X (Grad)"), ("End Y (degrees)", "Ende Y (Grad)"), ("End Z (degrees)", "Ende Z (Grad)")]))
        .command_args("gltfAddScaleAnimation", animation_args([("End X scale", "Endskalierung X"), ("End Y scale", "Endskalierung Y"), ("End Z scale", "Endskalierung Z")]))
        .command_args("gltfAddCamera", vec![choice("kind", "Projection", "Projektion", &[("perspective", "Perspective", "Perspektivisch"), ("orthographic", "Orthographic", "Orthografisch")])])
        .command_args("gltfExportFile", vec![choice("format", "Format", "Format", &[("glb", "Binary (.glb)", "Binär (.glb)"), ("gltf", "Text (.gltf)", "Text (.gltf)")])])
        .command_args("gltfExportCopy", vec![choice("format", "Format", "Format", &[("glb", "Binary (.glb)", "Binär (.glb)"), ("gltf", "Text (.gltf)", "Text (.gltf)")])])
        .command_args(commands::SPLICE_SOURCE_ID, vec![semio_plugin::ActionArgDef::text("splices", LocalizedLabel::native("Source changes", "Quelltextänderungen")).required()])
        .command_args("gltfOpenFiles", vec![choice("mode", "Action", "Aktion", &[("open", "Open", "Öffnen"), ("add", "Import into scene", "In Szene importieren")])])
        .command_args(GLTF_ANY_IMPORT_TOOL_ID, semio_plugin::ActionArgDef::file_drop_set(&[".glb", ".gltf", ".zip", ".bin", ".png", ".jpg", ".jpeg", ".webp"], &[".glb", ".gltf"], commands::import::MAXIMUM_FILE_BYTES as u32, 4 * commands::import::MAXIMUM_FILE_BYTES as u32));
    let mut definition = editing::snapshot_edit_commands_with(builder).build_definition();
    semio_plugin::declare_natural_open_extensions(&mut definition, GLTF_ANY_NATURAL_FILE, &[".gltf"]);
    definition
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "🎞️retained-import/🦀️.rs"]
mod retained_import;
//#endregion 🧪️Tests

#[cfg(test)]
mod artifact_tree_contract {
    /// 🧪️ The manifest declares the artifact tab and the editor renders its tree of entity rows.
    #[test]
    fn declares_the_artifact_tab_and_renders_a_non_empty_entity_tree() {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let definition = super::create_gltf_any_editor();
        let tree = semio_s_artifact_stdio_contract::editing::check_artifact_tree_contract::<super::GltfAnyEditor>(&definition, &(<super::GltfAnyEditor as semio_plugin::ArtifactEditor>::reference_birth().expect("reference birth"))().expect("reference document")).unwrap_or_else(|reason| panic!("{reason}"));
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|reason| panic!("artifact tree projection: {reason}"));
        semio_plugin::artifact_app_laws::assert_artifact_panel_tree(&definition, &projection);
    }
}
