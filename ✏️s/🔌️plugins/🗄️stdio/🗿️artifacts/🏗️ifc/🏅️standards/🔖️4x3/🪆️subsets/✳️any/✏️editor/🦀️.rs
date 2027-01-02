//! ✏️ IFC4x3 editor using the shared retained command, publication and details infrastructure.

use crate::templates::application::{work::factory as template_factory, APPLY_TEMPLATE_ACTION};
use semio_framework_2d_compute::EngineHandles;
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_plugin::app::InteractionView;
use semio_plugin::{ArtifactEditor, ArtifactView, ConfigView, DraftView, Emit, Fault, MeshWindowKit, NoConfig, NoConfigMutation, NoDraft, NoDraftMutation, NoPresence, NoPresenceMutation, NoTransient, NoTransientMutation, WindowKit};
use semio_ui_locale::{Label, LocalizedLabel};
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_s_artifact_stdio_contract::editing;
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcSnapshot;
use semio_s_artifact_stdio_ifc_4::standards::v4::subsets::any::io::inspector;
use semio_s_artifact_stdio_ifc_4_mutations::standards::v4::subsets::any::schema::mutations::{edit_rules, IfcMutation};

pub const IFC4X3_ANY_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.ifc", standard: StandardId("4x3"), subset: SubsetId::ANY };
pub const IFC4X3_DOCUMENT_SCHEMA: &str = "s.stdio.ifc@4x3/*";
pub const IFC4X3_CONTROLLER: &str = "s.stdio.ifc@4x3/*#editor";
const NATURAL_FORMAT_KIND: &str = "s.stdio.ifc@4x3";
const NATURAL_MIME_TYPE: &str = "application/x-ifc";
const INVALID_UTF8: &str = "file-import.ifc4x3.invalid-utf8";

#[path = "natural-source.rs"]
mod natural_source;
#[path = "natural-paged-utf8.rs"]
mod natural_paged_utf8;
#[path = "natural-paged-record.rs"]
mod natural_paged_record;
#[path = "natural-paged-lexer.rs"]
mod natural_paged_lexer;
#[path = "natural-paged-opening.rs"]
mod natural_paged_opening;
#[path = "natural-paged-description.rs"]
mod natural_paged_description;

fn invalid_ifc_natural_utf8() -> semio_plugin::MediaError {
    semio_plugin::MediaError::Payload("artifact:native".into(), INVALID_UTF8.into())
}

fn decode_ifc_natural_text(text: &str, live: &mut dyn FnMut() -> bool) -> Result<IfcSnapshot, semio_plugin::MediaError> {
    crate::io::parse_ifc4x3_step_controlled(text, &mut |_| live())
        .map_err(|error| semio_plugin::MediaError::Payload("artifact:native".into(), error.to_string()))
}

fn decode_ifc_natural_file(bytes: &[u8], live: &mut dyn FnMut() -> bool) -> Result<IfcSnapshot, semio_plugin::MediaError> {
    if !live() { return Err(semio_plugin::MediaError::Payload("artifact:native".into(), "IFC Open cancelled".into())); }
    let text = std::str::from_utf8(bytes).map_err(|_| invalid_ifc_natural_utf8())?;
    decode_ifc_natural_text(text, live)
}


#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(deny_unknown_fields)]
pub enum Ifc4x3EditCommand {
    EditSnapshot { event: editing::SnapshotEditEvent },
    EditSelectedName { application: DslValue },
    ApplyTemplate { application: DslValue },
}

