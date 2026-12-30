//! 🏗️ Registered app construction and typed operation settlement: the reserved action factories, the app constructors and registries, the store constructor settlement, the typed operation receipts and settlement, the extension invocations and the registered app close. See [`super`].

use super::*;

/// 🧪️ Mounts the production shared reserved-action factories on an isolated harness bus.
pub fn register_framework_reserved_action_factories<A: ArtifactApp>(bus: &semio_framework::ActionBus, controller_id: &str) -> Result<(), semio_framework::Fault> {
    let mut registry = ArtifactToolFactoryRegistry::<A>::new(bus, controller_id);
    register_framework_reserved_factories(&mut registry)
}

/// 🧲️ Drives the media admission under one fixture source until the mounted operation is announced.
pub async fn import_media<P: PluginApp>(app: &mut P, port: &str, media: semio_framework::Media, meta: &ActionMeta, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework::kernel::InvocationResult, semio_framework_job::OriginalTurnFailure> {
    let mut media = Some(media);
    let fuel = OriginalFixtureCaller::turn_fuel();
    let (grant, _) = cx.original_turn_ceiling();
    for turn in 0..OriginalFixtureCaller::maximum_turns() {
        fixture_renew_turn(cx, fuel, grant)?;
        if cx.is_cancelled() || cx.should_yield() {
            break;
        }
        if let Some(result) = app.import_media(port, &mut media, meta, cx).await? { return Ok(result) }
        if turn == 0 {
            app.history_snapshot().await?;
            ensure_fixture_cancellation_issuer(app, cx)?;
        }
        app.maintenance_step(cx, fixture_mounted_policy().maintenance).map_err(semio_framework_job::OriginalTurnFailure::from)?;
    }
    Err(semio_framework_value::ValueError::new(
        semio_framework_value::ValueRefusalKind::WorkLimit,
        format!("fixture media import on {port} exceeded its authored turn bound: {}", app.typed_operation_diagnostic()),
    ).into())
}

/// 🧲️ Re-polls one pending-aware media consumption until it settles; refuses once its fixture scope is no longer funded.
pub async fn consume_media<P: PluginApp>(app: &mut P, port: &str, artifact: semio_plugin_document_media::MediaArtifact, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin_decl_app::MediaConsumption, semio_plugin_decl_app::MediaArtifactOperationFailure> {
    let mut artifact = Some(artifact);
    let fuel = OriginalFixtureCaller::turn_fuel();
    let (grant, _) = cx.original_turn_ceiling();
    for turn in 0..OriginalFixtureCaller::maximum_turns() {
        fixture_renew_turn(cx, fuel, grant)?;
        if cx.is_cancelled() || cx.should_yield() { break }
        if let Some(consumed) = app.consume_media(port, &mut artifact, cx).await? { return Ok(consumed) }
        if turn == 0 {
            app.history_snapshot().await?;
            ensure_fixture_cancellation_issuer(app, cx)?;
        }
        app.maintenance_step(cx, fixture_mounted_policy().maintenance).map_err(semio_framework_job::OriginalTurnFailure::from)?;
    }
    Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::WorkLimit, format!("fixture media consumption on {port} exceeded its authored turn bound: {}", app.typed_operation_diagnostic())).into())
}

/// 🚫️ Polls one media consumption under steps that fund no retained work: each must stay pending without decoding or taking its source; the funded polls then settle it.
pub async fn consume_media_refused_then_funded<P: PluginApp>(app: &mut P, port: &str, artifact: semio_plugin_document_media::MediaArtifact, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin_decl_app::MediaConsumption, semio_plugin_decl_app::MediaArtifactOperationFailure> {
    let original = artifact.data.len();
    let mut artifact = Some(artifact);
    let (mut refused, mut donated) = (0usize, false);
    let fuel = OriginalFixtureCaller::turn_fuel();
    let (grant, _) = cx.original_turn_ceiling();
    for turn in 0..OriginalFixtureCaller::maximum_turns() {
        fixture_renew_turn(cx, fuel, grant)?;
        if cx.is_cancelled() || cx.should_yield() { break }
        let mut polled = None;
        cx.with_retained_loan(semio_framework_value::RetainedCloneGrant::default(), |unfunded| {
            let mut poll = std::pin::pin!(app.consume_media(port, &mut artifact, unfunded));
            polled = Some(std::future::Future::poll(poll.as_mut(), &mut std::task::Context::from_waker(std::task::Waker::noop())));
            Ok(())
        })?;
        match polled.expect("the unfunded poll ran") {
            std::task::Poll::Ready(Ok(None)) => refused += 1,
            std::task::Poll::Ready(Ok(Some(_))) => panic!("an unfunded step settled its media consumption"),
            std::task::Poll::Ready(Err(failure)) => panic!("an unfunded step refused instead of staying pending: {failure:?}"),
            std::task::Poll::Pending => panic!("the fixture media consumption never suspends"),
        }
        if !donated { assert_eq!(artifact.as_ref().map(|source| source.data.len()), Some(original), "an unfunded step took its media source"); }
        if let Some(consumed) = app.consume_media(port, &mut artifact, cx).await? {
            assert!(refused > 0, "the funded step settled before any unfunded step was refused");
            return Ok(consumed)
        }
        donated = artifact.as_ref().map_or(true, |source| source.data.len() != original);
        if turn == 0 {
            app.history_snapshot().await?;
            ensure_fixture_cancellation_issuer(app, cx)?;
        }
        app.maintenance_step(cx, fixture_mounted_policy().maintenance).map_err(semio_framework_job::OriginalTurnFailure::from)?;
    }
    Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::WorkLimit, format!("fixture media consumption on {port} exceeded its authored turn bound: {}", app.typed_operation_diagnostic())).into())
}

/// 🪪️ A local-actor `ActionMeta` for test dispatch (`instance_id: 1`).
// 🚫️async: E1 pure constructor, called pervasively as `&meta("...")` — see R9.
pub fn meta(actor: &str) -> ActionMeta {
    ActionMeta { expected_document_revision:None, actor: actor.into(), instance_id: 1, view_state: None }
}

