//! ✏️ BCF editor — thin, kit-based editor surface (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.1). `BcfAnyEditor`
//! implements `ArtifactEditor`, wiring the shared `TableWindowKit` to a single Main window.

use crate::editor::bcf::modes::edit;
use crate::editor::bcf::modes::edit::windows::main;
use crate::standards::v2_1::subsets::any::schema::mutations::{insert_topic::InsertTopic,remove_topic::RemoveTopic,set_topic_markup::SetTopicMarkup,BcfMutation};

use crate::standards::v2_1::subsets::any::schema::snapshot::{BcfSnapshot, BcfTopic};
use semio_framework_2d_compute::EngineHandles;
use semio_plugin::app::InteractionView;
use semio_plugin::retained_command::{ArtifactRetainedCommandInputs, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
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
use {semio_framework_artifact_reference::StandardId};
use {semio_framework_artifact_reference::SubsetId};
use semio_plugin::ToolExecutionContract;
use semio_plugin::ToolFactoryKey;
use semio_plugin::ToolJobFactory;
use semio_plugin::ToolJobFactoryError;
use semio_plugin::ToolOperationSpec;
use semio_ui_locale::Label;
use semio_s_artifact_stdio_contract::editing;
use semio_s_artifact_stdio_contract::editing::SnapshotEditEvent;
#[cfg(test)] use semio_s_artifact_stdio_contract::pack;

//#region 🔖️Dialect
pub const BCF_ANY_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.bcf", standard: StandardId("2.1"), subset: SubsetId::ANY };
pub const BCF_ANY_DOCUMENT_SCHEMA: &str = "stdio.bcf";
//#endregion 🔖️Dialect

//#region 🔖️Command
/// ✏️ The standard table-cell edit, guarded by a whole-snapshot revision because BCF topics are
/// stored positionally. The reducer publishes the topic-markup leaf, or a path-scoped snapshot patch for the GUID, after
/// changing exactly one modeled topic field.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
pub enum BcfAnyEditCommand {
    SetCell {
        row: u32,
        column: u32,
        revision: String,
        value: String,
    },
    EditSnapshot {
        event: SnapshotEditEvent,
    },
    /// 🎬️ The navbar example picker's payload.
    SetActiveExample {
        example_id: String,
    },
}

impl protocol::OpBinary for BcfAnyEditCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = BCF_COMMAND_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(semio_framework_pack_json::to_json_string(self).into_bytes())
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let parsed = semio_framework_pack_json::parse_bytes(bytes, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| protocol::ProtocolError::Malformed { what: "bcf-edit-command", offset: 0, detail: error.to_string() })?;
        <Self as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(&parsed)).map_err(|error| protocol::ProtocolError::Malformed { what: "bcf-edit-command", offset: 0, detail: error.to_string() })
    }
}
//#endregion 🔖️Command

const BCF_RETAINED_TOOL_IDS: &[&str] = &[semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, "set-cell"];
const BCF_COMMAND_TOOL_IDS: &[&str] = &[
    semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
    "set-cell",
    editing::SET_SNAPSHOT_VALUE_ACTION_ID,
    editing::INSERT_SNAPSHOT_VALUE_ACTION_ID,
    editing::REMOVE_SNAPSHOT_VALUE_ACTION_ID,
    editing::MOVE_SNAPSHOT_VALUE_ACTION_ID,
    editing::RENAME_SNAPSHOT_KEY_ACTION_ID,
    editing::REPLACE_SNAPSHOT_SOURCE_ACTION_ID,
];
const BCF_RETAINED_PAYLOAD_SCHEMA: &str = "stdio.bcf.tool-command.v1";
const BCF_RETAINED_RAW_BYTES: usize = 8_192;
const BCF_RETAINED_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "set-cell", lanes: &[ArtifactToolPublicationLane::Artifact] },
];

pub fn bcf_example_snapshot(example_id: &str) -> BcfSnapshot {
    if example_id == crate::examples::demo::ID {
        <BcfSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(crate::examples::demo::PRIMARY_TEXT).unwrap_or_default()
    } else {
        BcfSnapshot::default()
    }
}

fn bcf_command_id(command: &BcfAnyEditCommand) -> &'static str {
    match command {
        BcfAnyEditCommand::SetCell { .. } => "set-cell",
        BcfAnyEditCommand::EditSnapshot { event } => event.action_id(),
        BcfAnyEditCommand::SetActiveExample { .. } => semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
    }
}

