//! ✏️ Artifact editor trait: the editable surface contract `ArtifactEditor` with its snapshot, mutation, view and history hooks. See [`super`].

use super::*;
use semio_framework_2d_compute::EngineHandles;

pub trait ArtifactEditor: Default + Send + 'static {
    /// 🗂️ Enumerates byte-file roots of one retained typed snapshot; unsupported owners refuse.
    fn snapshot_byte_references(_snapshot: &Self::Snapshot, _output: &mut [protocol::ByteReference], _admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> { None }
    /// 🗂️ Enumerates byte-file roots retained by one typed history operation; unsupported owners refuse.
    fn mutation_byte_references(_mutation: &Self::Mutation, _output: &mut [protocol::ByteReference], _admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> { None }
    /// 🔎️ Offers an opt-in query against this editor’s committed snapshot.
    fn document_query(_snapshot: &Self::Snapshot, _revision: u64, _capability: &str, _payload: &[u8], _output: &mut [u8], _admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> { None }
    /// 📏️ Quotes the complete physical demand for retirement admission of the original completion.
    fn completion_retirement_demand(value:&ArtifactToolCompletionValue<EditorApp<Self>>)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{semio_plugin_decl_app::completion_retirement::derived_completion_retirement_demand(value)}
    /// 🎟️ Retains the editor completion on every unsupported or unfunded cleanup admission.
    fn admit_completion_retirement(value:&mut Option<ArtifactToolCompletionValue<EditorApp<Self>>>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<Option<(Box<dyn semio_framework_value::ErasedSnapshotRetirement>,RetainedCloneProgress)>>{semio_plugin_decl_app::completion_retirement::derived_admit_completion_retirement(value,effect)}
    /// 📐️ Declares the physical authority frame needed to retain this editor's original mutation batch.
    fn owned_mutation_batch_birth_bytes() -> Option<usize> { None }

    /// 🔍️ Selects the editor's funded parent replay probe when its mutation supports immutable projection.
    fn parent_replay_probe_factory() -> Option<store::ParentReplayProbeFactory<Self::Snapshot, Self::Mutation>> {
        None
    }

    /// 🫱️ Admits the original editor batch only when its first-party retirement authority is funded.
    fn admit_owned_mutation_batch(_values: &mut Option<Vec<Self::Mutation>>, _grant: RetainedCloneGrant) -> Result<Option<(store::MemberStoreOwnedBatch, RetainedCloneProgress)>, ValueError> { Ok(None) }

    /// 🎭️ Always `Editor` in practice — defaulted so implementors never restate it.
    const ROLE: AppRole = AppRole::Editor;
    /// 🧩️ The closed member roster every surface of this editor runs over — the ONE place a bundle
    /// reads it from, so `genesis_member_schema::<Self::Members>` resolves every dialect
    /// `genesis_child_pack` derives no matter which plugin registers the surface. `NoMembers` (the
    /// default) is right for an editor that composes no children; an editor that does state its own.
    type Members: ReferenceSpaceMember + MemberFactory + Send + 'static = NoMembers;
    const DIALECT: Dialect;
    /// 🧬️ Supplies the editor's bounded projection of real parent child fields.
    fn child_restore_projection(_snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        Err(plugin_sdk_fault("editor did not declare a loaded-parent child projection"))
    }
    /// 📏️ Quotes the app-owned structural demand; no producer is available by default.
    fn child_restore_projection_paid_demand() -> Option<semio_framework_value::RetirementDemand> { None }
    /// 🧺️ Selects one row in the caller's scoped frame; undeclared producers refuse.
    fn child_restore_row_scoped<'a>(_snapshot: &'a Self::Snapshot, _index: usize, _frame: &mut semio_framework_composition_admission::ChildRestoreProjection<'a>, _effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<Option<(&'static str, semio_framework_schema_composition::ChildRefFields<'a>)>>, semio_framework_value::ValueError> {
        *progress = semio_framework_value::RetainedCloneProgress::default();
        semio_framework_value::RetainedWorkOutcome { result: Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "app did not declare a scoped child projection")), work: 0 }
    }
    /// 🧺️ Selects one row in the caller's paged frame; undeclared producers refuse.
    fn child_restore_row_paged<'a>(_snapshot: &'a Self::Snapshot, _index: usize, _frame: &mut semio_framework_composition_admission::PagedChildRestoreProjection<'a>, _effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<Option<(&'static str, semio_framework_schema_composition::ChildRefFields<'a>)>>, semio_framework_value::ValueError> {
        *progress = semio_framework_value::RetainedCloneProgress::default();
        semio_framework_value::RetainedWorkOutcome { result: Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "app did not declare a paged child projection")), work: 0 }
    }
    /// 📏️ Quotes the lifetime-free paged selector; undeclared producers refuse.
    fn owned_child_projection_paid_demand() -> Option<semio_framework_value::RetirementDemand> { None }
    /// 🧺️ Selects one typed row without retaining its snapshot borrow in the page owner.
    fn child_restore_row_owned_paged<'a>(_snapshot: &'a Self::Snapshot, _index: usize, _frame: &mut semio_framework_composition_admission::OwnedPagedChildRestoreProjection, _effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<Option<(&'static str, semio_framework_schema_composition::ChildRefFields<'a>)>>, semio_framework_value::ValueError> {
        *progress = semio_framework_value::RetainedCloneProgress::default();
        semio_framework_value::RetainedWorkOutcome { result: Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "app did not declare an owned paged child projection")), work: 0 }
    }
    /// 🎟️ Explicit Original-funded child projection; undeclared producers refuse.
    fn child_restore_projection_paid<'a>(_snapshot: &'a Self::Snapshot, _effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, _progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<semio_framework_composition_admission::ChildRestoreProjection<'a>>, semio_framework_value::ValueError> {
        *_progress = semio_framework_value::RetainedCloneProgress::default();
        semio_framework_value::RetainedWorkOutcome { result: Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "app did not declare an Original child projection")), work: 0 }
    }
    /// 🌱️ The editor's derivable-child genesis — see `ArtifactApp::genesis_child_pack`.
    fn genesis_child_pack(_snapshot: &Self::Snapshot, _slot: &str, _child_id: &str) -> Result<Option<Vec<u8>>, ValueError> {
        Ok((|| None)())
    }
    /// 🌳️ Supplies an original typed producer for locally generated members in a document replacement.
    fn local_member_genesis() -> Option<store::os_store::member_open::LocalMemberGenesisLauncher<Self::Snapshot, <Self::Members as MemberFactory>::Open>> { None }
    /// 📜️ Stable document schema id — prefer this over `artifact_schema(&self)`.
    const DOCUMENT_SCHEMA: &'static str;
    /// 📚️ Examples authored for this editor's dialect. `PluginBuilder::editor` stamps this
    /// catalogue onto the plugin manifest; the navbar dropdown is `examples_for_app` over that
    /// manifest, so a plugin never passes the list itself.
    fn examples() -> Vec<ExampleSource> {
        Vec::new()
    }
    /// 🌱️ Produces the document used by the empty example and File New.
    fn empty_example_birth() -> Option<semio_plugin_decl_app::ReferenceArtifactAppBirth<Self::Snapshot>> {
        Self::reference_birth()
    }
    type Snapshot: ::semio_os_kernel::StoreState + PartialEq + semio_framework_value::ToValue + semio_framework_value::retirement::RetireOwned + Send + Sync + pack::snapshot::ArtifactPack + pack::snapshot::ArtifactPackMetadata + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + semio_framework_schema_composition::ArtifactCompositionFields + 'static;
    type Mutation: ::semio_os_kernel::StoreMutationFor<Self::Snapshot> + store::ArtifactPersistedOperation + protocol::SemanticMutation<Self::Snapshot> + store::ArtifactCanonicalJsonTree + PartialEq + semio_framework_value::retirement::RetireOwned + Send + ::protocol::OpText + ::protocol::OpBinary + 'static;
    type Config: Clone + Default + PartialEq + semio_framework_value::ToValue + semio_framework_value::FromValue + semio_framework_value::retirement::RetireOwned + Send + Sync + store::ConfigRecord + ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + 'static;
    type ConfigMutation: Clone + ::protocol::ColdMutation<Self::Config> + ::protocol::Mutation<Self::Config> + store::ArtifactCanonicalJsonTree + PartialEq + semio_framework_value::retirement::RetireOwned + Send + ::protocol::OpText + ::replication::OpBinaryReceiving + 'static;
    type Draft: Clone + Default + PartialEq + semio_framework_value::ToValue + semio_framework_value::FromValue + semio_framework_value::retirement::RetireOwned + Send + Sync + pack::snapshot::ArtifactDsl + ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + 'static;
    type DraftMutation: Clone + ::protocol::ColdMutation<Self::Draft> + ::protocol::Mutation<Self::Draft> + store::ArtifactCanonicalJsonTree + PartialEq + semio_framework_value::retirement::RetireOwned + Send + ::protocol::OpText + ::protocol::OpBinary + ::replication::OpBinaryReceiving + 'static;
    type Presence: Clone + Default + PartialEq + semio_framework_value::ToValue + semio_framework_value::FromValue + semio_framework_value::retirement::RetireOwned + Send + Sync + pack::snapshot::ArtifactDsl + ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + store::ArtifactPresenceSnapshot + 'static;
    type PresenceMutation: Clone + ::protocol::ColdMutation<Self::Presence> + ::protocol::Mutation<Self::Presence> + PartialEq + semio_framework_value::retirement::RetireOwned + Send + ::protocol::OpText + ::protocol::OpBinary + 'static;
    type Transient: semio_framework_value::retirement::RetireOwned + Clone + Default + PartialEq + semio_framework_value::ToValue + semio_framework_value::FromValue + Send + Sync + pack::snapshot::ArtifactDsl + ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + 'static;
    type TransientMutation: Clone + ::protocol::ColdMutation<Self::Transient> + ::protocol::Mutation<Self::Transient> + PartialEq + semio_framework_value::retirement::RetireOwned + Send + ::protocol::OpText + ::protocol::OpBinary + 'static;
    type Command: ::protocol::OpBinary + semio_framework_value::retirement::RetireOwned + Send + Sync + 'static;

    /// 👑️ Exact owner-local bounded reducer proofs forwarded by `EditorApp<Self>`.
    fn bounded_first_step_tool_proofs() -> Vec<ArtifactBoundedFirstStepProof> {
        Vec::new()
    }

    fn mounted_job_maintenance_demands(_instance_id: u32, _body: usize) -> Result<RetirementDemand, ValueError> {
        Ok(RetirementDemand::default())
    }

    fn mounted_job_maintenance_phase(_instance_id: u32) -> Option<MountedOwnerPhaseV1> { None }

    /// 🔔️ Takes a retry requested by the mounted owner after releasing a dependency.
    fn take_mounted_pending_effects_retry(_instance_id: u32) -> bool { false }

    /// 🖼️ Whether this editor has an unacknowledged mounted UI refresh; unconfigured editors have none.
    fn mounted_ui_refresh_pending(_instance_id: u32) -> bool { false }

    /// 📬️ Acknowledges an admitted mounted UI refresh, if this editor owns one.
    fn take_mounted_ui_refresh(_instance_id: u32) -> bool { false }

    /// 🪟️ Identifies the pending panel on this mounted instance without consuming the request.
    fn mounted_ui_refresh_panel(_owner: &ArtifactInstanceOperationOwnerHandle, _instance_id: u32) -> Option<&'static str> { None }

    /// 📬️ Consumes the matching panel request after the host admits its scope.
    fn take_mounted_ui_refresh_panel(_owner: &ArtifactInstanceOperationOwnerHandle, _instance_id: u32, _panel: &'static str) -> bool { false }

    /// 📏️ Quotes a pending preparation retry; unconfigured editors have no retry demand.
    fn mounted_job_preparation_retry_demand(_operation: AppRenderOperationContext, _snapshot: &Self::Snapshot) -> Option<semio_framework_value::RetirementDemand> { None }

    /// 🧹️ Whether this mounted editor retains deferred retirement work.
    fn mounted_deferred_retirement_pending(_instance_id: u32) -> bool { false }

    fn mounted_job_maintenance_step(_instance_id: u32,cx:&mut semio_framework_job::StepContext<'_>,_grant: RetainedCloneGrant) -> Result<PluginLifecycleStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        Ok(PluginLifecycleStep::Complete(RetainedCloneProgress::default()))
    }

    fn mounted_job_close_demands(_instance_id: u32, _body: usize) -> Result<RetirementDemand, ValueError> {
        Ok(RetirementDemand::default())
    }

    fn mounted_job_close_step(_instance_id: u32,cx:&mut semio_framework_job::StepContext<'_>,_grant: RetainedCloneGrant) -> Result<PluginLifecycleStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        Ok(PluginLifecycleStep::Complete(RetainedCloneProgress::default()))
    }

    fn mounted_jobs_terminal_is_empty(_instance_id: u32) -> bool {
        true
    }

    fn mounted_job_prepare_snapshot_read(_operation: AppRenderOperationContext, _snapshot: &Self::Snapshot, _windows: &WindowConfigOwnerRegistry, _window_transients: &WindowTransientOwnerRegistry, _view: Option<&ViewModel>, _grant: RetainedCloneGrant) -> crate::MountedSnapshotReadPreparation {
        crate::MountedSnapshotReadPreparation::default()
    }

    /// 🛂️ Author-owned forwarding seam for factories whose concrete runtime owner is the
    /// framework's `EditorApp<Self>` adapter.
    fn register_tool_job_factories(_registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        Ok(())
    }
    /// 🎯️ Author-owned one reducer pass of the tools declared `ToolExecutionShape::BoundedOneShot`, whose runtime owner is `EditorApp<Self>`.
    fn bounded_one_shot_reduce(_input: &semio_plugin_decl_app::tool_contract::ArtifactBoundedOneShotInputs<'_, EditorApp<Self>>) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, Fault> {
        Err(plugin_sdk_fault("editor declares no bounded one-shot reducer"))
    }
    /// 🚧️ Why `tool_id` cannot run on this document yet: the ToolRun panel says it instead of "Ready to start" and
    /// disables Start. Default: nothing blocks.
    fn tool_run_blocker(_tool_id: &str, _snapshot: &Self::Snapshot) -> Option<semio_ui_locale::LocalizedLabel> {
        None
    }
    /// ⏯️ Author-owned run/revalidate job builder whose runtime owner is `EditorApp<Self>`.
    fn build_tool_run_job(_request: ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<ToolRunJob>, Fault> {
        Ok(None)
    }
    /// 🎯️ Author-owned retargetable run/revalidate job builder whose runtime owner is `EditorApp<Self>`.
    fn build_retargetable_tool_run_job(_request: ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<Box<dyn ToolRunRetargetableJob<Self::Config, Self::Snapshot, Self::Mutation>>>, Fault> {
        Ok(None)
    }
    /// ⌨️ The editor's original typing algebra is forwarded by `EditorApp<Self>`; independent deliveries split by default.
    fn original_typing_fold() -> semio_plugin_decl_app::tool_contract::OriginalTypingFoldPolicy<Self::Mutation> {
        semio_plugin_decl_app::tool_contract::OriginalTypingFoldPolicy::Split
    }
    /// 🔰️ This editor's entity label for a history-edit reference chip — forwarded verbatim to
    /// `ArtifactApp::entity_label` by `EditorApp<Self>`, where the contract lives.
    fn entity_label(_snapshot: &Self::Snapshot, _kinds: &[String], _id: &str) -> Option<LocalizedLabel> {
        None
    }
    /// 🧲️ This editor's selection-row → entity-id map for a history edit's "Use selection" — forwarded verbatim to
    /// `ArtifactApp::selection_reference_id` by `EditorApp<Self>`, where the contract lives.
    fn selection_reference_id(_snapshot: &Self::Snapshot, _kinds: &[String], row: &str, _path: &str, _draft: &semio_framework_value::DslValue) -> Option<(String, Option<(String, String)>)> {
        Some((row.to_string(), None))
    }
    /// 🧭️ This editor's intent leaf kinds per tool — forwarded verbatim to `ArtifactApp::tool_intent_kinds` by
    /// `EditorApp<Self>`, where the contract lives (default: none, the first operation labels a transaction row).
    fn tool_intent_kinds(_tool: &str) -> &'static [&'static str] {
        &[]
    }
    /// 📣️ This editor's fault notices — forwarded verbatim to `ArtifactApp::fault_notices` by `EditorApp<Self>`, where the
    /// contract lives (default: none).
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        &[]
    }
    fn register_window_transient_owners(_registry: &mut WindowTransientOwnerRegistry) -> Result<(), Fault> {
        Ok(())
    }
    fn register_window_config_owners(_registry: &mut WindowConfigOwnerRegistry) -> Result<(), Fault> {
        Ok(())
    }

    /// 🎯️ Declares the exact attached window supplying config input for a command verb.
    fn retained_window_config_target<'a>(_verb: &str, _view: Option<&'a ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        Ok(None)
    }

    /// 🧭️ Resolves the config input owner from an explicit window address in the command.
    /// The factory publication contract governs config writes.
    fn retained_typed_window_config_target<'a>(verb: &str, _command: &'a Self::Command, view: Option<&'a ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        Self::retained_window_config_target(verb, view)
    }

    /// 🎫️ A decoded command was admitted as `operation`, or with `None` failed before it became one. `true` asks the
    /// framework to follow up: it watches that operation (`operation_ended_unpublished`) and redraws once it published
    /// nothing.
    fn command_admitted(_command: &Self::Command, _instance: u32, _window: Option<&str>, _operation: Option<u64>) -> bool {
        false
    }

    fn retained_window_transient_target<'a>(_command: &'a Self::Command, _view: Option<&'a ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        Ok(None)
    }

    /// 🐢️ This editor's declared interaction refresh scope — forwarded verbatim to
    /// `ArtifactApp::interaction_scope` by `EditorApp<Self>`, where the contract lives.
    fn interaction_scope(_verb: InteractionVerb, _domains: &[&str]) -> Option<UiDirtyScope> {
        None
    }

    /// 🪞️ Whether the config rows `verb` publishes belong to its document edit: undoing that edit restores what they
    /// changed and redoing it applies them again, each only while the config still holds what the other left, so a later
    /// choice of the person stays. Kept in memory for this person's own edits, so it ends with the instance. A declaring
    /// verb publishes absolute setters that may be dropped cold. No verb declares it unless the app says so.
    fn config_follows_document_edit(_verb: &str) -> bool {
        false
    }
    /// 🧲️ Config rows published beside every document edit, computed from the document and config it edits: state that
    /// addresses the document by position follows the edit's mutations here, for every verb at once. A declaring verb of
    /// [`Self::config_follows_document_edit`] has them taken back and applied again by undo and redo.
    fn config_following_edit<'a>(_snapshot: &Self::Snapshot, _mutations: &mut dyn Iterator<Item = &'a Self::Mutation>, _config: &Self::Config, _document_id: &str) -> Vec<Self::ConfigMutation> {
        Vec::new()
    }
    /// 🪶️ Whether `verb` computes everything it publishes without reading the document, so a document edit that lands before
    /// its publication cannot make it wrong. Every other verb is refused `interactive-job.stale`, which its host answers by
    /// running it again on the edited document. No verb declares it unless the app says so.
    fn command_ignores_document(_verb: &str) -> bool {
        false
    }

    /// ⏳️ This editor's operation-progress refresh scope — forwarded verbatim to
    /// `ArtifactApp::operation_progress_scope` by `EditorApp<Self>`, where the contract lives.
    fn operation_progress_scope() -> UiDirtyScope {
        UiDirtyScope::None
    }
    /// 🏁️ The number of completed units at which `tool_id` is done, so the progress caption reads as a percentage; `None` counts units.
    fn operation_progress_total(_tool_id: &str) -> Option<u64> {
        None
    }

    /// 📨️ This editor's answer to a [`HostEvent`] — forwarded verbatim to `ArtifactApp::host_event` by
    /// `EditorApp<Self>`, where the contract lives.
    /// 📏️ Quotes the boxed domain command and payload without constructing it; the runtime adds its own custody headers.
    fn host_event_demands(_event:&HostEvent)->Option<semio_framework_value::RetirementDemand>{None}
    fn host_event(_event: &HostEvent) -> Option<Self::Command> {
        None
    }

    fn build_instance_operation_owner() -> Box<dyn ArtifactInstanceOperationOwner> {
        Box::new(EmptyArtifactInstanceOperationOwner)
    }

    /// 🏗️ Author-owned payload builder paired with `register_tool_job_factories`.
    fn build_tool_job(_request:&mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>,_output:&mut Option<semio_framework::ErasedToolJob>,_construction:&mut semio_framework_job::OriginalConstructionAdmission,_cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"registered surface tool lacks its original source-preserving producer").into())
    }

    /// 📥️ Supplies the framework-owned bounded natural-file importer while leaving every other
    /// reserved route to the editor. Editors with a richer media route may override this method.
    fn build_reserved_tool_job(request:&mut Option<ArtifactReservedToolJobRequest<EditorApp<Self>>>,body:&mut Option<Box<dyn semio_plugin_decl_app::tool_contract::ArtifactReservedJob+Send>>,construction:&mut semio_framework_job::OriginalConstructionAdmission,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if request.as_ref().is_some_and(|original|matches!(original.tool_id.as_str(),"copy"|"cut"|"paste")&&matches!(original.input,Some(ArtifactReservedToolInput::Action{..}))){
            return semio_plugin_decl_app::tool_contract::admit_reserved_work::<EditorApp<Self>,crate::clipboard_work::EditorClipboardWork<Self>>(request,body,construction,cx)
        }
        if let Some(original)=request.as_ref(){let natural=matches!(&original.input,Some(ArtifactReservedToolInput::Media{port,..})if port==NATURAL_FILE_PORT)&&Self::natural_file_codec().is_some();if !natural||!original.raw_wire.is_empty(){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"natural-file import requires its owned declared media and no wire").into())}}
        semio_plugin_decl_app::tool_contract::admit_reserved_work::<EditorApp<Self>,crate::natural_file_import::NaturalFileImportWork<Self>>(request,body,construction,cx)
    }

    /// 🎞️ Author-owned format producer for a picked Original file of `EditorApp<Self>`.
    fn build_original_picker_job(
        _request: &mut Option<ArtifactReservedToolJobRequest<EditorApp<Self>>>,
        _body: &mut Option<Box<dyn semio_plugin_decl_app::tool_contract::ArtifactReservedJob+Send>>,
        _construction: &mut semio_framework_job::OriginalConstructionAdmission,
        _cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        Err(semio_framework_value::ValueError::literal(
            semio_framework_value::ValueRefusalKind::UnsupportedOwner,
            "This editor has no registered Original picker format",
        ).into())
    }

    fn build_media_export_job(_request:&mut Option<ArtifactMediaExportJobRequest<EditorApp<Self>>>,_body:&mut Option<Box<dyn semio_plugin_decl_app::tool_contract::ArtifactReservedJob+Send>>,_construction:&mut semio_plugin_decl_app::media_contract::MediaConstruction,_cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"registered media surface lacks its concrete source-preserving producer").into())
    }

    fn build_envelope_decode_owner_bundle() -> Option<store::os_store::owned_schema_decode::ArtifactEnvelopeDecodeOwnerBundle<Self::Snapshot, Self::Mutation>> {
        None
    }

    /// 🔐️ Framework-owned owner catalogs, paired with this trait's default disposers below — the
    /// adapter forwards these answers to `ArtifactApp`, so the defaults live on both traits.
    /// The document and config catalogs carry the cold replay producer: every live press, typing run and history preview
    /// folds its provisional leaves through it, so an editor without it would refuse every command after its first live tick.
    fn document_store_owners_source_demands()->Result<RetirementDemand,ValueError>{store::os_store::document_store_owners::bounded_artifact_store_owners_shared_semantic_source_demands::<Self::Snapshot,Self::Mutation,store::ColdMutationApplyFactory<Self::Snapshot,Self::Mutation>>(semio_framework_value::retained_clone::RetainedCloneBirthDemand{capacity_bytes:0,depth:0},0)}
    fn build_document_store_owners(grant: RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(store::os_store::document_store_owners::bounded_artifact_store_owners_with_shared_semantic_preparation(grant, semio_framework_value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 }, 0, store::ColdMutationApplyFactory::<Self::Snapshot, Self::Mutation>::default))
    }

    fn config_store_owners_source_demands()->Result<RetirementDemand,ValueError>{store::os_store::document_store_owners::bounded_artifact_store_owners_shared_semantic_source_demands::<Self::Config,Self::ConfigMutation,store::ColdMutationApplyFactory<Self::Config,Self::ConfigMutation>>(semio_framework_value::retained_clone::RetainedCloneBirthDemand{capacity_bytes:0,depth:0},0)}
    fn build_config_store_owners(grant: RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Config, Self::ConfigMutation>, RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Config, Self::ConfigMutation>>> {
        Some(store::os_store::document_store_owners::bounded_artifact_store_owners_with_shared_semantic_preparation(grant, semio_framework_value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 }, 0, store::ColdMutationApplyFactory::<Self::Config, Self::ConfigMutation>::default))
    }

    /// 📝️ Grants exact draft retirement ownership to this editor adapter.
    fn draft_store_owners_source_demands()->Result<RetirementDemand,ValueError>{store::os_store::document_store_owners::bounded_artifact_store_owners_source_demands::<Self::Draft,Self::DraftMutation>()}
    fn build_draft_store_owners(grant: RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Draft, Self::DraftMutation>, RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Draft, Self::DraftMutation>>> {
        Some(store::os_store::document_store_owners::bounded_artifact_store_owners::<Self::Draft, Self::DraftMutation>(grant))
    }

    /// 🎁️ Grants retained one-item document preparation to this editor adapter.
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        None
    }

    /// ⚙️ Grants retained one-item config preparation to this editor adapter.
    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        None
    }

    /// 🔌️ Grants retained one-item draft preparation to this editor adapter.
    fn build_draft_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Draft, Self::DraftMutation>>> {
        None
    }

    /// 🔗️ Grants retained shared-live presence preparation to this editor adapter.
    fn build_presence_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Presence, Self::PresenceMutation>>> {
        None
    }

    /// 🏡️ Grants retained local-live transient preparation to this editor adapter.
    fn build_transient_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Transient, Self::TransientMutation>>> {
        None
    }

    /// 🧹️ Grants bounded displaced-presence-root retirement to this editor adapter.
    /// Framework-owned by default — `EditorApp<E>` forwards THIS answer, so a `None` here
    /// would strip the `ArtifactApp` default and break registered-fixture close.
    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin_decl_views::presence_retirement::bounded_presence_root_retirement_factory::<Self::Presence>())
    }

    /// 👥️ Grants exact typed retirement for peer presence snapshots to this editor adapter.
    /// Framework-owned by default, for the same reason as `ArtifactApp`'s twin: `EditorApp<E>`
    /// forwards THIS answer, so a `None` here would take the framework's default back out.
    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin_decl_views::presence_retirement::bounded_presence_root_retirement_factory::<Self::Presence>())
    }

    /// 🛌️ Grants bounded displaced-transient-root retirement to this editor adapter.
    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin_decl_views::transient_retirement::shared_transient_local_root_retirement_factory::<Self::Transient>())
    }

    #[expect(clippy::result_large_err, reason = "Unavailable initialization returns the original completed envelope; boxing the refusal would change its retained ownership boundary.")]
    fn build_document_store_initialization_job(
        envelope: ArtifactEnvelope<Self::Snapshot, Self::Mutation>,
        operation: semio_framework_job::OperationId,
        generation: semio_framework_job::Generation,
        actor: ActorId,
    ) -> ArtifactInitializationAdmission<Self::Snapshot, Self::Mutation> {
        Ok(bounded_document_store_initialization_job::<_,_,EditorDocumentStoreOwnerProducer<Self>>(envelope, Self::DOCUMENT_SCHEMA, operation, generation, actor))
    }

    /// 🔽️ Revalidates the framework-minted publication token in the atomic replacement branch.
    fn validate_document_store_publication(token: &DocumentStorePublicationToken, live: DocumentStoreLivePublication) -> Result<(), Fault> {
        token.validate_live(live)
    }

    /// 🚪️ The bounded close lanes are FRAMEWORK-owned by default — see `ArtifactApp`'s own
    /// defaults for the measurement. The adapter (`EditorApp`/`ViewerApp`) FORWARDS this trait's
    /// answer to `ArtifactApp`, so a `None` here overrides the framework default one layer up
    /// and reinstates `interactive-job.close-owned-disposer-missing`; the defaults therefore
    /// live on both traits (ticket 26/09/18 slice TC4 §3).
    fn build_document_store_disposer() -> ArtifactDisposal<ArtifactStore<Self::Snapshot, Self::Mutation>> {
        Some(bounded_document_store_disposer::<Self::Snapshot, Self::Mutation>())
    }

    fn build_config_store_disposer() -> ArtifactDisposal<ConfigStore<Self::Config, Self::ConfigMutation>> {
        Some(bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
    }

    fn build_draft_store_disposer() -> ArtifactDisposal<store::DraftStore<Self::Draft, Self::DraftMutation>> {
        Some(bounded_document_store_disposer::<Self::Draft, Self::DraftMutation>())
    }

    fn build_presence_store_disposer() -> ArtifactDisposal<store::PresenceStore<Self::Presence, Self::PresenceMutation>> {
        Some(semio_plugin_decl_views::presence_retirement::bounded_presence_store_disposer::<Self::Presence, Self::PresenceMutation>())
    }

    fn build_transient_store_disposer() -> ArtifactDisposal<store::TransientStore<Self::Transient, Self::TransientMutation>> {
        Some(bounded_transient_store_disposer::<Self::Transient, Self::TransientMutation>())
    }

    /// 🎮️🫧️ The two EPHEMERAL lanes this command touches. Returns a plain tuple rather than
    /// `EphemeralEmit<Self>` — that struct is bound to the RUNTIME `ArtifactApp` trait, which
    /// `Self` here does not implement; `EditorApp<E>::ephemeral` wraps this tuple into a real
    /// `EphemeralEmit` at the adapter boundary, where the bound is satisfied.
    fn ephemeral(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _presence: &PresenceView<'_, Self::Presence>,
        _transient: &TransientView<'_, Self::Transient>,
    ) -> (Vec<Self::PresenceMutation>, Vec<Self::TransientMutation>) {
        (Vec::new(), Vec::new())
    }
    fn config_schema() -> &'static str {
        "config.empty"
    }
    fn reference_birth() -> Option<semio_plugin_decl_app::ReferenceArtifactAppBirth<Self::Snapshot>> { None }
    fn initial_config() -> Self::Config {
        Self::Config::default()
    }
    /// 🏠️ Resolves a host-owned control-plane action to one configuration mutation.
    /// `EditorApp<E>` forwards this exact owner hook to the runtime adapter.
    fn original_host_configuration(_action:&str)->Option<&'static semio_plugin_decl_emission::OriginalHostConfigurationDeclaration<Self::ConfigMutation>>{None}
    fn initial_draft() -> Self::Draft {
        Self::Draft::default()
    }
    /// ❤️ The pure heart of an editor — identical shape to `ArtifactApp::handle`.
    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        interaction: &InteractionView<'_>,
        view_state: Option<&ViewModel>,
        draft: &DraftView<'_, Self::Draft>,
        engines: &EngineHandles,
    ) -> ArtifactMutationOutcome<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>;
    fn command_id(_command: &Self::Command) -> &'static str {
        "typed-command"
    }
    /// 🏭️ The declared native producer owns original action arguments, command birth and exact operation wire.
    fn original_action_command_producer()->Option<&'static dyn semio_plugin_decl_app::tool_contract::ArtifactOriginalCommandProducerFactory<Self::Command>>{None}
    fn command_from_action(action: &str, _args: &mut Option<DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        Err(Fault::new(
            FaultOrigin::App,
            FaultCode::new("app.command.unsupported"),
            format!("action '{action}' is not a framework-reserved action (history/clipboard/revert/filter/noteShellCommand) — app actions are dispatched exclusively through the typed command channel now (see `dispatch_typed_command`)"),
        ))
    }
    /// 🧓️ `ArtifactApp::agent_target_revision`'s sibling for a hand-authored `ArtifactEditor`; `EditorApp<E>` delegates here.
    fn agent_target_revision(_action: &str, _args: &DslValue, _doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Option<String>, Fault> {
        Ok(None)
    }

    fn config_spec() -> ConfigSpec {
        ConfigSpec::default()
    }
    /// 📏️ The most bytes one staged file import of `action` may reassemble; an app raises or lowers it per action.
    fn import_maximum_bytes(_action: &str) -> usize {
        semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES
    }
    fn clipboard_media_type() -> Option<MediaType> {
        None
    }
    fn clipboard_accepts() -> Vec<MediaType> {
        Self::clipboard_media_type().into_iter().collect()
    }
    fn copy_fragment(_doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _interaction: &InteractionView<'_>) -> Result<ClipboardFragment, ClipboardError> {
        Err(ClipboardError::EmptySelection)
    }
    /// ✂️ Copies exactly the editable selection that Cut will remove.
    fn cut_fragment(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, interaction: &InteractionView<'_>) -> Result<ClipboardFragment, ClipboardError> {
        Self::copy_fragment(doc, cfg, interaction)
    }
    fn cut_operations(_doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _interaction: &InteractionView<'_>) -> Vec<Self::Mutation> {
        Vec::new()
    }
    fn interaction_topology(_doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<protocol::InteractionTopology, ValueError> {
        Ok((|| protocol::InteractionTopology::default())())
    }
    /// 🫂️ The closed groups of one domain (id → group key, ids not listed stand alone): a user's pick of a member takes the
    /// whole group, a pick of granularity `member` takes the one. The table claims nothing about which ids exist.
    fn interaction_closed_groups(_doc: &ArtifactView<'_, Self::Snapshot>, _domain_id: &str) -> std::collections::BTreeMap<String, String> {
        Default::default()
    }
    /// 🪦️ Those of `ids` the document of one domain still holds, asked after every document change so that what a step removed
    /// leaves the selection. `None`: the app cannot tell, every id is kept.
    fn interaction_live_ids(_doc: &ArtifactView<'_, Self::Snapshot>, _domain_id: &str, _ids: &[String]) -> Option<Vec<String>> {
        None
    }
    /// ✅️ What `selectAll` reaches in one domain of the addressed `view` when not every topology node is selectable;
    /// `selected` is that domain's current selection. `None` keeps the framework rule: every node of the active granularity.
    /// An empty answer is refused as `app.selection.nothing-to-select` when the app declares a notice of that code.
    fn interaction_select_all(_doc: &ArtifactView<'_, Self::Snapshot>, _view: Option<&semio_framework::ViewModel>, _domain_id: &str, _selected: &[String]) -> Option<Vec<String>> {
        None
    }
    /// 🪟️ Resolves Select All with the captured configuration of the addressed window.
    fn interaction_select_all_with_config(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view: Option<&semio_framework::ViewModel>, domain_id: &str, selected: &[String]) -> Option<Vec<String>> {
        Self::interaction_select_all(doc, view, domain_id, selected)
    }
    /// 🗺️ Supplies topology directly from the current snapshot when the app has one.
    fn snapshot_interaction_topology() -> Option<fn(&Self::Snapshot) -> Result<protocol::InteractionTopology, ValueError>> {
        None
    }
    /// 🖱️ Chooses an initial local selection for the opened document.
    fn document_open_selection() -> Option<fn(&Self::Snapshot) -> Option<semio_plugin_decl_emission::InteractionWrite>> {
        None
    }
    fn paste_operations(_doc: &ArtifactView<'_, Self::Snapshot>, _fragment: &ClipboardFragment, _placement: &PastePlacement) -> Result<Vec<Self::Mutation>, ClipboardError> {
        Ok(Vec::new())
    }
    /// 🎯️ Resolves where a paste lands from the framework interaction selection (a grid anchor, say) before [`Self::paste_emit`] reads it; defaults to the placement the request named.
    fn paste_placement(_doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _interaction: &InteractionView<'_>, placement: PastePlacement) -> Result<PastePlacement, ClipboardError> {
        Ok(placement)
    }
    /// 📋️ The paste emission when placement also reads or moves the viewer's config lane (a replay cursor, say); defaults to the document mutations of [`Self::paste_operations`].
    fn paste_emit(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, fragment: &ClipboardFragment, placement: &PastePlacement) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, ClipboardError> {
        Self::paste_operations(doc, fragment, placement).map(Emit::mutations)
    }
    /// 🎯️ Emits paste using the framework selection and the locale carried by the interaction view. Defaults to [`Self::paste_emit`].
    fn paste_emit_into(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, _interaction: &InteractionView<'_>, fragment: &ClipboardFragment, placement: &PastePlacement) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, ClipboardError> {
        Self::paste_emit(doc, cfg, fragment, placement)
    }
    /// ✂️ The cut emission when removal also moves the viewer's config lane; defaults to the document mutations of [`Self::cut_operations`].
    fn cut_emit(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, interaction: &InteractionView<'_>) -> Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation> {
        Emit::mutations(Self::cut_operations(doc, cfg, interaction))
    }
    fn pending_effects(_owner: &ArtifactInstanceOperationOwnerHandle, _doc: &crate::ArtifactPendingView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _view: Option<&ViewModel>) -> Vec<Effect> {
        Vec::new()
    }
    /// 👥️ A fingerprint of what the peers' presence lays over the document, `0` when nothing: a poll owes work when it moves.
    fn peer_overlay_fingerprint(_peers: &PresencePeersView<'_, Self::Presence>) -> u64 { 0 }

    /// 🪢️ The peer window configuration this render body reads.
    fn linked_render_window<'a>(_body_key: &str, _view_state: &'a ViewModel) -> Option<&'a str> { None }

    /// 🪟️ Declares another attached window whose transient the body reads during rendering.
    fn render_window_transient_target<'a>(_body_key: &str, _view_state: &'a ViewModel) -> Option<(&'a str, &'static str)> { None }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel) -> UiAssemblyResult<ComponentTree>;
    /// 🖼️ Renders against the same instance-retained operation owner used by typed jobs.
    fn render_with_instance_operation_owner(owner: &ArtifactInstanceOperationOwnerHandle, body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel) -> UiAssemblyResult<ComponentTree> {
        let _ = owner;
        Self::render(body_key, doc, cfg, view_state)
    }
    /// 🧮️ Renders from the same immutable transient snapshot retained by app-owned jobs.
    ///
    /// 🕹️ `interaction` reads the framework-owned interaction mechanism (hover + selection) so a
    /// window can paint its own hovered/selected state instead of ever storing it again itself —
    /// see `26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM`.
    /// 🧳️ Retains query state under the original render identity until funded retirement.
    type RenderWork: semio_framework_value::retirement::RetireOwned + Send + 'static = ();
    fn uses_render_work(_body_key: &str) -> bool { false }
    /// 🙆️ Retains only the original donor accepted for this exact window render work.
    fn receive_render_work_request(_work:&mut Self::RenderWork,_request:&mut Option<semio_framework::action_staging::StagedFormRequest>,_view:&ViewModel,_cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<()>,semio_framework_job::OriginalTurnFailure>{Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"staging.render-request-unsupported").into())}
    /// 🆕️ Creates only the work admitted and receipted by this original turn.
    fn begin_render_work(_body_key: &str, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Self::RenderWork>, semio_framework_job::OriginalTurnFailure> {
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "artifact did not declare retained render work").into())
    }
    /// 📏️ Quotes the next original query action before the scheduler lends its independent physical currencies.
    fn render_work_demand(_work:&Self::RenderWork,_maximum_body_bytes:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(Default::default())}
    /// 🪢️ Advances the same query owner; a completed tree remains private until retirement.
    fn render_with_work_context(
        _work: &mut Self::RenderWork,
        _owner: &ArtifactInstanceOperationOwnerHandle,
        _body_key: &str,
        _source: &std::sync::Arc<Self::Snapshot>,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _view_state: &ViewModel,
        _transient: &TransientView<'_, Self::Transient>,
        _interaction: &InteractionView<'_>,
        _cx: &mut semio_framework_job::StepContext<'_>,
    ) -> semio_plugin_ownership::sdk_fault::OriginalRenderResult<ComponentTree> {
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "artifact did not implement retained render work").into())
    }
    /// 👥️ [`Self::render_with_request_context`] plus every other collaborator's typed presence, as last broadcast. Renders that draw collaborators override this; the default ignores the peers, so existing renders are unchanged.
    fn render_with_peers(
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
        let _ = peers;
        Self::render_with_request_context(owner, body_key, doc, cfg, view_state, transient, interaction, cx)
    }
    fn render_with_request_context(
        owner: &ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &ViewModel,
        transient: &TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        cx:&mut semio_framework_job::StepContext<'_>,
    ) -> semio_plugin_ownership::sdk_fault::OriginalRenderResult<ComponentTree> {
        let rendered:crate::UiAssemblyResult<semio_ui_runtime::ComponentTree>=(||{
        let _ = (transient, interaction);
        Self::render_with_instance_operation_owner(owner, body_key, doc, cfg, view_state)

        })();
        rendered.map(Some).map_err(Into::into)
        }
    fn window_engagements(_doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _view_state: &ViewModel) -> HashMap<String, WindowEngagement> {
        HashMap::new()
    }
    fn window_engagements_with_request_context(
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &ViewModel,
        transient: &TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
    ) -> HashMap<String, WindowEngagement> {
        let _ = (transient, interaction);
        Self::window_engagements(doc, cfg, view_state)
    }
    fn window_measures(_doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _view_state: &ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        HashMap::new()
    }
    /// 🕹️ See `ArtifactApp::window_measures_with_request_context` — same additive default.
    fn window_measures_with_request_context(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel, transient: &TransientView<'_, Self::Transient>, interaction: &InteractionView<'_>) -> HashMap<String, Vec<WindowMeasure>> {
        let _ = (transient, interaction);
        Self::window_measures(doc, cfg, view_state)
    }
    fn tool_measures(_doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _view_state: &ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        HashMap::new()
    }
    /// 🛍️ See `ArtifactApp::app_catalogue_json` — the app-static catalogue published once per app
    /// instance on the reserved `framework.section.catalogue` surface, never per scene payload.
    fn app_catalogue_json() -> String {
        String::from("{}")
    }
    fn context_menu(_request: &ContextMenuRequest, _doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _view_state: &ViewModel, _registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
        Vec::new()
    }
    /// 🍔️ See `ArtifactApp::context_menu_with_request_context` — same additive default.
    fn context_menu_with_request_context(
        request: &ContextMenuRequest,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &ViewModel,
        interaction: &InteractionView<'_>,
        registry: &AppActionRegistry,
    ) -> Vec<ContextMenuItemSpec> {
        let _ = interaction;
        Self::context_menu(request, doc, cfg, view_state, registry)
    }
    fn genesis() -> Vec<Self::Mutation> {
        Vec::new()
    }
    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        None
    }
    fn io() -> Option<AppIo> {
        None
    }
    /// 📄️ Declares the exact representation only when this editor mounts both directions.
    fn natural_file_codec() -> Option<NaturalFileCodec> {
        None
    }
    /// 💾️ Encodes genuine natural-format bytes.
    fn encode_natural_file(_snapshot: &Self::Snapshot) -> Result<Vec<u8>, MediaError> {
        Err(MediaError::NotImplemented)
    }
    /// 📂️ Decodes genuine natural-format bytes.
    fn decode_natural_file(_bytes: &[u8]) -> Result<Self::Snapshot, MediaError> {
        Err(MediaError::NotImplemented)
    }

    /// 🔁️ Judges the mutations of a rebasable operation against the document that moved meanwhile: `true` publishes them on it, `false` keeps the operation strict, a fault refuses it.
    fn admit_rebased_publication(_snapshot: &Self::Snapshot, _mutations: &[Self::Mutation], _locale: &str) -> Result<bool, Fault> { Ok(false) }

    /// 📥️ Declares one exact binary archive input independently of natural-file export.
    fn original_archive_media_type(_port: &str, _format_kind: &str) -> Option<semio_framework::MediaType> { None }

    /// 📦️ Donates an entirely funded producer without retaining the borrowed target or media.
    fn begin_original_archive_media(
        _target: semio_plugin_decl_app::OriginalMediaArchiveTarget<'_>, _media: &Media,
        _receiver: &mut Option<Box<dyn semio_plugin_decl_app::OriginalMediaArchiveProducer>>,
        _cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "archive input has no declared producer").into())
    }

    /// 🧊️ Transfers owned natural bytes into this format's decoder. The explicit
    /// synchronous owner is the temporary small-input refusal path, never a bounded-parser claim.
    fn build_natural_file_decode_owner(bytes: Vec<u8>, _contract: semio_framework::ToolExecutionContract) -> Result<NaturalFileDecodeOwner<Self::Snapshot>, MediaError> {
        Ok(NaturalFileDecodeOwner::Synchronous(bytes))
    }
    /// 📂️ Enables the single-turn natural-file codec for inputs within the scheduler's work limit.
    const SINGLE_TURN_NATURAL_DECODE: bool = false;

    /// 📐 Enables the paged natural route when its decoder admission is implemented.
    const PAGED_NATURAL_SOURCE_MAXIMUM_BYTES: u32 = 0;

    /// 📎️ The import actions that read a picked file through the paged natural source instead of their arguments.
    const FILE_ACTIONS: &'static [semio_plugin_decl_app::FileActionSpec] = &[];

    /// 🌧️ Admits a picked file and its action arguments to an editor-owned paged decoder.
    fn admit_paged_file_action(
        _action: &str, _args: &[u8], _snapshot: &Self::Snapshot,
        _source: &mut Option<semio_plugin_decl_media::original_media::natural_source::NaturalFilePagedSource>,
        _receiving: &mut Option<NaturalFileDecodeOwner<Vec<Self::Mutation>>>,
        _cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<Option<bool>, semio_framework_job::OriginalTurnFailure> { Ok(None) }

    /// 🫴️ The reader of one picked file of a declared action: it takes the file in chunks and ends in the mutations the action makes of `snapshot`. The file itself reaches no event.
    fn file_action_stream(_action: &str, _args: Option<&semio_framework_value::DslValue>, _snapshot: &Self::Snapshot) -> Result<Box<dyn semio_plugin_decl_app::NaturalFileStream<Vec<Self::Mutation>>>, MediaError> {
        Err(MediaError::NotImplemented)
    }

    /// 🧳 Receives the paid natural byte owner under the format's granted decoder turn.
    fn admit_paged_natural_file_decode_owner(
        _source: &mut Option<semio_plugin_decl_media::original_media::natural_source::NaturalFilePagedSource>,
        _contract: semio_framework::ToolExecutionContract,
        _receiving: &mut Option<NaturalFileDecodeOwner<Self::Snapshot>>,
        _cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,
            "natural-file format has no original paged decoder").into())
    }

    /// 🎟️ Moves the original byte buffer into the decoder once the scheduler funds its owner.
    fn admit_natural_file_decode_owner(
        bytes: &mut Option<Vec<u8>>,
        contract: semio_framework::ToolExecutionContract,
        receiving: &mut Option<NaturalFileDecodeOwner<Self::Snapshot>>,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if !Self::SINGLE_TURN_NATURAL_DECODE {
            return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "natural-file format has no original controlled decoder").into());
        }
        if receiving.is_some() {
            if bytes.is_some() {
                return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "natural-file source and decoder both occupied").into());
            }
            return Ok(true);
        }
        let source = bytes.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "missing original natural-file bytes"))?;
        if source.len().max(1) > contract.max_work_units_per_step as usize {
            return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "natural-file codec requires a controlled decoder for this input size").into());
        }
        let copied = std::mem::size_of::<NaturalFileDecodeOwner<Self::Snapshot>>();
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied {
            return Ok(false);
        }
        cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() })?;
        *receiving = bytes.take().map(NaturalFileDecodeOwner::Synchronous);
        cx.consume_fuel(1);
        Ok(true)
    }
    /// 🧷️ Declares an exact original text-wire binding for one non-document media input.
    fn accepts_original_structured_media(_port:&str,_schema:&str,_media_type:&MediaType)->bool{false}
    async fn media_ports() -> Vec<MediaPortSpec> {
        match Self::io() {
            Some(io) => io.all_ports().await,
            None => Vec::new(),
        }
    }
    /// 🌀️ `io-async-signatures`: async signature, behaviourally unchanged body.
    fn export_media(port: &str, doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Media, MediaError> {
        if port != "artifact:out" {
            return Err(MediaError::NotImplemented);
        }
        let media_type = Self::io().map_or(MediaType { class: MediaClass::Data, form: MediaForm::Value }, |io| io.artifact_media_type);
        let codec=<Self::Snapshot as store::os_store::serialization::ArtifactStoreSnapshot>::reference_snapshot_codec().ok_or(MediaError::NotImplemented)?;
        let bytes=(codec.encode)(doc.snapshot).map_err(|error|MediaError::Payload(port.to_string(),error.to_string()))?;
        Ok(Media { media_type, payload: MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } })
    }
    fn export_media_with_request_context(owner: &ArtifactInstanceOperationOwnerHandle, port: &str, doc: &ArtifactView<'_, Self::Snapshot>, transient: &TransientView<'_, Self::Transient>) -> Result<Media, MediaError> {
        let _ = (owner, transient);
        Self::export_media(port, doc)
    }
    fn import_media(port: &str, media: &Media, _doc: &ArtifactView<'_, Self::Snapshot>) -> ArtifactMutationOutcome<Self::Mutation, Self::ConfigMutation, Self::DraftMutation, MediaError> {
        if port == NATURAL_FILE_PORT {
            let codec = Self::natural_file_codec().ok_or(MediaError::NotImplemented)?;
            let bytes = natural_file_input_bytes(port, codec, media)?;
            let snapshot = Self::decode_natural_file(bytes)?;
            return document_reference_load_emit(&snapshot, Self::DOCUMENT_SCHEMA);
        }
        if port != "artifact:in" {
            return Err(MediaError::NotImplemented);
        }
        let MediaPayload::Structured { json, .. } = &media.payload else {
            return Err(MediaError::Payload(port.to_string(), "default document:in importer only accepts a Structured (base64 pack) payload".into()));
        };
        let bytes = store::pack_rt::pack_value_from_base64(json).map_err(|error| MediaError::Payload(port.to_string(), error.to_string()))?;
        let codec=<Self::Snapshot as store::os_store::serialization::ArtifactStoreSnapshot>::reference_snapshot_codec().ok_or(MediaError::NotImplemented)?;
        let snapshot=(codec.decode)(&bytes).map_err(|error| MediaError::Payload(port.to_string(),error.to_string()))?;
        document_reference_load_emit(&snapshot, Self::DOCUMENT_SCHEMA)
    }
    /// ✍️ `io-async-signatures`: async signature (delegates to the now-async `export_media`).
    fn media_fingerprint(port: &str, doc: &ArtifactView<'_, Self::Snapshot>) -> Result<MediaFingerprint, MediaError> {
        match Self::export_media(port, doc) {
            Ok(media) => Ok(MediaFingerprint::of(&media)),
            Err(error) => Err(error),
        }
    }
}

/// 🏞️ Uses the surface's actual owner catalog, with the app's persisted operation wire installed, for every native replay initialization.
struct EditorDocumentStoreOwnerProducer<A>(std::marker::PhantomData<fn()->A>);
impl<A:ArtifactEditor> store::os_store::document_store_owners::DocumentStoreOwnerProducer<A::Snapshot,A::Mutation> for EditorDocumentStoreOwnerProducer<A>{
 fn source_demands()->Result<RetirementDemand,ValueError>{A::document_store_owners_source_demands()}
 fn admit_sources(grant:RetainedCloneGrant)->Result<(store::os_store::document_store_owners::DocumentStoreOwners<A::Snapshot,A::Mutation>,RetainedCloneProgress),store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<A::Snapshot,A::Mutation>>{
  <EditorApp<A> as ArtifactApp>::persisted_document_store_owners(grant).unwrap_or_else(||Err(store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError{error:ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"surface did not supply its declared native document owner catalog"),owners:None,progress:Default::default()}))
 }
}