// 🏛️ 👁️✏️ W3 dissolution (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET): the two-
// generations-obsolete `assert_constitutional_crates`/`assert_taxonomy_components` gate (ticket
// 26/07/29/MOVE-APPS-INTO-S-PRODUCT-TREE-WITH-CONSTITUTIONAL-CRATES) hunted for a literal
// `🎛️apps/` directory next to a plugin's manifest dir and hard-`panic!`ked when none was found.
// Repo-wide grep confirmed zero callers (not even `Plugin::builder`, despite its own docstring's
// stale claim) — dead code whose ONE reachable branch would now panic unconditionally, since
// `🎛️apps` can never exist again. Deleted rather than retargeted: the shape it enforced (an
// app-root ⚙️engine, `constitutional-crate` slots) is itself retired by the ENGINELESS ticket and
// by this ticket's surface dissolution, and the same completeness duty is covered live by the
// TS-side `validateTaxonomyTree` (📇️registry/📜️script.ts) and `policyTaxonomyDirsBreaches` (root
// 📜️script.ts), both already surface-aware.

/// 🪣️ Publishes the framework's shared schema documents before a fixture app's manifest is authored, exactly as production app construction does ([`PluginRuntimeRegistry::publish_framework_schema_documents`]), so a command or input schema that `$ref`s a framework document resolves while the manifest is built. Idempotent.
pub fn publish_framework_schemas() {
    semio_plugin_decl_registry::artifact_registration::PluginRuntimeRegistry::publish_framework_schema_documents().expect("the OS's own schema documents never conflict");
}

/// 🧬️ A registry-less wrapper (`VcsArtifactApp::new`) for store-only tests. UI and typed
/// command dispatch fail closed until a real registry and exact factory are supplied.
pub async fn new_app<A: ArtifactApp + Default>(actor: protocol::ActorId, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> VcsArtifactApp<A> {
    publish_framework_schemas();
    let mut app = VcsArtifactApp::new(A::default(), actor, mounted_policy, identity).await.expect("the reference snapshot births");
    settle_store_constructor(&mut app, mounted_policy);
    app
}

/// 🧬️ A registry-backed wrapper carrying `manifest`'s real `AppActionRegistry` — needed whenever a
/// test must exercise declared-arg defaults/required-arg enforcement or View/Shell kind discipline.
pub async fn new_app_with_registry<A: ArtifactApp + Default>(manifest: fn() -> App, actor: protocol::ActorId, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> VcsArtifactApp<A> {
    new_app_with_registry_and_members::<A, store::NoMembers>(manifest, actor, mounted_policy, identity).await
}

/// 🧬️ `new_app_with_registry` over an explicit member roster `M` — for an app whose snapshot
/// composes children it derives (`ArtifactApp::genesis_child_pack`), which `NoMembers` can never open.
pub async fn new_app_with_registry_and_members<A: ArtifactApp + Default, M: store::ReferenceSpaceMember + store::MemberFactory + Send + 'static>(manifest: fn() -> App, actor: protocol::ActorId, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> VcsArtifactApp<A, M> {
    *new_app_with_registry_boxed_and_members::<A, M>(manifest, actor, mounted_policy, identity).await
}

/// 📦️ [`new_app_with_registry_and_members`] whose app handle lives on the heap from its construction.
pub async fn new_app_with_registry_boxed_and_members<A: ArtifactApp + Default, M: store::ReferenceSpaceMember + store::MemberFactory + Send + 'static>(manifest: fn() -> App, actor: protocol::ActorId, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Box<VcsArtifactApp<A, M>> {
    publish_framework_schemas();
    let definition = manifest().definition;
    let registry = AppActionRegistry::from_definition(&definition);
    drop(definition);
    let mut app = VcsArtifactApp::with_registry_boxed(A::default(), registry, actor, mounted_policy, identity).await.expect("the reference snapshot births");
    settle_store_constructor(&mut *app, mounted_policy);
    app
}

