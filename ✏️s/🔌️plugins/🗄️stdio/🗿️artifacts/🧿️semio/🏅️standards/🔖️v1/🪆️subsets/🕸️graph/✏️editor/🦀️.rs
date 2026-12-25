//! ✏️ Semio Graph editor — thin, kit-based editor surface (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.1). `SemioGraphEditor`
//! implements `ArtifactEditor`, wiring the shared `MeshWindowKit` to a single Main window.

use crate::editor::modes::edit;
use crate::editor::modes::edit::windows::main;
use crate::schema::mutations::SemioGraphMutation;
use crate::schema::snapshot::SemioGraphSnapshot;
use semio_s_artifact_stdio_semio_base::SemioMemberStoreProducer;
use store::os_store::{ColdMutationApplyFactory, OriginalRecordMemberSnapshotOpen};
use store::os_store::document_store_owners::{
    DocumentStoreOwners, DocumentStoreOwnersAdmissionError, MemberStoreProducer,
    bounded_artifact_store_owners_shared_semantic_source_demands,
    bounded_artifact_store_owners_with_shared_semantic_preparation,
};
use semio_framework_value::retained_clone::{RetainedCloneBirthDemand, RetainedCloneGrant, RetainedCloneProgress};
use semio_framework_value::{RetirementDemand, ValueError};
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

type GraphPreparation = ColdMutationApplyFactory<SemioGraphSnapshot, SemioGraphMutation>;
const GRAPH_PREPARATION_CHILDREN: RetainedCloneBirthDemand = RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 };

fn graph_member_demand() -> Result<RetirementDemand, ValueError> {
    bounded_artifact_store_owners_shared_semantic_source_demands::<SemioGraphSnapshot, SemioGraphMutation, GraphPreparation>(GRAPH_PREPARATION_CHILDREN, 0)
}

impl MemberStoreProducer<SemioGraphSnapshot, SemioGraphMutation> for SemioMemberStoreProducer<SemioGraphSnapshot, SemioGraphMutation> {
    type SnapshotOpen = OriginalRecordMemberSnapshotOpen<SemioGraphSnapshot>;

    fn member_store_owners_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(graph_member_demand()?.copy_bytes)
    }

    fn member_store_owners_birth_demand(&self) -> Result<RetainedCloneBirthDemand, ValueError> {
        let demand = graph_member_demand()?;
        Ok(RetainedCloneBirthDemand { capacity_bytes: demand.capacity_bytes, depth: demand.depth })
    }

    fn member_store_owners(&self, grant: RetainedCloneGrant) -> Result<(DocumentStoreOwners<SemioGraphSnapshot, SemioGraphMutation>, RetainedCloneProgress), DocumentStoreOwnersAdmissionError<SemioGraphSnapshot, SemioGraphMutation>> {
        bounded_artifact_store_owners_with_shared_semantic_preparation(grant, GRAPH_PREPARATION_CHILDREN, 0, GraphPreparation::default).map(|(mut owners, progress)| {
            owners.operation_wire = <SemioGraphMutation as store::os_store::ArtifactPersistedOperation>::install_persisted_receiving(store::os_store::ArtifactOperationWire::semantic::<SemioGraphSnapshot>().with_batch_digest())
                .with_original_target(store::os_store::whole_document_target::<SemioGraphMutation>);
            (owners, progress)
        })
    }
}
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

//#region 🔖️Dialect
pub const SEMIO_GRAPH_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("graph") };

use semio_plugin::app::{child_read::{ChildReadCapability, ChildReadRegistration}, child_editor::{registration::ChildEditorRegistration, source::ChildEditorCapability}};

/// 🪟️ The live graph owner's typed child read.
pub static SEMIO_GRAPH_CHILD_READ: ChildReadRegistration<SemioGraphSnapshot> = ChildReadRegistration::new(ChildReadCapability {
    artifact_kind: SEMIO_GRAPH_DIALECT.artifact_kind,
    standard: SEMIO_GRAPH_DIALECT.standard.0,
    subset: SEMIO_GRAPH_DIALECT.subset.0,
});