impl protocol::OpBinary for Ifc4x3EditCommand {
    const TOOL_JOB_IDS: &'static [&'static str] = &[
        editing::SET_SNAPSHOT_VALUE_ACTION_ID,
        editing::INSERT_SNAPSHOT_VALUE_ACTION_ID,
        editing::REMOVE_SNAPSHOT_VALUE_ACTION_ID,
        editing::MOVE_SNAPSHOT_VALUE_ACTION_ID,
        editing::RENAME_SNAPSHOT_KEY_ACTION_ID,
        editing::REPLACE_SNAPSHOT_SOURCE_ACTION_ID,
        name_cas::ACTION,
        APPLY_TEMPLATE_ACTION,
    ];
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(semio_framework_pack_json::to_json_string(self).into_bytes())
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let parsed = semio_framework_pack_json::parse_bytes(bytes, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| protocol::ProtocolError::Malformed { what: "Ifc4x3EditCommand", offset: 0, detail: error.to_string() })?;
        <Self as semio_framework_value::FromValue>::from_value(semio_framework_pack_json::to_dsl_value(&parsed)).map_err(|error| protocol::ProtocolError::Malformed { what: "Ifc4x3EditCommand", offset: 0, detail: error.to_string() })
    }
}

#[derive(Default, Clone, Copy)]
pub struct Ifc4x3AnyEditor;

#[path = "natural-output.rs"]
mod natural_output;
#[path = "natural-page.rs"]
mod natural_page;
#[path = "natural-saver.rs"]
mod natural_saver;
#[path = "../../../../4️⃣4/🪆️subsets/✳️any/✏️editor/natural-request-shared.rs"]
mod natural_request;
#[path = "../../../../4️⃣4/🪆️subsets/✳️any/✏️editor/natural-job-shared.rs"]
mod natural_job;

#[path = "name-cas.rs"]
mod name_cas;

#[path = "render-work.rs"]
pub mod render_work;
#[cfg(test)]
#[path = "tree-probe-tests.rs"]
pub(crate) mod tree_probe;


fn selected_name_editable(entity:&semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcEntity,id:u64)->bool{
 name_cas::selected_name(entity,id).is_some()
}
fn selected_name_opener(id:u64,locale:semio_ui_locale::Locale,details:semio_plugin::BuiltNode)->semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode>{
 use semio_plugin::{plugin_app_close_prelude as ui,ActionId,Buildable,HasBase,HasChildren,UiMapBuilder,UiText,UiValue};
 let error=||semio_plugin::PluginAssemblyError::new("ifc.name-opener","Selected Name control admission failed");
 let mut args=UiMapBuilder::try_new().ok_or_else(error)?;
 let id=id.to_string();let value=UiText::try_from_str(&id).ok_or_else(error)?;
 args.try_insert("entityId".into(),UiValue::Text(value)).map_err(|_|error())?;
 let label=match locale{semio_ui_locale::Locale::En=>"Edit selected Name",semio_ui_locale::Locale::De=>"Name der Auswahl bearbeiten"};
 let text=UiText::try_from_str(label).ok_or_else(error)?;
 let action=ActionId::try_v1(IFC4X3_CONTROLLER,name_cas::ACTION).ok_or_else(error)?;
 let button=ui::button(ui::Label(text)).try_id("ifc-edit-selected-name").map_err(|_|error())?.try_on_with(ui::Trigger::Activate,action,UiValue::Map(args.finish())).map_err(|_|error())?.try_build().map_err(|_|error())?;
 ui::column().try_id("ifc-selected-details").map_err(|_|error())?.try_children(vec![button,details]).map_err(|_|error())?.try_build().map_err(|_|error())
}
fn ifc4x3_inspector_window()->semio_plugin::WindowKindDefinition{
 let mut window=inspector::window_definition(false);
 let mut action=semio_plugin::ActionDefinition::bounded_catalog(name_cas::ACTION,LocalizedLabel::native("Edit selected Name","Name der Auswahl bearbeiten"),semio_plugin::ActionKind::Mutation)
  .with_args(name_cas::factory::command().args).with_staging(semio_plugin::action_staging::STAGED_FORM_BODY_KEY).with_in_palette(false);
 action.staging.as_mut().unwrap().revision_policy=Some(semio_plugin::action_staging::StagedRevisionPolicy::Fixed);
 window.actions.push(action);window
}