/// 📦️ [`new_app_with_registry_boxed_and_members`] over the default (empty) member roster.
pub async fn new_app_with_registry_boxed<A: ArtifactApp + Default>(manifest: fn() -> App, actor: protocol::ActorId, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Box<VcsArtifactApp<A>> {
    new_app_with_registry_boxed_and_members::<A, store::NoMembers>(manifest, actor, mounted_policy, identity).await
}

/// 🧬️ A registry-backed wrapper whose manifest is authored asynchronously by the concrete fixture,
/// over the default (empty) member roster. The body lives in
/// [`new_registered_app_with_members`]; this is the `NoMembers` spelling of it.
pub async fn new_registered_app<A, Manifest>(manifest: Manifest, actor: protocol::ActorId, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> VcsArtifactApp<A>
where
    A: ArtifactApp + Default,
    Manifest: std::future::Future<Output = App>,
{
    new_registered_app_with_members::<A, store::NoMembers, Manifest>(manifest, actor, mounted_policy, identity).await
}

/// 🧬️ [`new_registered_app`] over an explicit member roster `M`. An app whose
/// `ArtifactApp::genesis_child_pack` mints a composed child cannot be constructed on the default
/// roster at all — its own construction fails `derived child dialect '…' is not declared by this
/// app's member roster` — so every registered law was unreachable for a composing app
/// (mathematical's equation and imperative's procedure, ticket
/// 26/09/19/SEMIO-TECH-PLAY-GRID-WITH-EVERY-APP, knowledge). Rust has no default type parameter on
/// a function, so the roster-carrying generic is the twin and the plain name delegates to it.
///
/// 🪪️ A REGISTERED fixture app is by definition mounted: `dispatch_typed_command_inner`
/// refuses `interactive-job.live-instance` for any command whose `ActionMeta.instance_id`
/// is not the app's bound live runtime instance, and a fresh app has none. `meta` stamps 1,
/// so every caller of this helper gets the instance its own `meta(...)` addresses; a caller
/// that binds a different id afterwards simply overwrites this one.
pub async fn new_registered_app_with_members<A, M, Manifest>(manifest: Manifest, actor: protocol::ActorId, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> VcsArtifactApp<A, M>
where
    A: ArtifactApp + Default,
    M: store::ReferenceSpaceMember + store::MemberFactory + Send + 'static,
    Manifest: std::future::Future<Output = App>,
{
    *new_registered_app_boxed_with_members::<A, M, Manifest>(manifest, actor, mounted_policy, identity).await
}

/// 📦️ [`new_registered_app_with_members`] whose app lives on the heap from its construction: laws that hold several instances across awaits may keep the box.
pub async fn new_registered_app_boxed_with_members<A, M, Manifest>(manifest: Manifest, actor: protocol::ActorId, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Box<VcsArtifactApp<A, M>>
where
    A: ArtifactApp + Default,
    M: store::ReferenceSpaceMember + store::MemberFactory + Send + 'static,
    Manifest: std::future::Future<Output = App>,
{
    publish_framework_schemas();
    let definition = manifest.await.definition;
    let mut app = VcsArtifactApp::with_registry_boxed(A::default(), AppActionRegistry::from_definition(&definition), actor, mounted_policy, identity).await.expect("the reference snapshot births");
    app.bind_instance_id(meta("local").instance_id).await;
    settle_store_constructor(&mut *app, mounted_policy);
    app
}


/// 🏗️ A `VcsArtifactApp` is born constructing: its store owner catalogs are installed by metered constructor turns
/// the reactor drives before it admits any command. A fixture that reaches the stores directly settles that
/// constructor first, claiming and validating every phase receipt exactly as the reactor's exchange does.
pub fn settle_store_constructor<A: ArtifactApp, M: store::ReferenceSpaceMember + store::MemberFactory + Send + 'static>(app: &mut VcsArtifactApp<A, M>, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1) -> Vec<TypedOperationFixtureOwnershipReceipt> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let mut receipts = Vec::new();
    loop {
        retain_original_ownership_receipts(app, mounted_policy, &mut receipts).expect("original fixture constructor receipts");
        if !app.store_constructor_is_pending() { return receipts; }
        assert!(std::time::Instant::now() < deadline, "registered fixture store constructor did not settle");
        app.stores.drive_store_constructor_unit_cold(&mut app.constructor, mounted_policy.preparation).expect("registered fixture store constructor turn");
    }
}

/// 🚰️ Drains a standalone Store's displaced-owner maintenance queue to terminal emptiness under its own quoted grant — the caller no scheduler funds — so a fixture that edits a long history frees the fixed 1 024-slot retirement authority between batches.
pub fn drain_store_displaced_retirements<P, Mutation>(store: &mut store::ArtifactStore<P, Mutation>)
where
    P: Clone + semio_framework_value::ToValue + semio_framework_value::FromValue + pack::snapshot::ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + Send + Sync + 'static,
    Mutation: store::StoreMutationFor<P>,
{
    for _ in 0..1_000_000 {
        if store.maintenance_retirements_terminal_is_empty() { return; }
        let demand = store.maintenance_retirements_demands(4096).expect("original displaced-owner quote");
        store.maintenance_retirements_step_cold(RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes.max(4096), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) }).expect("original displaced-owner step");
    }
    panic!("the displaced-owner queue did not drain under its quoted grants");
}

/// 🧹 The close-side twin of [`settle_store_constructor`]: drives the constructor's own close phase to terminal emptiness, claiming every phase receipt, so the close quote that follows names the next application owner instead of the constructor.
pub fn settle_store_constructor_close<A: ArtifactApp, M: store::ReferenceSpaceMember + store::MemberFactory + Send + 'static>(app: &mut VcsArtifactApp<A, M>, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1) -> Vec<TypedOperationFixtureOwnershipReceipt> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let mut receipts = Vec::new();
    loop {
        retain_original_ownership_receipts(app, mounted_policy, &mut receipts).expect("original fixture constructor close receipts");
        if app.constructor.constructor_terminal_is_empty() { return receipts; }
        assert!(std::time::Instant::now() < deadline, "registered fixture store constructor close did not settle");
        crate::artifact_app_laws::run_fixture_effect(mounted_policy.close, |effect| app.stores.close_store_constructor_unit(&mut app.constructor, effect)).expect("registered fixture store constructor close grant must fund its work quote").expect("registered fixture store constructor close turn");
    }
}

/// 📬️ Host-visible output collected while one registered fixture operation reaches quiescence.
/// 🧾️ Fixtures retain the original producer receipt under the caller's declared phase policy.
pub enum TypedOperationFixtureOwnershipReceipt {
    Constructor { kind: semio_plugin_operation::original_catalog_constructor::ArtifactStoreConstructorKind, phase: semio_plugin_operation::original_catalog_constructor::ArtifactStoreConstructorPhase, grant: RetainedCloneGrant, progress: RetainedCloneProgress },
    Preparation { operation: semio_framework_job::OperationId, grant: RetainedCloneGrant, progress: RetainedCloneProgress },
    Retirement { operation: semio_framework_job::OperationId, grant: RetainedCloneGrant, progress: RetainedCloneProgress },
    History { grant: RetainedCloneGrant, progress: RetainedCloneProgress },
    ToolRun { grant: RetainedCloneGrant, progress: RetainedCloneProgress },
    LocalInteraction { grant: RetainedCloneGrant, progress: RetainedCloneProgress },
    Maintenance { grant: RetainedCloneGrant, progress: RetainedCloneProgress },
}

pub struct FixtureDownload {
    pub filename: String,
    pub mime_type: String,
    pub encoding: Option<String>,
    pub data: Vec<u8>,
}

pub struct TypedOperationFixtureReceipt {
    pub downloads: Vec<FixtureDownload>,
    pub ownership_receipts: Vec<TypedOperationFixtureOwnershipReceipt>,
    pub lanes: Vec<TypedOperationResultLane>,
    /// 🧾️ Every commit-witness page with the token it was acknowledged by.
    pub witness_pages: Vec<(TypedOperationResultToken, Vec<u8>)>,
    pub effects: Vec<semio_framework::kernel::Effect>,
    pub events: Vec<semio_framework::kernel::AppEvent>,
    pub ui_scope: Option<semio_framework::kernel::UiDirtyScope>,
    pub ui_scopes: Vec<semio_framework::kernel::UiDirtyScope>,
    pub completions: usize,
    pub completion_operations: Vec<u64>,
    pub revisions: Vec<u64>,
    pub history_patches: Vec<semio_framework::kernel::HistoryPatch>,
    /// 🔁️ One entry per task follow-up this settle saw settled: its mounted command's receipt, or the fault that refused its delivery.
    pub resume_outcomes: Vec<Result<semio_framework::kernel::InvocationResult, semio_framework::Fault>>,
    /// 🧩️ One entry per composed gesture this settle observed — see
    /// [`crate::app::ComposedGestureResult`].
    pub composed: Vec<semio_plugin_composition_publication::ComposedGestureResult>,
    /// 🔬️ One entry per settle turn: what that turn copied and worked, for per-command cost laws.
    pub turn_costs: Vec<TypedOperationTurnCost>,
}

/// 🔬️ The retained copying and original work one settle turn spent, with the last stage the turn named.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TypedOperationTurnCost {
    pub stage: &'static str,
    pub copied_items: usize,
    pub copied_bytes: usize,
    pub work_units: u128,
    pub wall_micros: u128,
    pub maintenance_copied_bytes: usize,
    pub publication_copied_bytes: usize,
    pub publication_copied_items: usize,
    pub operation: String,
    pub publication_stage: &'static str,
    pub maintenance_wall_micros: u128,
    pub publication_wall_micros: u128,
}