/// 📨️ Authorizes a batch of the graph owner's native semantic mutations.
pub static SEMIO_GRAPH_CHILD_APPLY_MUTATIONS: ChildEditorRegistration<SemioGraphSnapshot> = ChildEditorRegistration::new(ChildEditorCapability {
    artifact_kind: SEMIO_GRAPH_DIALECT.artifact_kind,
    standard: SEMIO_GRAPH_DIALECT.standard.0,
    subset: SEMIO_GRAPH_DIALECT.subset.0,
    editor_id: "s.stdio.semio@v1/graph#editor",
    command_id: "applyMutations",
});
pub const SEMIO_GRAPH_DOCUMENT_SCHEMA: &str = "stdio.semio.graph";
//#endregion 🔖️Dialect

//#region 🔖️Command
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
pub enum SemioGraphEditCommand {
    /// 🎬️ Navbar example picker payload.
    SetActiveExample { example_id: String },
    EditSnapshot { event: editing::SnapshotEditEvent },
}

impl protocol::OpBinary for SemioGraphEditCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = SEMIO_GRAPH_DOCUMENT_SCHEMA_COMMAND_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(semio_framework_pack_json::to_json_string(self).into_bytes())
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let parsed = semio_framework_pack_json::parse_bytes(bytes, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| protocol::ProtocolError::Malformed { what: "SemioGraphEditCommand", offset: 0, detail: error.to_string() })?;
        <Self as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(&parsed)).map_err(|error| protocol::ProtocolError::Malformed { what: "SemioGraphEditCommand", offset: 0, detail: error.to_string() })
    }
}
//#endregion 🔖️Command

const SEMIO_GRAPH_DOCUMENT_SCHEMA_EXAMPLE_CONTRACT: ArtifactToolPublicationContract = ArtifactToolPublicationContract { tool_id: semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::HostOnly] };

const SEMIO_GRAPH_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS: &[&str] = &[semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID];
const SEMIO_GRAPH_DOCUMENT_SCHEMA_COMMAND_TOOL_IDS: &[&str] = &[
    semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
    editing::SET_SNAPSHOT_VALUE_ACTION_ID,
    editing::INSERT_SNAPSHOT_VALUE_ACTION_ID,
    editing::REMOVE_SNAPSHOT_VALUE_ACTION_ID,
    editing::MOVE_SNAPSHOT_VALUE_ACTION_ID,
    editing::RENAME_SNAPSHOT_KEY_ACTION_ID,
    editing::REPLACE_SNAPSHOT_SOURCE_ACTION_ID,
];
const SEMIO_GRAPH_DOCUMENT_SCHEMA_EXAMPLE_SCHEMA: &str = "s.stdio.semio.graph.tool-command.v1";
const SEMIO_GRAPH_DOCUMENT_SCHEMA_EXAMPLE_BYTES: usize = 8_192;

fn semio_graph_editor_example_snapshot(example_id: &str) -> Result<SemioGraphSnapshot, Fault> {
    semio_s_artifact_stdio_contract::parse_example_snapshot(example_id, semio_s_artifact_stdio_semio_graph_examples::examples::wires::ID, semio_s_artifact_stdio_semio_graph_examples::examples::wires::PRIMARY_TEXT, SEMIO_GRAPH_DOCUMENT_SCHEMA, |snapshot: &SemioGraphSnapshot| snapshot.schema.as_str())
}

fn semio_graph_editor_command_id(command: &SemioGraphEditCommand) -> &'static str {
    if let SemioGraphEditCommand::EditSnapshot { event } = command { return event.action_id(); }
    match command {
        SemioGraphEditCommand::SetActiveExample { .. } => semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
        _ => "other",
    }
}

fn semio_graph_editor_command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<SemioGraphEditCommand, Fault> {
    if editing::is_snapshot_edit_action(action) { return editing::snapshot_edit_event_from_action(action, args).and_then(|event| event.map(|event| SemioGraphEditCommand::EditSnapshot { event }).ok_or_else(|| Fault::from(format!("action '{action}' is not a snapshot edit")))); }
    match action {
        semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID => Ok(SemioGraphEditCommand::SetActiveExample { example_id: semio_s_artifact_stdio_contract::example_id_argument(args, "") }),
        _ => Err(Fault::from(format!("action '{action}' is not setActiveExample"))),
    }
}

