

include!("🪜️composite-child-ladder/🦀️.rs");#[doc(hidden)]
/// 🏠️ The retained turn input a host builds for one native turn from the one long-lived caller context: its operation, generation, bound actor epoch (born on first use, as the host binds it once per actor), clock, deadline, remaining fuel and remaining grant.
pub fn reactor_native_retained_turn(cx: &mut semio_framework_job::StepContext<'_>) -> semio_framework::kernel::RetainedTurnInput {
    if cx.original_source_epoch().is_none() { cx.bind_original_source_epoch(1).expect("the native turn binds its actor epoch on the caller's parent source supplier"); }
    semio_framework::kernel::RetainedTurnInput {
        operation: cx.operation().0,
        generation: cx.generation().0,
        epoch: cx.original_source_epoch().expect("fixture Source epoch"),
        work: semio_framework::kernel::OriginalActorTurnWork { clock_binding: cx.original_clock_binding().expect("fixture Source clock"), absolute_deadline_us: cx.original_absolute_deadline_us(), fuel: cx.fuel_remaining() },
        grant: cx.retained_grant(),
    }
}

#[doc(hidden)]
pub fn reactor_native_lifecycle_budget(cx: &mut semio_framework_job::StepContext<'_>) -> Budget {
    Budget::from_retained(reactor_native_retained_turn(cx), 64, 16, 65536, 16)
}

#[doc(hidden)]
/// 🎛️ The documented interactive component grant every hosted native lifecycle runs under: a close step settles up to 64 one-item units per host turn, so a ladder of hundreds of retained owners retires inside the lifecycle turn bound; a one-item grant costs about fifty host turns per unit (see [`semio_plugin_mounted_owner::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT`]).
pub fn reactor_native_lifecycle_policy() -> semio_plugin_mounted_owner::MountedOwnerPolicyV1 {
    semio_plugin_mounted_owner::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT
}

#[doc(hidden)]
pub fn reactor_native_lifecycle_open(instance: u32, request_sequence: u64, actor: String) -> Event {
    Event::InstanceOpen {
        purpose: semio_framework::kernel::ActorInstanceOpenPurpose::Ordinary,
        request: ActorInstanceOpenRequest { activation_generation: 41, instance_id: instance, request_sequence },
        app_id: AppInstanceId(TestApp::<false>::APP_ID.into()),
        actor, config: Vec::new(), assets: Vec::new(), capabilities: Vec::new(), quotas: Default::default(),
    }
}

#[doc(hidden)]
/// 🏠️ One host-shaped native turn: the persistent caller (it owns the parent source supplier, the actor epoch and the Source dispatch the native lifecycle turn binds) hosts every poll as its own renewed Interactive turn, exactly as the host births one turn per native event.
pub async fn reactor_native_lifecycle_poll(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<TestRuntimeApps>, turn_state: std::pin::Pin<&semio_plugin_reactor_turn::ReactorTurnState>, events: Vec<Event>, host: &mut semio_plugin_testing_caller::OriginalFixtureCaller) -> TurnResult {
    assert!(events.len() <= 1, "a reactor turn admits at most one event");
    for attempt in 0..64 {
        thread_local! { static LIFECYCLE_ARENA: semio_plugin_testing_laws::FixtureUiArena = semio_plugin_testing_laws::FixtureUiArena::admit(); }
        LIFECYCLE_ARENA.with(|_| ());
        let mut event = events.first().cloned();
        let polled = host.host_turn(|cx| {
            let budget = reactor_native_lifecycle_budget(cx);
            ::semio_framework_async::poll::resolve_ready(semio_plugin_reactor_turn::poll_kernel(runtime, turn_state.as_ref(), &mut event, &mut None, None, budget, &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity(), cx))
        });
        match polled {
            Ok(result) => return result,
            Err(failure) if failure.primary_fault().is_some_and(|fault| fault.code.0 == "plugin.reactor-turn-deadline" && fault.retryable) => {
                eprintln!("retained lifecycle exact-event deadline retry={} events={:?}", attempt + 1, events);
                std::thread::yield_now();
            }
            Err(failure) => panic!("actual native lifecycle turn: {failure:?}"),
        }
    }
    panic!("retained lifecycle could not finish within 64 exact-event retries")
}