impl ArtifactEditor for Ifc4x3AnyEditor {
    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<protocol::InteractionTopology, semio_framework_value::ValueError> { Ok(inspector::topology(doc.snapshot)) }
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![crate::demo::source()]
    }
    type Snapshot = IfcSnapshot;
    type Mutation = IfcMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = Ifc4x3EditCommand;
    type RenderWork = render_work::Ifc4x3RenderWork;
    fn uses_render_work(body_key: &str)->bool{body_key==editing::SNAPSHOT_DETAILS_BODY_KEY||body_key==semio_plugin::action_staging::STAGED_FORM_BODY_KEY}
    fn begin_render_work(body_key: &str,cx: &mut semio_framework_job::StepContext<'_>)->Result<Option<Self::RenderWork>,semio_framework_job::OriginalTurnFailure>{Self::RenderWork::begin(body_key,cx)}
    fn receive_render_work_request(work:&mut Self::RenderWork,request:&mut Option<semio_plugin::action_staging::StagedFormRequest>,view:&semio_plugin::ViewModel,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<()>,semio_framework_job::OriginalTurnFailure>{work.receive_request(request,view,cx)}
    fn render_work_demand(work:&Self::RenderWork,maximum:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{work.demand(maximum)}
    fn render_work_turn_demand(work:&Self::RenderWork,_maximum:usize)->Result<Option<(semio_framework_job::OriginalConstructionDemand,u64)>,semio_framework_value::ValueError>{work.admitted_turn_demand()}
    fn render_with_work_context(work:&mut Self::RenderWork,_owner:&semio_plugin::ArtifactInstanceOperationOwnerHandle,body_key:&str,source:&std::sync::Arc<Self::Snapshot>,doc:&ArtifactView<'_,Self::Snapshot>,_cfg:&ConfigView<'_,Self::Config>,view_state:&semio_plugin::ViewModel,_transient:&semio_plugin::TransientView<'_,Self::Transient>,interaction:&InteractionView<'_>,cx:&mut semio_framework_job::StepContext<'_>)->semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree>{work.render_in_context(body_key,source,doc,view_state,interaction,cx)}
    const DIALECT: Dialect = IFC4X3_ANY_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = IFC4X3_DOCUMENT_SCHEMA;

    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        static NOTICES: std::sync::LazyLock<Vec<(&'static str, LocalizedLabel)>> = std::sync::LazyLock::new(|| vec![(INVALID_UTF8, LocalizedLabel::native("The IFC file is not valid UTF-8.", "Die IFC-Datei ist kein gültiges UTF-8."))]);
        &NOTICES
    }

    fn natural_file_codec() -> Option<semio_plugin::NaturalFileCodec> {
        Some(semio_plugin::NaturalFileCodec { format_kind: NATURAL_FORMAT_KIND, extension: ".ifc", media_type: NATURAL_MIME_TYPE, binary: false })
    }

    fn encode_natural_file(snapshot: &Self::Snapshot) -> Result<Vec<u8>, semio_plugin::MediaError> {
        crate::io::write_ifc4x3_step(snapshot).map(String::into_bytes).map_err(|error| semio_plugin::MediaError::Payload("artifact:native".into(), error.to_string()))
    }

    fn decode_natural_file(bytes: &[u8]) -> Result<Self::Snapshot, semio_plugin::MediaError> {
        decode_ifc_natural_file(bytes, &mut || true)
    }

    fn build_natural_file_decode_owner(bytes: Vec<u8>, contract: semio_plugin::ToolExecutionContract) -> Result<semio_plugin::NaturalFileDecodeOwner<Self::Snapshot>, semio_plugin::MediaError> {
        Ok(semio_plugin::build_buffered_natural_decode(bytes, contract, Self::decode_natural_file))
    }

    fn admit_natural_file_decode_owner(bytes: &mut Option<Vec<u8>>, contract: semio_plugin::ToolExecutionContract, receiving: &mut Option<semio_plugin::NaturalFileDecodeOwner<Self::Snapshot>>, cx: &mut semio_plugin::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        natural_source::admit(bytes, contract, receiving, cx)
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        let mut proofs = editing::snapshot_edit_bounded_first_step_proofs::<Self>("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/🦀️.rs", IFC4X3_CONTROLLER, IFC4X3_DOCUMENT_SCHEMA);
        proofs.push(template_factory::proof());
        proofs.push(name_cas::factory::proof());
        proofs
    }

    fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, semio_plugin::EditorApp<Self>>) -> Result<(), Fault> {
        editing::register_snapshot_edit_tool_factory::<Self>(registry)?;
        template_factory::register(registry)?;
        name_cas::factory::register(registry)?;
        let controller = registry.controller_id().to_string();
        registry.register(natural_job::IfcNaturalMediaFactory::new(&controller))
    }
    fn build_tool_job(request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<semio_plugin::EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction: &mut semio_plugin::__job::OriginalConstructionAdmission, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        if request.as_ref().is_some_and(|request| request.tool_id == name_cas::ACTION) {
            return name_cas::factory::build(request, output, cx);
        }
        template_factory::build(request, output, cx)
    }
    fn build_media_export_job(request:&mut Option<semio_plugin::ArtifactMediaExportJobRequest<semio_plugin::EditorApp<Self>>>,body:&mut Option<Box<dyn semio_plugin::ArtifactReservedJob+Send>>,construction:&mut semio_plugin::MediaConstruction,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        natural_job::IfcNaturalMediaJob::admit_original(request,body,construction,cx)
    }
    semio_s_artifact_stdio_contract::snapshot_editing_publication_authority!();

    fn command_id(command: &Self::Command) -> &'static str {
        match command {
            Ifc4x3EditCommand::EditSnapshot { event } => event.action_id(),
            Ifc4x3EditCommand::EditSelectedName { .. } => name_cas::ACTION,
            Ifc4x3EditCommand::ApplyTemplate { .. } => APPLY_TEMPLATE_ACTION,
        }
    }
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() {
            return Err(fault);
        }
        if action == name_cas::ACTION {
            return args.take().map(|application| Ifc4x3EditCommand::EditSelectedName { application }).ok_or_else(|| Fault::from("Name authority payload is missing"));
        }
        if action == APPLY_TEMPLATE_ACTION {
            return args.take().map(|application| Ifc4x3EditCommand::ApplyTemplate { application }).ok_or_else(|| Fault::from("Template application payload is missing"));
        }
        if action == editing::REMOVE_SNAPSHOT_VALUE_ACTION_ID {
            if let Some(DslValue::Object(entries)) = args.as_ref() {
                if entries.iter().any(|(key, _)| matches!(key.as_str(), "canonicalRevision" | "publicationRevision" | "entityId")) {
                    return Err(Fault::from("IFC removal authority is unsupported by this action"));
                }
            }
        }
        editing::snapshot_edit_event_from_action(action, args.as_ref())?.map(|event| Ifc4x3EditCommand::EditSnapshot { event }).ok_or_else(|| Fault::from(format!("unsupported IFC4x3 action '{action}'")))
    }
    fn reference_birth() -> Option<fn() -> Result<IfcSnapshot, Fault>> {
        Some(|| Self::decode_natural_file(include_bytes!("blank.ifc")).map_err(|error| Fault::from(error.to_string())))
    }
    fn import_media(port: &str, media: &semio_plugin::app::Media, _doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, semio_plugin::MediaError> {
        semio_s_artifact_stdio_contract::import_media_as_load::<Self>(port, media)
    }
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
            Ifc4x3EditCommand::EditSnapshot { event } => <Self as editing::SnapshotEditingEditor>::snapshot_edit_emit(event, doc.snapshot),
            Ifc4x3EditCommand::EditSelectedName { .. } => Err(Fault::from("Selected Name requires its retained native tool job")),
            Ifc4x3EditCommand::ApplyTemplate { .. } => Err(Fault::from("Template applications require their retained native tool job")),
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
        if body_key == inspector::BODY_KEY {
            let mut selected_details = |projection: &semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::semantics::SemanticProjection, windows: &semio_plugin::TreeWindows<'_>| {
                let path = [editing::SnapshotDetailPathSegment::Key("entities".into()), editing::SnapshotDetailPathSegment::Index(projection.row)];
                let revision = semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc)?;
                let details=editing::render_snapshot_details_subtree_provider_revisioned(&crate::details::Ifc4x3DetailsProvider::new(doc.snapshot), &path, revision, view_state.locale, IFC4X3_CONTROLLER, windows)?;
                let editable=doc.snapshot.entities.get(projection.row).is_some_and(|entity|selected_name_editable(entity,projection.id)&&crate::validation::metadata::root_name_role(&entity.name).is_some_and(|index|projection.fields.iter().any(|field|field.descriptor.id=="name"&&field.descriptor.editable&&field.descriptor.index==index)));
                if editable{selected_name_opener(projection.id,view_state.locale,details)}else{Ok(details)}
            };
            return inspector::render_with_subtype_and_details(doc, _interaction, view_state, IFC4X3_CONTROLLER, crate::validation::metadata::is_subtype, &mut selected_details, cx).map(semio_plugin::built_to_component_tree).map(Some).map_err(Into::into);
        }
        if body_key == MeshWindowKit::KIND_ID {
            return semio_s_artifact_stdio_ifc_4::standards::v4::subsets::any::io::geometry::render_selected_in_context(doc, cx, _interaction, view_state).map(semio_plugin::built_to_component_tree).map(Some).map_err(Into::into);
        }
        Self::render(body_key, doc, cfg, view_state).map(Some).map_err(Into::into)
    }
    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        if body_key == MeshWindowKit::KIND_ID {
            return semio_s_artifact_stdio_ifc_4::standards::v4::subsets::any::io::geometry::render(doc.snapshot, view_state.locale).map(semio_plugin::built_to_component_tree);
        }
        if body_key == editing::ARTIFACT_TREE_BODY_KEY {
            return editing::render_artifact_tree_provider(&crate::details::Ifc4x3DetailsProvider::new(doc.snapshot), view_state, IFC4X3_CONTROLLER).map(semio_plugin::built_to_component_tree);
        }
        if body_key == editing::SNAPSHOT_SOURCE_BODY_KEY {
            return editing::render_snapshot_source_provider_revisioned(&crate::details::Ifc4x3DetailsProvider::new(doc.snapshot), semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc)?, view_state.locale).map(semio_plugin::built_to_component_tree);
        }
        if body_key != editing::SNAPSHOT_DETAILS_BODY_KEY {
            return semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}")));
        }
        let revision = semio_s_artifact_stdio_contract::window_kit_artifact_publication_revision(doc)?;
        editing::render_snapshot_details_provider_revisioned(
            &crate::details::Ifc4x3DetailsProvider::new(doc.snapshot),
            revision,
            view_state.locale,
            IFC4X3_CONTROLLER,
            &semio_plugin::TreeWindows::for_body(view_state, editing::SNAPSHOT_DETAILS_BODY_KEY),
        )
        .map(semio_plugin::built_to_component_tree)
    }
}

