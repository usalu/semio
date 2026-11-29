//! ✏️ Step CC5 editor — thin, kit-based editor surface (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.1). `StepCc5Editor`
//! implements `ArtifactEditor`, wiring the shared `MeshWindowKit` to a single Main window.

use crate::editor::step_cc5::modes::edit;
use crate::editor::step_cc5::modes::edit::windows::main;
use semio_s_artifact_stdio_step_cc5::standards::v_ap214::subsets::cc5::schema::mutations::StepCc5Mutation;
use semio_s_artifact_stdio_step_snapshot::standards::v_ap214::subsets::base::schema::snapshot::StepSnapshot;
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
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_ui_locale::Label;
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
use semio_plugin::EditorApp;
use semio_plugin::InteractiveJobClassification;
use semio_framework_2d_compute::EngineHandles;
use semio_s_artifact_stdio_contract::editing;
use semio_s_artifact_stdio_step_cc5::standards::v_ap214::subsets::cc5::schema::mutations::edit_rules;

//#region 🔖️Dialect
pub const STEP_CC5_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.step", standard: StandardId("ap214"), subset: SubsetId("cc5") };
pub const STEP_CC5_DOCUMENT_SCHEMA: &str = "stdio.step";
//#endregion 🔖️Dialect

//#region 🔖️Command
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
pub enum StepCc5EditCommand {
    /// 🎬️ Navbar example picker payload.
    SetActiveExample { example_id: String },
    EditSnapshot { event: editing::SnapshotEditEvent },
}

impl protocol::OpBinary for StepCc5EditCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = STEP_CC5_DOCUMENT_SCHEMA_COMMAND_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(semio_framework_pack_json::to_json_string(self).into_bytes())
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let parsed = semio_framework_pack_json::parse_bytes(bytes, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| protocol::ProtocolError::Malformed { what: "StepCc5EditCommand", offset: 0, detail: error.to_string() })?;
        <Self as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(&parsed)).map_err(|error| protocol::ProtocolError::Malformed { what: "StepCc5EditCommand", offset: 0, detail: error.to_string() })
    }
}
//#endregion 🔖️Command

const STEP_CC5_DOCUMENT_SCHEMA_EXAMPLE_CONTRACT: ArtifactToolPublicationContract = ArtifactToolPublicationContract { tool_id: semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::HostOnly] };

const STEP_CC5_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS: &[&str] = &[semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID];
const STEP_CC5_DOCUMENT_SCHEMA_COMMAND_TOOL_IDS: &[&str] = &[
    semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
    editing::SET_SNAPSHOT_VALUE_ACTION_ID,
    editing::INSERT_SNAPSHOT_VALUE_ACTION_ID,
    editing::REMOVE_SNAPSHOT_VALUE_ACTION_ID,
    editing::MOVE_SNAPSHOT_VALUE_ACTION_ID,
    editing::RENAME_SNAPSHOT_KEY_ACTION_ID,
    editing::REPLACE_SNAPSHOT_SOURCE_ACTION_ID,
];
const STEP_CC5_DOCUMENT_SCHEMA_EXAMPLE_SCHEMA: &str = "stdio.step.tool-command.v1";
const STEP_CC5_DOCUMENT_SCHEMA_EXAMPLE_BYTES: usize = 8_192;

fn step_cc5_editor_example_snapshot(example_id: &str) -> StepSnapshot {
    if example_id == semio_s_artifact_stdio_step_base_editor::examples::demo::ID {
        StepSnapshot::from_part21_document(&semio_s_artifact_stdio_contract::part21::parse_part21(semio_s_artifact_stdio_step_base_editor::examples::demo::EXCHANGE_TEXT).expect("authored AP214 exchange example"))
    } else {
        StepSnapshot::default()
    }
}

fn step_cc5_editor_command_id(command: &StepCc5EditCommand) -> &'static str {
    if let StepCc5EditCommand::EditSnapshot { event } = command { return event.action_id(); }
    match command {
        StepCc5EditCommand::SetActiveExample { .. } => semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
        _ => "other",
    }
}

fn step_cc5_editor_command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<StepCc5EditCommand, Fault> {
    if editing::is_snapshot_edit_action(action) { return editing::snapshot_edit_event_from_action(action, args).and_then(|event| event.map(|event| StepCc5EditCommand::EditSnapshot { event }).ok_or_else(|| Fault::from(format!("action '{action}' is not a snapshot edit")))); }
    match action {
        semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID => Ok(StepCc5EditCommand::SetActiveExample { example_id: semio_s_artifact_stdio_contract::example_id_argument(args, "") }),
        _ => Err(Fault::from(format!("action '{action}' is not setActiveExample"))),
    }
}

fn step_cc5_editor_retained_extent(command: &StepCc5EditCommand, _snapshot: &StepSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    matches!(command, StepCc5EditCommand::SetActiveExample { .. }).then_some(1)
}