#[doc(hidden)]
/// 🚪️ Opens one instance the way the host does: the open event is admitted on one turn and the lifecycle admission advances over the following idle turns (each a fresh host turn on the same caller context) until the Captured receipt is published.
pub async fn reactor_native_lifecycle_open_poll(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<TestRuntimeApps>, turn_state: std::pin::Pin<&semio_plugin_reactor_turn::ReactorTurnState>, events: Vec<Event>, host: &mut semio_plugin_testing_caller::OriginalFixtureCaller) -> TurnResult {
    let mut turn = reactor_native_lifecycle_poll(runtime, turn_state.as_ref(), events, host).await;
    for _ in 0..semio_plugin_testing_caller::OriginalFixtureCaller::maximum_turns() {
        if turn.lifecycle_receipt.is_some() { return turn; }
        turn = reactor_native_lifecycle_poll(runtime, turn_state.as_ref(), Vec::new(), host).await;
    }
    panic!("the lifecycle admission never published its Captured receipt within its turn bound")
}

#[doc(hidden)]
/// 🛑️ Whether one native turn over `event` is refused: the host turn runs, and the refusal it answers is the observable.
pub async fn reactor_native_lifecycle_is_refused(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<TestRuntimeApps>, turn_state: std::pin::Pin<&semio_plugin_reactor_turn::ReactorTurnState>, event: Event, host: &mut semio_plugin_testing_caller::OriginalFixtureCaller) -> bool {
    let mut event = Some(event);
    host.host_turn(|cx| {
        let budget = reactor_native_lifecycle_budget(cx);
        Ok(::semio_framework_async::poll::resolve_ready(semio_plugin_reactor_turn::poll_kernel(runtime, turn_state.as_ref(), &mut event, &mut None, None, budget, &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity(), cx)).is_err())
    }).expect("the refused native turn is itself a funded host turn")
}

#[doc(hidden)]
/// 🚫️ The fault code a refused native turn answers, or `None` when the turn was accepted.
pub async fn reactor_native_lifecycle_refusal_code(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<TestRuntimeApps>, turn_state: std::pin::Pin<&semio_plugin_reactor_turn::ReactorTurnState>, event: Event, host: &mut semio_plugin_testing_caller::OriginalFixtureCaller) -> Option<String> {
    let mut event = Some(event);
    host.host_turn(|cx| {
        let budget = reactor_native_lifecycle_budget(cx);
        Ok(::semio_framework_async::poll::resolve_ready(semio_plugin_reactor_turn::poll_kernel(runtime, turn_state.as_ref(), &mut event, &mut None, None, budget, &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity(), cx)).err().and_then(|failure| failure.primary_fault().map(|fault| fault.code.0.to_string())))
    }).expect("the refused native turn is itself a funded host turn")
}

#[doc(hidden)]
/// 💥️ One native turn whose output conversion fails: answers the fault the refused turn carries.
pub async fn reactor_native_lifecycle_poll_with_output_failure(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<TestRuntimeApps>, turn_state: std::pin::Pin<&semio_plugin_reactor_turn::ReactorTurnState>, events: Vec<Event>, host: &mut semio_plugin_testing_caller::OriginalFixtureCaller) -> Result<(), semio_framework::Fault> {
    let mut event = events.into_iter().next();
    host.host_turn(|cx| {
        let budget = reactor_native_lifecycle_budget(cx);
        Ok(::semio_framework_async::poll::resolve_ready(semio_plugin_reactor_turn::poll_kernel_output(runtime, turn_state.as_ref(), &mut event, &mut None, None, budget, |_| Err(semio_plugin_reactor_lifecycle::life_reactor_close::reactor_close_fault("injected output conversion failure")), |_, ()| (), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity(), cx)).map_err(|failure| failure.primary_fault().cloned().expect("a refused output carries its primary fault")))
    }).expect("the failed-output native turn is itself a funded host turn")
}

