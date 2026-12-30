//! 🕹️ Forms play app: the `FormsPlayApp` editor and its `ArtifactEditor` implementation.

use super::*;
use semio_s_artifact_forms_forms_archive_codecs::standards::v1::subsets::any::io::tables::TableExport;
use semio_framework_2d_compute::EngineHandles;
use semio_framework_value::{RetirementDemand, ValueError, retained_clone::{RetainedCloneBirthDemand, RetainedCloneGrant, RetainedCloneProgress}};
use store::os_store::{ColdMutationApplyFactory, document_store_owners::{
    DocumentStoreOwners, DocumentStoreOwnersAdmissionError, bounded_artifact_store_owners_shared_semantic_source_demands,
    bounded_artifact_store_owners_with_shared_semantic_preparation,
}};

type FormsDocumentPreparation = ColdMutationApplyFactory<FormsSnapshot, FormMutation>;
const FORMS_DOCUMENT_PREPARATION_CHILDREN: RetainedCloneBirthDemand = RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 };

//#region 🔖️FormsPlayApp
/// 🧪️ B1: unit struct — every former `FormsPlayRuntime` field now lives in `FormsConfig`, written through
/// `FormsConfigMutation`s.
#[derive(Default)]
pub struct FormsPlayApp;

impl ArtifactEditor for FormsPlayApp {
    /// 📏️ A picked table or form file arrives as one data url, larger than the framework's default import extent.
    fn import_maximum_bytes(action: &str) -> usize {
        match action {
            "importTableFile" => crate::editor::forms::commands::import_table_request::FORMS_TABLE_FILE_BYTES,
            import_form::IMPORT_FORM_ACTION => import_form::plan::IMPORT_PAYLOAD_MAXIMUM_BYTES,
            _ => semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES,
        }
    }

    type Snapshot = FormsSnapshot;
    type Members = crate::FormsMembers;
    type Mutation = FormMutation;
    type Config = FormsConfig;
    type ConfigMutation = FormsConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = semio_plugin::NoPresence;
    type PresenceMutation = semio_plugin::NoPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;

    type Command = FormsCommand;

