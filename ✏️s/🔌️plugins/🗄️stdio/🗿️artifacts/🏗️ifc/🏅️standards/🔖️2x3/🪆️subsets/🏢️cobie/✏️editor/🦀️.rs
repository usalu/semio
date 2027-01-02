//! ✏️ IFC 2x3 Cobie editor — thin, kit-based editor surface (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.1). `Ifc2x3CobieEditor`
//! implements `ArtifactEditor`, wiring the shared `MeshWindowKit` to a single Main window.

use semio_s_artifact_stdio_ifc_2x3_base::standards::v2x3::subsets::base::io::{inspector,details};
use crate::editor::ifc2x3_cobie::modes::edit;
use crate::editor::ifc2x3_cobie::modes::edit::windows::main;
use crate::standards::v2x3::subsets::cobie::schema::mutations::Ifc2x3Mutation;
use crate::standards::v2x3::subsets::cobie::schema::snapshot::Ifc2x3Snapshot;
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
use semio_s_artifact_stdio_ifc_2x3_base_mutations::standards::v2x3::subsets::base::schema::mutations::edit_rules;

//#region 🔖️Dialect
pub const IFC2X3_COBIE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.ifc", standard: StandardId("2x3"), subset: SubsetId("cobie") };
pub const IFC2X3_COBIE_DOCUMENT_SCHEMA: &str = "stdio.ifc.2x3";
//#endregion 🔖️Dialect

//#region 🔖️Command
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
pub enum Ifc2x3CobieEditCommand {
    /// 🎬️ Navbar example picker payload.
    SetActiveExample { example_id: String },
    EditSnapshot { event: editing::SnapshotEditEvent },
}

impl protocol::OpBinary for Ifc2x3CobieEditCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = IFC2X3_COBIE_DOCUMENT_SCHEMA_COMMAND_TOOL_IDS;

    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(semio_framework_pack_json::to_json_string(self).into_bytes())
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let parsed = semio_framework_pack_json::parse_bytes(bytes, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| protocol::ProtocolError::Malformed { what: "Ifc2x3CobieEditCommand", offset: 0, detail: error.to_string() })?;
        <Self as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(&parsed)).map_err(|error| protocol::ProtocolError::Malformed { what: "Ifc2x3CobieEditCommand", offset: 0, detail: error.to_string() })
    }
}
//#endregion 🔖️Command

const IFC2X3_COBIE_DOCUMENT_SCHEMA_EXAMPLE_CONTRACT: ArtifactToolPublicationContract = ArtifactToolPublicationContract { tool_id: semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, lanes: &[ArtifactToolPublicationLane::HostOnly] };

const IFC2X3_COBIE_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS: &[&str] = &[semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID];
const IFC2X3_COBIE_DOCUMENT_SCHEMA_COMMAND_TOOL_IDS: &[&str] = &[
    semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
    editing::SET_SNAPSHOT_VALUE_ACTION_ID,
    editing::INSERT_SNAPSHOT_VALUE_ACTION_ID,
    editing::REMOVE_SNAPSHOT_VALUE_ACTION_ID,
    editing::MOVE_SNAPSHOT_VALUE_ACTION_ID,
    editing::RENAME_SNAPSHOT_KEY_ACTION_ID,
    editing::REPLACE_SNAPSHOT_SOURCE_ACTION_ID,
];
const IFC2X3_COBIE_DOCUMENT_SCHEMA_EXAMPLE_SCHEMA: &str = "stdio.ifc.2x3.tool-command.v1";
const IFC2X3_COBIE_DOCUMENT_SCHEMA_EXAMPLE_BYTES: usize = 8_192;

fn ifc2x3_cobie_editor_example_snapshot(example_id: &str) -> Ifc2x3Snapshot {
    if example_id == semio_s_artifact_stdio_ifc_2x3_base::examples::demo::ID {
        <Ifc2x3Snapshot as pack::snapshot::ArtifactDsl>::parse_dsl(semio_s_artifact_stdio_ifc_2x3_base::examples::demo::PRIMARY_TEXT).unwrap_or_default()
    } else {
        Ifc2x3Snapshot::default()
    }
}