#[doc(hidden)]
/// 🩹️ One native turn whose output conversion fails (or overruns its clock): answers the fault and the patch receipt the turn staged.
pub async fn reactor_native_lifecycle_poll_with_patch_output_fault(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<TestRuntimeApps>, turn_state: std::pin::Pin<&semio_plugin_reactor_turn::ReactorTurnState>, events: Vec<Event>, late_clock: bool, host: &mut semio_plugin_testing_caller::OriginalFixtureCaller) -> (Result<(), semio_framework::Fault>, Option<semio_framework::kernel::ActorUiPatchReceipt>) {
    let mut receipt = None;
    let mut event = events.into_iter().next();
    let result = host.host_turn(|cx| {
        let budget = reactor_native_lifecycle_budget(cx);
        Ok(::semio_framework_async::poll::resolve_ready(semio_plugin_reactor_turn::poll_kernel_output(runtime, turn_state.as_ref(), &mut event, &mut None, None, budget, |result| {
            receipt = result.ui_patch_receipt;
            if late_clock {
                std::thread::sleep(std::time::Duration::from_micros(semio_framework_trace::GUEST_LIFECYCLE_TURN_CEILING_US + 1));
                Ok(())
            } else {
                Err(semio_plugin_reactor_lifecycle::life_reactor_close::reactor_close_fault("injected output conversion failure"))
            }
        }, |_, ()| (), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity(), cx)).map_err(|failure| failure.primary_fault().cloned().expect("a refused output carries its primary fault")))
    }).expect("the faulted-output native turn is itself a funded host turn");
    (result, receipt)
}

#[doc(hidden)]
pub async fn reactor_native_lifecycle_ack(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<TestRuntimeApps>, turn_state: std::pin::Pin<&semio_plugin_reactor_turn::ReactorTurnState>, receipt: ActorInstanceLifecycleReceipt, host: &mut semio_plugin_testing_caller::OriginalFixtureCaller) {
    reactor_native_lifecycle_poll(runtime, turn_state.as_ref(), vec![Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt })], host).await;
}

#[doc(hidden)]
pub async fn reactor_native_lifecycle_finish(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<TestRuntimeApps>, turn_state: std::pin::Pin<&semio_plugin_reactor_turn::ReactorTurnState>, lifetime: ActorInstanceLifetime, request_sequence: u64, host: &mut semio_plugin_testing_caller::OriginalFixtureCaller) {
    use semio_framework::kernel::{ActorInstanceCloseRequest, ActorInstanceLifecycleReceipt as Receipt, Event};
    let request = ActorInstanceCloseRequest { lifetime, request_sequence };
    let first = reactor_native_lifecycle_poll(runtime, turn_state.as_ref(), vec![Event::InstanceClose(request)], host).await.lifecycle_receipt.expect("accepted native close");
    let Receipt::Accepted { close_generation, .. } = first else { panic!("close must publish Accepted before Retired") };
    assert!(close_generation > 0);
    assert!(semio_plugin_reactor_lifecycle::life_instance_registry::instance_lifetime::plugin_capture_instance_close(runtime, lifetime.instance_id).is_err());
    let duplicate = reactor_native_lifecycle_poll(runtime, turn_state.as_ref(), vec![Event::InstanceClose(request)], host).await.lifecycle_receipt;
    assert_eq!(duplicate, Some(first), "duplicate exact close retains the same native generation");
    reactor_native_lifecycle_ack(runtime, turn_state.as_ref(), first, host).await;
    let mut retired = None;
    for _ in 0..16384 {
        let turn = reactor_native_lifecycle_poll(runtime, turn_state.as_ref(), Vec::new(), host).await;
        if let Some(receipt @ Receipt::Retired { .. }) = turn.lifecycle_receipt {
            let lifetimes = runtime.guest_lifetimes.borrow();
            let owner = lifetimes.get(lifetime.instance_id).unwrap().cell.owner().unwrap();
            assert!(semio_plugin_reactor_lifecycle::instance_lifetime::GuestLifetimeOwner::terminal_is_empty(owner, &semio_plugin_reactor_core::ReactorClosePeers).unwrap(), "Retired must prove actual native emptiness");
            retired = Some(receipt);
            break;
        }
        std::thread::yield_now();
    }
    let retired = retired.expect("bounded real reactor and native close retirement");
    let Receipt::Retired { close_generation: retired_generation, .. } = retired else { unreachable!() };
    assert_eq!(retired_generation, close_generation);
    assert!(runtime.guest_lifetimes.borrow().get(lifetime.instance_id).is_some(), "terminal receipt keeps its native owner");
    for _ in 0..8 {
        reactor_native_lifecycle_ack(runtime, turn_state.as_ref(), retired, host).await;
        if runtime.guest_lifetimes.borrow().get(lifetime.instance_id).is_none() { break; }
    }
    assert!(runtime.guest_lifetimes.borrow().get(lifetime.instance_id).is_none(), "exact final ACK releases the structural owner");
}