pub fn bcf_command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<BcfAnyEditCommand, Fault> {
    if let Some(event) = editing::snapshot_edit_event_from_action(action, args)? {
        return Ok(BcfAnyEditCommand::EditSnapshot { event });
    }
    match action {
        semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID => Ok(BcfAnyEditCommand::SetActiveExample { example_id: semio_s_artifact_stdio_contract::example_id_argument(args, "") }),
        "set-cell" => {
            let edit = semio_s_artifact_stdio_contract::window_kit_revisioned_cell_edit(args)?;
            Ok(BcfAnyEditCommand::SetCell { row: edit.row, column: edit.column, revision: edit.revision, value: edit.value })
        }
        other => Err(Fault::from(format!("action '{other}' is not one of this editor's declared verbs (setActiveExample, set-cell)"))),
    }
}

fn bcf_retained_extent(command: &BcfAnyEditCommand, _snapshot: &BcfSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    (!matches!(command, BcfAnyEditCommand::EditSnapshot { .. })).then_some(1)
}

pub fn bcf_emit(command: &BcfAnyEditCommand, snapshot: &BcfSnapshot) -> Result<Emit<BcfMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    bcf_emit_at_revision(command, snapshot, None)
}

fn bcf_emit_at_revision(command: &BcfAnyEditCommand, snapshot: &BcfSnapshot, canonical_revision: Option<&str>) -> Result<Emit<BcfMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    match command {
        BcfAnyEditCommand::SetActiveExample { example_id } => Ok(Emit { effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&bcf_example_snapshot(example_id), BCF_ANY_DOCUMENT_SCHEMA)], ..Default::default() }),
        BcfAnyEditCommand::SetCell { row, column, revision, value } => {
            let current_revision = canonical_revision.map(str::to_owned).unwrap_or_else(|| semio_s_artifact_stdio_contract::window_kit_snapshot_revision(snapshot));
            if current_revision != *revision {
                return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.bcf.table-conflict"), "The BCF document changed before this cell draft was applied."));
            }
            let topic = snapshot.topics.get(*row as usize).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.bcf.row-stale"), format!("BCF topic row {row} no longer exists")))?;
            let mutation = match column {
                0 => {
                    if topic.guid == *value {
                        return Ok(Emit::default());
                    }
                    let renamed = BcfTopic { guid: value.clone(), ..topic.clone() };
                    return Ok(Emit::mutations(vec![BcfMutation::RemoveTopic(RemoveTopic { guid: topic.guid.clone() }), BcfMutation::InsertTopic(InsertTopic { topic: renamed, index: Some(*row as usize) })]));
                }
                1 => BcfMutation::SetTopicMarkup(SetTopicMarkup { guid: topic.guid.clone(), title: Some(value.clone()), description: None, status: None, priority: None, labels: None, creation_date: None, creation_author: None }),
                2 => BcfMutation::SetTopicMarkup(SetTopicMarkup { guid: topic.guid.clone(), title: None, description: None, status: Some(value.clone()), priority: None, labels: None, creation_date: None, creation_author: None }),
                3 => BcfMutation::SetTopicMarkup(SetTopicMarkup { guid: topic.guid.clone(), title: None, description: None, status: None, priority: Some(value.clone()), labels: None, creation_date: None, creation_author: None }),
                4 => BcfMutation::SetTopicMarkup(SetTopicMarkup { guid: topic.guid.clone(), title: None, description: None, status: None, priority: None, labels: None, creation_date: None, creation_author: Some(value.clone()) }),
                _ => return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("stdio.bcf.column-stale"), format!("BCF topic column {column} does not exist"))),
            };
            Ok(Emit::mutations(vec![mutation]))
        }
        BcfAnyEditCommand::EditSnapshot { .. } => Err(Fault::from("stdio-bcf-snapshot-edit-routed-to-native-reducer")),
    }
}

fn bcf_retained_reduce(
    command: &BcfAnyEditCommand,
    snapshot: &BcfSnapshot,
    _config: &NoConfig,
    _history: &semio_plugin::HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<BcfAnyEditor>>>,
    operation: &AppOperationContext,
) -> Result<Emit<BcfMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    let revision = semio_s_artifact_stdio_contract::window_kit_canonical_revision(operation.canonical_base_revision);
    bcf_emit_at_revision(command, snapshot, Some(&revision))
}