fn ifc2x3_cobie_editor_command_id(command: &Ifc2x3CobieEditCommand) -> &'static str {
    if let Ifc2x3CobieEditCommand::EditSnapshot { event } = command { return event.action_id(); }
    match command {
        Ifc2x3CobieEditCommand::SetActiveExample { .. } => semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID,
        _ => "other",
    }
}

fn ifc2x3_cobie_editor_command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<Ifc2x3CobieEditCommand, Fault> {
    if editing::is_snapshot_edit_action(action) { return editing::snapshot_edit_event_from_action(action, args).and_then(|event| event.map(|event| Ifc2x3CobieEditCommand::EditSnapshot { event }).ok_or_else(|| Fault::from(format!("action '{action}' is not a snapshot edit")))); }
    match action {
        semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID => Ok(Ifc2x3CobieEditCommand::SetActiveExample { example_id: semio_s_artifact_stdio_contract::example_id_argument(args, "") }),
        _ => Err(Fault::from(format!("action '{action}' is not setActiveExample"))),
    }
}

fn ifc2x3_cobie_editor_retained_extent(command: &Ifc2x3CobieEditCommand, _snapshot: &Ifc2x3Snapshot, _interaction: &protocol::InteractionState) -> Option<usize> {
    matches!(command, Ifc2x3CobieEditCommand::SetActiveExample { .. }).then_some(1)
}

fn ifc2x3_cobie_editor_retained_reduce(
    command: &Ifc2x3CobieEditCommand,
    _snapshot: &Ifc2x3Snapshot,
    _config: &NoConfig,
    _history: &semio_plugin::HistoryView,
    _interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Ifc2x3CobieEditor>>>,
    _operation: &AppOperationContext,
) -> Result<Emit<Ifc2x3Mutation, NoConfigMutation, NoDraftMutation>, Fault> {
    match command {
        Ifc2x3CobieEditCommand::SetActiveExample { example_id } => Ok(Emit {
            effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&ifc2x3_cobie_editor_example_snapshot(example_id), IFC2X3_COBIE_DOCUMENT_SCHEMA)],
            ..Default::default()
        }),
        _ => Err(Fault::from("stdio-example-retained-route-mismatch")),
    }
}

struct Ifc2x3CobieEditorExampleFactory {
    keys: Vec<ToolFactoryKey>,
}

impl Ifc2x3CobieEditorExampleFactory {
    fn new(controller_id: &str) -> Self {
        Self { keys: IFC2X3_COBIE_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for Ifc2x3CobieEditorExampleFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Ifc2x3CobieEditor>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Ifc2x3CobieEditor>>;
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { IFC2X3_COBIE_DOCUMENT_SCHEMA_EXAMPLE_SCHEMA }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { ToolExecutionContract::bounded_first_step(IFC2X3_COBIE_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 64, 1, 65_536, 7_500) }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: IFC2X3_COBIE_DOCUMENT_SCHEMA_EXAMPLE_BYTES, checkpoint_resume: false);
}

impl ArtifactOwnedToolJobFactory for Ifc2x3CobieEditorExampleFactory {
    type Owner = EditorApp<Ifc2x3CobieEditor>;
    const TOOL_IDS: &'static [&'static str] = IFC2X3_COBIE_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = IFC2X3_COBIE_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[IFC2X3_COBIE_DOCUMENT_SCHEMA_EXAMPLE_CONTRACT];
}
//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct Ifc2x3CobieEditor;