fn step_cc5_editor_retained_reduce(
    command: &StepCc5EditCommand,
    _snapshot: &StepSnapshot,
    _config: &NoConfig,
    _history: &semio_plugin::HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<StepCc5Editor>>>,
    _operation: &AppOperationContext,
) -> Result<Emit<StepCc5Mutation, NoConfigMutation, NoDraftMutation>, Fault> {
    match command {
        StepCc5EditCommand::SetActiveExample { example_id } => Ok(Emit {
            effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&step_cc5_editor_example_snapshot(example_id), STEP_CC5_DOCUMENT_SCHEMA)],
            ..Default::default()
        }),
        _ => Err(Fault::from("stdio-example-retained-route-mismatch")),
    }
}

struct StepCc5EditorExampleFactory {
    keys: Vec<ToolFactoryKey>,
}

impl StepCc5EditorExampleFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: STEP_CC5_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for StepCc5EditorExampleFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<StepCc5Editor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<StepCc5Editor>>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { STEP_CC5_DOCUMENT_SCHEMA_EXAMPLE_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { ToolExecutionContract::bounded_first_step(STEP_CC5_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 64, 1, 65_536, 7_500) }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: STEP_CC5_DOCUMENT_SCHEMA_EXAMPLE_BYTES, checkpoint_resume: false);
}

impl ArtifactOwnedToolJobFactory for StepCc5EditorExampleFactory {
    type Owner = EditorApp<StepCc5Editor>;
    const TOOL_IDS: &'static [&'static str] = STEP_CC5_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = STEP_CC5_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[STEP_CC5_DOCUMENT_SCHEMA_EXAMPLE_CONTRACT];
}
//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct StepCc5Editor;