    const DIALECT: Dialect = crate::FORMS_DIALECT;
    /// 🧬️ The crate's one loaded-parent child projection (`crate::forms_child_restore_projection`).
    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
 Ok((||{
        crate::forms_genesis_child_pack(snapshot, slot, child_id)
    
})())
}

    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        crate::forms_child_restore_projection(snapshot)
    }
    const DOCUMENT_SCHEMA: &'static str = FORMS_DOCUMENT_SCHEMA;

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    fn document_store_owners_source_demands() -> Result<RetirementDemand, ValueError> {
        bounded_artifact_store_owners_shared_semantic_source_demands::<Self::Snapshot, Self::Mutation, FormsDocumentPreparation>(FORMS_DOCUMENT_PREPARATION_CHILDREN, 0)
    }

    fn build_document_store_owners(grant: RetainedCloneGrant) -> Option<Result<(DocumentStoreOwners<Self::Snapshot, Self::Mutation>, RetainedCloneProgress), DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(bounded_artifact_store_owners_with_shared_semantic_preparation(grant, FORMS_DOCUMENT_PREPARATION_CHILDREN, 0, FormsDocumentPreparation::default))
    }

    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(store::snapshot_clone_preparation::config_apply_preparation_factory::<FormsConfig, FormsConfigMutation>())
    }

    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(semio_plugin::bounded_document_store_disposer::<Self::Snapshot, Self::Mutation>())
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
    }

    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(semio_plugin::no_draft_store_disposer())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(semio_plugin::no_presence_store_disposer())
    }

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_local_root_retirement_factory())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_peer_retirement_factory())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::no_transient_store_disposer())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::no_transient_local_root_retirement_factory())
    }

    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        support::fault_notices()
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        try_window::config::register(registry)
    }

    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        try_window::transient::register(registry)?;
        builder::transient::register(registry)?;
        responses::results::transient::register(registry)
    }

    fn retained_window_transient_target<'a>(command: &'a Self::Command, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        let target = match command {
            FormsCommand::SetTryValue(payload) => (&payload.window_id, &payload.window_kind_id),
            FormsCommand::SetTryValues(payload) => (&payload.window_id, &payload.window_kind_id),
            FormsCommand::SetTryValueStep(payload) => (&payload.window_id, &payload.window_kind_id),
            FormsCommand::ResetTry(payload) => (&payload.window_id, &payload.window_kind_id),
            FormsCommand::PreviousStep(payload) => (&payload.window_id, &payload.window_kind_id),
            FormsCommand::NextStep(payload) => (&payload.window_id, &payload.window_kind_id),
            FormsCommand::Submit(payload) => (&payload.window_id, &payload.window_kind_id),
            FormsCommand::ShowResponses(payload) => return Ok((!payload.window_id.is_empty() && payload.window_kind_id == responses::results::WINDOW).then_some((payload.window_id.as_str(), responses::results::WINDOW))),
            FormsCommand::ShowRows(_) => return Ok(view.and_then(|view| view.window_id.as_deref()).map(|window| (window, builder::FORMS_PLAY_WINDOW_BLUEPRINT))),
            _ => return Ok(None),
        };
        Ok((!target.0.is_empty() && target.1 == support::FORMS_PLAY_WINDOW_TRY).then_some((target.0.as_str(), support::FORMS_PLAY_WINDOW_TRY)))
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(FormsBoundedCommandJobFactory::new(&controller))?;
        registry.register(FormsImportCommandJobFactory::new(&controller))?;
        registry.register(FormsPagedValueCommandJobFactory::new(&controller))?;
        registry.register(FormsTableImportJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !FORMS_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "the forms command does not match its exact registered tool").into());
        }
        let tool_id = original.command.command_id();
        let maximum_work_items = match &*original.command {
            FormsCommand::ExportResponses(_) => crate::standards::v1::subsets::any::io::text::snapshot::response::export::ResponseExport::work_items(&original.snapshot.responses),
            FormsCommand::ExportTable(_) => TableExport::work_items(&original.snapshot),
            FormsCommand::ImportTableFile(payload) => import_table_file::work_items(&payload.name, payload.payload.len(), original.snapshot.responses.len()),
            FormsCommand::ExportSnapshot(_) => export_snapshot::BackupExport::work_items(&original.snapshot),
            FormsCommand::ImportForm(payload) => import_form::ImportRun::work_items(payload.payload.len()),
            FormsCommand::Submit(_) => submit::SubmitWork::work_items(&original.snapshot),
            FormsCommand::ShowResponses(_) => original.snapshot.responses.len() / FORMS_REPORT_STEP + 2,
            _ => 1,
        };
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, FormsCommand::command_id, forms_tool_raw_bytes(tool_id), maximum_work_items, false, |request| FormsWindowCommandWork::new(tool_id))
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> { forms_command_proofs() }

    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(crate::forms_config::schema::app_schema_descriptor())
    }

    fn reference_birth()->Option<fn()->Result<FormsSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::schema::empty_forms_snapshot())
    })}

    fn clipboard_media_type() -> Option<MediaType> {
        Some(MediaType { class: MediaClass::Data, form: MediaForm::Value })
    }

    fn copy_fragment(doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>, interaction: &InteractionView<'_>) -> Result<semio_framework::kernel::ClipboardFragment, semio_framework::kernel::ClipboardError> {
        let text = clipboard::fragment_text(&doc.snapshot.definition.steps, &interaction.selection(FORMS_INTERACTION_FIELDS).ids).ok_or(semio_framework::kernel::ClipboardError::EmptySelection)?;
        Ok(semio_framework::kernel::ClipboardFragment { schema: clipboard::CLIPBOARD_SCHEMA.into(), media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value }, dsl_text: text, pack_bytes: None, source_app: support::FORMS_PLAY_APP_ID.into(), label: "Forms".into() })
    }

    fn cut_operations(doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>, interaction: &InteractionView<'_>) -> Vec<FormMutation> {
        clipboard::cut_events(&doc.snapshot.definition.steps, &interaction.selection(FORMS_INTERACTION_FIELDS).ids)
    }

    fn paste_placement(doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>, interaction: &InteractionView<'_>, placement: semio_framework::kernel::PastePlacement) -> Result<semio_framework::kernel::PastePlacement, semio_framework::kernel::ClipboardError> {
        Ok(semio_framework::kernel::PastePlacement { position: clipboard::anchor(&doc.snapshot.definition.steps, &interaction.selection(FORMS_INTERACTION_FIELDS).ids), ..placement })
    }

    fn paste_operations(doc: &ArtifactView<'_, FormsSnapshot>, fragment: &semio_framework::kernel::ClipboardFragment, placement: &semio_framework::kernel::PastePlacement) -> Result<Vec<FormMutation>, semio_framework::kernel::ClipboardError> {
        if fragment.schema != clipboard::CLIPBOARD_SCHEMA { return Err(semio_framework::kernel::ClipboardError::ParseFailed(fragment.schema.clone())); }
        clipboard::paste_events(&doc.snapshot.definition.steps, placement.position, &fragment.dsl_text).map_err(semio_framework::kernel::ClipboardError::ParseFailed)
    }

    fn io() -> Option<semio_plugin::AppIo> {
        Some(forms_io())
    }

    /// 🏷️ The manifest action id each command was declared under — supplied wholesale by
    /// declaration (host-pushed, not user-facing actions).
    fn command_id(command: &FormsCommand) -> &'static str {
        command.command_id()
    }

    /// 📨️ An answer command carries a whole file or long text, so its wire bound exceeds the runtime default.
    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<FormsCommand>> {
        static PROVIDER: semio_plugin::OriginalActionCommandBridge<FormsCommand> = semio_plugin::OriginalActionCommandBridge(
            <FormsPlayApp as ArtifactEditor>::command_from_action,
            |command| match command {
                FormsCommand::SetTryValue(_) | FormsCommand::SetTryValues(_) => crate::answering::ANSWER_WIRE_BYTES,
                _ => semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM,
            },
        );
        Some(&PROVIDER)
    }

    /// 🎯️ Host-action bridge into the closed `FormsCommand` enum (ticket
    /// 26/09/16/FORMS-PLUGIN-END-TO-END). The React/wgpu shells still speak `{action, args}` with
    /// camelCase argument keys; every `🎮️commands/*` payload derives `FromValue` over its own
    /// snake_case field names, so this boundary folds the keys and decodes — the default trait impl
    /// refuses every app action outright, which left `setActiveExample`/`addStep`/… dead in the shell.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        args_bridge::command_from_action(action, args)
    }

    fn handle(
        command: &FormsCommand,
        doc: &ArtifactView<'_, FormsSnapshot>,
        cfg: &ConfigView<'_, FormsConfig>,
        _interaction: &InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<FormMutation, FormsConfigMutation, Self::DraftMutation>, Fault> {
        match (command, view_state) {
            (FormsCommand::NextStep(_), _)
            | (FormsCommand::PreviousStep(_), _)
            | (FormsCommand::SetTryValue(_), _)
            | (FormsCommand::SetTryValues(_), _)
            | (FormsCommand::SetTryValueStep(_), _)
            | (FormsCommand::ResetTry(_), _) => Err(Fault::from("forms-try-window-retained-context-required")),
            _ => command.dispatch(doc, cfg),
        }
    }

    /// 🕹️ `fields` domain: `HierarchyProvider::Topology` from the document's own step/question nesting —
    /// see `forms_fields_topology`'s doc comment.
    fn interaction_topology(doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<InteractionTopology, semio_framework_value::ValueError> {
 Ok((||{
        let mut domains = std::collections::BTreeMap::new();
        domains.insert(FORMS_INTERACTION_FIELDS.to_string(), forms_fields_topology(doc.snapshot));
        InteractionTopology { domains }
    
})())
}

    //#region 🔖️Media
    /// 🎞️ WORKFLOWS-END-TO-END-TYPED-PORTS port recipe: `document:out` replicates the trait default
    /// exactly (overriding `export_media` for `dictionary:out` forfeits the default's dispatch);
    /// `dictionary:out` re-exports the form's currently-configured default field values as a
    /// typed `form.dictionary` intrinsic object keyed by question id — no `cfg` parameter reaches this method, so
    /// this is the form's authored defaults, not a live in-progress Try-wizard session (which lives
    /// in the exact Try window config and transient owners).
    fn export_media(port: &str, doc: &ArtifactView<'_, FormsSnapshot>) -> Result<semio_plugin::Media, MediaError> {
        match port {
            "artifact:out" => {
                let bytes = pack::snapshot::ArtifactPack::encode_pack(doc.snapshot);
                Ok(semio_plugin::Media {
                    media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value },
                    payload: MediaPayload::Structured { schema: FORMS_DOCUMENT_SCHEMA.into(), json: store::pack_rt::pack_value_to_base64(&bytes) },
                })
            }
            "dictionary:out" => {
                let dictionary=crate::schema::configured_dictionary(doc.snapshot).map_err(|error|MediaError::Payload(port.to_string(),error.into_message()))?;
                Ok(semio_plugin::Media { media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value }, payload: MediaPayload::Intrinsic { schema: "form.dictionary".into(), value:dictionary.into_intrinsic() } })
            }
            _ => Err(MediaError::NotImplemented),
        }
    }
    //#endregion 🔖️Media

    fn render(body_key: &str, doc: &ArtifactView<'_, FormsSnapshot>, cfg: &ConfigView<'_, FormsConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let spec = doc.snapshot;
        let config = cfg.snapshot;
        let labels = forms_play_labels(view_state);
        let node = match body_key {
            FORMS_PLAY_BODY_BLUEPRINT => builder::render(spec, config, view_state, &[], &Default::default()),
            responses::results::BODY => responses::results::render(spec, None, &Default::default(), labels, view_state),
            FORMS_PLAY_BODY_TRY => try_window::render(spec, config, &try_window::config::current(cfg), &try_window::transient::FormsTryWindowTransient::default(), labels, view_state),
            FORMS_PLAY_BODY_ARTIFACT => document_panel::render(spec, config, labels, &semio_plugin::TreeWindows::for_body(view_state, FORMS_PLAY_BODY_ARTIFACT)),
            FORMS_PLAY_BODY_CATALOGUE => catalogue_panel::render(spec, config, view_state, &semio_plugin::TreeWindows::for_body(view_state, FORMS_PLAY_BODY_CATALOGUE)),
            FORMS_PLAY_BODY_INSPECTION => inspection_panel::render(spec, config, &[], view_state, &semio_plugin::TreeWindows::for_body(view_state, FORMS_PLAY_BODY_INSPECTION)),
            _ => return semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }?;
        Ok(semio_plugin::built_to_component_tree(node))
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, FormsSnapshot>,
        cfg: &ConfigView<'_, FormsConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, semio_plugin::NoTransient>,
        interaction: &InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        let spec = doc.snapshot;
        let config = cfg.snapshot;
        let labels = forms_play_labels(view_state);
        let node = match body_key {
            FORMS_PLAY_BODY_BLUEPRINT => builder::render_with_peers(spec, config, view_state, &interaction.selection(FORMS_INTERACTION_FIELDS).ids, &builder::transient::current(transient), interaction.peers),
            responses::results::BODY => responses::results::render(spec, doc.committed_render_operation().as_ref().map(|operation| &operation.canonical_base_revision), &responses::results::transient::current(transient), labels, view_state),
            FORMS_PLAY_BODY_TRY => try_window::render(spec, config, &try_window::config::current(cfg), &try_window::transient::current(transient), labels, view_state),
            FORMS_PLAY_BODY_ARTIFACT => document_panel::render(spec, config, labels, &semio_plugin::TreeWindows::for_body(view_state, FORMS_PLAY_BODY_ARTIFACT)),
            FORMS_PLAY_BODY_CATALOGUE => catalogue_panel::render(spec, config, view_state, &semio_plugin::TreeWindows::for_body(view_state, FORMS_PLAY_BODY_CATALOGUE)),
            FORMS_PLAY_BODY_INSPECTION => inspection_panel::render(spec, config, &interaction.selection(FORMS_INTERACTION_FIELDS).ids, view_state, &semio_plugin::TreeWindows::for_body(view_state, FORMS_PLAY_BODY_INSPECTION)),
            _ => return semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }?;
        Ok(semio_plugin::built_to_component_tree(node))

        })();
        rendered.map(Some).map_err(Into::into)
        }
}
//#endregion 🔖️FormsPlayApp