fn semio_graph_editor_retained_extent(command: &SemioGraphEditCommand, _snapshot: &SemioGraphSnapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    matches!(command, SemioGraphEditCommand::SetActiveExample { .. }).then_some(1)
}

fn semio_graph_editor_retained_reduce(
    command: &SemioGraphEditCommand,
    _snapshot: &SemioGraphSnapshot,
    _config: &NoConfig,
    _history: &semio_plugin::HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<SemioGraphEditor>>>,
    _operation: &AppOperationContext,
) -> Result<Emit<SemioGraphMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    match command {
        SemioGraphEditCommand::SetActiveExample { example_id } => Ok(Emit {
            effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&semio_graph_editor_example_snapshot(example_id)?, SEMIO_GRAPH_DOCUMENT_SCHEMA)],
            ..Default::default()
        }),
        _ => Err(Fault::from("stdio-example-retained-route-mismatch")),
    }
}

struct SemioGraphEditorExampleFactory {
    keys: Vec<ToolFactoryKey>,
}

impl SemioGraphEditorExampleFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: SEMIO_GRAPH_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for SemioGraphEditorExampleFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<SemioGraphEditor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<SemioGraphEditor>>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { SEMIO_GRAPH_DOCUMENT_SCHEMA_EXAMPLE_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { ToolExecutionContract::bounded_first_step(SEMIO_GRAPH_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 64, 1, 65_536, 7_500) }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: SEMIO_GRAPH_DOCUMENT_SCHEMA_EXAMPLE_BYTES, checkpoint_resume: false);
}

impl ArtifactOwnedToolJobFactory for SemioGraphEditorExampleFactory {
    type Owner = EditorApp<SemioGraphEditor>;
    const TOOL_IDS: &'static [&'static str] = SEMIO_GRAPH_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = SEMIO_GRAPH_DOCUMENT_SCHEMA;

    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[SEMIO_GRAPH_DOCUMENT_SCHEMA_EXAMPLE_CONTRACT];
}
#[path = "🧭️edit-rules/🦀️.rs"]
pub mod edit_rules;

//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct SemioGraphEditor;