fn command_cost_trace()->bool{std::env::var_os("SEMIO_COMMAND_COST_TRACE").is_some()}

impl TypedOperationFixtureReceipt {
    /// 🔬️ The number of settle turns this receipt spans.
    pub fn turns(&self) -> usize { self.turn_costs.len() }
    /// 🔬️ Bytes copied by retained clones across every turn.
    pub fn copied_bytes(&self) -> usize { self.turn_costs.iter().map(|turn| turn.copied_bytes).sum() }
    /// 🔬️ Items copied by retained clones across every turn.
    pub fn copied_items(&self) -> usize { self.turn_costs.iter().map(|turn| turn.copied_items).sum() }
    /// 🔬️ The most bytes any single turn copied.
    pub fn peak_turn_copied_bytes(&self) -> usize { self.turn_costs.iter().map(|turn| turn.copied_bytes).max().unwrap_or(0) }
}

/// 🎚️ Projects current config from the concrete window registry, including its applied event history.
pub async fn capture_fixture_window_config<O: semio_plugin_window_config::WindowConfigOwner, A: ArtifactApp, M: store::ReferenceSpaceMember + store::MemberFactory>(app: &mut VcsArtifactApp<A, M>, view: &semio_framework::ViewModel) -> Result<Option<O::State>, semio_framework::Fault> {
    Ok(app.stores.window_config_store.capture(Some(view)).await?.and_then(|authority| authority.snapshot.get::<O>().cloned()))
}
/// ⏱️ Settles every pending typed operation like [`settle_registered_typed_operation_within`] under the fixture's authored turn ceiling and returns only its receipt.
pub async fn settle_registered_typed_operation<P: PluginApp>(app: &mut P, receiver: u32, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<TypedOperationFixtureReceipt, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    settle_registered_typed_operation_within(app, receiver, mounted_policy, identity, cx, OriginalFixtureCaller::maximum_turns()).await.map(|(receipt, _)| receipt)
}


/// 🔁️ Drives the same bounded continuation and exact ACK protocol as the plugin host.
///
/// 📄️ EVERY presented page, not one per turn: `has_pending_typed_operations` counts the
/// effect/event/ui/completion outboxes and the mounted operations, but NOT a presented
/// page waiting for its ACK — so a turn that leaves a second page queued can be the turn
/// the loop exits on, and that page is never seen. A command that publishes an artifact,
/// a config and an app transient reported two of the three
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
///
/// 🧩️ The composed lane rides the same bounded outbox and is counted by
/// `has_pending_typed_operations`, so leaving it undrained would spin this loop to its
/// 30 s deadline exactly the way the terminal witness once did.
///
/// 🧹️ The terminal witness lands in its OWN outbox (`typed_completion_outbox`), which
/// `has_pending_typed_operations` counts — leaving it undrained spun this loop until
/// its 30 s deadline for every operation that produced no lane page at all
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
///
/// 📜️ A pending history patch (a time-travel stage change) rides a UI-progress frame the host takes every turn;
/// left untaken it kept `has_pending_typed_operations` true until the deadline for the first operation after a
/// history edit (ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING, forms frozen-press law).
pub async fn settle_registered_typed_operation_within<P: PluginApp>(app: &mut P, receiver: u32, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>,maximum_turns:usize) -> Result<(TypedOperationFixtureReceipt, usize), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let (receipt, turns, complete) = advance_registered_typed_operation_within(app, receiver, mounted_policy, identity, cx, maximum_turns).await?;
    if !complete { return Err(typed_operation_settlement_refusal(app, cx, mounted_policy.maintenance, turns)); }
    Ok((receipt, turns))
}

fn fixture_worker_census_bucket(diagnostic:&str)->usize{
 let Some(line)=diagnostic.split("; ").find(|line|line.contains("\u{27}import-natural-source\u{27}")) else{return 0};
 if !line.contains(" Worker "){return 5}
 if line.contains(" sem=true"){1}else if line.contains(" out=true"){2}else if line.contains(" res=true"){3}else{4}
}
struct FixtureWorkerCensus{turns:[usize;6],work:[u128;6],copied:[usize;6],regressions:usize}
impl FixtureWorkerCensus{
 fn record(&mut self,bucket:usize,before_work:u128,after_work:u128,before_copy:usize,after_copy:usize){
  self.turns[bucket]+=1;match(after_work.checked_sub(before_work),after_copy.checked_sub(before_copy)){(Some(work),Some(copy))=>{self.work[bucket]=self.work[bucket].saturating_add(work);self.copied[bucket]=self.copied[bucket].saturating_add(copy)},_=>self.regressions+=1}
 }
}
impl Drop for FixtureWorkerCensus{fn drop(&mut self){eprintln!("fixture worker census: buckets=[absent,semantic,outcome,resume,worker,other] turns={:?} work={:?} copied={:?} regressions={}",self.turns,self.work,self.copied,self.regressions)}}
#[cfg(test)]
#[test]
fn fixture_worker_census_matches_neutral_vectors(){let cases:serde_json::Value=serde_json::from_str(include_str!("worker-census.json")).unwrap();for case in cases["cases"].as_array().unwrap(){assert_eq!(fixture_worker_census_bucket(case["text"].as_str().unwrap()),case["bucket"].as_u64().unwrap() as usize)}let budget=&cases["budget"];assert_eq!(OriginalFixtureCaller::maximum_turns(),budget["maximumTurns"].as_u64().unwrap() as usize);assert_eq!(OriginalFixtureCaller::maximum_idle_turns(),budget["maximumIdleTurns"].as_u64().unwrap() as usize);assert_eq!(OriginalFixtureCaller::turn_fuel(),budget["turnFuel"].as_u64().unwrap())}