impl ArtifactEditor for StepCc5Editor {
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![semio_s_artifact_stdio_step_base_editor::examples::demo::source()]
    }
    type Snapshot = StepSnapshot;
    type Mutation = StepCc5Mutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = StepCc5EditCommand;

    const DIALECT: Dialect = STEP_CC5_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = STEP_CC5_DOCUMENT_SCHEMA;

    fn natural_file_codec() -> Option<semio_plugin::NaturalFileCodec> {
        Some(semio_plugin::NaturalFileCodec { format_kind: "s.stdio.step@ap214", extension: ".step", media_type: "model/step", binary: false })
    }

    fn encode_natural_file(snapshot: &Self::Snapshot) -> Result<Vec<u8>, semio_plugin::MediaError> {
        Ok(semio_s_artifact_stdio_contract::part21::write_part21(&snapshot.to_part21_document()).into_bytes())
    }

    fn decode_natural_file(bytes: &[u8]) -> Result<Self::Snapshot, semio_plugin::MediaError> {
        let text = std::str::from_utf8(bytes).map_err(|error| semio_plugin::MediaError::Payload("artifact:native".into(), error.to_string()))?;
        let document = semio_s_artifact_stdio_contract::part21::parse_part21(text).map_err(|error| semio_plugin::MediaError::Payload("artifact:native".into(), error.to_string()))?;
        Ok(<Self::Snapshot>::from_part21_document(&document))
    }

    fn import_media(port: &str, media: &semio_plugin::app::Media, _doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, semio_plugin::MediaError> {
        semio_s_artifact_stdio_contract::import_media_as_load::<Self>(port, media)
    }

    /// 📂️ Opening a natural file or a document pack is the whole-document LOAD (genesis path), never a history mutation.
    fn import_media(port: &str, media: &semio_plugin::app::Media, _doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, semio_plugin::MediaError> {
        semio_s_artifact_stdio_contract::import_media_as_load::<Self>(port, media)
    }

    semio_s_artifact_stdio_contract::snapshot_editing_bounded_first_step_tool_proofs! {
        owner: EditorApp<StepCc5Editor>,
        owner_file: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/5️⃣cc5/✏️editor/🦀️.rs",
        controller: "s.stdio.step@ap214/cc5#editor",
        artifact_schema: "stdio.step",
        factory: "StepCc5EditorExampleFactory",
        factory_type: StepCc5EditorExampleFactory,
        contract: ToolExecutionContract::bounded_first_step(STEP_CC5_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 64, 1, 65_536, 7_500),
        tools: ["setActiveExample"]
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        registry.register(StepCc5EditorExampleFactory::new(registry.controller_id()))?;
        editing::register_snapshot_edit_tool_factory::<Self>(registry)
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if editing::is_snapshot_edit_action(&original.tool_id) { return editing::build_snapshot_edit_tool_job::<Self>(request, output, cx); }
        if !STEP_CC5_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if step_cc5_editor_command_id(&original.command) != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "stdio-example-tool-mismatch").into());
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, step_cc5_editor_command_id, STEP_CC5_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 1, false, |request| BoundedArtifactCommandWork::new(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, step_cc5_editor_retained_reduce, step_cc5_editor_retained_extent))
    }

    semio_s_artifact_stdio_contract::snapshot_editing_publication_authority!();

    fn command_id(command: &Self::Command) -> &'static str { step_cc5_editor_command_id(command) }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref(); step_cc5_editor_command_from_action(action, args) }

    fn reference_birth()->Option<fn()->Result<StepSnapshot,semio_plugin::Fault>>{Some(||{
        <semio_s_artifact_stdio_step_cc5::standards::v_ap214::subsets::cc5::io::StepCc5BuilderConstruction as semio_plugin::ArtifactBuilder>::build(<semio_s_artifact_stdio_step_cc5::standards::v_ap214::subsets::cc5::io::StepCc5BuilderConstruction as semio_plugin::ArtifactBuilder>::from_snapshot(semio_s_artifact_stdio_step_snapshot::standards::v_ap214::subsets::base::schema::snapshot::initial_ap214_snapshot())).map_err(|error|semio_plugin::reference_birth_fault("valid authored AP214 cc5 initial owner",format_args!("{error:?}")))
    })}

    fn handle(
        command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, Fault> {
        match command {
            StepCc5EditCommand::EditSnapshot { event } => <Self as editing::SnapshotEditingEditor>::snapshot_edit_emit(event, _doc.snapshot),
            StepCc5EditCommand::SetActiveExample { example_id } => Ok(Emit {
                effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&step_cc5_editor_example_snapshot(example_id), STEP_CC5_DOCUMENT_SCHEMA)],
                ..Default::default()
            }),
        }
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        match body_key {
            main::BODY_KEY => main::render(doc.snapshot, view_state.locale).map(semio_plugin::built_to_component_tree),
            editing::ARTIFACT_TREE_BODY_KEY => editing::render_artifact_tree_snapshot(doc, view_state, "s.stdio.step@ap214/cc5#editor").map(semio_plugin::built_to_component_tree),
            editing::SNAPSHOT_DETAILS_BODY_KEY => editing::render_snapshot_details(doc, view_state.locale, "s.stdio.step@ap214/cc5#editor", &semio_plugin::TreeWindows::for_body(view_state, editing::SNAPSHOT_DETAILS_BODY_KEY)).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Editor


impl editing::SnapshotEditingEditor for StepCc5Editor {
    fn snapshot_edit_event(command: &Self::Command) -> Option<&editing::SnapshotEditEvent> {
        match command { StepCc5EditCommand::EditSnapshot { event } => Some(event), _ => None }
    }
    fn snapshot_edit_rules() -> &'static editing::EditRules {
        &edit_rules::EDIT_RULES
    }
    fn snapshot_edit_special(event: &editing::SnapshotEditEvent, snapshot: &Self::Snapshot) -> Result<Option<Vec<Self::Mutation>>, Fault> {
        edit_rules::special(event, snapshot).map_err(|error| Fault::from(error.to_string()))
    }
}

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_step_cc5_editor() -> semio_plugin::AppDefinition {
    let builder = Editor::builder(STEP_CC5_DIALECT).document(["stdio", "step"]).icon_id("box").mode_def(edit::definition()).default_mode_id(edit::STEP_CC5_EDIT_MODE_ID).window_kind_def(main::definition()).window_kind_def(editing::snapshot_details_window_definition()).default_layout(semio_s_artifact_stdio_contract::editing::snapshot_details_split_layout(main::WINDOW_KIND_ID)).command(semio_s_artifact_stdio_contract::set_active_example_command())
        .command_args(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_s_artifact_stdio_contract::set_active_example_args(&[(semio_s_artifact_stdio_step_base_editor::examples::demo::ID, semio_s_artifact_stdio_step_base_editor::examples::demo::label())], semio_s_artifact_stdio_step_base_editor::examples::demo::ID))
        .action_destructive(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID)
        .action_describe(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_s_artifact_stdio_contract::set_active_example_description())
        .action_interactive_job(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, InteractiveJobClassification::Migrated)
        ;
    editing::snapshot_edit_commands_with(builder).build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[cfg(test)]
mod artifact_tree_contract {
    /// 🧪️ The manifest declares the artifact tab and the editor renders its tree of entity rows.
    #[test]
    fn declares_the_artifact_tab_and_renders_a_non_empty_entity_tree() {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let definition = super::create_step_cc5_editor();
        let tree = semio_s_artifact_stdio_contract::editing::check_artifact_tree_contract::<super::StepCc5Editor>(&definition, &(<super::StepCc5Editor as semio_plugin::ArtifactEditor>::reference_birth().expect("reference birth"))().expect("reference document")).unwrap_or_else(|reason| panic!("{reason}"));
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|reason| panic!("artifact tree projection: {reason}"));
        semio_plugin::artifact_app_laws::assert_artifact_panel_tree(&definition, &projection);
    }
}
