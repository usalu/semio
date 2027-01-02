//! 🎛️ Artifact app trait: the typed per-app author surface `ArtifactApp` with its snapshot and mutation types and every defaulted hook. See [`super`].

use super::*;
use semio_framework_2d_compute::EngineHandles;

/// 🛂️ Checks the exact declared port, intrinsic byte schema and media type for an archive source.
pub fn prepares_original_archive_media<A: ArtifactApp>(port: &str, media: &semio_framework::Media) -> bool {
    let semio_framework::MediaPayload::Intrinsic { schema, value: semio_framework_value::DslValue::Bytes(_) } = &media.payload else { return false; };
    A::original_archive_media_type(port, schema).is_some_and(|expected| expected == media.media_type)
}

/// 🧩️ Typed, per-app author surface. An app declares its `Snapshot` and `Mutation` (a
/// `store::Mutation<Snapshot>`), mutates nothing directly, and returns an {@link ActionEmit} whose
/// operations flow through a persistent `ArtifactStore` owned by {@link VcsArtifactApp}. Ephemeral
/// view state (selection/camera/active utility) lives in the app struct itself, not in the document.
///
/// # 🔖️ToolContract
/// The formalized actions-vs-utilities contract:
/// - **Actions** are non-interactive: they carry optional declared `ActionArgDef`s, stage in the
///   renderer, and execute once. `Mutation`-kind actions emit operations; `View`/`🐚️Shell`-kind actions must
///   emit **zero** operations ({@link VcsArtifactApp} enforces this — a View/Shell action returning operations is a
///   hard error).
/// - **Utilities** are interactive live-preview pointer modes. Exactly one utility is active per window kind;
///   the active utility arrives via `view_state.active_utility_id` and is **never** stored in the document
///   nor emitted as an operation. Switching utilities dispatches the framework `setActiveUtility` View action; on a
///   switch the app must clear any in-progress preview scratch.
/// - **Gestures are tool machines** (design §5, §15): a press-drag-release drives a persisted `ToolMachineRunner`
///   through the host's `phase` (`stream` / `commit` / `abort` + `reason`; none = one-shot), previews from a
///   local-only transient and yields its relative leaves as ONE transaction through
///   {@link ActionEmit::commit_transaction}; an abort leaves zero trace. No gesture bracket verb exists.
/// - The pointer vocabulary (`canvasPointerDown/Move/Up`, `worldPointerDown/Move/Up`) are internal action ids
///   driving the above.
pub trait ArtifactApp: Default + Send + 'static {
    /// 🗂️ Enumerates byte-file roots of one retained typed snapshot; unsupported owners refuse.
    fn snapshot_byte_references(_snapshot: &Self::Snapshot, _output: &mut [protocol::ByteReference], _admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> { None }
    /// 🗂️ Enumerates byte-file roots retained by one typed history operation; unsupported owners refuse.
    fn mutation_byte_references(_mutation: &Self::Mutation, _output: &mut [protocol::ByteReference], _admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> { None }
    /// 🧷️ Borrows a bounded picker replacement ID from one actual typed mutation, if supported.
    fn original_picker_replacement_id<'a>(_tool: &str, _mutation: &'a Self::Mutation) -> Option<&'a str> { None }
    /// 🔎️ Checks the committed location of a previously projected picker replacement ID.
    fn original_picker_replacement_present(_snapshot: &Self::Snapshot, _id: &str) -> bool { false }
    /// 🔎️ Offers an opt-in bounded query against the committed snapshot at its content revision.
    fn document_query(_snapshot: &Self::Snapshot, _revision: u64, _capability: &str, _payload: &[u8], _output: &mut [u8], _admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> { None }
    /// 📏️ Quotes the complete physical demand for retirement admission of the original completion.
    fn completion_retirement_demand(value:&ArtifactToolCompletionValue<Self>)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{crate::completion_retirement::derived_completion_retirement_demand(value)}
    /// 🎟️ Admits the original completion payload without consuming it on an unfunded or unsupported route.
    fn admit_completion_retirement(value:&mut Option<ArtifactToolCompletionValue<Self>>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<Option<(Box<dyn semio_framework_value::ErasedSnapshotRetirement>,RetainedCloneProgress)>>{crate::completion_retirement::derived_admit_completion_retirement(value,effect)}
    /// 📱️ Declares the exact first-party scaffold birth for an applying parent mutation source.
    fn owned_mutation_batch_birth_bytes()->Option<usize>{None}

    /// 🔍️ Selects the editor's funded parent replay probe when its mutation supports immutable projection.
    fn parent_replay_probe_factory() -> Option<store::ParentReplayProbeFactory<Self::Snapshot, Self::Mutation>> {
        None
    }
    /// 🪵️ Retains the original parent source on every refused or unfunded admission.
    fn admit_owned_mutation_batch(_values:&mut Option<Vec<Self::Mutation>>,_grant:RetainedCloneGrant)->Result<Option<(store::MemberStoreOwnedBatch,RetainedCloneProgress)>,ValueError>{Ok(None)}
    /// 🪪️ Exact author-owned coordinate stamped into every document envelope.
    const DIALECT: Dialect;
    /// 🗂️ Projects actual loaded child references; an undeclared owner grants no restore authority.
    fn child_restore_projection(_snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        Err(plugin_sdk_fault("app did not declare a loaded-parent child projection"))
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
    /// 🌱️ Initial pack for one composed child the parent snapshot declares (`slot`/`child_id`) but no
    /// archive member carries — the content-addressed half a parent derives from its own state, such as
    /// sourcing's kit catalogue. `None` keeps the closure strict: a missing member the app cannot derive
    /// still rejects the load as `Incomplete`. Read at boot for the initial snapshot and by every
    /// document archive load before its member roster is reserved.
    fn genesis_child_pack(_snapshot: &Self::Snapshot, _slot: &str, _child_id: &str) -> Result<Option<Vec<u8>>, ValueError> {
        Ok((|| None)())
    }
    /// 🛤️ Stable app id — prefer this over `app_id(&self)` on the path to receiverless ZSTs.
    /// For a hand-written direct `ArtifactApp` impl this IS the real canonical id. `EditorApp<E>`/
    /// `ViewerApp<V>` cannot follow suit — `surface_app_id` is only knowable at runtime from
    /// `E::DIALECT`/`E::ROLE` — so they keep this a fixed placeholder and override `instance_id`
    /// below instead; every ownership check MUST read `instance_id`, never this const, or it
    /// silently reduces to comparing every surface against the same placeholder (ticket
    /// 26/08/16/HUB-SPACES-LIVE-PRESENCE-AND-COLLABORATIVE-STUDIOS lane 4-G).
    const APP_ID: &'static str;
    /// 🏃️ The real, runtime-resolved app id an ownership check must compare against. Defaults to
    /// `Self::APP_ID` (correct for every hand-written impl, where the const already IS the real
    /// id); `EditorApp<E>`/`ViewerApp<V>` override it to return their derived `surface_app_id`.
    async fn instance_id(&self) -> &str {
        Self::APP_ID
    }
    /// 📜️ Exact owner-local bounded reducer proofs. Empty grants no execution authority.
    fn bounded_first_step_tool_proofs() -> Vec<ArtifactBoundedFirstStepProof> {
        Vec::new()
    }
    /// 🧹️ Selects the next owner-local work phase. An idle mounted owner returns `None`
    /// so the host can service the other live maintenance queues.
    fn mounted_job_maintenance_phase(_instance_id: u32) -> Option<MountedOwnerPhaseV1> { None }

    /// 🔔️ Takes a retry requested by the mounted owner after releasing a dependency.
    fn take_mounted_pending_effects_retry(_instance_id: u32) -> bool { false }

    /// 🖼️ Whether a mounted result publication still owes a UI refresh.
    fn mounted_ui_refresh_pending(_instance_id: u32) -> bool { false }

    /// 📬️ Acknowledges the refresh after the host has admitted its UI scope.
    fn take_mounted_ui_refresh(_instance_id: u32) -> bool { false }

    /// 🪟️ Identifies the pending panel on this mounted instance without consuming the request.
    fn mounted_ui_refresh_panel(_owner: &ArtifactInstanceOperationOwnerHandle, _instance_id: u32) -> Option<&'static str> { None }

    /// 📬️ Consumes the matching panel request after the host admits its scope.
    fn take_mounted_ui_refresh_panel(_owner: &ArtifactInstanceOperationOwnerHandle, _instance_id: u32, _panel: &'static str) -> bool { false }

    /// 🎫️ Opts in to receiving exact live-parent child publication receipts.
    fn mounted_child_receipt_enabled() -> bool { false }

    /// 📮️ Acknowledges a committed child result within the operation's original retained turn.
    fn mounted_child_receipt(_owner: &ArtifactInstanceOperationOwnerHandle, _receipt: &MountedChildPublishedReceipt, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> { Ok(true) }

    /// 🪙️ Enables retained artifact receipt delivery and pre-commit cancellation cleanup.
    fn mounted_artifact_commit_enabled() -> bool { false }

    /// 🧾️ Settles an exact committed artifact receipt before its result page may advance.
    /// A stale call may carry the admission frontier and must retire pending work; a settled receipt must remain idempotent on every retry.
    /// A stale retry after successful delivery must not remove the already acknowledged result.
    fn mounted_artifact_commit(_owner: &ArtifactInstanceOperationOwnerHandle, _instance_id: u32, _operation: u64, _generation: u64, _revision: &[u8; 32], _incarnation: Option<u64>, _stale: bool, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> { Ok(true) }

    /// 📏️ Quotes a pending preparation step that needs a later original grant.
    fn mounted_job_preparation_retry_demand(_operation: AppRenderOperationContext, _snapshot: &Self::Snapshot) -> Option<semio_framework_value::RetirementDemand> { None }

    /// 🧹️ Whether this mounted owner retains deferred retirement work.
    fn mounted_deferred_retirement_pending(_instance_id: u32) -> bool { false }

    /// 📏️ Quotes the exact next [`Self::mounted_job_maintenance_step`] turn of the owner-local mounted jobs.
    fn mounted_job_maintenance_demands(_instance_id: u32, _body: usize) -> Result<RetirementDemand, ValueError> {
        Ok(RetirementDemand::default())
    }

    fn mounted_job_maintenance_step(_instance_id: u32,cx:&mut semio_framework_job::StepContext<'_>,_grant: RetainedCloneGrant) -> Result<PluginLifecycleStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        Ok(PluginLifecycleStep::Complete(RetainedCloneProgress::default()))
    }
    /// 💼️ Quotes the exact next [`Self::mounted_job_close_step`] turn of the owner-local mounted jobs.
    fn mounted_job_close_demands(_instance_id: u32, _body: usize) -> Result<RetirementDemand, ValueError> {
        Ok(RetirementDemand::default())
    }
    /// 👑️ Advances one owner-local mounted background-job close opportunity.
    fn mounted_job_close_step(_instance_id: u32,cx:&mut semio_framework_job::StepContext<'_>,_grant: RetainedCloneGrant) -> Result<PluginLifecycleStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        Ok(PluginLifecycleStep::Complete(RetainedCloneProgress::default()))
    }
    /// 🚪️ Returns true once [`Self::mounted_job_close_step`] has retired every mounted owner.
    fn mounted_jobs_terminal_is_empty(_instance_id: u32) -> bool {
        true
    }
    /// 🔍️ Requests an opaque immutable snapshot lease only when the mounted owner has
    /// admitted genuinely new work. The default path issues no lease.
    fn mounted_job_prepare_snapshot_read(_operation: AppRenderOperationContext, _snapshot: &Self::Snapshot, _windows: &WindowConfigOwnerRegistry, _window_transients: &WindowTransientOwnerRegistry, _view: Option<&ViewModel>, _grant: RetainedCloneGrant) -> crate::MountedSnapshotReadPreparation {
        crate::MountedSnapshotReadPreparation::default()
    }

    /// 🔗️ Prepares with the pending owner under the original caller turn.
    fn mounted_job_prepare_snapshot_read_with_owner(_owner: &ArtifactInstanceOperationOwnerHandle, operation: AppRenderOperationContext, snapshot: &Self::Snapshot, windows: &WindowConfigOwnerRegistry, window_transients: &WindowTransientOwnerRegistry, view: Option<&ViewModel>, _incarnation: u64, grant: RetainedCloneGrant, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        Ok(Self::mounted_job_prepare_snapshot_read(operation, snapshot, windows, window_transients, view, grant).record(grant, cx)?)
    }
    /// 🫙️ Registers only app-owned exact factories. The empty default contributes no execution
    /// authority; implementations must bind every factory's `Owner` associated type to `Self`.
    fn register_tool_job_factories(_registry: &mut ArtifactToolFactoryRegistry<'_, Self>) -> Result<(), Fault> {
        Ok(())
    }
    /// 🧭️ Declares whether a command depends on the current child content frontier.
    fn command_reads_child_content(_verb: &str) -> bool { false }
    /// 🎫️ Declares when this command captures its exact live solver parent.
    fn command_live_parent_requirement(_verb: &str) -> LiveParentRequirement { LiveParentRequirement::None }
    /// 🔑️ Identifies the child inputs for a tool run, or declares no child dependency.
    fn tool_run_child_input_key(_tool_id: &str, _snapshot: &Self::Snapshot) -> Option<[u8; 32]> { None }
    /// 🚧️ Why `tool_id` cannot run on this document yet: the ToolRun panel says it instead of "Ready to start" and
    /// disables Start. Default: nothing blocks.
    fn tool_run_blocker(_tool_id: &str, _snapshot: &Self::Snapshot) -> Option<semio_ui_locale::LocalizedLabel> {
        None
    }
    /// ⏯️ Builds one run or revalidate job of a tool run (contract §3.7); `None` faults the run.
    fn build_tool_run_job(_request: ToolRunJobRequest<'_, Self>) -> Result<Option<ToolRunJob>, Fault> {
        Ok(None)
    }
    /// 🎯️ Builds a job that honours the in-place retarget hooks (`ToolRunRetargetableJob`); the driver asks
    /// this first and falls back to `build_tool_run_job` on `None`.
    fn build_retargetable_tool_run_job(_request: ToolRunJobRequest<'_, Self>) -> Result<Option<Box<dyn ToolRunRetargetableJob<Self::Config, Self::Snapshot, Self::Mutation>>>, Fault> {
        Ok(None)
    }
    fn register_window_transient_owners(_registry: &mut WindowTransientOwnerRegistry) -> Result<(), Fault> {
        Ok(())
    }
    fn register_window_config_owners(_registry: &mut WindowConfigOwnerRegistry) -> Result<(), Fault> {
        Ok(())
    }
    /// 👆️ Selects a concrete attached window as the retained command's window-transient owner.
    /// The runtime validates the id and expected kind against the command's trusted ViewModel
    /// roster before it captures mutation authority for the current app and document.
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
    /// 🐢️ What one framework-owned interaction verb (`InteractionVerb`) dirties in THIS app,
    /// for the domains it actually touched — the app half of `dispatch_interaction_action`'s
    /// refresh scope. `None` means "not declared", and the framework then DERIVES the scope from the
    /// app's own surface declarations (`semio_framework::interaction_declared_refresh_scope`: the
    /// bodies of the window kinds that declare a touched domain, plus every panel body for the three
    /// verbs that move a selection), keeping the widest, always-correct answer
    /// ([`UiDirtyScope::Full`]) only when not even that is declared.
    ///
    /// 🌪️ Why this is a hook and not a constant: `interactionHover` fires on pointer motion, so a
    /// blanket `Full` makes every mouse move repaint every window body, every panel body, the
    /// utilities/tools/engagements rails, labels and measures — measured at 24 interaction
    /// ingresses and 3 whole-shell completions per 80 s lane, which is what a document mutation's
    /// own refresh pass then queues behind (ticket 26/09/02 `📓️2026-09-12-wave-B32-…md` §3.2).
    /// Only the app knows which of its bodies render a hover or a selection, so only the app can
    /// answer; the framework owns the verbs and the default.
    fn interaction_scope(_verb: InteractionVerb, _domains: &[&str]) -> Option<UiDirtyScope> {
        None
    }
    /// 🪞️ Whether the config rows `verb` publishes belong to its document edit: undoing that edit restores what they
    /// changed and redoing it applies them again, each only while the config still holds what the other left, so a later
    /// choice of the person stays. Kept in memory for this person's own edits, so it ends with the instance. A declaring
    /// verb publishes absolute setters that may be dropped cold. No verb declares it unless the app says so.
    fn config_follows_document_edit(_verb: &str) -> bool { false }
    /// 🧲️ Config rows published beside every document edit, computed from the document and config it edits: state that
    /// addresses the document by position follows the edit's mutations here, for every verb at once. A declaring verb of
    /// [`Self::config_follows_document_edit`] has them taken back and applied again by undo and redo.
    fn config_following_edit<'a>(_snapshot: &Self::Snapshot, _mutations: &mut dyn Iterator<Item = &'a Self::Mutation>, _config: &Self::Config, _document_id: &str) -> Vec<Self::ConfigMutation> {
        Vec::new()
    }
    /// 🪶️ Whether `verb` computes everything it publishes without reading the document, so a document edit that lands before
    /// its publication cannot make it wrong. Every other verb is refused `interactive-job.stale`, which its host answers by
    /// running it again on the edited document. No verb declares it unless the app says so.
    fn command_ignores_document(_verb: &str) -> bool { false }
    /// ⏳️ What a typed operation's progress change or retirement dirties in THIS app: the bodies that render
    /// `ArtifactView::operations`. Only the app knows which of its bodies show them, so the default refreshes
    /// nothing — an operation's progress never widens the dirty scope its own result declared.
    fn operation_progress_scope() -> UiDirtyScope {
        UiDirtyScope::None
    }
    /// 🏁️ The number of completed units at which `tool_id` is done, so the progress caption reads as a percentage; `None` counts units.
    fn operation_progress_total(_tool_id: &str) -> Option<u64> {
        None
    }
    /// 📨️ The typed command this app answers a [`HostEvent`] with: the runtime dispatches it to the event's window
    /// through the ordinary typed pipeline, and a command that edits no store is never a history row. `None` (the
    /// default) ignores the event.
    /// 📏️ Quotes the boxed domain command and payload without constructing it; the runtime adds its own custody headers.
    fn host_event_demands(_event:&HostEvent)->Option<semio_framework_value::RetirementDemand>{None}
    fn host_event(_event: &HostEvent) -> Option<Self::Command> {
        None
    }
    /// 🧳️ Builds one operation owner retained by the concrete VCS app instance. The owner is
    /// never process-global and closes only after every mounted typed command has retired.
    fn build_instance_operation_owner() -> Box<dyn ArtifactInstanceOperationOwner> {
        Box::new(EmptyArtifactInstanceOperationOwner)
    }
    /// 🏗️ Builds one payload-owning operation for an explicitly registered app factory. Returning
    /// `None` is fail-closed; the framework never substitutes its bounded-first-step factory.
    fn build_tool_job(_request:&mut Option<ArtifactOwnedToolJobRequest<Self>>,_output:&mut Option<semio_framework::ErasedToolJob>,_construction:&mut semio_framework_job::OriginalConstructionAdmission,_cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"registered app tool lacks its original source-preserving producer").into())
    }
    /// 🎯️ The one reducer pass of every tool declared `ToolExecutionShape::BoundedOneShot`; an app that declares no such tool never receives the call, so the default refuses.
    fn bounded_one_shot_reduce(_input:&crate::tool_contract::ArtifactBoundedOneShotInputs<'_,Self>)->ArtifactMutationOutcome<Self::Mutation,Self::ConfigMutation,Self::DraftMutation>{
        Err(plugin_sdk_fault("app declares no bounded one-shot reducer"))
    }
    /// 🧭️ Builds a persistent producer/import job for one explicitly registered reserved route.
    /// The empty default grants no route authority and never calls legacy monolithic hooks.
    fn build_reserved_tool_job(_request:&mut Option<ArtifactReservedToolJobRequest<Self>>,_body:&mut Option<Box<dyn crate::tool_contract::ArtifactReservedJob+Send>>,_construction:&mut semio_framework_job::OriginalConstructionAdmission,_cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"registered reserved app route lacks its original producer").into())
    }
    /// 🎞️ Builds the registered format producer for a picked Original file (`ArtifactReservedToolInput::OriginalPicker`);
    /// the reserved preparation routes every picker input here instead of [`Self::build_reserved_tool_job`].
    fn build_original_picker_job(
        _request: &mut Option<ArtifactReservedToolJobRequest<Self>>,
        _body: &mut Option<Box<dyn crate::tool_contract::ArtifactReservedJob+Send>>,
        _construction: &mut semio_framework_job::OriginalConstructionAdmission,
        _cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        Err(semio_framework_value::ValueError::literal(
            semio_framework_value::ValueRefusalKind::UnsupportedOwner,
            "This editor has no registered Original picker format",
        ).into())
    }

    /// 🔗️ Borrows ArtifactLink JSON for a port whose producer accepts a resolved Pack.
    fn media_export_link<'a>(_port: &str, _variant: u32, _window: &'a crate::media_contract::WindowConfigBorrow<'_>) -> Result<Option<&'a str>, semio_framework_value::ValueError> {
        Ok(None)
    }

    fn build_media_export_job(_request:&mut Option<ArtifactMediaExportJobRequest<Self>>,_body:&mut Option<Box<dyn crate::tool_contract::ArtifactReservedJob+Send>>,_construction:&mut crate::media_contract::MediaConstruction,_cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"registered media output lacks its concrete source-preserving producer").into())
    }

    /// 🧬️ Installs the exact domain-owned catalog and nested retirement factories for
    /// retained envelope decode. `None` grants no decoder authority.
    fn build_envelope_decode_owner_bundle() -> Option<store::os_store::owned_schema_decode::ArtifactEnvelopeDecodeOwnerBundle<Self::Snapshot, Self::Mutation>> {
        None
    }

    /// 🔐️ Supplies the exact snapshot/mutation/store disposal catalog used by document
    /// replacement and close. Framework-owned by default, paired with
    /// [`Self::build_document_store_disposer`]'s default: that disposer drives the store's
    /// installed owner catalog, so a default disposer over no catalog faulted every close with
    /// `artifact store has no owner-supplied bounded disposer`. `None` keeps both routes fail closed.
    fn document_store_owners_source_demands()->Result<RetirementDemand,ValueError>{store::os_store::document_store_owners::bounded_artifact_store_owners_shared_semantic_source_demands::<Self::Snapshot,Self::Mutation,store::ColdMutationApplyFactory<Self::Snapshot,Self::Mutation>>(semio_framework_value::retained_clone::RetainedCloneBirthDemand{capacity_bytes:0,depth:0},0)}
    /// 🪪️ The one operation wire of every document Store of this app: live ingress and every replacement catalog install it, so persisted history replays through the vocabulary's own codec; a vocabulary's own conflict target stays, otherwise the whole document is the target.
    fn persisted_operation_wire() -> store::ArtifactOperationWire<Self::Mutation> {
        let wire = <Self::Mutation as store::ArtifactPersistedOperation>::install_persisted_receiving(store::ArtifactOperationWire::semantic::<Self::Snapshot>().with_batch_digest());
        if wire.original_target.is_some() { wire } else { wire.with_original_target(store::whole_document_target::<Self::Mutation>) }
    }

    /// 🏛️ Every document Store catalog of this app, live or replacement, carries the persisted operation wire and keeps the catalog's own original message admission: the catalog's wire source is authoritative when it installs.
    fn persisted_document_store_owners(grant: RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Self::build_document_store_owners(grant).map(|built| built.map(|(mut owners, progress)| { let (birth, admission) = (owners.operation_wire.original_message_birth, owners.operation_wire.original_message_admission); owners.operation_wire = Self::persisted_operation_wire(); owners.operation_wire.original_message_birth = birth; owners.operation_wire.original_message_admission = admission; (owners, progress) }))
    }

    fn build_document_store_owners(grant: RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(store::os_store::document_store_owners::bounded_artifact_store_owners_with_shared_semantic_preparation(grant, semio_framework_value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 }, 0, store::ColdMutationApplyFactory::<Self::Snapshot, Self::Mutation>::default))
    }

    /// ⚙️ Supplies exact config snapshot/mutation/store retirement authority, framework-owned by
    /// default beside [`Self::build_config_store_disposer`].
    fn config_store_owners_source_demands()->Result<RetirementDemand,ValueError>{store::os_store::document_store_owners::bounded_artifact_store_owners_shared_semantic_source_demands::<Self::Config,Self::ConfigMutation,store::ColdMutationApplyFactory<Self::Config,Self::ConfigMutation>>(semio_framework_value::retained_clone::RetainedCloneBirthDemand{capacity_bytes:0,depth:0},0)}
    fn build_config_store_owners(grant: RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Config, Self::ConfigMutation>, RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Config, Self::ConfigMutation>>> {
        Some(store::os_store::document_store_owners::bounded_artifact_store_owners_with_shared_semantic_preparation(grant, semio_framework_value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 }, 0, store::ColdMutationApplyFactory::<Self::Config, Self::ConfigMutation>::default))
    }

    /// 📝️ Supplies exact draft snapshot/mutation/store retirement authority, framework-owned by
    /// default beside [`Self::build_draft_store_disposer`].
    fn draft_store_owners_source_demands()->Result<RetirementDemand,ValueError>{store::os_store::document_store_owners::bounded_artifact_store_owners_source_demands::<Self::Draft,Self::DraftMutation>()}
    fn build_draft_store_owners(grant: RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Draft, Self::DraftMutation>, RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Draft, Self::DraftMutation>>> {
        Some(store::os_store::document_store_owners::bounded_artifact_store_owners::<Self::Draft, Self::DraftMutation>(grant))
    }

    /// 🛂️ Supplies the app-owned retained semantic preparation authority for one
    /// document mutation. `None` is an explicit fail-closed publication denial.
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        None
    }

    /// 🌀️ Supplies the app-owned retained semantic preparation authority for one
    /// config mutation. Generic config mutation replay is never substituted.
    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        None
    }

    /// 🌁️ Supplies the app-owned retained semantic preparation authority for one
    /// draft mutation. Generic draft mutation replay is never substituted.
    fn build_draft_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Draft, Self::DraftMutation>>> {
        None
    }

    /// 🔗️ Supplies retained shared-live presence preparation. Absence denies the lane.
    fn build_presence_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Presence, Self::PresenceMutation>>> {
        None
    }

    /// 🏡️ Supplies retained local-only transient preparation. Absence denies the lane.
    fn build_transient_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Transient, Self::TransientMutation>>> {
        None
    }

    /// 🛌️ Supplies exact bounded retirement for a displaced local presence root. The framework
    /// owns this lane by default (`bounded_presence_root_retirement_factory`) — an app that wants
    /// its own paging overrides it, but none has to declare one to be allowed to READ its own
    /// presence.
    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin_decl_views::presence_retirement::bounded_presence_root_retirement_factory::<Self::Presence>())
    }

    /// 🌂️ Supplies exact bounded retirement for a displaced transient root.
    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin_decl_views::transient_retirement::shared_transient_local_root_retirement_factory::<Self::Transient>())
    }

    /// ✔️ Begins the app's retained semantic-validation/replay/store-construction job — framework-owned by
    /// default, paired with [`Self::build_document_store_owners`]' bounded default, so every whole-document load
    /// (Import Document, example switch, archive restore) can replace the store; an app with its own owner catalog
    /// supplies its own job. Rejection returns the exact completed envelope and grants no replacement authority.
    #[expect(clippy::result_large_err, reason = "Unavailable initialization returns the original completed envelope; boxing the refusal would change its retained ownership boundary.")]
    fn build_document_store_initialization_job(
        envelope: ArtifactEnvelope<Self::Snapshot, Self::Mutation>,
        operation: semio_framework_job::OperationId,
        generation: semio_framework_job::Generation,
        actor: ActorId,
    ) -> ArtifactInitializationAdmission<Self::Snapshot, Self::Mutation> {
        Ok(bounded_document_store_initialization_job::<_,_,AppDocumentStoreOwnerProducer<Self>>(envelope, Self::DOCUMENT_SCHEMA, operation, generation, actor))
    }

    /// 📐️ Quotes the concrete replay initializer and its one cancellation-signal allocation.
    fn original_genesis_initializer_demand() -> RetirementDemand {
        let mut demand=store::ArtifactStoreReplayInitializer::<Self::Snapshot,Self::Mutation,AppDocumentStoreOwnerProducer<Self>>::awaiting_envelope_birth_demands();
        demand.capacity_bytes+=semio_framework_value::shared_retirement_allocation_bytes::<std::sync::atomic::AtomicBool>();
        demand
    }

    /// 🌱️ Enters the canonical replay initializer with an already-admitted genesis envelope.
    fn build_original_genesis_initializer(
        envelope: ArtifactEnvelope<Self::Snapshot,Self::Mutation>,
        operation: semio_framework_job::OperationId,
        generation: semio_framework_job::Generation,
        actor: ActorId,
    ) -> semio_plugin_store_lifecycle::store_lifecycle::ArtifactStoreInitializationJob<Self::Snapshot,Self::Mutation> {
        bounded_document_store_initialization_job::<_,_,AppDocumentStoreOwnerProducer<Self>>(envelope,Self::DOCUMENT_SCHEMA,operation,generation,actor)
    }

    /// 📦️ Enters the quoted replay initializer before receiving the original archive owners.
    fn build_original_archive_initializer(
        actor: ActorId,
        operation: semio_framework_job::OperationId,
        generation: semio_framework_job::Generation,
    ) -> semio_plugin_store_lifecycle::store_lifecycle::ArtifactStoreInitializationJob<Self::Snapshot,Self::Mutation> {
        semio_plugin_store_lifecycle::store_lifecycle::ArtifactStoreInitializationJob::new(Box::new(
            store::ArtifactStoreReplayInitializer::<Self::Snapshot,Self::Mutation,AppDocumentStoreOwnerProducer<Self>>::awaiting_envelope(Self::DOCUMENT_SCHEMA,operation,generation,actor),
        ))
    }

    /// ⚛️ Revalidates domain-owned publication authority in the atomic replacement branch.
    fn validate_document_store_publication(token: &DocumentStorePublicationToken, live: DocumentStoreLivePublication) -> Result<(), Fault> {
        token.validate_live(live)
    }

    /// 🌃️ The five bounded close lanes `VcsArtifactApp`'s ladder drives
    /// (`drive_artifact_owned_disposer`, lanes 0–4) are FRAMEWORK-owned by default, the same way
    /// the presence retirement lane below is. Each default is built from the app's own
    /// associated types — there is nothing app-specific in any of them — and an app that wants
    /// its own paging still declares one, because these are defaults, not replacements.
    ///
    /// 🪦️ They were `None`, which `drive_artifact_owned_disposer` turns into
    /// `interactive-job.close-owned-disposer-missing`: an app that declared no disposer could
    /// not be CLOSED at all. Measured on 2026-09-22 (ticket 26/09/18 slices TC3e §7a, TC4 §3):
    /// 229 of the 298 editor/viewer impls under `✏️s/🔌️plugins` sat on that fail-closed default,
    /// and it is what killed the first three-package trusted-catalog bootstrap — the `codec`
    /// resolver constructs EVERY app of a bundle to read its schema and closes each one it
    /// rejects, so one undeclared disposer anywhere in a package refuses the whole publication.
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

    /// 🏁️ The peer half of the same lane, framework-owned by the same default.
    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin_decl_views::presence_retirement::bounded_presence_root_retirement_factory::<Self::Presence>())
    }

    fn build_transient_store_disposer() -> ArtifactDisposal<store::TransientStore<Self::Transient, Self::TransientMutation>> {
        Some(bounded_transient_store_disposer::<Self::Transient, Self::TransientMutation>())
    }
    /// 🌄️ Stable document schema id — prefer this over `artifact_schema(&self)`.
    const DOCUMENT_SCHEMA: &'static str;
    /// 📚️ Document body for `setActiveExample` when this app did not declare that action.
    /// `None` means there is no catalogue. `Some(Ok(body))` is DSL or JSON. An empty id requests an unseeded document.
    fn catalogue_example_document(_example_id: &str) -> Option<Result<String, Fault>> {
        None
    }
    /// 👁️✏️ Contract §2.3: `VcsArtifactApp` reads this to decide whether to reject the
    /// eight mutating verbs (see `VIEWER_REJECTED_ACTION_IDS`) with `viewer.read-only`. Defaults
    /// to `Editor` so every pre-surfaces direct `ArtifactApp` impl (hand-written, `document_app`)
    /// keeps its existing full-mutation behavior untouched; `EditorApp<E>`/`ViewerApp<V>` override
    /// it from `E::ROLE`/`V::ROLE` (contract §2.1).
    const ROLE: AppRole = AppRole::Editor;
    type Snapshot: ::semio_os_kernel::StoreState + PartialEq + semio_framework_value::ToValue + semio_framework_value::retirement::RetireOwned + Send + Sync + pack::snapshot::ArtifactPack + pack::snapshot::ArtifactPackMetadata + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + semio_framework_schema_composition::ArtifactCompositionFields + 'static;
    /// 🧵️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (design-abi.md §4): `+ 'static` added to the
    /// three mutation lanes below — every real impl was ALREADY effectively 'static (a plain
    /// owned enum/struct crossing the wasm component boundary via `OpBinary`; none of the ~30
    /// plugins declares a borrowed lifetime on any of these), but nothing forced the compiler to
    /// KNOW that until now: `⚛️reactor::spawn_task`'s `AsyncTask<M, C, D>` future must outlive
    /// the synchronous `dispatch_emit` call that spawns it, which needs `M/C/D: 'static` provable
    /// from `A: ArtifactApp` alone — the associated type itself, not merely `A`.
    ///
    /// 🏷️ `SemanticMutation` (design §16.2): every document operation labels itself in every shell locale through its
    /// leaf (`MutationKind::label`), so a history row, the history-edit editor and a tool-transaction row are never the
    /// operation's text line — `#[derive(Mutations)]` is the one way an aggregate answers it.
    type Mutation: ::semio_os_kernel::StoreMutationFor<Self::Snapshot> + store::ArtifactPersistedOperation + Clone + ::protocol::ColdMutation<Self::Snapshot> + protocol::SemanticMutation<Self::Snapshot> + store::ArtifactCanonicalJsonTree + PartialEq + semio_framework_value::retirement::RetireOwned + Send + ::protocol::OpText + ::protocol::OpBinary + 'static;
    type Config: Clone + Default + PartialEq + semio_framework_value::ToValue + semio_framework_value::FromValue + semio_framework_value::retirement::RetireOwned + Send + Sync + store::ConfigRecord + ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + 'static;
    type ConfigMutation: Clone + ::protocol::ColdMutation<Self::Config> + ::protocol::Mutation<Self::Config> + store::ArtifactCanonicalJsonTree + PartialEq + semio_framework_value::retirement::RetireOwned + Send + ::protocol::OpText + ::protocol::OpBinary + ::replication::OpBinaryReceiving + 'static;
    /// 🧲️ Volatile draft snapshot — use {@link NoDraft} when the app has no draft lane.
    type Draft: Clone + Default + PartialEq + semio_framework_value::ToValue + semio_framework_value::FromValue + semio_framework_value::retirement::RetireOwned + Send + Sync + pack::snapshot::ArtifactDsl + ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + 'static;
    /// 🏪️ Draft-lane operations applied to {@link store::DraftStore}.
    type DraftMutation: Clone + ::protocol::ColdMutation<Self::Draft> + ::protocol::Mutation<Self::Draft> + store::ArtifactCanonicalJsonTree + PartialEq + semio_framework_value::retirement::RetireOwned + Send + ::protocol::OpText + ::protocol::OpBinary + ::replication::OpBinaryReceiving + 'static;
    /// 👥️ Shared live presence — use {@link NoPresence} when the app has no shareable live state.
    type Presence: Clone + Default + PartialEq + semio_framework_value::ToValue + semio_framework_value::FromValue + semio_framework_value::retirement::RetireOwned + Send + Sync + pack::snapshot::ArtifactDsl + ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + store::ArtifactPresenceSnapshot + 'static;
    /// 🔤️ Presence-lane operations applied to the app's typed presence snapshot.
    type PresenceMutation: Clone + ::protocol::ColdMutation<Self::Presence> + ::protocol::Mutation<Self::Presence> + PartialEq + semio_framework_value::retirement::RetireOwned + Send + ::protocol::OpText + ::protocol::OpBinary + 'static;
    /// 🫧️ Ephemeral LOCAL-ONLY UI state — use {@link NoTransient} when the app has none.
    /// The fourth and last state mechanism; see `NoTransient`'s doc for how it differs from a
    /// draft (which is ephemeral *artifact* content, not UI state).
    type Transient: semio_framework_value::retirement::RetireOwned + Clone + Default + PartialEq + semio_framework_value::ToValue + semio_framework_value::FromValue + Send + Sync + pack::snapshot::ArtifactDsl + ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + 'static;
    /// 🌅️ Transient-lane operations applied to {@link store::TransientStore}.
    type TransientMutation: Clone + ::protocol::ColdMutation<Self::Transient> + ::protocol::Mutation<Self::Transient> + PartialEq + semio_framework_value::retirement::RetireOwned + Send + ::protocol::OpText + ::protocol::OpBinary + 'static;

    /// 🎮️🫧️ The two EPHEMERAL lanes this command touches — presence (shared) and
    /// transient (local-only UI). Separate from `handle` because neither lane has an op log, an
    /// undo group, or a failure mode: they are applied unconditionally and cannot fail, so
    /// folding them into `handle`'s `Result<Emit, Fault>` would misrepresent them.
    ///
    /// Defaults to emitting nothing. An app-owned job invokes this from its measured, cancellable
    /// worker stage and transfers the result to its completion; dispatch never invokes it.
    async fn ephemeral(_command: &Self::Command, _doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _presence: &PresenceView<'_, Self::Presence>, _transient: &TransientView<'_, Self::Transient>) -> EphemeralEmit<Self> {
        EphemeralEmit::default()
    }
    /// 🔢️ B1: this app's closed, typed command enum — the SOLE dispatch surface for
    /// `handle` below, replacing the deleted stringly-typed `handle_action`/`handle_command`/
    /// `handle_typed_command` trio. Decoded off the wire once, by `VcsArtifactApp::dispatch_typed_command`,
    /// via `OpBinary::decode_op`; framework-reserved verbs (undo/redo/checkpoint/alternative/clipboard/
    /// revert/history-filter/noteShellCommand) never reach here — the wrapper intercepts those itself
    /// (see `VcsArtifactApp::dispatch_framework_action`) since they are host mechanics, not app behavior.
    type Command: ::protocol::OpBinary + semio_framework_value::retirement::RetireOwned + Send + Sync + 'static;

    async fn config_schema() -> &'static str {
        "config.empty"
    }
    fn reference_birth() -> Option<crate::ReferenceArtifactAppBirth<Self::Snapshot>> { None }
    async fn initial_config() -> Self::Config {
        Self::Config::default()
    }
    /// 🏠️ Resolves a host-owned control-plane action directly to one event-sourced
    /// configuration mutation. App interaction commands remain on the retained tool-operation
    /// path; hidden host catalogue publication does not impersonate an interactive reducer.
    fn original_host_configuration(_action:&str)->Option<&'static semio_plugin_decl_emission::OriginalHostConfigurationDeclaration<Self::ConfigMutation>>{None}
    /// ⌨️ The original typing algebra keeps independent deliveries separate unless the app declares a bounded fold.
    fn original_typing_fold() -> crate::tool_contract::OriginalTypingFoldPolicy<Self::Mutation> {
        crate::tool_contract::OriginalTypingFoldPolicy::Split
    }
    /// 🪧️ The label, in every shell locale, of the entity `id` (one of `kinds`, the reference's declared entity kinds)
    /// in `snapshot` — what a history-edit reference chip reads instead of the raw id. `None` shows the id as data.
    fn entity_label(_snapshot: &Self::Snapshot, _kinds: &[String], _id: &str) -> Option<LocalizedLabel> {
        None
    }
    /// 🖱️ The entity id one selected row `row` of a reference input's interaction domain names for an input of entity
    /// `kinds` — what a history edit's "Use selection" drafts (design §16.4). `None` drops a row the input cannot name.
    /// The default is the row id itself. A composite row can also provide one sibling reference update, which is
    /// applied and validated atomically with the selected value against the current draft.
    fn selection_reference_id(_snapshot: &Self::Snapshot, _kinds: &[String], row: &str, _path: &str, _draft: &semio_framework_value::DslValue) -> Option<(String, Option<(String, String)>)> {
        Some((row.to_string(), None))
    }
    /// 🍃️ The leaf kinds (`SemanticDescriptor::kind`, e.g. `"drag-selection"`) that state the intent of a transaction the
    /// tool `tool` (the stamped `TransactionRef.tool`, `<appId>#<toolId>`) commits (design §19.1): its history row is
    /// labelled by the first of its operations of one of these kinds instead of its first operation, so a gesture whose
    /// support leaves come first still reads as what the user did. Empty (the default): the first operation labels it.
    fn tool_intent_kinds(_tool: &str) -> &'static [&'static str] {
        &[]
    }
    /// 📢️ The localized notice of every fault code this app's guest refuses with (design §20.12): `(code, label)`, the code
    /// `<app>.<area>.<name>`, the label complete in every locale × terminology with `{name}` placeholders filled from
    /// `Fault.params`. Stamped into `AppDefinition::fault_notices` at registration (validated there) and resolved by both
    /// shells after the framework's own table. Empty (the default): the app declares no notices.
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        &[]
    }
    async fn initial_draft() -> Self::Draft {
        Self::Draft::default()
    }
    /// ❤️ B1: the pure heart of the app — a total, side-effect-free function from
    /// `(command, document, config, draft, engines)` to an {@link Emit}. No `&mut self`.
    /// `engines` is the host-owned {@link EngineHandles} bag (empty until WIT engine-derive/read
    /// is threaded through exchange).
    async fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        interaction: &InteractionView<'_>,
        view_state: Option<&ViewModel>,
        draft: &DraftView<'_, Self::Draft>,
        engines: &EngineHandles,
    ) -> ArtifactMutationOutcome<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>;
    /// 🏷️ `command`'s action/command id string — used for command-log labeling and
    /// `AppActionRegistry` kind-discipline lookup (`View`/`🐚️Shell`-kind must not emit
    /// `artifact_mutations`; `VcsArtifactApp::dispatch_typed_command_inner` enforces this when the
    /// registry has a matching declaration). Default: `"typed-command"` for every command (correct but
    /// generic — an app that wants per-command labels/kind-discipline overrides this to match the id
    /// the command was declared under in its `AppDefinition`, e.g. via `.operation`/`.view_action`).
    async fn command_id(_command: &Self::Command) -> &'static str {
        "typed-command"
    }
    /// 🌉️ Builds this app's typed `Command` from a host action id + JSON args — the bridge
    /// the React/wgpu shells still speak (`{action,args}`) until every call site sends `OpBinary`
    /// bytes directly. Default rejects (same error as the pre-bridge `dispatch_action` arm); apps
    /// that the shells drive must override this so chrome actions reach `handle`.
    /// 🏭️ The declared native producer owns original action arguments, command birth and exact operation wire; absent a hand-written one, the declared `command_from_action` bridge feeds the generic OpBinary producer.
    fn original_action_command_producer()->Option<&'static dyn crate::tool_contract::ArtifactOriginalCommandProducerFactory<Self::Command>>{crate::tool_contract::declared_action_command_bridge::<Self>()}
    async fn command_from_action(action: &str, _args: &mut Option<DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        Err(Fault::new(
            FaultOrigin::App,
            FaultCode::new("app.command.unsupported"),
            format!("action '{action}' is not a framework-reserved action (history/clipboard/revert/filter/noteShellCommand) — app actions are dispatched exclusively through the typed command channel now (see `dispatch_typed_command`)"),
        ))
    }
    /// 🧓️ The agent lane's fill for an omitted [`ActionArgDef::target_revision`] argument: the token the rendered
    /// binding of the target `args` address carries in `doc` right now, or `None` when this app resolves no such target —
    /// the agent lane then refuses the call by name. The shell lanes never call it (ticket 26/09/23, G12 session 14c).
    async fn agent_target_revision(_action: &str, _args: &DslValue, _doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Option<String>, Fault> {
        Ok(None)
    }

    /// 🧮️ This app's typed configuration spec — empty (the default) means "no configuration options."
    async fn config_spec() -> ConfigSpec {
        ConfigSpec::empty().await
    }
    /// 📏️ The most bytes one staged file import of `action` may reassemble; an app raises or lowers it per action.
    fn import_maximum_bytes(_action: &str) -> usize {
        semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES
    }
    /// 📋️ The `MediaType` this app copies fragments as and accepts pastes of by default — `None` (the
    /// default) means this app doesn't participate in the clipboard mechanism, and `VcsArtifactApp`'s
    /// injected `copy`/`cut`/`paste` actions silently no-op. Override alongside `copy_fragment`/
    /// `cut_operations`/`paste_operations`.
    async fn clipboard_media_type() -> Option<MediaType> {
        None
    }
    /// 🙆️ Every `MediaType` this app accepts a paste of — defaults to just `clipboard_media_type()`.
    /// Override to additionally accept fragments copied from a compatible sibling app (e.g. puzzle
    /// accepting a block kind-definition fragment as a catalog merge).
    async fn clipboard_accepts() -> Vec<MediaType> {
        Self::clipboard_media_type().await.into_iter().collect()
    }
    /// 🌆️ Builds a `ClipboardFragment` from the current selection. Called by `VcsArtifactApp`'s
    /// injected `copy` and `cut` actions; `cut` additionally calls `cut_operations`. Default: always
    /// empty (apps that don't override `clipboard_media_type` never reach here in practice, since the
    /// interception only calls this when a media type is declared).
    async fn copy_fragment(_doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _interaction: &InteractionView<'_>) -> Result<ClipboardFragment, ClipboardError> {
        Err(ClipboardError::EmptySelection)
    }
    async fn cut_operations(_doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _interaction: &InteractionView<'_>) -> Vec<Self::Mutation> {
        Vec::new()
    }
    /// 🕹️ This app's `InteractionTopology` for the CURRENT document/config — one `DomainTopology`
    /// per domain whose `HierarchyProvider::Topology` the app itself supplies (a DAG, scene graph,
    /// AST parent chain, …). Default: empty (correct for `Flat`/`UiTree`/`PathDelimited` domains,
    /// which `VcsArtifactApp` derives itself — see `resolve_domain_topology`); an app that declares
    /// any `HierarchyProvider::Topology` domain MUST override this or that domain's transitive
    /// hover/select and range-selection degrade to single-target (an empty topology contains no
    /// node, so `DomainTopology::descendant_closure`/`index_of` find nothing).
    async fn interaction_topology(_doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<protocol::InteractionTopology, ValueError> {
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
    /// 🌱️ Chooses the initial local selection after a document opens.
    fn document_open_selection() -> Option<fn(&Self::Snapshot) -> Option<semio_plugin_decl_emission::InteractionWrite>> {
        None
    }
    /// 📋️ The whole emission of one `copy`, `cut` or `paste` against the given document and selection — what the agent lane
    /// previews, carrying the copied fragment in its result instead of writing any clipboard. Default: nothing.
    fn clipboard_emit(_verb: &str, _args: Option<&semio_framework_value::DslValue>, _doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _interaction: &protocol::InteractionState, _locale: Option<semio_ui_locale::Locale>) -> Result<semio_plugin_decl_emission::Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, Fault> {
        Ok(semio_plugin_decl_emission::Emit::default())
    }
    async fn paste_operations(_doc: &ArtifactView<'_, Self::Snapshot>, _fragment: &ClipboardFragment, _placement: &PastePlacement) -> Result<Vec<Self::Mutation>, ClipboardError> {
        Ok(Vec::new())
    }
    /// 🛍️ This app's STATIC catalogue payload as canonical JSON — the whole registered operator /
    /// palette catalogue a node-graph-backed app offers. It is published ONCE per app instance on the
    /// reserved `framework.section.catalogue` retained surface (`semio_framework::UiRefreshSection::Catalogue`),
    /// hash-conditional like every other reserved section, and referenced from a scene by operator kind
    /// id only. It deliberately does NOT ride on `NodeGraphScene`: the payload is ~100 KB with the real
    /// `brep`/`math` operator sets installed, three times `ui_contract::UI_FIXED_BYTES`, so embedding it
    /// per surface made every node-graph window unrenderable (ticket 26/09/09/PROCEDURAL-3D-END-TO-END §3.1).
    /// Default: `"{}"` — an app with no catalogue.
    async fn app_catalogue_json() -> String {
        String::from("{}")
    }
    /// ⏱️ Background work the host should dispatch after this pass. `view` is the host's own
    /// attached-window roster — the ONLY place an app can learn which concrete window instance owns
    /// a window-scoped self-dispatch chain, so an armed `Effect::DispatchAction` can carry that
    /// window's id in its `args` instead of landing on whichever window happens to be current
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END). `None` means no surface is mounted yet: an app
    /// with window-scoped work must arm NOTHING and wait for the first `Event::SurfaceVisible`.
    async fn pending_effects(_owner: &ArtifactInstanceOperationOwnerHandle, _doc: &crate::ArtifactPendingView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _view: Option<&ViewModel>) -> Vec<Effect> {
        Vec::new()
    }
    /// 🖼️ SEMANTIC-UI-CONTRACT-AND-RENDERER-FAMILY (`sdk-flip`, 26/08/20): return type flipped
    /// from `ui_wgpu::wgpu::UiNode` to `ui_runtime::ComponentTree` — the choke-point change every
    /// implementer of this trait must follow; see `📓️recipe-plugin.md` in this ticket's folder.
    async fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel) -> UiAssemblyResult<ComponentTree>;
    /// 🎭️ Renders against the same instance-retained operation owner used by typed jobs.
    async fn render_with_instance_operation_owner(
        owner: &ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &ViewModel,
    ) -> UiAssemblyResult<ComponentTree> {
        let _ = owner;
        Self::render(body_key, doc, cfg, view_state).await
    }
    /// 🧊️ Supplies the immutable local request snapshot used by retained reducers to render.
    ///
    /// 🕹️ `interaction` reads the framework-owned interaction mechanism (hover + selection) so a
    /// window can paint its own hovered/selected state instead of ever storing it again itself —
    /// see `26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM`.
    /// 🧳️ Retains query state under the original render identity until funded retirement.
    type RenderWork: semio_framework_value::retirement::RetireOwned + Send + 'static = ();
    fn uses_render_work(_body_key: &str) -> bool { false }
    /// 🪟️ Permits direct rendering of an explicit noncanonical override.
    fn allows_direct_render_override(_body_key: &str) -> bool { false }
    /// 🌬️ Retains only the original donor accepted for this exact window render work.
    fn receive_render_work_request(_work:&mut Self::RenderWork,_request:&mut Option<semio_framework::action_staging::StagedFormRequest>,_view:&ViewModel,_cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<()>,semio_framework_job::OriginalTurnFailure>{Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"staging.render-request-unsupported").into())}
    /// 🆕️ Creates only the work admitted and receipted by this original turn.
    fn begin_render_work(_body_key: &str, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Self::RenderWork>, semio_framework_job::OriginalTurnFailure> {
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "artifact did not declare retained render work").into())
    }
    /// ❓️ Quotes the next original query action before the scheduler lends its independent physical currencies.
    fn render_work_demand(_work:&Self::RenderWork,_maximum_body_bytes:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(Default::default())}
    /// 🎟️ Quotes one indivisible retained render action using all grant axes and fuel.
    fn render_work_turn_demand(
        _work: &Self::RenderWork, _maximum_body_bytes: usize,
    ) -> Result<Option<(semio_framework_job::OriginalConstructionDemand, u64)>, semio_framework_value::ValueError> {
        Ok(None)
    }
    /// 🪢️ Advances the same query owner; a completed tree remains private until retirement.
    async fn render_with_work_context(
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
        let _ = peers;
        Self::render_with_request_context(owner, body_key, doc, cfg, view_state, transient, interaction, cx).await
    }
    /// 👥️ A fingerprint of what the peers' presence lays over the document, `0` when nothing: a poll owes work when it moves.
    fn peer_overlay_fingerprint(_peers: &PresencePeersView<'_, Self::Presence>) -> u64 { 0 }

    /// 🔗️ Names one peer window whose configuration this render needs.
    fn linked_render_window<'a>(_body_key: &str, _view_state: &'a ViewModel) -> Option<&'a str> { None }

    /// 🪟️ Declares another attached window whose transient the body reads during rendering.
    fn render_window_transient_target<'a>(_body_key: &str, _view_state: &'a ViewModel) -> Option<(&'a str, &'static str)> { None }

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
        let rendered:crate::UiAssemblyResult<semio_ui_runtime::ComponentTree>=async{
        let _ = (transient, interaction);
        Self::render_with_instance_operation_owner(owner, body_key, doc, cfg, view_state).await

        }.await;
        rendered.map(Some).map_err(Into::into)
        }
    /// 🪟️ Keyed by window INSTANCE id — an app with two open instances of the same kind (e.g. split
    /// panes) returns one entry per instance so their chrome/options never collapse together. Apps with
    /// a single window kind and no splitting return `vec![kind_id]`-worth of entries either way.
    async fn window_engagements(_doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _view_state: &ViewModel) -> HashMap<String, WindowEngagement> {
        HashMap::new()
    }
    /// 📽️ Projects window chrome from the exact transient root captured for the addressed window.
    ///
    /// 🕹️ `interaction` is the SAME framework-owned hover/selection `render_with_request_context`,
    /// `window_measures_with_request_context` and `context_menu_with_request_context` already carry —
    /// window chrome is the fourth and last per-request projection, so an engagement HUD reports what
    /// the user actually picked (cad's "N selected") instead of a permanently empty local snapshot.
    /// Default discards it and falls through to `window_engagements`, exactly like every other twin.
    async fn window_engagements_with_request_context(
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &ViewModel,
        transient: &TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
    ) -> HashMap<String, WindowEngagement> {
        let _ = (transient, interaction);
        Self::window_engagements(doc, cfg, view_state).await
    }
    /// 🗝️ See `window_engagements` — same per-window-instance keying.
    async fn window_measures(_doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _view_state: &ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        HashMap::new()
    }
    /// 🌇️ `window_measures`' interaction-aware twin — the same per-window-instance chrome, plus the
    /// framework-owned hover/selection an option group needs to gate itself on what the user picked
    /// (e.g. puzzle3d's Brush "Placement" picker, which only exists for a hovered/selected vortex).
    /// Default discards `interaction` and falls through to `window_measures`, exactly like
    /// `render_with_request_context` does — see `26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM`.
    async fn window_measures_with_request_context(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel, transient: &TransientView<'_, Self::Transient>, interaction: &InteractionView<'_>) -> HashMap<String, Vec<WindowMeasure>> {
        let _ = (transient, interaction);
        Self::window_measures(doc, cfg, view_state).await
    }
    /// 🛠️ Keyed by TOOL id (`AppDefinition.tools[].id`), not window instance — a tool's live options
    /// (e.g. puzzle3d fill's count slider) rendered in the mode-level tool panel rather than a
    /// window's utility-options rail. Reuses `WindowMeasure` as the shared control vocabulary; the
    /// `Group.active_utility_id` tag is simply unused for tool measures.
    async fn tool_measures(_doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _view_state: &ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        HashMap::new()
    }
    /// 🍔️ Answers an on-demand right-click menu request — the WIT `context-menu` export's SDK
    /// counterpart. Called fresh at right-click time (never cached, never part of `refreshUi`);
    /// `request.menu.id` names the target the host resolved (a `UiMenuRef` a plugin attached to a
    /// `UiNode`, or a scene-surface convention id like `"world3d"`/`"nodeGraph"`/`"window"`).
    /// Default: empty — the host falls through to the next outer menu layer (window/OS chrome),
    /// so apps that never attach a `menu` never need to override this. `registry` is this app's
    /// `AppActionRegistry` (the same one `VcsArtifactApp` enforces the actions contract with) —
    /// pass it to `Menu::of(registry, view_state)` to resolve labels/icons from declared `ActionDefinition`s in the call's axes
    /// instead of hand-building rows.
    async fn context_menu(_request: &ContextMenuRequest, _doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _view_state: &ViewModel, _registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
        Vec::new()
    }
    /// 🏞️ `context_menu`'s interaction-aware twin. `ContextMenuRequest.surface.selection` is
    /// CLIENT-supplied and only ever carries what that surface itself painted, so a granularity the
    /// surface does not model (a vortex marker, a target volume) never reaches a menu through it;
    /// `interaction` is the authoritative framework-owned selection for every declared domain.
    /// Default discards it and falls through to `context_menu` — see
    /// `26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM`.
    async fn context_menu_with_request_context(
        request: &ContextMenuRequest,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &ViewModel,
        interaction: &InteractionView<'_>,
        registry: &AppActionRegistry,
    ) -> Vec<ContextMenuItemSpec> {
        let _ = interaction;
        Self::context_menu(request, doc, cfg, view_state, registry).await
    }
    /// 🚀️ Initial mutations applied through normal dispatch right after the store is constructed —
    /// replaces the old `seed(&mut ArtifactStore)` direct-store-touch hook (ticket
    /// 26/08/12/ARTIFACTS-ONLY-PLUGIN-ARCHITECTURE M4: this was the only place an app touched a
    /// store directly; routing genesis mutations through the same `ArtifactCommand::Apply` path
    /// every user edit takes removes that exception). Default: no mutations — only apps whose
    /// fixture is itself a rich history (e.g. a history-UI demo/exerciser) need this — every
    /// program driven purely by user actions leaves it untouched.
    async fn genesis() -> Vec<Self::Mutation> {
        Vec::new()
    }

    /// 🌈️ This app's own config+presence schema descriptor, declared by
    /// `PluginBuilder::document_app` the moment this type is bound to a plugin (ticket
    /// 26/08/12/ARTIFACTS-ONLY-PLUGIN-ARCHITECTURE W1c: app-scope schema is keyed off `Self`, so the
    /// builder call that already names `Self` is the correct place to register it, not a plugin-root
    /// side callback). `None` (the default) means this app has no schema of its own — a plugin
    /// library with zero document apps, or a document app whose config truly has no dedicated facet.
    async fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        None
    }

    /// 🔌️ This app's typed media I/O surface — `None` (the default) means "declares no ports beyond
    /// the implicit document ports" (`media_ports` below still returns those two). Override to return
    /// a real `AppIo` (e.g. `shooting_engine::shooting_io()`) to declare extra workflow ports.
    async fn io() -> Option<AppIo> {
        None
    }
    /// 📄️ Declares the exact natural representation this app can both decode and encode.
    async fn natural_file_codec() -> Option<NaturalFileCodec> {
        None
    }
    /// 🧮 Maximum selected natural bytes when the app installs an original paged decoder.
    fn natural_file_paged_maximum_bytes() -> u32 { 0 }
    /// 📎️ The import actions that read a picked file through the paged natural source.
    fn file_actions() -> &'static [crate::FileActionSpec] { &[] }

    /// 💾️ Encodes genuine natural-format bytes; unsupported apps must keep the default refusal.
    async fn encode_natural_file(_snapshot: &Self::Snapshot) -> Result<Vec<u8>, MediaError> {
        Err(MediaError::NotImplemented)
    }
    /// 📂️ Decodes genuine natural-format bytes before the result enters the ordinary mutation lane.
    async fn decode_natural_file(_bytes: &[u8]) -> Result<Self::Snapshot, MediaError> {
        Err(MediaError::NotImplemented)
    }
    /// 🔁️ Judges the mutations of a rebasable operation against the document that moved meanwhile: `true` publishes them on it, `false` keeps the operation strict, a fault refuses it.
    fn admit_rebased_publication(_snapshot: &Self::Snapshot, _mutations: &[Self::Mutation], _locale: &str) -> Result<bool, Fault> { Ok(false) }

    /// 📥️ Declares one exact binary archive input independently of natural-file export.
    fn original_archive_media_type(_port: &str, _format_kind: &str) -> Option<semio_framework::MediaType> { None }

    /// 📦️ Donates an entirely funded producer without retaining the borrowed target or media.
    fn begin_original_archive_media(
        _target: OriginalMediaArchiveTarget<'_>, _media: &Media,
        _receiver: &mut Option<Box<dyn OriginalMediaArchiveProducer>>,
        _cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "archive input has no declared producer").into())
    }

    /// 🧷️ Declares an exact original text-wire binding for one non-document media input.
    fn accepts_original_structured_media(_port:&str,_schema:&str,_media_type:&MediaType)->bool{false}
    /// 🌊️ Declares this app's workflow ports — delegates to `Self::io().all_ports()` (implicit
    /// `document:in`/`document:out` plus any app-specific ports) when `io()` is overridden; an app that
    /// never overrides `io()` still gets no ports (matches the old `Vec::new()` default) since there is
    /// no document media type to synthesize the implicit pair from.
    async fn media_ports() -> Vec<MediaPortSpec> {
        match Self::io().await {
            Some(io) => io.all_ports().await,
            None => Vec::new(),
        }
    }
    /// 📤️ Pure export of the current document onto one declared output port — must not mutate
    /// anything. Called by both the UI (preview/export) and a headless runner (moving media along a
    /// workflow edge). Default: the whole document pack, base64-wrapped, for `"artifact:out"`;
    /// `MediaError::NotImplemented` for any other port (apps declaring extra output ports override
    /// this to handle them, falling through to `ArtifactApp::export_media`'s default via `_ =>` for
    /// `"artifact:out"` if desired).
    /// 🌀️ `io-async-signatures`: async signature, behaviourally unchanged body — see
    /// `ArtifactSerializer::serialize`'s doc comment for the ready-future guarantee.
    async fn export_media(port: &str, doc: &ArtifactView<'_, Self::Snapshot>) -> Result<Media, MediaError> {
        if port != "artifact:out" {
            return Err(MediaError::NotImplemented);
        }
        let media_type = Self::io().await.map_or(MediaType { class: MediaClass::Data, form: MediaForm::Value }, |io| io.artifact_media_type);
        let codec=<Self::Snapshot as store::os_store::serialization::ArtifactStoreSnapshot>::reference_snapshot_codec().ok_or(MediaError::NotImplemented)?;
        let bytes=(codec.encode)(doc.snapshot).map_err(|error|MediaError::Payload(port.to_string(),error.to_string()))?;
        Ok(Media { media_type, payload: MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } })
    }
    /// 📸️ Exports with the exact immutable transient snapshot captured for this request.
    async fn export_media_with_request_context(owner: &ArtifactInstanceOperationOwnerHandle, port: &str, doc: &ArtifactView<'_, Self::Snapshot>, transient: &TransientView<'_, Self::Transient>) -> Result<Media, MediaError> {
        let _ = (owner, transient);
        Self::export_media(port, doc).await
    }
    /// 🔟️ Translates an incoming media value on one declared input port into a document load — never a mutation, so an
    /// import writes no history row: it is the load/genesis path (`Effect::LoadDocument` over a fresh history), the same path a
    /// catalogue example takes. Default: decodes a `"artifact:in"` structured (base64 pack) payload, or a natural file through the
    /// app's codec; `MediaError::NotImplemented` for any other port.
    async fn import_media(port: &str, media: &Media, _doc: &ArtifactView<'_, Self::Snapshot>) -> ArtifactMutationOutcome<Self::Mutation, Self::ConfigMutation, Self::DraftMutation, MediaError> {
        if port == NATURAL_FILE_PORT {
            let codec = Self::natural_file_codec().await.ok_or(MediaError::NotImplemented)?;
            let bytes = natural_file_input_bytes(port, codec, media)?;
            let snapshot = Self::decode_natural_file(bytes).await?;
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
    /// 📼️ Cheap identity for one output port's current value, without serializing the payload.
    /// Default re-derives it from `export_media`; override when a fingerprint is derivable without
    /// materializing the full export (e.g. from a cached head edit id).
    /// 🌀️ `io-async-signatures`: async signature (delegates to the now-async `export_media`
    /// above, behaviourally unchanged otherwise).
    async fn media_fingerprint(port: &str, doc: &ArtifactView<'_, Self::Snapshot>) -> Result<MediaFingerprint, MediaError> {
        match Self::export_media(port, doc).await {
            Ok(media) => Ok(MediaFingerprint::of(&media)),
            Err(error) => Err(error),
        }
    }
}

/// 🏭️ Uses the surface's actual owner catalog for every native replay initialization.
struct AppDocumentStoreOwnerProducer<A>(std::marker::PhantomData<fn()->A>);
impl<A:ArtifactApp> store::os_store::document_store_owners::DocumentStoreOwnerProducer<A::Snapshot,A::Mutation> for AppDocumentStoreOwnerProducer<A>{
 fn source_demands()->Result<RetirementDemand,ValueError>{A::document_store_owners_source_demands()}
 fn admit_sources(grant:RetainedCloneGrant)->Result<(store::os_store::document_store_owners::DocumentStoreOwners<A::Snapshot,A::Mutation>,RetainedCloneProgress),store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<A::Snapshot,A::Mutation>>{
  A::persisted_document_store_owners(grant).unwrap_or_else(||Err(store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError{error:ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"surface did not supply its declared native document owner catalog"),owners:None,progress:Default::default()}))
 }
}