/// ⏳️ Advances the registered fixture up to a turn limit and returns its partial receipt on yield.
pub async fn advance_registered_typed_operation_within<P: PluginApp>(app: &mut P, receiver: u32, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>, maximum_turns: usize) -> Result<(TypedOperationFixtureReceipt, usize, bool), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let mut turns=0;
    let mut census=std::env::var_os("SEMIO_PDF_INSTITUTION_CENSUS").map(|_|FixtureWorkerCensus{turns:[0;6],work:[0;6],copied:[0;6],regressions:0});
    let mut receipt = TypedOperationFixtureReceipt { downloads: Vec::new(), ownership_receipts: Vec::new(), lanes: Vec::new(), witness_pages: Vec::new(), effects: Vec::new(), events: Vec::new(), ui_scope: None, ui_scopes: Vec::new(), completions: 0, completion_operations: Vec::new(), revisions: Vec::new(), history_patches: Vec::new(), resume_outcomes: Vec::new(), composed: Vec::new(), turn_costs: Vec::new() };
    let (fresh_fuel,(fresh_grant,_))=(OriginalFixtureCaller::turn_fuel(),cx.original_turn_ceiling());let(mut idle,maximum_idle)=(0usize,OriginalFixtureCaller::maximum_idle_turns());
    crate::artifact_app_laws::ensure_fixture_cancellation_issuer(app,cx)?;
    retain_registered_ownership_receipts(app, mounted_policy, &mut receipt)?;
    while app.has_pending_typed_operations() || !app.maintenance_quiescent_under_live_preview() {
        crate::artifact_app_laws::fixture_end_turn(cx)?;
        if semio_framework_job::testkit::return_budget_is_bound(cx){crate::artifact_app_laws::fixture_succeed_event_stock(cx,OriginalFixtureCaller::event_stock())?}
        fixture_renew_turn(cx,fresh_fuel,fresh_grant)?;
        if cx.should_yield() || turns >= maximum_turns {
            return Ok((receipt, turns, false));
        }
        turns += 1;
        let census_before=census.as_ref().map(|_|(fixture_worker_census_bucket(&app.typed_operation_diagnostic()),cx.original_work_units_spent(),cx.retained_progress().copied_bytes));
        let turn_start=(cx.retained_progress(),cx.original_work_units_spent());let turn_clock=std::time::Instant::now();
        let before=(cx.retained_progress(),receipt.ownership_receipts.len()+receipt.lanes.len()+receipt.effects.len()+receipt.events.len()+receipt.completions+receipt.resume_outcomes.len()+receipt.composed.len()+receipt.history_patches.len());
        let maintenance_start=(cx.retained_progress().copied_bytes,std::time::Instant::now());
        if !app.maintenance_terminal_is_empty() {
            use semio_plugin_mounted_owner::{MountedOwnerIdentityV1, MountedOwnerTurnV1};
            use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
            let phase = app.mounted_owner_maintenance_phase()?;
            let caller = MountedOwnerIdentityV1 { instance_id: receiver, operation: cx.operation(), generation: cx.generation() };
            if let Some(mut turn) = MountedOwnerTurnV1::admit(receiver, caller, phase, mounted_policy, cx)? {
                let grant = turn.grant();
                let maintenance = app.mounted_owner_maintenance_step(&mut turn)?;
                if maintenance.progress().unwrap_or_default() != turn.progress() || matches!(maintenance, PluginLifecycleStep::Complete(_)) && !app.maintenance_terminal_is_empty() {
                    return Err(semio_framework_value::ValueError::invariant("fixture maintenance receipt or terminal witness disagrees").into());
                }
                if let Some(progress) = maintenance.progress().filter(|progress| *progress != RetainedCloneProgress::default()) {
                    receipt.ownership_receipts.push(TypedOperationFixtureOwnershipReceipt::Maintenance { grant, progress });
                }
            }
            fixture_renew_turn(cx, fresh_fuel, fresh_grant)?;
        }
        let maintenance_end=(cx.retained_progress().copied_bytes,std::time::Instant::now());
        fixture_renew_turn(cx,fresh_fuel,fresh_grant.restricted_by(if crate::artifact_app_laws::host_worker_turns_armed(){mounted_policy.worker_turn()}else{mounted_policy.preparation}))?;
        let publication_start=(cx.retained_progress().copied_bytes,std::time::Instant::now(),cx.retained_progress().copied_items);
        let census_start=semio_plugin_operation::typed_operation_unit_census();
        app.advance_typed_operation_publication(identity,cx).await?;
        let publication_end=(cx.retained_progress().copied_bytes,std::time::Instant::now(),cx.retained_progress().copied_items);
        let publication_stage=cx.stage();let operation=if command_cost_trace(){let text=app.typed_operation_diagnostic();let head:String=text.chars().take(70).collect();let from=text.find(" ckpt=").unwrap_or(0);let tail:String=text[from..].chars().take(330).collect();format!("units[{}] {head} ..{tail}",semio_plugin_operation::typed_operation_unit_census()-census_start)}else{String::new()};
        retain_registered_ownership_receipts(app, mounted_policy, &mut receipt)?;
        fixture_renew_turn(cx,fresh_fuel,fresh_grant)?;
        while let Some(mut page) = crate::artifact_app_laws::take_fixture_result_page(app, receiver, mounted_policy.preparation, cx)? {
            let lane = page.lane;
            let fault = (lane == TypedOperationResultLane::Fault).then(|| semio_plugin_decl_app::tool_contract::decode_typed_operation_fault_page(page.bytes()));
            let download = (lane == TypedOperationResultLane::Download).then(|| {
                serde_json::from_slice::<(String, String, Option<String>, usize)>(page.bytes()).expect("segmented download header")
            });
            let witness = (lane == TypedOperationResultLane::CommitWitness).then(|| page.bytes().to_vec());
            let token = crate::artifact_app_laws::close_fixture_result_page(&mut page, mounted_policy.close, cx)?;
            if !app.acknowledge_typed_operation_result(token)? {
                return Err(semio_framework::Fault::from("registered fixture typed operation rejected its exact result ACK").into());
            }
            if let Some((filename, mime_type, encoding, length)) = download {
                let mut data = Vec::new();
                while let Some(chunk) = app.take_segmented_download_chunk(token.operation).await? {
                    assert!(!chunk.is_empty() && chunk.len() <= length - data.len(), "download chunk exceeds its declared extent or makes no progress");
                    data.extend_from_slice(&chunk);
                }
                assert_eq!(data.len(), length, "download closed before its declared extent");
                receipt.downloads.push(FixtureDownload { filename, mime_type, encoding, data });
            }
            receipt.lanes.push(lane);
            receipt.witness_pages.extend(witness.map(|bytes| (token, bytes)));
            if let Some(fault) = fault { return Err(fault.into()); }
        }
        while let Some(effect) = app.take_typed_operation_effect() {
            receipt.effects.push(effect);
        }
        while let Some(event) = app.take_typed_operation_event() {
            receipt.events.push(event);
        }
        let reserved = app.take_reserved_commit_outcome().transpose()?;
        let reserved_completed = reserved.is_some();
        if let Some(result) = reserved {
            receipt.effects.extend(result.requested_effects);
            receipt.events.extend(result.events);
            receipt.ui_scopes.push(result.ui_scope.clone());
            receipt.ui_scope = Some(result.ui_scope);
            receipt.history_patches.extend(result.history_patch);
        }
        while let Some(outcome) = app.take_task_resume_outcome() {
            receipt.resume_outcomes.push(outcome);
        }
        while let Some(composed) = app.take_typed_operation_composed_result() {
            receipt.composed.push(composed);
        }
        while let Some(completion) = app.take_typed_operation_completion().await? {
            receipt.completions += 1;
            receipt.completion_operations.push(completion.operation);
            receipt.revisions.push(completion.revision);
            receipt.history_patches.extend(completion.history_patch);
        }
        while let Some(progress) = app.take_typed_operation_ui_progress() {
            receipt.ui_scopes.push(progress.ui_scope.clone());
            receipt.ui_scope = Some(progress.ui_scope);
            receipt.history_patches.extend(progress.history_patch);
        }
        while let Some(reply) = app.take_local_interaction_query_reply() {
            if let protocol::LocalInteractionQueryReply::Page { page } = reply {
                let token = protocol::LocalInteractionQueryToken { request_id: page.request_id, query_generation: page.query_generation, identity: page.identity.clone(), ordinal: page.ordinal };
                if !app.acknowledge_local_interaction_query(&token) {
                    return Err(semio_framework::Fault::from("registered fixture typed operation rejected its exact local-interaction ACK").into());
                }
            }
        }
        let after=(cx.retained_progress(),receipt.ownership_receipts.len()+receipt.lanes.len()+receipt.effects.len()+receipt.events.len()+receipt.completions+receipt.resume_outcomes.len()+receipt.composed.len()+receipt.history_patches.len());
        if let (Some(census),Some((bucket,work,copy)))=(&mut census,census_before){census.record(bucket,work,cx.original_work_units_spent(),copy,cx.retained_progress().copied_bytes)}
        {let end=cx.retained_progress();receipt.turn_costs.push(TypedOperationTurnCost{stage:cx.stage(),copied_items:end.copied_items.saturating_sub(turn_start.0.copied_items),copied_bytes:end.copied_bytes.saturating_sub(turn_start.0.copied_bytes),work_units:cx.original_work_units_spent().saturating_sub(turn_start.1),wall_micros:turn_clock.elapsed().as_micros(),maintenance_copied_bytes:maintenance_end.0.saturating_sub(maintenance_start.0),publication_copied_bytes:publication_end.0.saturating_sub(publication_start.0),publication_copied_items:publication_end.2.saturating_sub(publication_start.2),operation,publication_stage,maintenance_wall_micros:maintenance_end.1.duration_since(maintenance_start.1).as_micros(),publication_wall_micros:publication_end.1.duration_since(publication_start.1).as_micros()})}
        idle=if after==before&&!reserved_completed{idle+1}else{0};
        if idle >= maximum_idle {
            return Err(typed_operation_settlement_refusal(app, cx, mounted_policy.maintenance, turns));
        }
        if idle>0{std::thread::sleep(std::time::Duration::from_millis(1))}else{std::thread::yield_now()}
    }
    Ok((receipt, turns, true))
}