// 🧾️ `Effect::LoadDocument` for a CHILDLESS single-document app — architect's, animate's and
// writer's exact shape. The composition suite next door only ever drives archives that carry owned
// members; the whole-document swap a `setActiveExample` emits carries `members: []` and a bare
// `store::os_store::text_format::empty_document_spr`, and that lane had no native coverage at all. Every batch-A plugin
// died on it with one opaque sentence (`📓️b1a-dormant-plugin-boots.md`).

/// 🏛️ The app shape every `setActiveExample` plugin has: cold-replay `bounded_document_store_owners`, the framework-default
/// document store initialization job, a disposer, a one-item artifact
/// preparation factory, and a snapshot with no `#[child]` field. Delegates every other hook to
/// `TestApp::<true>` so this fixture states only what it is testing.
#[doc(hidden)]
#[derive(Default)]
pub struct SingleDocumentApp;

impl ArtifactApp for SingleDocumentApp {
    fn parent_replay_probe_factory()->Option<store::ParentReplayProbeFactory<Self::Snapshot,Self::Mutation>>{Some(store::ParentReplayProbeFactory::native())}
    const APP_ID: &'static str = "s.test.single-document@1/*#editor";
    const DOCUMENT_SCHEMA: &'static str = "semio.test.single-document/v1";
    const DIALECT: Dialect = Dialect { artifact_kind: "s.test.single-document", standard: StandardId("1"), subset: SubsetId::ANY };

    type Snapshot = TestSnapshot;
    type Mutation = TestMutation;
    type Config = TestConfig;
    type ConfigMutation = TestConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = PublicationPresence;
    type PresenceMutation = PublicationPresenceMutation;
    type Transient = PublicationTransient;
    type TransientMutation = PublicationTransientMutation;
    type Command = TestCommand;

    /// 🗂️ One stored file per drawing, named by its count, so a byte-reference query tells documents apart.
    fn snapshot_byte_references(snapshot: &Self::Snapshot, output: &mut [protocol::ByteReference], admit: &mut dyn FnMut(u64) -> bool) -> Option<usize> {
        let count = u8::try_from(snapshot.count).ok()?;
        admit(1).then_some(())?;
        *output.first_mut()? = protocol::ByteReference { root: [count; 32], byte_size: u64::from(count) + 1 };
        Some(1)
    }

    fn reference_birth()->Option<fn()->Result<Self::Snapshot,semio_framework::Fault>>{Some(||{
        Ok(TestSnapshot { count: 0, label: "initial".into(), slot: Vec::new() })
    })}

    async fn handle(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &InteractionView<'_>,
        _view_state: Option<&ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &semio_framework_2d_compute::EngineHandles,
    ) -> Result<Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>, Fault> {
        Ok(Emit::default())
    }