struct BcfRetainedCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl BcfRetainedCommandJobFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: BCF_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for BcfRetainedCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<BcfAnyEditor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<BcfAnyEditor>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }
    fn payload_schema_id(&self) -> &str {
        BCF_RETAINED_PAYLOAD_SCHEMA
    }
    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }
    fn execution_contract(&self) -> ToolExecutionContract {
        ToolExecutionContract::bounded_first_step(BCF_RETAINED_RAW_BYTES, 64, 1, 65_536, 7_500)
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: BCF_RETAINED_RAW_BYTES, checkpoint_resume: false);
}

impl ArtifactOwnedToolJobFactory for BcfRetainedCommandJobFactory {
    type Owner = EditorApp<BcfAnyEditor>;
    const TOOL_IDS: &'static [&'static str] = BCF_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = BCF_ANY_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = BCF_RETAINED_PUBLICATION_CONTRACTS;
}

//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct BcfAnyEditor;

impl ArtifactEditor for BcfAnyEditor {
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![crate::examples::demo::source()]
    }
    type Snapshot = BcfSnapshot;
    type Mutation = BcfMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = BcfAnyEditCommand;

    const DIALECT: Dialect = BCF_ANY_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = BCF_ANY_DOCUMENT_SCHEMA;

    fn natural_file_codec() -> Option<semio_plugin::NaturalFileCodec> {
        Some(semio_plugin::NaturalFileCodec { format_kind: "s.stdio.bcf@2.1", extension: ".bcfzip", media_type: "application/vnd.bcf+xml", binary: true })
    }

    fn encode_natural_file(snapshot: &Self::Snapshot) -> Result<Vec<u8>, semio_plugin::MediaError> {
        crate::standards::v2_1::subsets::any::io::encode_bcf(snapshot).map_err(|detail| semio_plugin::MediaError::Payload("artifact:native".into(), detail))
    }

    fn decode_natural_file(bytes: &[u8]) -> Result<Self::Snapshot, semio_plugin::MediaError> {
        let refuse = |detail: String| semio_plugin::MediaError::Payload("artifact:native".into(), detail);
        let snapshot = crate::standards::v2_1::subsets::any::io::decode_bcf(bytes).map_err(refuse)?;
        if snapshot.version.is_empty() {
            return Err(refuse("bcf: the archive has no bcf.version part, so it is not a BCF 2.1 file".into()));
        }
        Ok(snapshot)
    }

    semio_s_artifact_stdio_contract::snapshot_editing_bounded_first_step_tool_proofs! {
        owner: EditorApp<BcfAnyEditor>,
        owner_file: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/✏️editor/🦀️.rs",
        controller: "s.stdio.bcf@2.1/*#editor",
        artifact_schema: "stdio.bcf",
        factory: "BcfRetainedCommandJobFactory",
        factory_type: BcfRetainedCommandJobFactory,
        contract: ToolExecutionContract::bounded_first_step(BCF_RETAINED_RAW_BYTES, 64, 1, 65_536, 7_500),
        tools: ["setActiveExample", "set-cell"]
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(BcfRetainedCommandJobFactory::new(&controller))?;
        editing::register_snapshot_edit_tool_factory::<Self>(registry)
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if editing::is_snapshot_edit_action(&original.tool_id) {
            return editing::build_snapshot_edit_tool_job::<Self>(request, output, cx);
        }
        if !BCF_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if bcf_command_id(&original.command) != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "stdio-bcf-retained-command-tool-mismatch").into());
        }
        let command_id = bcf_command_id(&original.command);
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, bcf_command_id, BCF_RETAINED_RAW_BYTES, 1, false, |request| BoundedArtifactCommandWork::new(command_id, bcf_retained_reduce, bcf_retained_extent))
    }

    /// 📬️ `set-cell` publishes on the `Artifact` lane; without this authority every cell edit fails closed with
    /// `interactive-job.publication-authority-missing`.
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    fn command_id(command: &Self::Command) -> &'static str {
        bcf_command_id(command)
    }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        bcf_command_from_action(action, args)
    }

    fn reference_birth()->Option<fn()->Result<BcfSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(BcfSnapshot::default())
    })}

    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, Fault> {
        match command {
            BcfAnyEditCommand::SetCell { .. } => {
                let revision = doc.operation_optional().map(|operation| semio_s_artifact_stdio_contract::window_kit_canonical_revision(operation.canonical_base_revision));
                bcf_emit_at_revision(command, doc.snapshot, revision.as_deref())
            }
            BcfAnyEditCommand::EditSnapshot { event } => <Self as editing::SnapshotEditingEditor>::snapshot_edit_emit(event, doc.snapshot),
            BcfAnyEditCommand::SetActiveExample { example_id } => Ok(Emit { effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&bcf_example_snapshot(example_id), BCF_ANY_DOCUMENT_SCHEMA)], ..Default::default() }),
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
                main::render_revisioned(doc.snapshot, &revision, publication_revision, view_state.locale, &semio_plugin::TreeWindows::for_body(view_state, main::BODY_KEY)).map(semio_plugin::built_to_component_tree)
            }
            editing::ARTIFACT_TREE_BODY_KEY => editing::render_artifact_tree_snapshot(doc, view_state, "s.stdio.bcf@2.1/*#editor").map(semio_plugin::built_to_component_tree),
            editing::SNAPSHOT_DETAILS_BODY_KEY => editing::render_snapshot_details(
                doc,
                view_state.locale,
                "s.stdio.bcf@2.1/*#editor",
                &semio_plugin::TreeWindows::for_body(view_state, editing::SNAPSHOT_DETAILS_BODY_KEY),
            )
            .map(semio_plugin::built_to_component_tree),
            editing::SNAPSHOT_SOURCE_BODY_KEY => editing::render_snapshot_source(
                doc,
                view_state.locale
            )
            .map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}