/// 🔭️ Describes the last process-wide maintenance unit and the live archive frontier after a fixture load fails.
pub fn fixture_document_load_diagnostic<P: PluginApp>(app: &P, cx: &semio_framework_job::StepContext<'_>) -> String {
    let stage = semio_plugin_reactor_app::LAST_MAINTENANCE_STAGE.load(std::sync::atomic::Ordering::Relaxed);
    format!("last process-wide maintenance stage {stage}, caller stage {}, {}", cx.stage(), app.document_load_diagnostic(cx.retained_grant()))
}

fn typed_operation_settlement_refusal<P: PluginApp>(app: &P, cx: &semio_framework_job::StepContext<'_>, maintenance: RetainedCloneGrant, turns: usize) -> semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure {
    let grant = cx.retained_grant().restricted_by(maintenance);
    let demand = app.maintenance_retirement_demands(grant.maximum_copy_bytes, cx.fuel_remaining());
    let stage = semio_plugin_reactor_app::LAST_MAINTENANCE_STAGE.load(std::sync::atomic::Ordering::Relaxed);
    let message = format!(
        "original fixture settlement stopped after {turns} turns (fuel {}, deadline exceeded {}, pending {}, maintenance empty {}, stage {stage}, demand {demand:?}, grant {grant:?}, close owner {}, ceiling {:?}, retained so far {:?})",
        cx.fuel_remaining(), cx.deadline_exceeded(), app.has_pending_typed_operations(), app.maintenance_terminal_is_empty(), app.close_diagnostic(), cx.original_turn_ceiling().0, cx.retained_progress(),
    ) + &format!(", typed operations [{}]", app.typed_operation_diagnostic());
    semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::WorkLimit, message).into()
}

fn retain_registered_ownership_receipts<P: PluginApp>(app: &mut P, policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, recipient: &mut TypedOperationFixtureReceipt) -> Result<(), semio_framework::Fault> {
    retain_original_ownership_receipts(app, policy, &mut recipient.ownership_receipts)
}

/// 🌐️ Whether a receipt's grant is the authority's own or a narrowing of it: a turn that already holds live retained capacity, such as the Pack pages of a large import, can only be granted the capacity that is left, and an armed host turn grant narrows every axis.
fn receipt_grant_matches(grant: RetainedCloneGrant, authority: RetainedCloneGrant) -> bool {
    grant.restricted_by(authority) == grant
}