impl editing::SnapshotEditingEditor for Ifc4x3AnyEditor {
    fn snapshot_edit_work_capacity() -> semio_plugin::retained_command::ArtifactRetainedWorkCapacity {
        crate::details::details_work_capacity()
    }
    fn snapshot_edit_work(tool: &'static str) -> Box<dyn semio_plugin::retained_command::ArtifactCommandWork<semio_plugin::EditorApp<Self>>> {
        crate::details::details_edit_work::<Self>(tool)
    }
    fn snapshot_edit_is_admitted(event: &editing::SnapshotEditEvent, snapshot: &IfcSnapshot) -> bool {
        crate::details::details_edit_is_admitted(event, snapshot)
    }
    fn snapshot_edit_retained_extent(_: &editing::SnapshotEditEvent,_:&IfcSnapshot)->Option<usize>{Some(Self::snapshot_edit_work_capacity().work_items())}
    fn snapshot_edit_retained_path_is_admitted(event:&editing::SnapshotEditEvent,snapshot:&IfcSnapshot)->bool{crate::details::details_edit_retained_path_is_admitted(event,snapshot)}
    fn snapshot_edit_event(command: &Self::Command) -> Option<&editing::SnapshotEditEvent> {
        match command {
            Ifc4x3EditCommand::EditSnapshot { event } => Some(event),
            _ => None,
        }
    }
    fn snapshot_edit_command_from_original(event:&mut Option<editing::SnapshotEditEvent>)->Option<Self::Command>{event.take().map(|event|Ifc4x3EditCommand::EditSnapshot{event})}
    fn snapshot_edit_event_mut(command: &mut Self::Command) -> Option<&mut editing::SnapshotEditEvent> {
        match command {
            Ifc4x3EditCommand::EditSnapshot { event } => Some(event),
            _ => None,
        }
    }
    fn snapshot_edit_rules() -> &'static editing::EditRules {
        &edit_rules::EDIT_RULES
    }
    fn snapshot_edit_special(event: &editing::SnapshotEditEvent, snapshot: &IfcSnapshot) -> Result<Option<Vec<IfcMutation>>, Fault> {
        crate::details::details_edit_special(event, snapshot)
    }
    fn snapshot_edit_emit_in_context(event: &editing::SnapshotEditEvent, snapshot: &IfcSnapshot, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Emit<IfcMutation, NoConfigMutation, NoDraftMutation>, Fault> {
        if matches!(event, editing::SnapshotEditEvent::ReplaceSource { .. }) {
            return Self::snapshot_edit_emit(event, snapshot);
        }
        let artifact_mutations = crate::details::details_edit_special_controlled(event, snapshot, &mut || {
            if cx.is_cancelled() {
                return Err("details-cancelled".into());
            }
            if cx.should_yield() {
                return Err("details-work-limit".into());
            }
            cx.consume_fuel(1);
            Ok(())
        })?
        .unwrap_or_default();
        Ok(Emit { artifact_mutations, ..Default::default() })
    }
}