    /// 📚️ The refresh poll's whole-document replacement, minted the way every app mints one:
    /// `encode_pack` plus a bare `store::os_store::text_format::empty_document_spr` naming the APP, not the live store.
    /// This lane never passed through the runtime's identity stamp.
    async fn pending_effects(_owner: &ArtifactInstanceOperationOwnerHandle, _doc: &semio_plugin_decl_views::ArtifactPendingView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _view: Option<&ViewModel>) -> Vec<Effect> {
        let pack = <TestSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&TestSnapshot { count: 42, label: "example".into(), slot: Vec::new() });
        let spr = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr(Self::APP_ID, Self::DOCUMENT_SCHEMA));
        vec![Effect::LoadDocument { pack, spr }]
    }

    async fn render(_body_key: &str, _doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, _view_state: &ViewModel) -> UiAssemblyResult<ComponentTree> {
        built_text_to_component_tree(semio_ui_locale::Label::data("Single-document fixture"))
    }

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(test_document_preparation_factory())
    }

    fn build_document_store_owners(grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_framework_value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_plugin_store_lifecycle::store_lifecycle::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant))
    }

    fn build_document_store_disposer() -> Option<Box<dyn ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(bounded_document_store_disposer::<Self::Snapshot, Self::Mutation>())
    }

    fn build_config_store_disposer() -> Option<Box<dyn ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        TestApp::<false>::build_config_store_disposer()
    }

    fn build_draft_store_disposer() -> Option<Box<dyn ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        TestApp::<false>::build_draft_store_disposer()
    }

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        TestApp::<false>::build_presence_local_root_retirement_factory()
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        TestApp::<false>::build_presence_peer_retirement_factory()
    }

    fn build_presence_store_disposer() -> Option<Box<dyn ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        TestApp::<false>::build_presence_store_disposer()
    }

    fn build_transient_store_disposer() -> Option<Box<dyn ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        TestApp::<false>::build_transient_store_disposer()
    }
}

#[doc(hidden)]
pub type SingleDocumentAppUnderTest = VcsArtifactApp<SingleDocumentApp, TestMembers>;

#[doc(hidden)]
pub async fn drive_single_document_archive(app: &mut SingleDocumentAppUnderTest, operation: u64, cx:&mut semio_framework_job::StepContext<'_>) -> protocol::DocumentArchiveLoadStatus {
    semio_plugin_testing_laws::artifact_app_laws::settle_store_constructor(app, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy());
    let mut last = None;
    let (fresh, (fresh_grant, _)) = (semio_plugin_testing_laws::OriginalFixtureCaller::turn_fuel(), cx.original_turn_ceiling());
    for _ in 0..semio_plugin_testing_laws::OriginalFixtureCaller::maximum_turns() {
        semio_plugin_testing_laws::artifact_app_laws::fixture_renew_turn(cx, fresh, fresh_grant).expect("single-document archive turn renewal");
        cx.consume_fuel(1);
        let grant = cx.retained_grant();
        PluginApp::maintenance_step(app, cx, grant).expect("single-document archive maintenance step");
        let status = Box::pin(PluginApp::poll_document_archive_load(app, operation, &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity(), cx)).await.expect("single-document archive operation status");
        last = Some(format!("{status:?}"));
        if matches!(status.state, protocol::DocumentArchiveLoadState::Ready | protocol::DocumentArchiveLoadState::Cancelled | protocol::DocumentArchiveLoadState::Fault) {
            return status;
        }
        semio_framework_async::yield_once().await;
    }
    panic!("single-document archive exceeded its public maintenance progress authority: last status {last:?}, {}", PluginApp::typed_operation_diagnostic(app))
}

#[doc(hidden)]
pub fn archive_fault_text(status: &protocol::DocumentArchiveLoadStatus) -> String {
    if status.fault.is_empty() {
        return "<no fault bytes>".to_string();
    }
    semio_framework_diagnostic::decode_fault_bytes(&status.fault).describe()
}