/// 🧾️ Collects original producer receipts once before any subsequent semantic fixture callback.
#[doc(hidden)]
pub fn retain_original_ownership_receipts<P: PluginApp>(app: &mut P, policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, recipient: &mut Vec<TypedOperationFixtureOwnershipReceipt>) -> Result<(), semio_framework::Fault> {
    if let Some((kind, phase, grant, progress)) = app.take_constructor_receipt() {
        let original = match phase { semio_plugin_operation::original_catalog_constructor::ArtifactStoreConstructorPhase::Preparation => policy.preparation, semio_plugin_operation::original_catalog_constructor::ArtifactStoreConstructorPhase::Close => fixture_close_grant(policy) };
        if grant != original || !progress.fits(grant) || grant.maximum_depth == 0 && progress != RetainedCloneProgress::default() { return Err(semio_framework::Fault::from("registered fixture constructor receipt differs from its original caller authority")); }
        recipient.push(TypedOperationFixtureOwnershipReceipt::Constructor { kind, phase, grant, progress });
    }
    if let Some((operation, grant, progress, _)) = app.take_typed_operation_preparation_receipt() {
        if grant.restricted_by(policy.worker_turn()) != grant { return Err(semio_framework::Fault::from(format!("registered fixture preparation receipt grant exceeds its original caller authority: grant {grant:?}, authority {:?}", policy.preparation))); }
        if !progress.fits(grant) || grant.maximum_depth == 0 && progress != RetainedCloneProgress::default() { return Err(semio_framework::Fault::from("registered fixture preparation receipt progress exceeds its original caller grant")); }
        recipient.push(TypedOperationFixtureOwnershipReceipt::Preparation { operation, grant, progress });
    }
    if let Some((operation, grant, progress)) = app.take_typed_operation_retirement_receipt() {
        if !receipt_grant_matches(grant, policy.close) || !progress.fits(grant) || grant.maximum_depth == 0 && progress != RetainedCloneProgress::default() { return Err(semio_framework::Fault::from(format!("registered fixture Close receipt differs from its original caller authority: grant {grant:?}, authority {:?}, progress {progress:?}", policy.close).as_str())); }
        recipient.push(TypedOperationFixtureOwnershipReceipt::Retirement { operation, grant, progress });
    }
    if let Some((grant, progress)) = app.take_history_command_receipt() {
        if !receipt_grant_matches(grant, policy.maintenance) || !progress.fits(grant) || grant.maximum_depth == 0 && progress != RetainedCloneProgress::default() { return Err(semio_framework::Fault::from("registered fixture history receipt differs from its original caller authority")); }
        recipient.push(TypedOperationFixtureOwnershipReceipt::History { grant, progress });
    }
    if let Some((grant, progress)) = app.take_tool_run_receipt() {
        if !receipt_grant_matches(grant, policy.maintenance) || !progress.fits(grant) || grant.maximum_depth == 0 && progress != RetainedCloneProgress::default() { return Err(semio_framework::Fault::from(format!("registered fixture tool run receipt differs from its original caller authority: grant {grant:?}, authority {:?}, progress {progress:?}", policy.maintenance).as_str())); }
        recipient.push(TypedOperationFixtureOwnershipReceipt::ToolRun { grant, progress });
    }
    if let Some((grant,progress))=app.take_local_interaction_query_receipt(){
        if !receipt_grant_matches(grant, policy.preparation)||!progress.fits(grant){return Err(semio_framework::Fault::from("registered fixture interaction receipt differs from its original caller authority"))}
        recipient.push(TypedOperationFixtureOwnershipReceipt::LocalInteraction{grant,progress});
    }
    Ok(())
}

/// 🔁️ One minted extension invocation as a fixture observes it — the `Effect::InvokeExtension`
/// `reactor::poll` would have handed the shell.
pub struct PendingExtensionInvocation {
    pub extension_id: String,
    pub capability: String,
    pub request_json: String,
}

/// 🔁️ The HOST half of the extension round trip, for a fixture that drives a `PluginApp`
/// directly and therefore has no `reactor::poll` to carry it.
///
/// An app declares its request through `Emit::extension_invocations`; the SDK mints the
/// `req`, parks a continuation and queues one `Effect::InvokeExtension` on the actor's
/// outbound queue. In production the shell runs the capability and answers with
/// `Event::Completed`, which `poll` routes back into `plugin_dispatch_response_action`. This
/// helper performs exactly those three steps: it drains the queued invocations, asks
/// `serve` for each capability's bytes, and dispatches the recorded `response_action` — with
/// the ORIGINAL request's own correlation fields plus `ok`/`outputJson` — back into `app`
/// through the same `PluginApp::handle_command` seam, settling each redispatch. Returns how
/// many invocations were answered, so a caller can loop until the chain quiesces
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
/// 🔁️ What one settled round of extension answers produced: how many invocations were
/// answered, and every `Effect` the redispatched response actions emitted in turn — a
/// continuation that re-arms its own chain (e.g. `flowEvalResolve` → `flowEvalTick`) is only
/// observable to the caller through these (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
pub struct SettledExtensionInvocations {
    pub ownership_receipts: Vec<TypedOperationFixtureOwnershipReceipt>,
    pub answered: usize,
    pub effects: Vec<semio_framework::kernel::Effect>,
    pub deliveries: Vec<ExtensionDeliveryCost>,
}

/// 🧮️ What the requester spent folding ONE extension answer: original work units (fuel) and host turns from the redispatch of the response action until the app owes nothing again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExtensionDeliveryCost {
    pub work_units: u128,
    pub turns: usize,
    pub census: semio_plugin_operation::TypedOperationUnitCensus,
}

/// 📦️ Passes the capability's Pack answer through unchanged, as the shell does across the ABI.
pub async fn settle_extension_invocations<P: PluginApp>(
    app: &mut P,
    receiver: u32,
    action_meta: &ActionMeta,
    serve: &mut dyn FnMut(&PendingExtensionInvocation) -> Result<Vec<u8>, semio_framework::Fault>,
    mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1,
    identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<SettledExtensionInvocations,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let mut settled = SettledExtensionInvocations { ownership_receipts: Vec::new(), answered: 0, effects: Vec::new(), deliveries: Vec::new() };
    for effect in semio_plugin_reactor_tasks::tasks_extension_continuation::drain_queued_effects(receiver) {
        let semio_framework::kernel::Effect::InvokeExtension { req, extension_id, capability, request_json, .. } = effect else { continue };
        if req.0 == semio_framework::kernel::extension_routing::EXTENSION_NOTIFICATION_REQUEST { continue }
        let pending = PendingExtensionInvocation { extension_id, capability, request_json };
        let outcome = serve(&pending);
        let Ok((instance, action, args, original_fault)) = semio_plugin_reactor_tasks::tasks_extension_continuation::take_extension_response(req, outcome) else { continue };
        let meta = ActionMeta { instance_id: instance, ..action_meta.clone() };
        let (work_before, census_before) = (cx.original_work_units_spent(), semio_plugin_operation::typed_operation_unit_census());
        dispatch_fixture_response_action(app,&action,Some(args),original_fault,&mut Some(meta),identity,cx,mounted_policy.close).await?;
        let (receipt, turns) = settle_registered_typed_operation_within(app, receiver, mounted_policy, identity, cx, OriginalFixtureCaller::maximum_turns()).await?;
        settled.deliveries.push(ExtensionDeliveryCost { work_units: cx.original_work_units_spent().saturating_sub(work_before), turns, census: semio_plugin_operation::typed_operation_unit_census() - census_before });
        settled.ownership_receipts.extend(receipt.ownership_receipts);
        settled.effects.extend(receipt.effects);
        settled.answered += 1;
    }
    Ok(settled)
}