pub fn create_ifc4x3_any_editor() -> semio_plugin::AppDefinition {
    let mode = semio_plugin::ModeDefinition { id: "edit".into(), label: LocalizedLabel::native("Edit", "Bearbeiten"), icon_id: "pencil".into(), tools: Vec::new(), layout_id: None, commands: Vec::new() };
    let layout = inspector::layout(MeshWindowKit::KIND_ID, true);
    let mut definition = editing::snapshot_edit_commands_with(
        semio_plugin::Editor::builder(IFC4X3_ANY_DIALECT)
            .document(["stdio", "ifc4x3"])
            .icon_id("box")
            .mode_def(mode)
            .default_mode_id("edit")
            .window_kind_def(MeshWindowKit::window_kind())
            .window_kind_def(editing::snapshot_details_window_definition()).window_kind_def(editing::snapshot_source_window_definition()).window_kind_def(ifc4x3_inspector_window())
            .default_layout(layout),
    )
    .command(template_factory::command())
    .command(name_cas::factory::command())
    .action_interactive_job(APPLY_TEMPLATE_ACTION, semio_plugin::InteractiveJobClassification::Migrated)
    .action_interactive_job(name_cas::ACTION, semio_plugin::InteractiveJobClassification::Migrated)
    .build_definition();
    definition.io.ports.push(semio_plugin::MediaPortSpec { id: semio_plugin::NATURAL_FILE_PORT.into(), label: LocalizedLabel::native("IFC document","IFC-Dokument"), direction: semio_plugin::MediaPortDirection::Out, media_type: definition.io.artifact_media_type, kind_id: Some(NATURAL_FORMAT_KIND.into()), required: false, multiplicity: semio_plugin::PortMultiplicity::Many });
    definition.commands.push(semio_plugin::plugin_app_close_prelude::media_file_export_command_definition(semio_plugin::plugin_app_close_prelude::EXPORT_MEDIA_FILE_ACTION_ID, LocalizedLabel::native("Export IFC file","IFC-Datei exportieren"), semio_plugin::NATURAL_FILE_PORT, "document.ifc", NATURAL_MIME_TYPE, NATURAL_FORMAT_KIND).with_in_palette(false));
    inspector::install_interaction(&mut definition);
    definition
}