impl ArtifactEditor for Ifc2x3CobieEditor {
    fn interaction_topology(doc:&ArtifactView<'_,Self::Snapshot>,_cfg:&ConfigView<'_,Self::Config>)->Result<protocol::InteractionTopology,semio_framework_value::ValueError>{Ok(inspector::topology(doc.snapshot))}
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![semio_s_artifact_stdio_ifc_2x3_base::examples::demo::source()]
    }
    type Snapshot = Ifc2x3Snapshot;
    type Mutation = Ifc2x3Mutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = Ifc2x3CobieEditCommand;

    const DIALECT: Dialect = IFC2X3_COBIE_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = IFC2X3_COBIE_DOCUMENT_SCHEMA;

    fn natural_file_codec() -> Option<semio_plugin::NaturalFileCodec> {
        Some(semio_plugin::NaturalFileCodec { format_kind: NATURAL_FORMAT_KIND, extension: ".ifc", media_type: "application/x-ifc", binary: false })
    }

    fn encode_natural_file(snapshot: &Self::Snapshot) -> Result<Vec<u8>, semio_plugin::MediaError> {
        semio_s_artifact_stdio_ifc_2x3_base::standards::v2x3::subsets::base::io::encode_ifc2x3(snapshot).map_err(|detail| semio_plugin::MediaError::Payload("artifact:native".into(), detail))
    }

    fn decode_natural_file(bytes: &[u8]) -> Result<Self::Snapshot, semio_plugin::MediaError> {
        semio_s_artifact_stdio_ifc_2x3_base::standards::v2x3::subsets::base::io::decode_ifc2x3(bytes).map_err(|detail| semio_plugin::MediaError::Payload("artifact:native".into(), detail))
    }

    fn build_natural_file_decode_owner(bytes: Vec<u8>, contract: semio_plugin::ToolExecutionContract) -> Result<semio_plugin::NaturalFileDecodeOwner<Self::Snapshot>, semio_plugin::MediaError> {
        Ok(semio_plugin::build_cancellable_buffered_natural_decode(bytes, contract, |bytes,active| semio_s_artifact_stdio_ifc_2x3_base::standards::v2x3::subsets::base::io::decode_ifc2x3_controlled(bytes,active).map_err(|detail|semio_plugin::MediaError::Payload("artifact:native".into(),detail))))
    }

    fn admit_natural_file_decode_owner(bytes: &mut Option<Vec<u8>>, contract: semio_plugin::ToolExecutionContract, receiving: &mut Option<semio_plugin::NaturalFileDecodeOwner<Self::Snapshot>>, cx: &mut semio_plugin::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        semio_plugin::admit_cancellable_buffered_natural_decode(bytes, contract, |bytes,active| semio_s_artifact_stdio_ifc_2x3_base::standards::v2x3::subsets::base::io::decode_ifc2x3_controlled(bytes,active).map_err(|detail|semio_plugin::MediaError::Payload("artifact:native".into(),detail)), receiving, cx)
    }

    /// 📂️ Opening a natural file or a document pack is the whole-document LOAD (genesis path), never a history mutation.
    fn import_media(port: &str, media: &semio_plugin::app::Media, _doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, semio_plugin::MediaError> {
        semio_s_artifact_stdio_contract::import_media_as_load::<Self>(port, media)
    }

    semio_s_artifact_stdio_contract::snapshot_editing_bounded_first_step_tool_proofs! {
        owner: EditorApp<Ifc2x3CobieEditor>,
        owner_file: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🏢️cobie/✏️editor/🦀️.rs",
        controller: "s.stdio.ifc@2x3/cobie#editor",
        artifact_schema: "stdio.ifc.2x3",
        factory: "Ifc2x3CobieEditorExampleFactory",
        factory_type: Ifc2x3CobieEditorExampleFactory,
        contract: ToolExecutionContract::bounded_first_step(IFC2X3_COBIE_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 64, 1, 65_536, 7_500),
        tools: ["setActiveExample"]
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        registry.register(Ifc2x3CobieEditorExampleFactory::new(registry.controller_id()))?;
        editing::register_snapshot_edit_tool_factory::<Self>(registry)?;
        let controller=registry.controller_id().to_string();
        registry.register(semio_s_artifact_stdio_ifc_2x3_base::standards::v2x3::subsets::base::io::Ifc2x3NaturalMediaFactory::<Self>::new(&controller))
    }

    fn build_media_export_job(request:&mut Option<semio_plugin::ArtifactMediaExportJobRequest<semio_plugin::EditorApp<Self>>>,body:&mut Option<Box<dyn semio_plugin::ArtifactReservedJob+Send>>,construction:&mut semio_plugin::MediaConstruction,cx:&mut semio_plugin::__job::StepContext<'_>)->Result<bool,semio_plugin::__job::OriginalTurnFailure>{
        semio_s_artifact_stdio_ifc_2x3_base::standards::v2x3::subsets::base::io::Ifc2x3NaturalMediaJob::<Self>::admit_original(request,body,construction,cx)
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if editing::is_snapshot_edit_action(&original.tool_id) { return editing::build_snapshot_edit_tool_job::<Self>(request, output, cx); }
        if !IFC2X3_COBIE_DOCUMENT_SCHEMA_EXAMPLE_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if ifc2x3_cobie_editor_command_id(&original.command) != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "stdio-example-tool-mismatch").into());
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, ifc2x3_cobie_editor_command_id, IFC2X3_COBIE_DOCUMENT_SCHEMA_EXAMPLE_BYTES, 1, false, |request| BoundedArtifactCommandWork::new(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, ifc2x3_cobie_editor_retained_reduce, ifc2x3_cobie_editor_retained_extent))
    }

    semio_s_artifact_stdio_contract::snapshot_editing_publication_authority!();

    fn command_id(command: &Self::Command) -> &'static str { ifc2x3_cobie_editor_command_id(command) }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref(); ifc2x3_cobie_editor_command_from_action(action, args) }

    fn reference_birth()->Option<fn()->Result<Ifc2x3Snapshot,semio_plugin::Fault>>{Some(||{
        <crate::standards::v2x3::subsets::cobie::io::Ifc2x3CobieBuilderConstruction as semio_plugin::ArtifactBuilder>::build(crate::standards::v2x3::subsets::cobie::io::Ifc2x3CobieBuilderConstruction::new()).map_err(|error|semio_plugin::reference_birth_fault("valid authored IFC2x3 cobie initial owner",format_args!("{error:?}")))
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
            Ifc2x3CobieEditCommand::EditSnapshot { event } => <Self as editing::SnapshotEditingEditor>::snapshot_edit_emit(event, _doc.snapshot),
            Ifc2x3CobieEditCommand::SetActiveExample { example_id } => Ok(Emit {
                effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&ifc2x3_cobie_editor_example_snapshot(example_id), IFC2X3_COBIE_DOCUMENT_SCHEMA)],
                ..Default::default()
            }),
        }
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        _transient: &semio_plugin::TransientView<'_, Self::Transient>,
        _interaction: &InteractionView<'_>,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        if body_key==inspector::BODY_KEY{return inspector::render(doc,_interaction,view_state,"s.stdio.ifc@2x3/cobie#editor",true,cx).map(semio_plugin::built_to_component_tree).map(Some).map_err(Into::into);}
        if body_key == main::BODY_KEY {
            return main::render_selected_in_context(doc.snapshot,cx,_interaction,inspector::DOMAIN,inspector::GRANULARITY, view_state).map(semio_plugin::built_to_component_tree).map(Some).map_err(Into::into);
        }
        Self::render(body_key, doc, cfg, view_state).map(Some).map_err(Into::into)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        match body_key {
            main::BODY_KEY => main::render(doc.snapshot, view_state.locale).map(semio_plugin::built_to_component_tree),
            editing::ARTIFACT_TREE_BODY_KEY => editing::render_artifact_tree_provider(&details::Ifc2x3DetailsProvider::new(doc.snapshot), view_state, "s.stdio.ifc@2x3/cobie#editor").map(semio_plugin::built_to_component_tree),
            editing::SNAPSHOT_DETAILS_BODY_KEY => editing::render_snapshot_details_provider_revisioned(&details::Ifc2x3DetailsProvider::new(doc.snapshot),semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc)?,view_state.locale,"s.stdio.ifc@2x3/cobie#editor",&semio_plugin::TreeWindows::for_body(view_state,editing::SNAPSHOT_DETAILS_BODY_KEY)).map(semio_plugin::built_to_component_tree),
            editing::SNAPSHOT_SOURCE_BODY_KEY => editing::render_snapshot_source_provider_revisioned(&details::Ifc2x3DetailsProvider::new(doc.snapshot),semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc)?,view_state.locale).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Editor