impl editing::SnapshotEditingEditor for BcfAnyEditor {
    fn snapshot_edit_event(command: &Self::Command) -> Option<&SnapshotEditEvent> {
        match command {
            BcfAnyEditCommand::EditSnapshot { event } => Some(event),
            _ => None,
        }
    }

    fn snapshot_edit_rules() -> &'static editing::EditRules {
        &crate::editor::bcf::edit_rules::EDIT_RULES
    }
}
//#endregion 🔖️Editor

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_bcf_any_editor() -> semio_plugin::AppDefinition {
    let builder = Editor::builder(BCF_ANY_DIALECT)
        .document(["stdio", "bcf"])
        .icon_id("box")
        .mode_def(edit::definition())
        .default_mode_id(edit::BCF_ANY_EDIT_MODE_ID)
        .window_kind_def(main::definition())
        .window_kind_def(editing::snapshot_details_window_definition()).window_kind_def(editing::snapshot_source_window_definition())
        .default_layout(editing::snapshot_details_split_layout(main::WINDOW_KIND_ID))
        .command(semio_s_artifact_stdio_contract::set_active_example_command())
        .command_args(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_s_artifact_stdio_contract::set_active_example_args(&[(crate::examples::demo::ID, crate::examples::demo::label())], crate::examples::demo::ID))
        .action_destructive(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID)
        .action_describe(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_s_artifact_stdio_contract::set_active_example_description())
        .action_interactive_job(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, InteractiveJobClassification::Migrated);
    editing::snapshot_edit_commands_with(builder).build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🧩️ArtifactItems9
pub mod artifact_items_9 {
use crate::{definition};
use crate::{formats};
use crate::{STDIO_BCF_DOCUMENT_SCHEMA};
use crate::{artifact_kind};
pub use crate::schema::mutations::BcfMutation;
pub use crate::schema::snapshot::BcfSnapshot;

//#region 🔖️Declaration
/// 🔖️ This artifact's declaration (ticket 26/08/12/ARTIFACTS-ONLY-PLUGIN-ARCHITECTURE W6, g2) —
/// replaces the old side-effecting `register()` (dissolved out of the former `⚙️engine`, ticket
/// 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES — the codec now lives in `🚪️io`). Mirrors
/// `🔋️energy`'s `s.model` exemplar: headless library artifact, zero `ArtifactApp`s, so
/// `.document_codec_bare` stands in for the old `store::os_store::codec_registry::register_document_codec(store::
/// bare_artifact_codec::<BcfSnapshot, BcfMutation>(...))` call. `.composers(...)` reaches the
/// subset io's own `io_registry` directly (fully qualified, not through the `io` shim), whose
/// `entries()` returns `&'static [ComposerEntry]` (owned rows) — NOT this file's own shadowing
/// `io_registry` below, whose `entries()` returns `&'static [&'static ComposerEntry]`
/// (references) and would silently rebind under a bare call (this ticket's "SILENT REBIND"
/// hazard).
///
/// **NOT covered by any field**: nothing — bcf's `register()` never called `register_schema_spec`
/// (`BcfSnapshot`/`BcfDiff`/`BcfMutation` are all hand-rolled, no derivable `RecordSpec` — see the
/// deleted `register_pilot_languages`' own doc comment), so this artifact converts cleanly with
/// zero residual `.setup()` calls.
/// 🧩️ Binds this executable root to its sole schema-owned definition.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn assembly() -> Result<semio_s_artifact_stdio_contract::ArtifactAssembly, semio_plugin::PluginAssemblyError> {
    semio_s_artifact_stdio_contract::runtime_assembly("bcf", definition()?, declaration)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn declaration(definition: semio_plugin::ArtifactDefinition) -> Result<semio_plugin::ArtifactDeclaration, semio_plugin::ArtifactDefinitionError> {
    let formats = formats()?;
    semio_plugin::ArtifactDeclaration::builder(definition)
        .schema(crate::schema::bcf_artifact_schema_descriptor())
        .formats(formats)
        .snapshot_inference::<crate::standards::v2_1::subsets::any::schema::inferences::BcfInference, _>(crate::standards::v2_1::subsets::any::schema::inferences::bcf_artifact_inference_descriptor())
        .composers(crate::standards::v2_1::subsets::any::io::io_registry::entries())
        .languages(pilot_languages())
        .document_codec_bare::<BcfSnapshot, BcfMutation>(STDIO_BCF_DOCUMENT_SCHEMA, semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.bcf", standard: semio_framework_artifact_reference::StandardId("2.1"), subset: semio_framework_artifact_reference::SubsetId("*") })
        .try_build()
}

/// 📌️ Handcrafted facet grammars (text) and protocols (binary), copied verbatim (five
/// `LanguageSpec` rows) from the former `⚙️engine::register_pilot_languages`'s own
/// `dsl::register_language(...)` call bodies (dissolved, ticket 26/08/12/ENGINELESS-ARTIFACTS-
/// AND-APP-STATE-MACHINES).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn pilot_languages() -> &'static [semio_framework_dsl::LanguageSpec] {
    static LANGUAGES: std::sync::OnceLock<Vec<semio_framework_dsl::LanguageSpec>> = std::sync::OnceLock::new();
    LANGUAGES
        .get_or_init(|| {
            vec![
                semio_framework_dsl::LanguageSpec {
                    id: "stdio.bcf",
                    extension: Some("bcf"),
                    role: semio_framework_dsl::LanguageRole::Document,
                    grammar: Some(crate::standards::v2_1::subsets::any::io::text::snapshot::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(crate::standards::v2_1::subsets::any::io::text::snapshot::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(crate::standards::v2_1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(crate::standards::v2_1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("stdio.bcf"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "stdio.bcf.op",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Ops,
                    grammar: Some(crate::standards::v2_1::subsets::any::io::text::mutations::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(crate::standards::v2_1::subsets::any::io::text::mutations::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(crate::standards::v2_1::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(crate::standards::v2_1::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("stdio.bcf.op"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "stdio.bcf.diff",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Diff,
                    grammar: Some(crate::standards::v2_1::subsets::any::io::text::diff::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(crate::standards::v2_1::subsets::any::io::text::diff::COMPONENT_GRAMMAR_PATH),
                    protocol: None,
                    protocol_path: None,
                    hooks: semio_framework_dsl::passthrough_hooks("stdio.bcf.diff"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "stdio.bcf.pack",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Pack,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(crate::standards::v2_1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(crate::standards::v2_1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("stdio.bcf.pack"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "stdio.bcf.spr",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Spr,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(crate::standards::v2_1::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(crate::standards::v2_1::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("stdio.bcf.spr"),
                },
            ]
        })
        .as_slice()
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
    semio_s_artifact_stdio_contract::ArtifactContribution { definition_constraint: None, identity: "bcf", schema: ARTIFACT_DEFINITION_SCHEMA, definition, assembly, formats, native_codecs }
}
}
//#endregion 🧩️ArtifactItems10

#[cfg(test)]
mod artifact_tree_contract {
    /// 🧪️ The manifest declares the artifact tab and the editor renders its tree of entity rows.
    #[test]
    fn declares_the_artifact_tab_and_renders_a_non_empty_entity_tree() {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let definition = super::create_bcf_any_editor();
        let tree = semio_s_artifact_stdio_contract::editing::check_artifact_tree_contract::<super::BcfAnyEditor>(&definition, &(<super::BcfAnyEditor as semio_plugin::ArtifactEditor>::reference_birth().expect("reference birth"))().expect("reference document")).unwrap_or_else(|reason| panic!("{reason}"));
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|reason| panic!("artifact tree projection: {reason}"));
        semio_plugin::artifact_app_laws::assert_artifact_panel_tree(&definition, &projection);
    }
}