#[cfg(test)]
#[path = "natural-utf8-tests.rs"]
mod natural_utf8_tests;

#[cfg(test)]
#[path = "i-profile-parity-tests.rs"]
mod i_profile_parity;

#[cfg(test)]
#[path = "selection-tests.rs"]
mod selection_tests;

#[cfg(test)]
mod artifact_tree_contract {
    /// 🧪️ The retained natural save declares the real IFC port without changing text Open.
    #[test]
    fn retained_natural_save_declaration_matches_text_codec() {
        use semio_plugin::ArtifactEditor;
        let definition=super::create_ifc4x3_any_editor();
        let codec=super::Ifc4x3AnyEditor::natural_file_codec().unwrap();
        assert_eq!((codec.format_kind,codec.extension,codec.media_type,codec.binary),("s.stdio.ifc@4x3",".ifc","application/x-ifc",false));
        assert_eq!(definition.io.ports.iter().filter(|port|port.id==semio_plugin::NATURAL_FILE_PORT).count(),1);
        assert_eq!(definition.io.ports.iter().filter(|port|port.id==semio_plugin::NATURAL_FILE_PORT&&port.direction==semio_plugin::MediaPortDirection::Out).count(),1);
        assert_eq!(definition.commands.iter().filter(|command|command.id==semio_plugin::plugin_app_close_prelude::EXPORT_MEDIA_FILE_ACTION_ID).count(),1);
    }