/// 🪪️ The close grant every fixture turn is driven under: exactly the caller's close policy, as a mounted runtime drives it.
#[doc(hidden)]
pub fn fixture_close_grant(mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1) -> RetainedCloneGrant {
    mounted_policy.close
}

/// 🧹️ Closes one registered fixture through the retained app close state machine, with a renewed caller turn for every step.
pub fn close_registered_fixture_app<A: PluginApp>(app: &mut A, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1,cx:&mut semio_framework_job::StepContext<'_>) -> Result<Vec<TypedOperationFixtureOwnershipReceipt>,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    close_registered_fixture_app_within(app, mounted_policy, cx, OriginalFixtureCaller::maximum_close_turns())
}

/// ⏳️ [`close_registered_fixture_app`] bounded by `maximum_turns`, so a ladder rung that never ends fails by its name.
pub fn close_registered_fixture_app_within<A: PluginApp>(app: &mut A, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1,cx:&mut semio_framework_job::StepContext<'_>,maximum_turns:usize) -> Result<Vec<TypedOperationFixtureOwnershipReceipt>,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    fixture_end_turn(cx)?;
    let close_stock=OriginalFixtureCaller::event_stock();
    if semio_framework_job::testkit::return_budget_is_bound(cx){fixture_succeed_event_stock(cx,close_stock)?;}else{semio_framework_job::testkit::issue_initiating_event(cx,close_stock)?;}
    let (fresh_grant, _) = cx.original_turn_ceiling();
    let fresh_fuel = OriginalFixtureCaller::turn_fuel();
    let mut pending_authority = None;
    let mut last_quote = None;
    let mut close_turn = 0usize;
    let maximum_idle_turns = OriginalFixtureCaller::maximum_idle_turns();
    let mut active_turns = 0usize;
    let mut idle_streak = 0usize;
    let mut ownership_receipts = Vec::new();
    let mut sampled_owner: Option<(String, RetainedCloneProgress, usize)> = None;
    retain_original_ownership_receipts(app, mounted_policy, &mut ownership_receipts)?;
    while close_turn < maximum_turns && idle_streak < maximum_idle_turns {
        if app.close_terminal_is_empty() { return Ok(ownership_receipts); }
        fixture_renew_turn(cx, fresh_fuel, fresh_grant)?;
        if cx.retirement_should_yield(){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original fixture close exhausted its caller opportunity").into())}
        let grant = fixture_close_grant(mounted_policy);
        let work_before = cx.original_work_units_spent();
        let mut batch_progress = RetainedCloneProgress::default();
        let mut step = semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(Default::default());
        let mut batched = 0usize;
        loop {
            let demand = app.close_retirement_demands(grant.maximum_copy_bytes)?;
            let available = semio_plugin_ownership::bounded_ownership::original_lifecycle_grant(cx, grant);
            if batched > 0 && available.maximum_copy_bytes < grant.maximum_copy_bytes { break; }
            last_quote = Some((demand, available, cx.fuel_remaining()));
            let before = cx.retained_progress();
            let reserved_before = cx.reserved_return_progress();
            let mut child_step = None;
            let result = semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx,grant,demand,|same,grant| {
                let step = app.close_step(same, grant)?;
                child_step = Some(step);
                Ok((step, app.close_terminal_is_empty()))
            });
            step = match result {
                Ok(step) => step,
                Err(error) => {
                    eprintln!("fixture close failure turn={close_turn} batch={batched} post_rung={} demand={demand:?} available={available:?} before={before:?} after={:?} reserved_before={reserved_before:?} reserved_after={:?} child_step={child_step:?} error={error:?}", app.close_diagnostic(), cx.retained_progress(), cx.reserved_return_progress());
                    return Err(error);
                }
            };
            let progress = step.progress().unwrap_or_default();
            batched += 1;
            if progress != RetainedCloneProgress::default() { batch_progress = progress; }
            let advanced = progress != RetainedCloneProgress::default();
            if !advanced || matches!(step, semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Complete(_)) || batched >= grant.maximum_items || cx.retirement_should_yield() { break; }
        }
        if batch_progress != RetainedCloneProgress::default() || cx.original_work_units_spent().saturating_sub(work_before) > 1 {
            active_turns += 1;
            idle_streak = 0;
        } else {
            idle_streak += 1;
            if last_quote.is_some_and(|(demand, available, _)| !semio_framework_value::retained_clone::retained_clone_grant_admits(available, demand)) {
                fixture_end_turn(cx)?;
                fixture_succeed_event_stock(cx, close_stock)?;
            }
        }
        retain_original_ownership_receipts(app, mounted_policy, &mut ownership_receipts)?;
        if close_turn % 128 == 0 {
            let owner = app.close_diagnostic();
            match sampled_owner.as_mut() {
                Some((previous, _, count)) if *previous == owner => *count += 1,
                _ => sampled_owner = Some((owner, cx.retained_progress(), 1)),
            }
        }
        match step {
            semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Progress(progress) | semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Complete(progress) => {
                assert!(progress.fits(grant), "registered fixture close turn {close_turn} exceeded its exact physical grant");
                if matches!(step, semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Complete(_)) { break; }
                if progress == Default::default() { std::thread::yield_now(); }
            }
            semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::AwaitingInput { reason } | semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::Blocked { reason } => {
                pending_authority = Some(reason);
                std::thread::yield_now();
            }
        }
        close_turn = close_turn.saturating_add(1);
    }
    assert!(app.close_terminal_is_empty(), "registered fixture did not reach its exact terminal-empty witness after {close_turn} turns ({active_turns} active, {idle_streak} consecutive idle), sampled owner {sampled_owner:?}, final progress {:?}{}{}", cx.retained_progress(), pending_authority.map(|reason| format!(", last pending close authority: {reason}")).unwrap_or_default(), last_quote.map(|(demand, grant, fuel)| format!(", last close quote {demand:?} against remaining grant {grant:?} and {fuel} fuel on rung {}; source total {:?}, spent {:?}", app.close_diagnostic(), cx.original_source_total_grant(), cx.retained_progress())).unwrap_or_default());
    Ok(ownership_receipts)
}