impl ArtifactEditor for SemioGraphEditor {
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![semio_s_artifact_stdio_semio_graph_examples::examples::wires::source()]
    }
    type Snapshot = SemioGraphSnapshot;
    type Mutation = SemioGraphMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = SemioGraphEditCommand;

    const DIALECT: Dialect = SEMIO_GRAPH_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = SEMIO_GRAPH_DOCUMENT_SCHEMA;

    semio_s_artifact_stdio_semio_base::semio_natural_file!(SemioGraphSnapshot, "stdio.semio.graph");

    semio_s_artifact_stdio_contract::snapshot_editing_bounded_first_step_tool_proofs! {
        owner: EditorApp<SemioGraphEditor>,
        owner_file: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🕸️graph/✏️editor/🦀️.rs",
        controller: "s.stdio.semio@v1/graph#editor",
        artifact_schema: "stdio.semio.graph",
        factory: "SemioGraphEditorExampleFactory",
        factory_type: SemioGraphEditorExampleFactory,
        contract: ToolExecutionContract::bounded_first_step(SEMIO_GRAPH_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 64, 1, 65_536, 7_500),
        tools: ["setActiveExample"]
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        registry.register(SemioGraphEditorExampleFactory::new(registry.controller_id()))?;
        editing::register_snapshot_edit_tool_factory::<Self>(registry)
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if editing::is_snapshot_edit_action(&original.tool_id) { return editing::build_snapshot_edit_tool_job::<Self>(request, output, cx); }
        if !SEMIO_GRAPH_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if semio_graph_editor_command_id(&original.command) != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "stdio-example-tool-mismatch").into());
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, semio_graph_editor_command_id, SEMIO_GRAPH_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 1, false, |request| BoundedArtifactCommandWork::new(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_graph_editor_retained_reduce, semio_graph_editor_retained_extent))
    }

    semio_s_artifact_stdio_contract::snapshot_editing_publication_authority!();

    fn command_id(command: &Self::Command) -> &'static str { semio_graph_editor_command_id(command) }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref(); semio_graph_editor_command_from_action(action, args) }

    fn reference_birth()->Option<fn()->Result<SemioGraphSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(SemioGraphSnapshot::default())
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
            SemioGraphEditCommand::EditSnapshot { event } => <Self as editing::SnapshotEditingEditor>::snapshot_edit_emit(event, _doc.snapshot),
            SemioGraphEditCommand::SetActiveExample { example_id } => Ok(Emit {
                effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&semio_graph_editor_example_snapshot(example_id)?, SEMIO_GRAPH_DOCUMENT_SCHEMA)],
                ..Default::default()
            }),
        }
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        match body_key {
            main::BODY_KEY => main::render(doc.snapshot, view_state.locale).map(semio_plugin::built_to_component_tree),
            editing::ARTIFACT_TREE_BODY_KEY => editing::render_artifact_tree_snapshot(doc, view_state, "s.stdio.semio@v1/graph#editor").map(semio_plugin::built_to_component_tree),
            editing::SNAPSHOT_DETAILS_BODY_KEY => editing::render_snapshot_details(doc, view_state.locale, "s.stdio.semio@v1/graph#editor", &semio_plugin::TreeWindows::for_body(view_state, editing::SNAPSHOT_DETAILS_BODY_KEY)).map(semio_plugin::built_to_component_tree),
            editing::SNAPSHOT_SOURCE_BODY_KEY => editing::render_snapshot_source(doc, view_state.locale).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Editor


impl editing::SnapshotEditingEditor for SemioGraphEditor {
    fn snapshot_edit_event(command: &Self::Command) -> Option<&editing::SnapshotEditEvent> {
        match command { SemioGraphEditCommand::EditSnapshot { event } => Some(event), _ => None }
    }
    fn snapshot_edit_rules() -> &'static editing::EditRules {
        &edit_rules::EDIT_RULES
    }
    fn snapshot_edit_special(event: &editing::SnapshotEditEvent, snapshot: &Self::Snapshot) -> Result<Option<Vec<Self::Mutation>>, Fault> {
        edit_rules::special(event, snapshot)
    }
}

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_semio_graph_editor() -> semio_plugin::AppDefinition {
    let builder = Editor::builder(SEMIO_GRAPH_DIALECT).document(["stdio", "semio"]).icon_id("box").mode_def(edit::definition()).default_mode_id(edit::SEMIO_GRAPH_EDIT_MODE_ID).window_kind_def(main::definition()).window_kind_def(editing::snapshot_details_window_definition()).window_kind_def(editing::snapshot_source_window_definition()).default_layout(edit::layout()).command(semio_s_artifact_stdio_contract::set_active_example_command())
        .command_args(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_s_artifact_stdio_contract::set_active_example_args(&[(semio_s_artifact_stdio_semio_graph_examples::examples::wires::ID, semio_s_artifact_stdio_semio_graph_examples::examples::wires::label())], semio_s_artifact_stdio_semio_graph_examples::examples::wires::ID))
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
#[test]
fn typed_example_selection_refuses_unknown_and_malformed_sources(){
    for id in ["","unknown-example","demo"]{assert!(semio_graph_editor_example_snapshot(id).is_err());}
    for source in ["","not a semio document"]{assert!(semio_s_artifact_stdio_contract::parse_example_snapshot::<SemioGraphSnapshot>(semio_s_artifact_stdio_semio_graph_examples::examples::wires::ID,semio_s_artifact_stdio_semio_graph_examples::examples::wires::ID,source,SEMIO_GRAPH_DOCUMENT_SCHEMA,|snapshot|snapshot.schema.as_str()).is_err());}
}

#[cfg(test)]
mod artifact_tree_contract {
    /// 🧪️ The manifest declares the artifact tab and the editor renders its tree of entity rows.
    #[test]
    fn declares_the_artifact_tab_and_renders_a_non_empty_entity_tree() {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let definition = super::create_semio_graph_editor();
        let tree = semio_s_artifact_stdio_contract::editing::check_artifact_tree_contract::<super::SemioGraphEditor>(&definition, &(<super::SemioGraphEditor as semio_plugin::ArtifactEditor>::reference_birth().expect("reference birth"))().expect("reference document")).unwrap_or_else(|reason| panic!("{reason}"));
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|reason| panic!("artifact tree projection: {reason}"));
        semio_plugin::artifact_app_laws::assert_artifact_panel_tree(&definition, &projection);
    }
}