    /// 🧪️ The manifest declares the artifact tab and the editor renders its tree of entity rows.
    #[test]
    fn declares_the_artifact_tab_and_renders_a_non_empty_entity_tree() {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let definition = super::create_ifc4x3_any_editor();
        let snapshot = <super::Ifc4x3AnyEditor as semio_plugin::ArtifactEditor>::decode_natural_file(crate::demo::EXCHANGE_TEXT.as_bytes()).expect("authored IFC model");
        assert!(!snapshot.entities.is_empty());
        let tree = semio_s_artifact_stdio_contract::editing::check_artifact_tree_contract::<super::Ifc4x3AnyEditor>(&definition, &snapshot).unwrap_or_else(|reason| panic!("{reason}"));
        let projection = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap_or_else(|reason| panic!("artifact tree projection: {reason}"));
        semio_plugin::artifact_app_laws::assert_artifact_panel_tree(&definition, &projection);
    }
}

type NaturalEditor=Ifc4x3AnyEditor;
use natural_saver::IfcNaturalSaver;
const NATURAL_DOCUMENT_SCHEMA:&str=IFC4X3_DOCUMENT_SCHEMA;
const NATURAL_JOB_SCHEMA:&str="s.stdio.ifc4x3.natural-export.v1";
fn natural_saver_admission_demand()->(semio_framework_value::RetirementDemand,u64){(IfcNaturalSaver::admission_demand(),1)}
fn admit_natural_saver(source:&std::sync::Arc<IfcSnapshot>,_:usize,receiver:&mut Option<IfcNaturalSaver>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<semio_framework_value::RetainedCloneProgress>,semio_framework_value::ValueError>{IfcNaturalSaver::admit(source,receiver,effect)}
fn close_natural_saver(saver:&mut IfcNaturalSaver,_:&std::sync::Arc<IfcSnapshot>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{saver.close(effect)}

#[cfg(test)]
#[path = "native-actor-save-tests.rs"]
mod native_actor_save_tests;