impl editing::SnapshotEditingEditor for Ifc2x3CobieEditor {
    fn snapshot_edit_work_capacity()->semio_plugin::retained_command::ArtifactRetainedWorkCapacity{inspector::edit_capacity()}
    fn snapshot_edit_work(tool:&'static str)->Box<dyn semio_plugin::retained_command::ArtifactCommandWork<semio_plugin::EditorApp<Self>>>{Box::new(details::Ifc2x3DetailsWork::<Self>::new(tool))}
    fn snapshot_edit_event_mut(command:&mut Self::Command)->Option<&mut editing::SnapshotEditEvent>{match command{Ifc2x3CobieEditCommand::EditSnapshot{event}=>Some(event),_=>None}}
    fn snapshot_edit_event(command:&Self::Command)->Option<&editing::SnapshotEditEvent>{match command{Ifc2x3CobieEditCommand::EditSnapshot{event}=>Some(event),_=>None}}
    fn snapshot_edit_is_admitted(event:&editing::SnapshotEditEvent,snapshot:&Self::Snapshot)->bool{inspector::edit_is_admitted(event,snapshot)}
    fn snapshot_edit_emit_in_context(event:&editing::SnapshotEditEvent,snapshot:&Self::Snapshot,cx:&mut semio_framework_job::StepContext<'_>)->Result<Emit<Self::Mutation,Self::ConfigMutation,Self::DraftMutation>,Fault>{if matches!(event,editing::SnapshotEditEvent::ReplaceSource{..}){return Self::snapshot_edit_emit(event,snapshot);}Ok(Emit{artifact_mutations:inspector::edit_in_context(event,snapshot,cx)?,..Default::default()})}
    fn snapshot_edit_rules()->&'static editing::EditRules{&edit_rules::EDIT_RULES}
    fn snapshot_edit_special(event:&editing::SnapshotEditEvent,snapshot:&Self::Snapshot)->Result<Option<Vec<Self::Mutation>>,Fault>{inspector::edit_special(event,snapshot)}
}

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_ifc2x3_cobie_editor() -> semio_plugin::AppDefinition {
    let builder = Editor::builder(IFC2X3_COBIE_DIALECT).document(["stdio", "ifc2x3"]).icon_id("box").mode_def(edit::definition()).default_mode_id(edit::IFC2X3_COBIE_EDIT_MODE_ID).window_kind_def(main::definition()).window_kind_def(editing::snapshot_details_window_definition()).window_kind_def(editing::snapshot_source_window_definition()).window_kind_def(inspector::window_definition(true)).default_layout(edit::layout()).command(semio_s_artifact_stdio_contract::set_active_example_command())
        .command_args(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_s_artifact_stdio_contract::set_active_example_args(&[(semio_s_artifact_stdio_ifc_2x3_base::examples::demo::ID, semio_s_artifact_stdio_ifc_2x3_base::examples::demo::label())], semio_s_artifact_stdio_ifc_2x3_base::examples::demo::ID))
        .action_destructive(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID)
        .action_describe(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, semio_s_artifact_stdio_contract::set_active_example_description())
        .action_interactive_job(semio_s_artifact_stdio_contract::SET_ACTIVE_EXAMPLE_ACTION_ID, InteractiveJobClassification::Migrated)
        ;
    let mut definition=editing::snapshot_edit_commands_with(builder).build_definition();
    definition.io.ports.push(semio_plugin::MediaPortSpec { id: semio_plugin::NATURAL_FILE_PORT.into(), label: semio_ui_locale::LocalizedLabel::native("IFC document","IFC-Dokument"), direction: semio_plugin::MediaPortDirection::Out, media_type: definition.io.artifact_media_type, kind_id: Some(NATURAL_FORMAT_KIND.into()), required: false, multiplicity: semio_plugin::PortMultiplicity::Many });
    definition.commands.push(semio_plugin::plugin_app_close_prelude::media_file_export_command_definition(semio_plugin::plugin_app_close_prelude::EXPORT_MEDIA_FILE_ACTION_ID, semio_ui_locale::LocalizedLabel::native("Export IFC file","IFC-Datei exportieren"), semio_plugin::NATURAL_FILE_PORT, "document.ifc", "application/x-ifc", NATURAL_FORMAT_KIND).with_in_palette(false));
    inspector::install_interaction(&mut definition);definition
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[cfg(test)]
mod artifact_tree_contract {
    /// 🧪️ Retained natural Save has exactly one matching text-file port.
    #[test]
    fn retained_natural_save_declaration_matches_text_codec() {
        use semio_plugin::ArtifactEditor;
        let definition=super::create_ifc2x3_cobie_editor();let codec=super::Ifc2x3CobieEditor::natural_file_codec().unwrap();
        let rows=semio_framework_pack_json::parse(include_str!("../../🧱️base/🚪️io/native-save-declarations.json"),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();let row=rows.as_array().unwrap().iter().find(|r|r["name"].as_str()==Some("cobie")).unwrap();
        assert_eq!((codec.format_kind,codec.extension,codec.media_type,codec.binary),(row["formatKind"].as_str().unwrap(),".ifc","application/x-ifc",false));
        assert_eq!(<super::Ifc2x3CobieEditor as semio_s_artifact_stdio_ifc_2x3_base::standards::v2x3::subsets::base::io::Ifc2x3NaturalEdition>::JOB_SCHEMA,row["jobSchema"].as_str().unwrap());
        assert_eq!(definition.io.ports.iter().filter(|p|p.id==semio_plugin::NATURAL_FILE_PORT).count(),1);
        assert_eq!(definition.io.ports.iter().filter(|p|p.id==semio_plugin::NATURAL_FILE_PORT&&p.direction==semio_plugin::MediaPortDirection::Out).count(),1);
        assert_eq!(definition.commands.iter().filter(|c|c.id==semio_plugin::plugin_app_close_prelude::EXPORT_MEDIA_FILE_ACTION_ID).count(),1);
    }

    /// 🧪️ The manifest declares the artifact tab and the editor renders its tree of entity rows.
    #[test]
    fn declares_the_artifact_tab_and_renders_a_non_empty_entity_tree() {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let definition = super::create_ifc2x3_cobie_editor();
        let tree = semio_s_artifact_stdio_contract::editing::check_artifact_tree_contract::<super::Ifc2x3CobieEditor>(&definition, &(<super::Ifc2x3CobieEditor as semio_plugin::ArtifactEditor>::reference_birth().expect("reference birth"))().expect("reference document")).unwrap_or_else(|reason| panic!("{reason}"));
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|reason| panic!("artifact tree projection: {reason}"));
        semio_plugin::artifact_app_laws::assert_artifact_panel_tree(&definition, &projection);
    }
}

const NATURAL_FORMAT_KIND:&str="s.stdio.ifc@2x3/cobie";
impl semio_s_artifact_stdio_ifc_2x3_base::standards::v2x3::subsets::base::io::Ifc2x3NaturalEdition for Ifc2x3CobieEditor {
    const FORMAT_KIND:&'static str=NATURAL_FORMAT_KIND;
    const JOB_SCHEMA:&'static str="s.stdio.ifc2x3.cobie.natural-export.v1";
}
