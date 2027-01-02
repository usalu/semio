//! 🖊️ Editor app: the app wrapper that turns an `ArtifactEditor` into an `ArtifactApp`. See [`super`].

use super::*;
use semio_framework_2d_compute::EngineHandles;

/// ✏️ Binds the authored editor and its original derived surface identity.
pub struct EditorApp<E:ArtifactEditor>{pub(super) id:String,_editor:std::marker::PhantomData<E>}

impl<E:ArtifactEditor> Default for EditorApp<E>{
    fn default()->Self{Self{id:surface_app_id(&E::DIALECT.into(),E::ROLE),_editor:std::marker::PhantomData}}
}

impl<E:ArtifactEditor> EditorApp<E>{
    /// 🌱️ Moves the admitted surface identity into this controller.
    pub(super) fn from_admitted_identity(id:String)->Self{Self{id,_editor:std::marker::PhantomData}}
    /// 🪪️ Borrows the actual derived surface identity used by the owning stores.
    pub async fn surface_id(&self)->&str{&self.id}
}

impl<E: ArtifactEditor> ArtifactApp for EditorApp<E> {
    fn snapshot_byte_references(snapshot: &Self::Snapshot, output: &mut [protocol::ByteReference], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> { E::snapshot_byte_references(snapshot, output, admit) }
    fn mutation_byte_references(mutation: &Self::Mutation, output: &mut [protocol::ByteReference], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> { E::mutation_byte_references(mutation, output, admit) }
    fn original_picker_replacement_id<'a>(tool: &str, mutation: &'a Self::Mutation) -> Option<&'a str> { E::original_picker_replacement_id(tool, mutation) }
    fn original_picker_replacement_present(snapshot: &Self::Snapshot, id: &str) -> bool { E::original_picker_replacement_present(snapshot, id) }
    fn document_query(snapshot: &Self::Snapshot, revision: u64, capability: &str, payload: &[u8], output: &mut [u8], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> { E::document_query(snapshot, revision, capability, payload, output, admit) }
    fn owned_mutation_batch_birth_bytes() -> Option<usize> { E::owned_mutation_batch_birth_bytes() }

    /// 🔍️ Selects the editor's funded parent replay probe when its mutation supports immutable projection.
    fn parent_replay_probe_factory() -> Option<store::ParentReplayProbeFactory<Self::Snapshot, Self::Mutation>> {
        E::parent_replay_probe_factory()
    }
    fn completion_retirement_demand(value:&ArtifactToolCompletionValue<Self>)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{E::completion_retirement_demand(value)}
    fn admit_completion_retirement(value:&mut Option<ArtifactToolCompletionValue<Self>>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<Option<(Box<dyn semio_framework_value::ErasedSnapshotRetirement>,RetainedCloneProgress)>>{E::admit_completion_retirement(value,effect)}

    fn admit_owned_mutation_batch(values: &mut Option<Vec<Self::Mutation>>, grant: RetainedCloneGrant) -> Result<Option<(store::MemberStoreOwnedBatch, RetainedCloneProgress)>, ValueError> { E::admit_owned_mutation_batch(values, grant) }

    const DIALECT: Dialect = E::DIALECT;
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        E::child_restore_projection(snapshot)
    }
    fn child_restore_projection_paid_demand() -> Option<semio_framework_value::RetirementDemand> { E::child_restore_projection_paid_demand() }
    fn child_restore_row_scoped<'a>(snapshot: &'a Self::Snapshot, index: usize, frame: &mut semio_framework_composition_admission::ChildRestoreProjection<'a>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<Option<(&'static str, semio_framework_schema_composition::ChildRefFields<'a>)>>, semio_framework_value::ValueError> {
        E::child_restore_row_scoped(snapshot, index, frame, effect, progress)
    }
    fn child_restore_row_paged<'a>(snapshot: &'a Self::Snapshot, index: usize, frame: &mut semio_framework_composition_admission::PagedChildRestoreProjection<'a>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<Option<(&'static str, semio_framework_schema_composition::ChildRefFields<'a>)>>, semio_framework_value::ValueError> {
        E::child_restore_row_paged(snapshot, index, frame, effect, progress)
    }
    fn owned_child_projection_paid_demand() -> Option<semio_framework_value::RetirementDemand> { E::owned_child_projection_paid_demand() }
    fn child_restore_row_owned_paged<'a>(snapshot: &'a Self::Snapshot, index: usize, frame: &mut semio_framework_composition_admission::OwnedPagedChildRestoreProjection, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<Option<(&'static str, semio_framework_schema_composition::ChildRefFields<'a>)>>, semio_framework_value::ValueError> {
        E::child_restore_row_owned_paged(snapshot, index, frame, effect, progress)
    }
    fn child_restore_projection_paid<'a>(snapshot: &'a Self::Snapshot, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<semio_framework_composition_admission::ChildRestoreProjection<'a>>, semio_framework_value::ValueError> {
        E::child_restore_projection_paid(snapshot, effect, progress)
    }
    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>, ValueError> {
        E::genesis_child_pack(snapshot, slot, child_id)
    }
    const APP_ID: &'static str = "surface";
    const ROLE: AppRole = E::ROLE;
    const DOCUMENT_SCHEMA: &'static str = E::DOCUMENT_SCHEMA;

    /// 📱️ Overrides the `APP_ID` placeholder default — every ownership check must see the real
    /// derived surface id (`self.id`, see struct doc), matching what `ShellHost` addresses.
    async fn instance_id(&self) -> &str {
        self.surface_id().await
    }
    fn bounded_first_step_tool_proofs() -> Vec<ArtifactBoundedFirstStepProof> {
        E::bounded_first_step_tool_proofs()
    }
    fn mounted_job_maintenance_phase(instance_id: u32) -> Option<MountedOwnerPhaseV1> { E::mounted_job_maintenance_phase(instance_id) }
    fn take_mounted_pending_effects_retry(instance_id: u32) -> bool { E::take_mounted_pending_effects_retry(instance_id) }
    fn mounted_ui_refresh_pending(instance_id: u32) -> bool { E::mounted_ui_refresh_pending(instance_id) }
    fn take_mounted_ui_refresh(instance_id: u32) -> bool { E::take_mounted_ui_refresh(instance_id) }
    fn mounted_ui_refresh_panel(owner: &ArtifactInstanceOperationOwnerHandle, instance_id: u32) -> Option<&'static str> {
        E::mounted_ui_refresh_panel(owner, instance_id)
    }
    fn take_mounted_ui_refresh_panel(owner: &ArtifactInstanceOperationOwnerHandle, instance_id: u32, panel: &'static str) -> bool {
        E::take_mounted_ui_refresh_panel(owner, instance_id, panel)
    }
    fn mounted_artifact_commit_enabled() -> bool { E::mounted_artifact_commit_enabled() }
    fn mounted_child_receipt_enabled() -> bool { E::mounted_child_receipt_enabled() }
    fn mounted_child_receipt(owner: &ArtifactInstanceOperationOwnerHandle, receipt: &semio_plugin_decl_app::MountedChildPublishedReceipt, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> { E::mounted_child_receipt(owner, receipt, cx) }
    fn mounted_artifact_commit(owner: &ArtifactInstanceOperationOwnerHandle, instance_id: u32, operation: u64, generation: u64, revision: &[u8; 32], incarnation: Option<u64>, stale: bool, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        E::mounted_artifact_commit(owner, instance_id, operation, generation, revision, incarnation, stale, cx)
    }
    fn mounted_job_preparation_retry_demand(operation: AppRenderOperationContext, snapshot: &Self::Snapshot) -> Option<semio_framework_value::RetirementDemand> { E::mounted_job_preparation_retry_demand(operation, snapshot) }
    fn mounted_deferred_retirement_pending(instance_id: u32) -> bool { E::mounted_deferred_retirement_pending(instance_id) }
    fn mounted_job_maintenance_demands(instance_id: u32, body: usize) -> Result<RetirementDemand, ValueError> { E::mounted_job_maintenance_demands(instance_id, body) }
    fn mounted_job_close_demands(instance_id: u32, body: usize) -> Result<RetirementDemand, ValueError> { E::mounted_job_close_demands(instance_id, body) }
    fn mounted_job_maintenance_step(instance_id: u32,cx:&mut semio_framework_job::StepContext<'_>,grant: RetainedCloneGrant) -> Result<PluginLifecycleStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        E::mounted_job_maintenance_step(instance_id,cx,grant)
    }
    fn mounted_job_close_step(instance_id: u32,cx:&mut semio_framework_job::StepContext<'_>,grant: RetainedCloneGrant) -> Result<PluginLifecycleStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        E::mounted_job_close_step(instance_id,cx,grant)
    }
    fn mounted_jobs_terminal_is_empty(instance_id: u32) -> bool {
        E::mounted_jobs_terminal_is_empty(instance_id)
    }
    fn mounted_job_prepare_snapshot_read(operation: AppRenderOperationContext, snapshot: &Self::Snapshot, windows: &WindowConfigOwnerRegistry, window_transients: &WindowTransientOwnerRegistry, view: Option<&ViewModel>, grant: RetainedCloneGrant) -> crate::MountedSnapshotReadPreparation {
        E::mounted_job_prepare_snapshot_read(operation, snapshot, windows, window_transients, view, grant)
    }
    fn mounted_job_prepare_snapshot_read_with_owner(owner: &ArtifactInstanceOperationOwnerHandle, operation: AppRenderOperationContext, snapshot: &Self::Snapshot, windows: &WindowConfigOwnerRegistry, window_transients: &WindowTransientOwnerRegistry, view: Option<&ViewModel>, incarnation: u64, grant: RetainedCloneGrant, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        E::mounted_job_prepare_snapshot_read_with_owner(owner, operation, snapshot, windows, window_transients, view, incarnation, grant, cx)
    }
    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, Self>) -> Result<(), Fault> {
        E::register_tool_job_factories(registry)
    }
    fn bounded_one_shot_reduce(input: &semio_plugin_decl_app::tool_contract::ArtifactBoundedOneShotInputs<'_, Self>) -> ArtifactMutationOutcome<Self::Mutation, Self::ConfigMutation, Self::DraftMutation> {
        E::bounded_one_shot_reduce(input)
    }
    fn command_reads_child_content(verb: &str) -> bool { E::command_reads_child_content(verb) }
    fn command_live_parent_requirement(verb: &str) -> semio_plugin_decl_app::LiveParentRequirement { E::command_live_parent_requirement(verb) }
    fn tool_run_child_input_key(tool_id: &str, snapshot: &Self::Snapshot) -> Option<[u8; 32]> { E::tool_run_child_input_key(tool_id, snapshot) }
    fn tool_run_blocker(tool_id: &str, snapshot: &Self::Snapshot) -> Option<semio_ui_locale::LocalizedLabel> {
        E::tool_run_blocker(tool_id, snapshot)
    }
    fn build_tool_run_job(request: ToolRunJobRequest<'_, Self>) -> Result<Option<ToolRunJob>, Fault> {
        E::build_tool_run_job(request)
    }
    fn build_retargetable_tool_run_job(request: ToolRunJobRequest<'_, Self>) -> Result<Option<Box<dyn ToolRunRetargetableJob<Self::Config, Self::Snapshot, Self::Mutation>>>, Fault> {
        E::build_retargetable_tool_run_job(request)
    }
    fn register_window_transient_owners(registry: &mut WindowTransientOwnerRegistry) -> Result<(), Fault> {
        E::register_window_transient_owners(registry)
    }
    fn register_window_config_owners(registry: &mut WindowConfigOwnerRegistry) -> Result<(), Fault> {
        E::register_window_config_owners(registry)
    }
    fn retained_window_config_target<'a>(verb: &str, view: Option<&'a ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        E::retained_window_config_target(verb, view)
    }
    fn retained_typed_window_config_target<'a>(verb: &str, command: &'a Self::Command, view: Option<&'a ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        E::retained_typed_window_config_target(verb, command, view)
    }
    fn command_admitted(command: &Self::Command, instance: u32, window: Option<&str>, operation: Option<u64>) -> bool {
        E::command_admitted(command, instance, window, operation)
    }
    fn retained_window_transient_target<'a>(command: &'a Self::Command, view: Option<&'a ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        E::retained_window_transient_target(command, view)
    }
    fn interaction_scope(verb: InteractionVerb, domains: &[&str]) -> Option<UiDirtyScope> {
        E::interaction_scope(verb, domains)
    }
    fn operation_progress_scope() -> UiDirtyScope {
        E::operation_progress_scope()
    }
    fn operation_progress_total(tool_id: &str) -> Option<u64> {
        E::operation_progress_total(tool_id)
    }
    fn config_follows_document_edit(verb: &str) -> bool {
        E::config_follows_document_edit(verb)
    }
    fn config_following_edit<'a>(snapshot: &Self::Snapshot, mutations: &mut dyn Iterator<Item = &'a Self::Mutation>, config: &Self::Config, document_id: &str) -> Vec<Self::ConfigMutation> {
        E::config_following_edit(snapshot, mutations, config, document_id)
    }
    fn command_ignores_document(verb: &str) -> bool {
        E::command_ignores_document(verb)
    }
    fn host_event_demands(event:&HostEvent)->Option<semio_framework_value::RetirementDemand>{E::host_event_demands(event)}
    fn host_event(event: &HostEvent) -> Option<Self::Command> {
        E::host_event(event)
    }
    fn build_instance_operation_owner() -> Box<dyn ArtifactInstanceOperationOwner> {
        E::build_instance_operation_owner()
    }
    fn build_tool_job(request:&mut Option<ArtifactOwnedToolJobRequest<Self>>,output:&mut Option<semio_framework::ErasedToolJob>,construction:&mut semio_framework_job::OriginalConstructionAdmission,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        E::build_tool_job(request,output,construction,cx)
    }
    fn build_reserved_tool_job(request:&mut Option<ArtifactReservedToolJobRequest<Self>>,body:&mut Option<Box<dyn semio_plugin_decl_app::tool_contract::ArtifactReservedJob+Send>>,construction:&mut semio_framework_job::OriginalConstructionAdmission,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if request.as_ref().is_some_and(|request| matches!(request.input.as_ref(), Some(ArtifactReservedToolInput::NaturalPaged { .. }))) {
            use semio_plugin_decl_app::tool_contract::admits_paged_natural_request;
            let original = request.as_ref().expect("paged request was observed");
            if (E::PAGED_NATURAL_SOURCE_MAXIMUM_BYTES == 0 && E::FILE_ACTIONS.is_empty()) || !admits_paged_natural_request(
                &original.tool_id, &original.payload_schema_id, original.contract, original.raw_wire.len(),
            ) {
                return Err(semio_framework_value::ValueError::invariant("paged natural input requires its exact reserved factory contract").into());
            }
            return semio_plugin_decl_app::tool_contract::admit_reserved_work::<Self, crate::natural_file_import::NaturalFileImportWork<E>>(
                request, body, construction, cx,
            );
        }
        if request.as_ref().is_some_and(|request| request.tool_id == semio_plugin_decl_app::tool_contract::NATURAL_SOURCE_TOOL_ID) {
            return Err(semio_framework_value::ValueError::invariant("paged natural factory requires its original source").into());
        }
        E::build_reserved_tool_job(request,body,construction,cx)
    }
    fn build_original_picker_job(
        request: &mut Option<ArtifactReservedToolJobRequest<Self>>,
        body: &mut Option<Box<dyn semio_plugin_decl_app::tool_contract::ArtifactReservedJob+Send>>,
        construction: &mut semio_framework_job::OriginalConstructionAdmission,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        E::build_original_picker_job(request, body, construction, cx)
    }
    fn media_export_link<'a>(port: &str, variant: u32, window: &'a semio_plugin_decl_app::media_contract::WindowConfigBorrow<'_>) -> Result<Option<&'a str>, semio_framework_value::ValueError> { E::media_export_link(port, variant, window) }
    fn build_media_export_job(request:&mut Option<ArtifactMediaExportJobRequest<Self>>,body:&mut Option<Box<dyn semio_plugin_decl_app::tool_contract::ArtifactReservedJob+Send>>,construction:&mut semio_plugin_decl_app::media_contract::MediaConstruction,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        E::build_media_export_job(request,body,construction,cx)
    }

    fn build_envelope_decode_owner_bundle() -> Option<store::os_store::owned_schema_decode::ArtifactEnvelopeDecodeOwnerBundle<Self::Snapshot, Self::Mutation>> {
        E::build_envelope_decode_owner_bundle()
    }
    fn document_store_owners_source_demands()->Result<RetirementDemand,ValueError>{E::document_store_owners_source_demands()}
    fn build_document_store_owners(grant: RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        E::build_document_store_owners(grant)
    }
    fn config_store_owners_source_demands()->Result<RetirementDemand,ValueError>{E::config_store_owners_source_demands()}
    fn build_config_store_owners(grant: RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Config, Self::ConfigMutation>, RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Config, Self::ConfigMutation>>> {
        E::build_config_store_owners(grant)
    }
    fn draft_store_owners_source_demands()->Result<RetirementDemand,ValueError>{E::draft_store_owners_source_demands()}
    fn build_draft_store_owners(grant: RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Draft, Self::DraftMutation>, RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Draft, Self::DraftMutation>>> {
        E::build_draft_store_owners(grant)
    }
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        E::build_artifact_store_one_item_preparation_factory()
    }
    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        E::build_config_store_one_item_preparation_factory()
    }
    fn build_draft_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Draft, Self::DraftMutation>>> {
        E::build_draft_store_one_item_preparation_factory()
    }
    fn build_presence_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Presence, Self::PresenceMutation>>> {
        E::build_presence_store_one_item_preparation_factory()
    }
    fn build_transient_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Transient, Self::TransientMutation>>> {
        E::build_transient_store_one_item_preparation_factory()
    }
    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        E::build_presence_local_root_retirement_factory()
    }
    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        E::build_presence_peer_retirement_factory()
    }
    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        E::build_transient_local_root_retirement_factory()
    }
    fn build_document_store_initialization_job(
        envelope: ArtifactEnvelope<Self::Snapshot, Self::Mutation>,
        operation: semio_framework_job::OperationId,
        generation: semio_framework_job::Generation,
        actor: ActorId,
    ) -> ArtifactInitializationAdmission<Self::Snapshot, Self::Mutation> {
        E::build_document_store_initialization_job(envelope, operation, generation, actor)
    }
    fn validate_document_store_publication(token: &DocumentStorePublicationToken, live: DocumentStoreLivePublication) -> Result<(), Fault> {
        E::validate_document_store_publication(token, live)
    }
    fn build_document_store_disposer() -> ArtifactDisposal<ArtifactStore<Self::Snapshot, Self::Mutation>> {
        E::build_document_store_disposer()
    }
    fn build_config_store_disposer() -> ArtifactDisposal<ConfigStore<Self::Config, Self::ConfigMutation>> {
        E::build_config_store_disposer()
    }
    fn build_draft_store_disposer() -> ArtifactDisposal<store::DraftStore<Self::Draft, Self::DraftMutation>> {
        E::build_draft_store_disposer()
    }
    fn build_presence_store_disposer() -> ArtifactDisposal<store::PresenceStore<Self::Presence, Self::PresenceMutation>> {
        E::build_presence_store_disposer()
    }
    fn build_transient_store_disposer() -> ArtifactDisposal<store::TransientStore<Self::Transient, Self::TransientMutation>> {
        E::build_transient_store_disposer()
    }
    type Snapshot = E::Snapshot;
    type Mutation = E::Mutation;
    type Config = E::Config;
    type ConfigMutation = E::ConfigMutation;
    type Draft = E::Draft;
    type DraftMutation = E::DraftMutation;
    type Presence = E::Presence;
    type PresenceMutation = E::PresenceMutation;
    type Transient = E::Transient;
    type TransientMutation = E::TransientMutation;
    type Command = E::Command;

    async fn ephemeral(command: &Self::Command, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, presence: &PresenceView<'_, Self::Presence>, transient: &TransientView<'_, Self::Transient>) -> EphemeralEmit<Self> {
        let (presence_mutations, transient_mutations) = E::ephemeral(command, doc, cfg, presence, transient);
        EphemeralEmit { presence: presence_mutations, transient: transient_mutations, window_transient: Vec::new() }
    }
    async fn config_schema() -> &'static str {
        E::config_schema()
    }
    fn catalogue_example_document(example_id: &str) -> Option<Result<String, Fault>> {
        let mut examples = E::examples();
        if examples.is_empty() {
            examples = subset_examples(&E::DIALECT);
        }
        if examples.is_empty() {
            return None;
        }
        if example_id.is_empty() {
            let print = <E::Snapshot as store::os_store::serialization::ArtifactStoreSnapshot>::reference_snapshot_codec()?.print_dsl?;
            let birth = E::empty_example_birth()?;
            return Some(birth().map(|snapshot| print(&snapshot)));
        }
        Some(catalogue_example_by_id(examples, example_id))
    }
    fn reference_birth()->Option<semio_plugin_decl_app::ReferenceArtifactAppBirth<Self::Snapshot>>{E::reference_birth()}
    async fn initial_config() -> Self::Config {
        E::initial_config()
    }
    fn original_host_configuration(action:&str)->Option<&'static semio_plugin_decl_emission::OriginalHostConfigurationDeclaration<Self::ConfigMutation>>{E::original_host_configuration(action)}
    fn original_typing_fold() -> semio_plugin_decl_app::tool_contract::OriginalTypingFoldPolicy<Self::Mutation> {
        E::original_typing_fold()
    }
    fn entity_label(snapshot: &Self::Snapshot, kinds: &[String], id: &str) -> Option<LocalizedLabel> {
        E::entity_label(snapshot, kinds, id)
    }
    fn selection_reference_id(snapshot: &Self::Snapshot, kinds: &[String], row: &str, path: &str, draft: &semio_framework_value::DslValue) -> Option<(String, Option<(String, String)>)> {
        E::selection_reference_id(snapshot, kinds, row, path, draft)
    }
    fn tool_intent_kinds(tool: &str) -> &'static [&'static str] {
        E::tool_intent_kinds(tool)
    }
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        E::fault_notices()
    }
    async fn initial_draft() -> Self::Draft {
        E::initial_draft()
    }
    async fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        interaction: &InteractionView<'_>,
        view_state: Option<&ViewModel>,
        draft: &DraftView<'_, Self::Draft>,
        engines: &EngineHandles,
    ) -> ArtifactMutationOutcome<Self::Mutation, Self::ConfigMutation, Self::DraftMutation> {
        E::handle(command, doc, cfg, interaction, view_state, draft, engines)
    }
    async fn command_id(command: &Self::Command) -> &'static str {
        E::command_id(command)
    }
    fn original_action_command_producer()->Option<&'static dyn semio_plugin_decl_app::tool_contract::ArtifactOriginalCommandProducerFactory<Self::Command>>{E::original_action_command_producer().or_else(semio_plugin_decl_app::tool_contract::declared_action_command_bridge::<Self>)}
    async fn command_from_action(action: &str, args: &mut Option<DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        E::command_from_action(action, args, original_fault)
    }
    async fn agent_target_revision(action: &str, args: &DslValue, doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Option<String>, Fault> {
        E::agent_target_revision(action, args, doc)
    }

    async fn config_spec() -> ConfigSpec {
        E::config_spec()
    }
    fn import_maximum_bytes(action: &str) -> usize {
        E::import_maximum_bytes(action)
    }
    async fn clipboard_media_type() -> Option<MediaType> {
        E::clipboard_media_type()
    }
    async fn clipboard_accepts() -> Vec<MediaType> {
        E::clipboard_accepts()
    }
    async fn copy_fragment(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, interaction: &InteractionView<'_>) -> Result<ClipboardFragment, ClipboardError> {
        E::copy_fragment(doc, cfg, interaction)
    }
    async fn cut_operations(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, interaction: &InteractionView<'_>) -> Vec<Self::Mutation> {
        E::cut_operations(doc, cfg, interaction)
    }
    async fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>) -> Result<protocol::InteractionTopology, ValueError> {
        E::interaction_topology(doc, cfg)
    }
    fn interaction_select_all(doc: &ArtifactView<'_, Self::Snapshot>, view: Option<&semio_framework::ViewModel>, domain_id: &str, selected: &[String]) -> Option<Vec<String>> {
        E::interaction_select_all(doc, view, domain_id, selected)
    }
    fn interaction_select_all_with_config(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view: Option<&semio_framework::ViewModel>, domain_id: &str, selected: &[String]) -> Option<Vec<String>> {
        E::interaction_select_all_with_config(doc, cfg, view, domain_id, selected)
    }
    fn interaction_closed_groups(doc: &ArtifactView<'_, Self::Snapshot>, domain_id: &str) -> std::collections::BTreeMap<String, String> {
        E::interaction_closed_groups(doc, domain_id)
    }
    fn interaction_live_ids(doc: &ArtifactView<'_, Self::Snapshot>, domain_id: &str, ids: &[String]) -> Option<Vec<String>> {
        E::interaction_live_ids(doc, domain_id, ids)
    }
    /// 🗺️ Supplies topology directly from the current snapshot when the app has one.
    fn snapshot_interaction_topology() -> Option<fn(&Self::Snapshot) -> Result<protocol::InteractionTopology, ValueError>> {
        E::snapshot_interaction_topology()
    }
    fn document_open_selection() -> Option<fn(&Self::Snapshot) -> Option<semio_plugin_decl_emission::InteractionWrite>> {
        E::document_open_selection()
    }
    fn clipboard_emit(verb: &str, args: Option<&semio_framework_value::DslValue>, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, interaction: &protocol::InteractionState, locale: Option<semio_ui_locale::Locale>) -> Result<semio_plugin_decl_emission::Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, Fault> {
        crate::clipboard_work::editor_clipboard_emit::<E>(verb, args, doc, cfg, interaction, locale)
    }
    async fn paste_operations(doc: &ArtifactView<'_, Self::Snapshot>, fragment: &ClipboardFragment, placement: &PastePlacement) -> Result<Vec<Self::Mutation>, ClipboardError> {
        E::paste_operations(doc, fragment, placement)
    }
    async fn pending_effects(owner: &ArtifactInstanceOperationOwnerHandle, doc: &crate::ArtifactPendingView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view: Option<&ViewModel>) -> Vec<Effect> {
        E::pending_effects(owner, doc, cfg, view)
    }
    fn peer_overlay_fingerprint(peers: &PresencePeersView<'_, Self::Presence>) -> u64 {
        E::peer_overlay_fingerprint(peers)
    }

    fn linked_render_window<'a>(body_key: &str, view_state: &'a ViewModel) -> Option<&'a str> {
        E::linked_render_window(body_key, view_state)
    }

    fn render_window_transient_target<'a>(body_key: &str, view_state: &'a ViewModel) -> Option<(&'a str, &'static str)> {
        E::render_window_transient_target(body_key, view_state)
    }

    async fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel) -> UiAssemblyResult<ComponentTree> {
        E::render(body_key, doc, cfg, view_state)
    }
    async fn render_with_instance_operation_owner(
        owner: &ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &ViewModel,
    ) -> UiAssemblyResult<ComponentTree> {
        E::render_with_instance_operation_owner(owner, body_key, doc, cfg, view_state)
    }
    type RenderWork = E::RenderWork;
    fn uses_render_work(body_key: &str) -> bool { E::uses_render_work(body_key) }
    fn allows_direct_render_override(body_key: &str) -> bool { E::allows_direct_render_override(body_key) }
    fn receive_render_work_request(work:&mut Self::RenderWork,request:&mut Option<semio_framework::action_staging::StagedFormRequest>,view:&ViewModel,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<()>,semio_framework_job::OriginalTurnFailure>{E::receive_render_work_request(work,request,view,cx)}
    fn begin_render_work(body_key: &str, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Self::RenderWork>, semio_framework_job::OriginalTurnFailure> { E::begin_render_work(body_key, cx) }
    fn render_work_demand(work:&Self::RenderWork,maximum_body_bytes:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{E::render_work_demand(work,maximum_body_bytes)}
    fn render_work_turn_demand(
        work: &Self::RenderWork, maximum_body_bytes: usize,
    ) -> Result<Option<(semio_framework_job::OriginalConstructionDemand, u64)>, semio_framework_value::ValueError> {
        E::render_work_turn_demand(work, maximum_body_bytes)
    }
    async fn render_with_work_context(
        work: &mut Self::RenderWork,
        owner: &ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        source: &std::sync::Arc<Self::Snapshot>,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &ViewModel,
        transient: &TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> semio_plugin_ownership::sdk_fault::OriginalRenderResult<ComponentTree> { E::render_with_work_context(work, owner, body_key, source, doc, cfg, view_state, transient, interaction, cx) }
    async fn render_with_peers(
        owner: &ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &ViewModel,
        transient: &TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        peers: &PresencePeersView<'_, Self::Presence>,
        cx:&mut semio_framework_job::StepContext<'_>,
    ) -> semio_plugin_ownership::sdk_fault::OriginalRenderResult<ComponentTree> {
        E::render_with_peers(owner, body_key, doc, cfg, view_state, transient, interaction, peers, cx)
    }
    async fn render_with_request_context(
        owner: &ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &ViewModel,
        transient: &TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        cx:&mut semio_framework_job::StepContext<'_>,
    ) -> semio_plugin_ownership::sdk_fault::OriginalRenderResult<ComponentTree> {
        E::render_with_request_context(owner, body_key, doc, cfg, view_state, transient, interaction,cx)
    }
    async fn window_engagements(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel) -> HashMap<String, WindowEngagement> {
        E::window_engagements(doc, cfg, view_state)
    }
    async fn window_engagements_with_request_context(
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &ViewModel,
        transient: &TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
    ) -> HashMap<String, WindowEngagement> {
        E::window_engagements_with_request_context(doc, cfg, view_state, transient, interaction)
    }
    async fn window_measures(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        E::window_measures(doc, cfg, view_state)
    }
    async fn window_measures_with_request_context(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel, transient: &TransientView<'_, Self::Transient>, interaction: &InteractionView<'_>) -> HashMap<String, Vec<WindowMeasure>> {
        E::window_measures_with_request_context(doc, cfg, view_state, transient, interaction)
    }
    async fn tool_measures(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        E::tool_measures(doc, cfg, view_state)
    }
    async fn app_catalogue_json() -> String {
        E::app_catalogue_json()
    }
    async fn context_menu(request: &ContextMenuRequest, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel, registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
        E::context_menu(request, doc, cfg, view_state, registry)
    }
    async fn context_menu_with_request_context(
        request: &ContextMenuRequest,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &ViewModel,
        interaction: &InteractionView<'_>,
        registry: &AppActionRegistry,
    ) -> Vec<ContextMenuItemSpec> {
        E::context_menu_with_request_context(request, doc, cfg, view_state, interaction, registry)
    }
    async fn genesis() -> Vec<Self::Mutation> {
        E::genesis()
    }
    async fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        E::app_schema()
    }
    async fn io() -> Option<AppIo> {
        E::io()
    }
    async fn natural_file_codec() -> Option<NaturalFileCodec> {
        E::natural_file_codec()
    }
    fn natural_file_paged_maximum_bytes() -> u32 { E::PAGED_NATURAL_SOURCE_MAXIMUM_BYTES }
    fn file_actions() -> &'static [semio_plugin_decl_app::FileActionSpec] { E::FILE_ACTIONS }

    async fn encode_natural_file(snapshot: &Self::Snapshot) -> Result<Vec<u8>, MediaError> {
        E::encode_natural_file(snapshot)
    }
    async fn decode_natural_file(bytes: &[u8]) -> Result<Self::Snapshot, MediaError> {
        E::decode_natural_file(bytes)
    }
    fn admit_rebased_publication(snapshot: &Self::Snapshot, mutations: &[Self::Mutation], locale: &str) -> Result<bool, Fault> {
        E::admit_rebased_publication(snapshot, mutations, locale)
    }
    fn original_archive_media_type(port: &str, format_kind: &str) -> Option<semio_framework::MediaType> {
        E::original_archive_media_type(port, format_kind)
    }

    fn begin_original_archive_media(
        target: semio_plugin_decl_app::OriginalMediaArchiveTarget<'_>, media: &Media,
        receiver: &mut Option<Box<dyn semio_plugin_decl_app::OriginalMediaArchiveProducer>>,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        E::begin_original_archive_media(target, media, receiver, cx)
    }

    fn accepts_original_structured_media(port:&str,schema:&str,media_type:&MediaType)->bool{E::accepts_original_structured_media(port,schema,media_type)}
    async fn media_ports() -> Vec<MediaPortSpec> {
        E::media_ports().await
    }
    async fn export_media(port: &str, doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Media, MediaError> {
        E::export_media(port, doc)
    }
    async fn export_media_with_request_context(owner: &ArtifactInstanceOperationOwnerHandle, port: &str, doc: &ArtifactView<'_, Self::Snapshot>, transient: &TransientView<'_, Self::Transient>) -> Result<Media, MediaError> {
        E::export_media_with_request_context(owner, port, doc, transient)
    }
    async fn import_media(port: &str, media: &Media, doc: &ArtifactView<'_, Self::Snapshot>) -> ArtifactMutationOutcome<Self::Mutation, Self::ConfigMutation, Self::DraftMutation, MediaError> {
        E::import_media(port, media, doc)
    }
    async fn media_fingerprint(port: &str, doc: &ArtifactView<'_, Self::Snapshot>) -> Result<MediaFingerprint, MediaError> {
        E::media_fingerprint(port, doc)
    }
}
