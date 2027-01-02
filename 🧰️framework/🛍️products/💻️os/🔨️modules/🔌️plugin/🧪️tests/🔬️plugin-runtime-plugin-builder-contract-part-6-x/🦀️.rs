/// 🔬️ Items of Part 6 of 7 of the plugin builder contract laws that came from included fixture files.


use semio_plugin_ownership::bounded_ownership::{ARTIFACT_LIVE_OUTPUT_SLOTS, PluginLifecycleStep};
use semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::TestMembers;

#[semio_framework_async_macros::async_test]
async fn preview_close_keeps_its_exact_key_until_pending_birth_is_retired() {
    let law:serde_json::Value=serde_json::from_str(include_str!("preview-pending.json")).unwrap();
    let mut caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original preview caller");let mut cx=caller.context();
    let mut app=Box::pin(VcsArtifactApp::<SingleDocumentApp,TestMembers>::new(SingleDocumentApp,protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()),semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(),&mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity())).await.expect("mounted preview app");
    for _ in 0..32 {if app.tools.tool_cancellations.ready(){break}let parent=cx.original_source_parent().unwrap();app.tools.tool_cancellations.admit_step(parent,&mut cx).unwrap();}
    assert!(app.tools.tool_cancellations.ready());
    let mut source=None;cx.original_source_parent().unwrap().admit_loan(&mut source,&mut cx).unwrap();let source=source.expect("original preview source");
    let key=semio_plugin_operation::ToolOperationKey{app_instance_id:1,document:semio_plugin_operation::ArtifactDocumentAuthority(1),operation_id:semio_framework_job::allocate_operation_id(),base_revision:semio_framework_job::RevisionId(0),generation:cx.generation()};
    for _ in 0..law["birthTurns"].as_u64().unwrap(){assert!(app.tools.tool_cancellations.begin_keyed(&key,&mut cx).unwrap().is_none());}
    let grant=cx.retained_grant();
    app.tools.agent_lane_preview=Some(semio_plugin_job::AgentLanePreview{key:Some(key.clone()),caller:std::mem::ManuallyDrop::new(Some(source)),starting:true,producer_request:None,producer_construction:Default::default(),producer_request_retirement:None,producer:None,children:None,completion:None,completion_close:None,lease:None,lease_close:None,config:semio_framework_job_worker_authority::BatchDriveConfig{retained:grant,site:"plugin_agent_lane_preview",stage:semio_framework_job::InteractiveStage::InteractiveStep,fuel_per_step:0,step_budget_us:0},maximum_bytes:0,steps:0,publication:None,complete:false,closing:false,publication_close:None});
    app.tools.close_agent_lane_preview(&mut cx,grant).unwrap();
    assert_eq!(app.tools.agent_lane_preview.as_ref().and_then(|preview|preview.key.as_ref()),law["keyRetainedUntilBirthRetires"].as_bool().unwrap().then_some(&key),"the original preview key cannot be forgotten while its issuer still owns the partial birth");
    for _ in 0..256 {if app.tools.agent_lane_preview.is_none(){break}app.tools.close_agent_lane_preview(&mut cx,grant).unwrap();}
    assert!(app.tools.agent_lane_preview.is_none(),"preview close must finish after its original pending birth retires");
    close_member_admission_app(&mut app,&mut cx);let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).expect("original preview source retirement");
}

/// 🪙️ Runs one operation inside the allocation effect of a funded original retirement pump turn.
fn run_retirement_effect<R>(grant: semio_framework_value::retained_clone::RetainedCloneGrant, operation: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> R) -> R {
    semio_framework_job::OriginalRetirementPump::new()
        .turn(1 << 16, u64::MAX, semio_framework_job::logical_now_us, grant)
        .and_then(|mut turn| turn.with_effect(operation))
        .expect("the retirement effect has a finite original Source turn")
        .map(|(output, _)| output)
        .expect("the retirement effect is funded")
}

/// 🧹️ One bounded close step of a completed-record owner through its funded retirement effect.
fn close_retained_owner(owner: &mut dyn store::os_store::owned_schema_decode::ArtifactEnvelopeCompletedRecord<TestSnapshot, TestMutation>, context: &str) -> store::RetainedCloneStep {
    match run_retirement_effect(store::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 }, |effect| owner.close_step(effect)) {
        semio_framework_value::RetainedWorkPoll::Complete(outcome) => outcome.result.unwrap_or_else(|_| panic!("{context}")),
        semio_framework_value::RetainedWorkPoll::Pending { .. } => panic!("{context}: pending"),
    }
}
#[semio_framework_async_macros::async_test]
async fn reactor_native_lifecycle_retains_exact_close_until_ack() {
    let _arena = semio_plugin_testing_laws::FixtureUiArena::admit();
    let mut host = semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("native host caller admission");
    use semio_framework::kernel::{ActorInstanceCloseRequest, ActorInstanceLifecycleReceipt as Receipt, Event};
    let fixture: Value = serde_json::from_str(include_str!("../../⚛️reactor/🚪️lifetime/🧪️tests/🧫️fixtures/🧵️production.json")).unwrap();
    let instance = fixture["open"]["instance_id"].as_u64().unwrap() as u32;
    let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::<TestRuntimeApps>::new(semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::reactor_native_lifecycle_policy()).expect("explicit test mounted owner policy");
    let turn_state = std::pin::pin!(semio_plugin_reactor_turn::ReactorTurnState::new());
    semio_plugin_runtime_instances::inst_descriptor::install_plugin_bundle(&runtime, __semio_plugin_bundle().await.unwrap());
    let captured = reactor_native_lifecycle_open_poll(&runtime, turn_state.as_ref(), vec![reactor_native_lifecycle_open(instance, 8, "native-fixture".into())], &mut host).await.lifecycle_receipt.expect("Captured receipt");
    let Receipt::Captured { lifetime, request_sequence } = captured else { panic!("open must emit Captured") };
    assert_eq!(request_sequence, 8);
    assert!(!runtime.guest_lifetimes.borrow().get(instance).unwrap().cell.is_live());
    assert_eq!(semio_plugin_runtime_instances::inst_wire_frames::instance_actor(&runtime, instance).await.expect("admitted actor"), "native-fixture");
    let early = Event::InstanceClose(ActorInstanceCloseRequest { lifetime, request_sequence: 9 });
    assert!(reactor_native_lifecycle_is_refused(&runtime, turn_state.as_ref(), early, &mut host).await);
    assert!(semio_plugin_reactor_lifecycle::life_instance_registry::instance_lifetime::plugin_capture_instance_close(&runtime, instance).is_ok());
    reactor_native_lifecycle_ack(&runtime, turn_state.as_ref(), captured, &mut host).await;
    assert!(runtime.guest_lifetimes.borrow().get(instance).unwrap().cell.is_live());
    reactor_native_lifecycle_finish(&runtime, turn_state.as_ref(), lifetime, 9, &mut host).await;
    host.retire_host().expect("paid native host retirement");
}

/// 🧯️ The close-cleanup worker admission completes within a bounded number of host turns under the documented interactive grant: one admission step per turn, never an idle grant.
#[semio_framework_async_macros::async_test]
async fn reactor_native_close_cleanup_admits_its_worker_under_the_documented_close_grant() {
    let _arena = semio_plugin_testing_laws::FixtureUiArena::admit();
    let mut host = semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("native host caller admission");
    use semio_framework::kernel::{ActorInstanceCloseRequest, ActorInstanceLifecycleReceipt as Receipt, Event};
    let policy = semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::reactor_native_lifecycle_policy();
    assert_eq!(policy, semio_plugin_mounted_owner::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT);
    assert!(policy.close.maximum_items >= 64, "a close ladder of thousands of one-item units retires inside the lifecycle turn bound only under the documented 64-item close grant");
    let fixture: Value = serde_json::from_str(include_str!("../../⚛️reactor/🚪️lifetime/🧪️tests/🧫️fixtures/🧵️production.json")).unwrap();
    let instance = fixture["open"]["instance_id"].as_u64().unwrap() as u32;
    let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::<TestRuntimeApps>::new(policy).expect("explicit test mounted owner policy");
    let turn_state = std::pin::pin!(semio_plugin_reactor_turn::ReactorTurnState::new());
    semio_plugin_runtime_instances::inst_descriptor::install_plugin_bundle(&runtime, __semio_plugin_bundle().await.unwrap());
    let captured = reactor_native_lifecycle_open_poll(&runtime, turn_state.as_ref(), vec![reactor_native_lifecycle_open(instance, 8, "native-fixture".into())], &mut host).await.lifecycle_receipt.expect("Captured receipt");
    let Receipt::Captured { lifetime, .. } = captured else { panic!("open must emit Captured") };
    reactor_native_lifecycle_ack(&runtime, turn_state.as_ref(), captured, &mut host).await;
    let first = reactor_native_lifecycle_poll(&runtime, turn_state.as_ref(), vec![Event::InstanceClose(ActorInstanceCloseRequest { lifetime, request_sequence: 9 })], &mut host).await.lifecycle_receipt.expect("accepted native close");
    reactor_native_lifecycle_ack(&runtime, turn_state.as_ref(), first, &mut host).await;
    let (mut admitted_at, mut retired) = (None, None);
    for turn in 0..16384usize {
        let polled = reactor_native_lifecycle_poll(&runtime, turn_state.as_ref(), Vec::new(), &mut host).await;
        if admitted_at.is_none() {
            let quarantine = runtime.close_quarantine.borrow();
            if quarantine.next_entry_from(0).is_some_and(|(_, _, entry)| entry.state.pump.lock().unwrap().session.is_some()) { admitted_at = Some(turn); }
        }
        if let Some(receipt @ Receipt::Retired { .. }) = polled.lifecycle_receipt { retired = Some(receipt); break; }
    }
    assert!(admitted_at.is_some_and(|turn| turn < 256), "close-cleanup worker admission completes within 256 host turns, got {admitted_at:?}");
    let retired = retired.expect("the close ladder retires inside the lifecycle turn bound under the documented grant");
    for _ in 0..8 {
        reactor_native_lifecycle_ack(&runtime, turn_state.as_ref(), retired, &mut host).await;
        if runtime.guest_lifetimes.borrow().get(instance).is_none() { break; }
    }
    assert!(runtime.guest_lifetimes.borrow().get(instance).is_none(), "exact final ACK releases the structural owner");
    host.retire_host().expect("paid native host retirement");
}

/// 🎟️ The native kernel adopts a marked picker in FIFO order and drives cancellation on its original Source.
#[semio_framework_async_macros::async_test]
async fn reactor_native_picker_adopts_in_fifo_order_and_retires_on_cancel() {
    let _arena = semio_plugin_testing_laws::FixtureUiArena::admit();
    use semio_framework::kernel::{
        ActorInstanceCloseRequest, ActorInstanceLifecycleAck, ActorInstanceLifecycleReceipt as Receipt,
        CommandIngressStatus, OriginalActorTurnWork, OriginalMediaControlEvent, OriginalMediaWireControl,
        OriginalMediaWireLoan, OriginalMediaWirePhase, OriginalMediaWireResult, RetainedTurnInput,
        ORIGINAL_MEDIA_COMMAND_KIND,
    };
    use semio_plugin_decl_media::original_media::{OriginalMediaLoan, issue::{decode_picker_effect, issue_file_picker, pending_picker_effect}};
    use semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime;

    async fn poll(runtime: &PluginRuntime<TestRuntimeApps>, turn_state: std::pin::Pin<&semio_plugin_reactor_turn::ReactorTurnState>, mut event: Option<Event>, cx: &mut semio_framework_job::StepContext<'_>) -> TurnResult {
        semio_plugin_testing_laws::artifact_app_laws::fixture_next_host_turn(cx).expect("the picker turn renews its host turn");
        if cx.original_source_epoch().is_none() { cx.bind_original_source_epoch(1).expect("the picker turn binds its actor epoch"); }
        let retained = RetainedTurnInput {
            operation: cx.operation().0,
            generation: cx.generation().0,
            epoch: cx.original_source_epoch().expect("fixture Source epoch"),
            work: OriginalActorTurnWork {
                clock_binding: cx.original_clock_binding().expect("fixture Source clock"),
                absolute_deadline_us: cx.original_absolute_deadline_us(),
                fuel: cx.fuel_remaining(),
            },
            grant: cx.retained_grant(),
        };
        semio_plugin_reactor_turn::poll_kernel(runtime, turn_state.as_ref(), &mut event, &mut None, None,
            Budget::from_retained(retained, 64, 16, 65_536, 16),
            &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity(), cx,
        ).await.expect("authenticated picker kernel turn")
    }

    let fixture: Value = serde_json::from_str(include_str!("../../⚛️reactor/🚪️lifetime/🧪️tests/🧫️fixtures/🧵️production.json")).unwrap();
    let law = &fixture["picker"];
    let instance = fixture["open"]["instance_id"].as_u64().unwrap() as u32;
    let open_sequence = fixture["open"]["request_sequence"].as_u64().unwrap();
    let request = law["request"].as_u64().unwrap();
    let maximum = u32::try_from(law["maximum_file_bytes"].as_u64().unwrap()).unwrap();
    let expected: Vec<&str> = law["effect_order"].as_array().unwrap().iter().map(|entry| entry.as_str().unwrap()).collect();
    let runtime = PluginRuntime::<TestRuntimeApps>::new(semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy()).unwrap();
    let turn_state = std::pin::pin!(semio_plugin_reactor_turn::ReactorTurnState::new());
    semio_plugin_runtime_instances::inst_descriptor::install_plugin_bundle(&runtime, __semio_plugin_bundle().await.unwrap());
    let mut scope = semio_plugin_testing_caller::OriginalFixtureScope::admit();
    let mut opened = poll(&runtime, turn_state.as_ref(), Some(reactor_native_lifecycle_open(instance, open_sequence, "native-picker".into())), scope.cx()).await;
    for _ in 0..semio_plugin_testing_caller::OriginalFixtureCaller::maximum_turns() {
        if opened.lifecycle_receipt.is_some() { break; }
        opened = poll(&runtime, turn_state.as_ref(), None, scope.cx()).await;
    }
    let captured = opened.lifecycle_receipt.expect("captured picker instance");
    let Receipt::Captured { lifetime, .. } = captured else { panic!("picker app must capture its lifetime") };
    poll(&runtime, turn_state.as_ref(), Some(Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt: captured })), scope.cx()).await;

    let cell = runtime.instances.borrow().get(instance).unwrap().clone();
    let wire_loan = {
        let mut mounted = cell.instance.try_lock().expect("live picker app");
        let (document_id, revision) = mounted.app.original_media_live_document().expect("live document identity");
        let wire = OriginalMediaWireLoan {
            operation_id: format!("{request:016x}"),
            generation: format!("{:016x}", scope.cx().generation().0),
            instance_id: instance,
            document_id: document_id.to_owned(),
            base_revision: revision.iter().map(|byte| format!("{byte:02x}")).collect(),
        };
        let loan = OriginalMediaLoan { operation_id: request, generation: scope.cx().generation().0, instance_id: instance,
            document_id: &wire.document_id, base_revision: &revision };
        let accept = law["accept"].as_str().unwrap();
        let target: [u64; 8] = serde_json::from_value(law["target"].clone()).unwrap();
        let marked = issue_file_picker(loan, target, RequestId(request), accept, maximum as usize, scope.cx()).unwrap().expect("funded internal picker marker");
        assert!(pending_picker_effect(&marked));
        let mut intent = None;
        assert!(decode_picker_effect(&marked).unwrap().prepare(&mut intent, scope.cx()).unwrap());
        assert_eq!(intent.unwrap().target(), target);
        let TestRuntimeApps::Test(app) = &mut mounted.app;
        let outbox = &mut app.tools.typed_effect_outbox;
        outbox.push(semio_plugin_instance_jobs::jobs_components::OwnedHostEffect::independent(Effect::Notify { message: expected[0].into() })).unwrap();
        outbox.push(semio_plugin_instance_jobs::jobs_components::OwnedHostEffect{effect:marked,owner:semio_plugin_instance_jobs::jobs_components::HostEffectOwner::Mounted{origin:Some(semio_framework::kernel::MountedUiActionOrigin{activation_generation:lifetime.activation_generation,action_sequence:7}),operation:request,generation:scope.cx().generation().0,instance},issuance:None}).unwrap();
        outbox.push(semio_plugin_instance_jobs::jobs_components::OwnedHostEffect::independent(Effect::Notify { message: expected[2].into() })).unwrap();
        wire
    };
    let mut effects = Vec::new();
    let mut issued_loan = None;
    for _ in 0..64 {
        let turn = poll(&runtime, turn_state.as_ref(), None, scope.cx()).await;
        for effect in turn.effects {
            assert!(!pending_picker_effect(&effect), "the internal marker must stay behind the public effect boundary");
            match effect {
                Effect::Notify { message } if message == expected[0] || message == expected[2] => effects.push(message),
                Effect::RequestFileOpen { req, read_as, accept, import_action, max_file_bytes, args: Some(args), .. } if req.0 == request => {
                    assert!(read_as.is_none(), "adoption issues the raw capsule");
                    assert_eq!(accept, law["accept"].as_str().unwrap());
                    assert_eq!(import_action, "import-media");
                    assert_eq!(max_file_bytes, Some(maximum));
                    let loan = args.get("originalMedia").and_then(|media| media.get("loan")).expect("adopted public loan");
                    let loan: OriginalMediaWireLoan = semio_framework_value::FromValue::from_value(loan.clone()).expect("public wire loan");
                    assert_eq!((&loan.operation_id, &loan.generation, loan.instance_id, &loan.document_id, &loan.base_revision),
                        (&wire_loan.operation_id, &wire_loan.generation, wire_loan.instance_id, &wire_loan.document_id, &wire_loan.base_revision));
                    assert!(issued_loan.replace(loan).is_none(), "the picker must be adopted only once");
                    effects.push("picker".into());
                }
                _ => {}
            }
        }
        if effects.len() >= expected.len() { break; }
    }
    assert_eq!(effects, expected, "the marked picker becomes public between its original neighbors");
    assert!(runtime.guest_lifetimes.borrow().get(instance).unwrap().raw_media.picker.issued_loan().is_some());

    let cancel = Event::OriginalMediaControl(OriginalMediaControlEvent {
        loan: issued_loan.expect("the host receives the loan used for Cancel"), owner: u64::from(instance),
        seq: law["cancel_sequence"].as_u64().unwrap(),
        kind: ORIGINAL_MEDIA_COMMAND_KIND, extent: 0, control: OriginalMediaWireControl::Cancel,
    });
    let CommandIngressStatus::OriginalMediaAck(pending) = poll(&runtime, turn_state.as_ref(), Some(cancel), scope.cx()).await.command_ingress
        else { panic!("the raw picker must receive the Cancel control") };
    assert!(matches!(pending.phase, OriginalMediaWirePhase::Cancel));
    assert!(matches!(pending.result, OriginalMediaWireResult::Pending));
    assert!(runtime.guest_lifetimes.borrow().get(instance).unwrap().raw_media.picker.receipt_due());
    let cancelled = poll(&runtime, turn_state.as_ref(), None, scope.cx()).await;
    let CommandIngressStatus::OriginalMediaAck(receipt) = cancelled.command_ingress
        else { panic!("the next kernel turn must advance the exact cancelling picker") };
    assert!(matches!(receipt.phase, OriginalMediaWirePhase::Cancel));
    assert!(matches!(receipt.result, OriginalMediaWireResult::Accepted));
    drop(cell);

    let close = Event::InstanceClose(ActorInstanceCloseRequest { lifetime, request_sequence: open_sequence + 1 });
    let accepted = poll(&runtime, turn_state.as_ref(), Some(close), scope.cx()).await.lifecycle_receipt.expect("accepted picker instance close");
    assert!(matches!(accepted, Receipt::Accepted { .. }));
    poll(&runtime, turn_state.as_ref(), Some(Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt: accepted })), scope.cx()).await;
    let mut retired = None;
    for _ in 0..semio_plugin_testing_caller::OriginalFixtureCaller::maximum_turns() {
        if let Some(receipt @ Receipt::Retired { .. }) = poll(&runtime, turn_state.as_ref(), None, scope.cx()).await.lifecycle_receipt {
            retired = Some(receipt);
            break;
        }
    }
    let retired = retired.expect("the real picker lifetime retires with the original caller");
    for _ in 0..8 {
        poll(&runtime, turn_state.as_ref(), Some(Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt: retired })), scope.cx()).await;
        if runtime.guest_lifetimes.borrow().get(instance).is_none() { break; }
    }
    assert!(runtime.guest_lifetimes.borrow().get(instance).is_none());
    scope.retire();
}

#[semio_framework_async_macros::async_test]
async fn reactor_native_lifecycle_rejects_foreign_and_colliding_owners() {
    let _arena = semio_plugin_testing_laws::FixtureUiArena::admit();
    let mut host = semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("native host caller admission");
    use semio_framework::kernel::{ActorInstanceCloseRequest, ActorInstanceLifecycleAck, ActorInstanceLifecycleReceipt as Receipt, Event};
    let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::<TestRuntimeApps>::new(semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::reactor_native_lifecycle_policy()).expect("explicit test mounted owner policy");
    let turn_state = std::pin::pin!(semio_plugin_reactor_turn::ReactorTurnState::new());
    semio_plugin_runtime_instances::inst_descriptor::install_plugin_bundle(&runtime, __semio_plugin_bundle().await.unwrap());
    assert!(reactor_native_lifecycle_is_refused(&runtime, turn_state.as_ref(), reactor_native_lifecycle_open(7, 8, "a".repeat(semio_plugin_reactor_lifecycle::life_instance_registry::PLUGIN_RUNTIME_ACTOR_BYTES + 1)), &mut host).await);
    assert!(runtime.guest_lifetimes.borrow().get(7).is_none());
    assert!(semio_plugin_reactor_lifecycle::life_instance_registry::instance_lifetime::plugin_capture_instance_close(&runtime, 7).is_err());
    let captured = reactor_native_lifecycle_open_poll(&runtime, turn_state.as_ref(), vec![reactor_native_lifecycle_open(7, 8, "native-fixture".into())], &mut host).await.lifecycle_receipt.unwrap();
    let Receipt::Captured { lifetime, .. } = captured else { panic!("real captured owner") };
    assert!(reactor_native_lifecycle_is_refused(&runtime, turn_state.as_ref(), reactor_native_lifecycle_open(1031, 8, "collision".into()), &mut host).await);
    assert_eq!(runtime.guest_lifetimes.borrow().get(7).unwrap().cell.lifetime(), lifetime);
    reactor_native_lifecycle_ack(&runtime, turn_state.as_ref(), captured, &mut host).await;
    for foreign in [
        ActorInstanceLifetime { activation_generation: 42, ..lifetime },
        ActorInstanceLifetime { guest_lifetime: lifetime.guest_lifetime + 1, ..lifetime },
    ] {
        assert!(reactor_native_lifecycle_is_refused(&runtime, turn_state.as_ref(), Event::InstanceClose(ActorInstanceCloseRequest { lifetime: foreign, request_sequence: 9 }), &mut host).await);
        assert!(semio_plugin_reactor_lifecycle::life_instance_registry::instance_lifetime::plugin_capture_instance_close(&runtime, 7).is_ok());
        assert!(runtime.guest_lifetimes.borrow().get(7).unwrap().cell.is_live());
    }
    let wrong = Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt: Receipt::Retired { lifetime, request_sequence: 9, close_generation: 1 } });
    assert!(reactor_native_lifecycle_is_refused(&runtime, turn_state.as_ref(), wrong, &mut host).await);
    reactor_native_lifecycle_finish(&runtime, turn_state.as_ref(), lifetime, 9, &mut host).await;
    let reopened = reactor_native_lifecycle_open_poll(&runtime, turn_state.as_ref(), vec![reactor_native_lifecycle_open(7, 10, "native-fixture".into())], &mut host).await.lifecycle_receipt.unwrap();
    let Receipt::Captured { lifetime: replacement, .. } = reopened else { panic!("new captured owner") };
    assert!(replacement.guest_lifetime > lifetime.guest_lifetime);
    assert!(reactor_native_lifecycle_is_refused(&runtime, turn_state.as_ref(), Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt: captured }), &mut host).await);
    reactor_native_lifecycle_ack(&runtime, turn_state.as_ref(), reopened, &mut host).await;
    reactor_native_lifecycle_finish(&runtime, turn_state.as_ref(), replacement, 11, &mut host).await;
    host.retire_host().expect("paid native host retirement");
}

/// 🪪️ An open whose actor is empty or past the declared byte bound is refused at the open boundary by name, and owns no lifetime.
#[semio_framework_async_macros::async_test]
async fn reactor_native_open_refuses_an_empty_or_oversized_actor_by_name() {
    let _arena = semio_plugin_testing_laws::FixtureUiArena::admit();
    let mut host = semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("native host caller admission");
    let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::<TestRuntimeApps>::new(semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::reactor_native_lifecycle_policy()).expect("explicit test mounted owner policy");
    let turn_state = std::pin::pin!(semio_plugin_reactor_turn::ReactorTurnState::new());
    semio_plugin_runtime_instances::inst_descriptor::install_plugin_bundle(&runtime, __semio_plugin_bundle().await.unwrap());
    let bound = semio_plugin_reactor_lifecycle::life_instance_registry::PLUGIN_RUNTIME_ACTOR_BYTES;
    for (instance, actor) in [(41, String::new()), (42, "a".repeat(bound + 1))] {
        let mut event = Some(reactor_native_lifecycle_open(instance, 8, actor)); let outcome = host.host_turn(|cx| { let budget = reactor_native_lifecycle_budget(cx); Ok(::semio_framework_async::poll::resolve_ready(semio_plugin_reactor_turn::poll_kernel(&runtime, turn_state.as_ref(), &mut event, &mut None, None, budget, &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity(), cx))) }).expect("the refused native turn is itself a funded host turn");
        assert!(runtime.guest_lifetimes.borrow().get(instance).is_none(), "instance={instance}, outcome={outcome:?}, remaining_event={event:?}"); assert_eq!(outcome.as_ref().err().and_then(|failure| failure.primary_fault()).map(|fault| fault.code.0.as_str()), Some("plugin.instance-open-actor"), "instance={instance}, outcome={outcome:?}, remaining_event={event:?}");
    }
    host.retire_host().expect("paid native host retirement");
}

#[semio_framework_async_macros::async_test]
async fn reactor_native_lifecycle_output_failure_preserves_ack_and_owner() {
    let _arena = semio_plugin_testing_laws::FixtureUiArena::admit();
    let mut host = semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("native host caller admission");
    use semio_framework::kernel::{ActorInstanceLifecycleAck, ActorInstanceLifecycleReceipt as Receipt, Event};
    let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::<TestRuntimeApps>::new(semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::reactor_native_lifecycle_policy()).expect("explicit test mounted owner policy");
    let turn_state = std::pin::pin!(semio_plugin_reactor_turn::ReactorTurnState::new());
    semio_plugin_runtime_instances::inst_descriptor::install_plugin_bundle(&runtime, __semio_plugin_bundle().await.unwrap());
    let captured = reactor_native_lifecycle_open_poll(&runtime, turn_state.as_ref(), vec![reactor_native_lifecycle_open(7, 8, "native-fixture".into())], &mut host).await.lifecycle_receipt.unwrap();
    let Receipt::Captured { lifetime, .. } = captured else { panic!("real captured owner") };
    let ack = Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt: captured });
    let failed = reactor_native_lifecycle_poll_with_output_failure(&runtime, turn_state.as_ref(), vec![ack], &mut host).await;
    assert!(failed.is_err());
    {
        let lifetimes = runtime.guest_lifetimes.borrow();
        let slot = lifetimes.get(7).unwrap();
        assert_eq!(slot.cell.retained_receipt(), Some(captured));
        assert!(!slot.cell.is_live());
        assert!(slot.cell.owner().is_some());
    }
    reactor_native_lifecycle_ack(&runtime, turn_state.as_ref(), captured, &mut host).await;
    reactor_native_lifecycle_finish(&runtime, turn_state.as_ref(), lifetime, 9, &mut host).await;
    host.retire_host().expect("paid native host retirement");
}

/// 🧪️ `PATCHES`/`PENDING_PATCHES` are ONE process-wide authority per thread (the actor is a
/// singleton by design), so the two cases must not share a surface: residue from the first
/// case would otherwise be emitted by the second case's very first poll and the law would
/// report it as "a freshly queued patch was emitted immediately". Each case therefore runs
/// on its own instance pair and its own surface id, and every clause names its case.
///
/// 🩹️ A queued patch is carried by the FIRST turn that runs after it is queued. It used to
/// need two (`publish_into` the turn handback on one call, extraction on the next — one whole
/// host round trip per published surface, the `<n>:e---p` half of the two-state ping-pong in
/// `📓️reactor-reconcile-spin-2026-09-14.md` §1), and this law used to spend a preparation poll
/// on that dead turn. The extraction now belongs to the same call, so the faulting poll below
/// IS the turn that stages this patch — which is exactly what makes it the turn under test.
#[semio_framework_async_macros::async_test]
async fn reactor_output_fault_returns_real_patch_and_preserves_other_lifecycle_ack() {
    let _arena = semio_plugin_testing_laws::FixtureUiArena::admit();
    let mut host = semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("native host caller admission");
    use semio_framework::kernel::{ActorInstanceLifecycleAck, ActorInstanceLifecycleReceipt as Receipt, Event};
    for late_clock in [false, true] {
        let (instance_a, instance_b) = if late_clock { (17u32, 18u32) } else { (7u32, 8u32) };
        let surface = format!("{instance_a}:output-fault-window");
        let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::<TestRuntimeApps>::new(semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::reactor_native_lifecycle_policy()).expect("explicit test mounted owner policy");
        let turn_state = std::pin::pin!(semio_plugin_reactor_turn::ReactorTurnState::new());
        semio_plugin_runtime_instances::inst_descriptor::install_plugin_bundle(&runtime, __semio_plugin_bundle().await.unwrap());
        let captured_a = reactor_native_lifecycle_open_poll(&runtime, turn_state.as_ref(), vec![reactor_native_lifecycle_open(instance_a, 8, "native-fixture".into())], &mut host).await.lifecycle_receipt.unwrap();
        let Receipt::Captured { lifetime: a, .. } = captured_a else { unreachable!() };
        reactor_native_lifecycle_ack(&runtime, turn_state.as_ref(), captured_a, &mut host).await;
        let captured_b = reactor_native_lifecycle_open_poll(&runtime, turn_state.as_ref(), vec![reactor_native_lifecycle_open(instance_b, 8, "native-fixture".into())], &mut host).await.lifecycle_receipt.unwrap();
        let Receipt::Captured { lifetime: b, .. } = captured_b else { unreachable!() };
        crate::reactor_driver::queue_external_patch(UiPatch {
            surface: semio_ui_contract::SurfaceId::try_from(surface.as_str()).unwrap(),
            base_revision: semio_ui_contract::UiRevision(0), revision: semio_ui_contract::UiRevision(2), ops: Default::default(),
        });
        assert!(
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../⚛️reactor/📨️pending/🦀️.rs")).contains("`publish_into` is atomic (it moves the whole
    /// source or nothing), so the extraction belongs to the same call"),
            "late_clock={late_clock}: this law depends on the atomic same-call publication"
        );
        let event = Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt: captured_b });
        let (failed, provisional) = reactor_native_lifecycle_poll_with_patch_output_fault(&runtime, turn_state.as_ref(), vec![event.clone()], late_clock, &mut host).await;
        let failure = failed.expect_err("injected real output failure");
        if late_clock { assert_eq!(failure.code.0, "plugin.reactor-turn-deadline"); assert!(failure.retryable); }
        let provisional = provisional.expect("the real pending patch was staged");
        assert!(!crate::reactor_driver::patch_receipt_is_issued(provisional));
        assert_eq!(runtime.guest_lifetimes.borrow().get(instance_b).unwrap().cell.retained_receipt(), Some(captured_b));
        assert!(!runtime.guest_lifetimes.borrow().get(instance_b).unwrap().cell.is_live());
        let emitted = reactor_native_lifecycle_poll(&runtime, turn_state.as_ref(), vec![event], &mut host).await;
        let issued = emitted.ui_patch_receipt.unwrap();
        assert_eq!(issued.lifetime, a);
        assert!(issued.patch_sequence > provisional.patch_sequence);
        let patch = emitted.ui_patches.iter().find(|patch| patch.surface.0.as_str() == surface).unwrap_or_else(|| panic!("late_clock={late_clock}: the staged patch is emitted on the very next turn"));
        assert_eq!(patch.revision.0, 2, "late_clock={late_clock}");
        assert!(runtime.guest_lifetimes.borrow().get(instance_b).unwrap().cell.is_live());
        let foreign = ActorUiPatchReceipt { lifetime: ActorInstanceLifetime { guest_lifetime: a.guest_lifetime + 1, ..a }, ..issued };
        for receipt in [provisional, foreign] {
            reactor_native_lifecycle_poll(&runtime, turn_state.as_ref(), vec![Event::PatchAck { receipt, surface: surface.clone().into(), revision: 2 }], &mut host).await;
            assert!(crate::reactor_driver::patch_receipt_is_issued(issued));
        }
        reactor_native_lifecycle_poll(&runtime, turn_state.as_ref(), vec![Event::PatchAck { receipt: issued, surface: surface.clone().into(), revision: 2 }], &mut host).await;
        assert!(!crate::reactor_driver::patch_receipt_is_issued(issued));
        drop(emitted);
        reactor_native_lifecycle_finish(&runtime, turn_state.as_ref(), b, 9, &mut host).await;
        reactor_native_lifecycle_finish(&runtime, turn_state.as_ref(), a, 9, &mut host).await;
    }
    host.retire_host().expect("paid native host retirement");
}


/// 🪪️ Native opening admits an explicit actor and refuses missing or empty authority.
#[semio_framework_async_macros::async_test]
async fn reactor_native_open_preserves_the_neutral_actor_authority() {
    let _arena = semio_plugin_testing_laws::FixtureUiArena::admit();
    let mut host = semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("native host caller admission");
    let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;
    let fixture: Value = serde_json::from_str(include_str!("../../../🏪️store/🧪️tests/🧫️fixtures/🧫️actor-genesis/🔣️.json")).expect("neutral actor/genesis fixture");
    let actor = fixture["actors"]["opened"].as_str().expect("opened actor");
    let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::<TestRuntimeApps>::new(semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::reactor_native_lifecycle_policy()).expect("explicit test mounted owner policy");
    let turn_state = std::pin::pin!(semio_plugin_reactor_turn::ReactorTurnState::new());
    semio_plugin_runtime_instances::inst_descriptor::install_plugin_bundle(&runtime, __semio_plugin_bundle().await.expect("production declarations"));
    assert!(semio_plugin_runtime_instances::inst_wire_frames::instance_actor(&runtime, 23).await.is_err(), "a missing admitted actor never invents authority");
    assert!(reactor_native_lifecycle_is_refused(&runtime, turn_state.as_ref(), reactor_native_lifecycle_open(23, 1, String::new()), &mut host).await);
    assert!(runtime.guest_lifetimes.borrow().get(23).is_none(), "empty actor admission owns no instance");
    let captured = reactor_native_lifecycle_open_poll(&runtime, turn_state.as_ref(), vec![reactor_native_lifecycle_open(23, 2, actor.into())], &mut host).await.lifecycle_receipt.expect("native open receipt");
    let ActorInstanceLifecycleReceipt::Captured { lifetime, .. } = captured else { panic!("opened native lifetime") };
    reactor_native_lifecycle_ack(&runtime, turn_state.as_ref(), captured, &mut host).await;
    assert_eq!(semio_plugin_runtime_instances::inst_wire_frames::instance_actor(&runtime, 23).await.expect("admitted native actor"), actor);
    let document = semio_plugin_runtime_ops::ops_document::plugin_document_pack(&runtime, 23).await.expect("native stored document");
    let pair = semio_plugin_runtime_ops::ops_document::plugin_document_pair(&runtime, 23).await.expect("native stored pair");
    assert_eq!((&pair.0, &pair.1), (&document.pack, &document.spr), "a checkpoint stores the same binary pair as the document read");
    semio_plugin_testing_laws::artifact_app_laws::plugin_load_document(&runtime, 23, &document, &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity(), cx).await.expect("native bounded document reload");
    assert_eq!(semio_plugin_runtime_instances::inst_wire_frames::instance_actor(&runtime, 23).await.expect("native actor after reload"), actor);
    reactor_native_lifecycle_finish(&runtime, turn_state.as_ref(), lifetime, 3, &mut host).await;
    let reopened = reactor_native_lifecycle_open_poll(&runtime, turn_state.as_ref(), vec![reactor_native_lifecycle_open(23, 4, actor.into())], &mut host).await.lifecycle_receipt.expect("native reopen receipt");
    let ActorInstanceLifecycleReceipt::Captured { lifetime, .. } = reopened else { panic!("reopened native lifetime") };
    reactor_native_lifecycle_ack(&runtime, turn_state.as_ref(), reopened, &mut host).await;
    assert_eq!(semio_plugin_runtime_instances::inst_wire_frames::instance_actor(&runtime, 23).await.expect("reopened native actor"), fixture["actors"]["reopened"].as_str().expect("reopened actor"));
    reactor_native_lifecycle_finish(&runtime, turn_state.as_ref(), lifetime, 5, &mut host).await;
    let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");
    host.retire_host().expect("paid native host retirement");
}

// 🧮️ …and what one turn RETAINS. `🖥️host/🧪️tests/🔬️poll-turn-memory` measured 4 437 B of guest
// linear memory per `poll` turn against a live instance on the real `wasm32-wasip2` component —
// identically for two different apps and with `max_frames = 0`, so the owner is a framework phase.
// This is the same measurement natively, through `PLUGIN_HEAP_WITNESS`, where it can be attributed
// to a phase with `SEMIO_RUNTIME_DIAGNOSTICS=1`.

/// ⏱️ Settled turns measured; growth is linear in the leak, so a short run extrapolates.
const SETTLED_TURNS: isize = 256;

/// 📐️ A settled turn may retain at most this much — one turn of a live actor holds NO new state, and
/// the guest's whole budget is one fixed linear memory with no process to restart.
const SETTLED_TURN_RETENTION_CEILING_BYTES: isize = 64;

/// 🧵️ The turn runs on THIS thread, so the law differences this thread's own allocator scope.
/// The process-wide reading is not a measurement of one turn under `cargo test`: libtest runs the
/// whole crate in one process on many threads, and the same law reads −144 B alone but tens of
/// kilobytes of its neighbours' work in a full suite. Isolating the scope is not loosening the
/// ceiling — `SETTLED_TURN_RETENTION_CEILING_BYTES` is unchanged.
///
/// 🧹️ The lifetime is retired and the runtime dropped BEFORE the assertion, never after it.
/// `NativeLifecycleRegistry`'s own `Drop` asserts that every runtime lifetime reached its
/// terminal exact ACK (`⚛️reactor/🚪️lifetime/🦀️.rs:489`); with the assertion first, a failed
/// reading unwound past `reactor_native_lifecycle_finish`, that `Drop` panicked a SECOND time
/// while unwinding, and "panic in a destructor during cleanup" is a NON-UNWINDING panic —
/// SIGABRT for the whole test binary, silently cancelling every one of this file's other laws.
/// A measurement that fails must fail as one red test, not as a process abort.
#[semio_framework_async_macros::async_test]
async fn a_settled_reactor_turn_retains_nothing_the_guest_cannot_afford() {
    let _arena = semio_plugin_testing_laws::FixtureUiArena::admit();
    let mut host = semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("native host caller admission");
    let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::<TestRuntimeApps>::new(semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::reactor_native_lifecycle_policy()).expect("explicit test mounted owner policy");
    let turn_state = std::pin::pin!(semio_plugin_reactor_turn::ReactorTurnState::new());
    semio_plugin_runtime_instances::inst_descriptor::install_plugin_bundle(&runtime, __semio_plugin_bundle().await.unwrap());
    let captured = reactor_native_lifecycle_open_poll(&runtime, turn_state.as_ref(), vec![reactor_native_lifecycle_open(4_001, 8, "turn-retention".into())], &mut host).await.lifecycle_receipt.expect("Captured receipt");
    let semio_framework::kernel::ActorInstanceLifecycleReceipt::Captured { lifetime, .. } = captured else { panic!("open must emit Captured") };
    reactor_native_lifecycle_ack(&runtime, turn_state.as_ref(), captured, &mut host).await;
    for _ in 0..32 {
        reactor_native_lifecycle_poll(&runtime, turn_state.as_ref(), Vec::new(), &mut host).await;
    }
    let settled = semio_framework_trace::retained_heap_bytes_on_this_thread();
    for _ in 0..SETTLED_TURNS {
        reactor_native_lifecycle_poll(&runtime, turn_state.as_ref(), Vec::new(), &mut host).await;
    }
    let after = semio_framework_trace::retained_heap_bytes_on_this_thread();
    let per_turn = (after - settled) / SETTLED_TURNS;
    eprintln!("settled reactor turn retention: settled={settled} after={after} per_turn={per_turn} B");
    reactor_native_lifecycle_finish(&runtime, turn_state.as_ref(), lifetime, 9, &mut host).await;
    drop(runtime);
    assert!(per_turn <= SETTLED_TURN_RETENTION_CEILING_BYTES, "a settled reactor turn retains {per_turn} B — {} B over {SETTLED_TURNS} turns; the guest's linear memory is fixed", after - settled);
    host.retire_host().expect("paid native host retirement");
}

/// 📦️ The RAW effect an app mints in `reset_document_effect`: its own `encode_pack` bytes, a bare
/// `store::os_store::text_format::empty_document_spr` carrying no composition section at all, and an EMPTY member roster.
/// This is what leaves the command handler, NOT what may legally reach the archive loader.
async fn raw_single_document_archive(doc_id: &str, snapshot: &TestSnapshot) -> protocol::DocumentArchivePack {
    protocol::DocumentArchivePack {
        parent_pack: <TestSnapshot as pack::snapshot::ArtifactPack>::encode_pack(snapshot),
        parent_spr: Box::pin(store::os_store::text_format::empty_document_spr(doc_id, SingleDocumentApp::DOCUMENT_SCHEMA)).await,
        members: Vec::new(),
    }
}

/// 🪪️ The same archive after the runtime's own `stamp_load_document_identity` — the live store's
/// id, schema, dialect and owner written into the log's composition section. `ShellHost` round-trips
/// the effect's bytes untouched, so this is exactly what the guest's archive loader receives.
async fn stamped_single_document_archive(app: &SingleDocumentAppUnderTest, snapshot: &TestSnapshot) -> protocol::DocumentArchivePack {
    let envelope = app.stores.store.envelope();
    let mut archive = Box::pin(raw_single_document_archive(&envelope.id, snapshot)).await;
    let dialect: ArtifactDialect = SingleDocumentApp::DIALECT.into();
    archive.parent_spr = Box::pin(store::os_store::text_format::stamp_document_spr_identity(&archive.parent_spr, &envelope.id, SingleDocumentApp::DOCUMENT_SCHEMA, &dialect, envelope.owner.as_ref()))
        .await
        .expect("load-document identity stamp");
    archive
}

/// 🎯️ THE slice's reproduction: a `setActiveExample`-shaped whole-document replace must land.
#[semio_framework_async_macros::async_test]
async fn a_childless_whole_document_archive_replaces_the_live_document() {
    let mut caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original composition caller input");let mut cx=caller.context();
    let mut app = Box::pin(VcsArtifactApp::<SingleDocumentApp, TestMembers>::new(SingleDocumentApp, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity())).await.expect("the reference snapshot births");
    assert_eq!(app.snapshot().expect("initial projection").label, "initial");
    let original_document_id = app.stores.store.envelope().id.clone();
    let archive = Box::pin(stamped_single_document_archive(&app, &TestSnapshot { count: 42, label: "example".into(), slot: Vec::new() })).await;
    semio_plugin_testing_laws::artifact_app_laws::admit_document_archive_load(&mut app, 91, archive, &mut cx).expect("whole-document archive admission");
    let status = Box::pin(drive_single_document_archive(&mut app, 91, &mut cx)).await;
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "whole-document archive replacement failed: {}", archive_fault_text(&status));
    PluginApp::acknowledge_document_archive_load(&mut app, 91).expect("whole-document archive acknowledgement");
    let loaded = app.snapshot().expect("replaced projection");
    assert_eq!(loaded.count, 42, "the live document was not replaced by the archive's snapshot");
    assert_eq!(loaded.label, "example");
    assert_eq!(app.stores.store.envelope().id, original_document_id, "whole-document import preserves the live authored identity");
    close_member_admission_app(&mut app, &mut cx);

    let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).expect("original composition caller paid retirement");
}

/// 🔎️ A strict inspection witness belongs to the actual live archive admission and expires on the next one.
#[semio_framework_async_macros::async_test]
async fn strict_archive_witness_tracks_real_inspection_and_next_admission() {
    let mut caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original composition caller input");let mut cx=caller.context();
    let mut app = Box::pin(VcsArtifactApp::<SingleDocumentApp, TestMembers>::new(SingleDocumentApp, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity())).await.expect("the reference snapshot births");
    let document = app.stores.store.envelope().id.clone();
    let archive = Box::pin(stamped_single_document_archive(&app, &TestSnapshot { count: 42, label: "inspect".into(), slot: Vec::new() })).await;
    semio_plugin_testing_laws::artifact_app_laws::admit_document_archive_inspection(&mut app, 95, archive, &mut cx).expect("inspection admission");
    let status = Box::pin(drive_single_document_archive(&mut app, 95, &mut cx)).await;
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "strict inspection failed: {}", archive_fault_text(&status));
    assert!(app.ingest.strict_archive_witness(&app.stores, &app.child_composition, &document, 95).is_some());
    assert!(app.ingest.strict_archive_witness(&app.stores, &app.child_composition, &document, 96).is_none());
    assert!(app.ingest.strict_archive_witness(&app.stores, &app.child_composition, "other-document", 95).is_none());
    let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:128};
    let begin=semio_plugin_testing_laws::artifact_app_laws::run_fixture_effect(grant,|effect|{let a=&mut app;a.ingest.begin_replay_ingress(&a.stores,&a.child_composition,101,95,&document,8,effect)}).unwrap().unwrap();
    let(generation,_)=begin.expect("issued replay generation");let mut offset=0;
    for _ in 0..10000{if offset==4{break}let(accepted,_)=semio_plugin_testing_laws::artifact_app_laws::run_fixture_effect(grant,|effect|{let a=&mut app;a.ingest.append_replay_ingress(&a.stores,&a.child_composition,101,generation,offset,8,&b"data"[offset..],effect)}).unwrap().unwrap();offset+=accepted;}
    assert_eq!(offset,4);
    PluginApp::acknowledge_document_archive_load(&mut app, 95).expect("inspection acknowledgement");
    let replacement = Box::pin(stamped_single_document_archive(&app, &TestSnapshot { count: 43, label: "next".into(), slot: Vec::new() })).await;
    semio_plugin_testing_laws::artifact_app_laws::admit_document_archive_load(&mut app, 96, replacement, &mut cx).expect("next archive admission");
    assert!(app.ingest.strict_archive_witness(&app.stores, &app.child_composition, &document, 95).is_none());
    let stale=semio_plugin_testing_laws::artifact_app_laws::run_fixture_effect(grant,|effect|{let a=&mut app;a.ingest.append_replay_ingress(&a.stores,&a.child_composition,101,generation,4,8,b"more",effect)}).unwrap();assert!(stale.is_err());

    let status = Box::pin(drive_single_document_archive(&mut app, 96, &mut cx)).await;
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "replacement failed: {}", archive_fault_text(&status));
    PluginApp::acknowledge_document_archive_load(&mut app, 96).expect("replacement acknowledgement");
    close_member_admission_app(&mut app, &mut cx);
    assert!(app.ingest.replay_ingress_terminal_is_empty());
    let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).expect("original composition caller paid retirement");
}

/// 🧬️ A real inspected archive covers only its exact retained ordinary mutation after paid acknowledgement.
#[semio_framework_async_macros::async_test]
async fn inspected_archive_ordinary_replay_is_qualified_only_after_acknowledgement(){
    use semio_plugin_instance_app::ReplayIngressPoll;
    use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::set_count::SetCount;
    let law:serde_json::Value=serde_json::from_str(include_str!("../../🧵️instance/📄️docs/🦠️envelope/📥️staging/replay-coverage.json")).unwrap();
    assert!(law["cases"].as_array().unwrap().iter().any(|case|case["id"]=="single-ordinary-committed"&&case["expected"]=="exact"));
    assert!(law["cases"].as_array().unwrap().iter().any(|case|case["id"]=="same-id-altered-actor"&&case["expected"]=="refused"));
    let mut caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().unwrap();let mut cx=caller.context();
    let mut app=Box::pin(VcsArtifactApp::<SingleDocumentApp,TestMembers>::new(SingleDocumentApp,protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()),semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(),&mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity())).await.unwrap();
    semio_plugin_testing_laws::artifact_app_laws::settle_store_constructor(&mut app,semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy());
    semio_plugin_testing_laws::with_authoring_identity!(|identity|Box::pin(app.stores.store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply{mutations:vec![TestMutation::SetCount(SetCount{value:17})],transaction:None},&mut identity)).await).unwrap();
    let document=app.stores.store.envelope().id.clone();let doc=protocol::ArtifactId(document.clone());let schema=protocol::SchemaId(SingleDocumentApp::DOCUMENT_SCHEMA.into());
    let envelopes=protocol::mutation_envelope_from_edit::<TestSnapshot,TestMutation>(app.stores.store.envelope().vcs.edits.last().unwrap(),&doc,&schema).unwrap();assert_eq!(envelopes.len(),1);
    let wire=protocol::OpBinary::encode_op(&store::os_store::backbone::BackboneMessage::from_envelopes(&envelopes)).unwrap();let archive=Box::pin(PluginApp::document_archive(&app)).await.unwrap();
    semio_plugin_testing_laws::artifact_app_laws::admit_document_archive_inspection(&mut app,195,archive,&mut cx).unwrap();let status=Box::pin(drive_single_document_archive(&mut app,195,&mut cx)).await;assert_eq!(status.state,protocol::DocumentArchiveLoadState::Ready,"{}",archive_fault_text(&status));PluginApp::acknowledge_document_archive_load(&mut app,195).unwrap();
    let before=app.snapshot().unwrap();let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:128};
    let(generation,_)=semio_plugin_testing_laws::artifact_app_laws::run_fixture_effect(grant,|effect|{let a=&mut app;a.ingest.begin_replay_ingress(&a.stores,&a.child_composition,201,195,&document,wire.len(),effect)}).unwrap().unwrap().unwrap();
    let mut offset=0;for _ in 0..10000{if offset==wire.len(){break}let end=wire.len().min(offset+65536);let(accepted,_)=semio_plugin_testing_laws::artifact_app_laws::run_fixture_effect(grant,|effect|{let a=&mut app;a.ingest.append_replay_ingress(&a.stores,&a.child_composition,201,generation,offset,wire.len(),&wire[offset..end],effect)}).unwrap().unwrap();offset+=accepted;}assert_eq!(offset,wire.len());
    assert!(semio_plugin_testing_laws::artifact_app_laws::run_fixture_effect(grant,|effect|{let a=&mut app;a.ingest.seal_replay_ingress(&a.stores,&a.child_composition,201,generation,effect)}).unwrap().unwrap().is_some());
    let admission_law:serde_json::Value=serde_json::from_str(include_str!("../../🧵️instance/📄️docs/🦠️envelope/📥️staging/replay-ingress.json")).unwrap();
    let one=semio_framework_value::RetainedCloneGrant{maximum_items:admission_law["single_item_admission"]["maximum_items"].as_u64().unwrap() as usize,..grant};
    let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..one};
    let mut advance = |grant: semio_framework_value::RetainedCloneGrant| {
        let work = app.ingest.replay_ingress_admission_work(grant.maximum_copy_bytes).unwrap();
        semio_framework_value::AuthoringWallet::new(grant, u128::from(work))
            .run(grant, work, |effect| {
                assert_eq!(effect.grant().maximum_items, 1);
                assert_eq!(effect.grant().maximum_copy_bytes, grant.maximum_copy_bytes);
                let app = &mut app;
                app.ingest.advance_replay_ingress_admission(&app.stores, &app.child_composition, 201, generation, effect)
            })
            .unwrap().unwrap().output.unwrap()
    };
    let mut admitted = false;
    for _ in 0..10000 {
        let (ready, receipt) = advance(denied);
        assert!(!ready);
        assert_eq!(receipt.copied_bytes, 0);
        assert!(receipt.fits(denied));
        let (ready, receipt) = advance(one);
        assert!(receipt.fits(one));
        if ready {
            assert_eq!(receipt.copied_items, 1);
            admitted = true;
            break;
        }
    }
    assert_eq!(admitted, admission_law["single_item_admission"]["expected_ready"].as_bool().unwrap());
    let(fuel,(turn_grant,_))=(semio_plugin_testing_laws::OriginalFixtureCaller::turn_fuel(),cx.original_turn_ceiling());let mut observed=None;
    for _ in 0..semio_plugin_testing_laws::OriginalFixtureCaller::maximum_turns(){semio_plugin_testing_laws::artifact_app_laws::fixture_renew_turn(&mut cx,fuel,turn_grant).unwrap();let status={let a=&mut app;a.ingest.poll_replay_ingress(&mut a.stores,&a.child_composition,201,generation,&mut cx).unwrap()};match status{ReplayIngressPoll::Running=>{},ReplayIngressPoll::Ready(matched)=>{observed=Some(matched);break},other=>panic!("unexpected replay poll: {other:?}")}}
    assert_eq!(observed,Some(true));assert_eq!(app.snapshot().unwrap(),before);
    let(matched,_)=semio_plugin_testing_laws::artifact_app_laws::run_fixture_effect(grant,|effect|{let a=&mut app;a.ingest.acknowledge_replay_ingress(&a.stores,&a.child_composition,201,generation,effect)}).unwrap().unwrap().unwrap();assert!(matched);assert!(app.ingest.replay_ingress_terminal_is_empty());
    let mut altered=envelopes.clone();altered[0].actor=protocol::ActorId("different-actor".into());let altered_wire=protocol::OpBinary::encode_op(&store::os_store::backbone::BackboneMessage::from_envelopes(&altered)).unwrap();
    let(generation,_)=semio_plugin_testing_laws::artifact_app_laws::run_fixture_effect(grant,|effect|{let a=&mut app;a.ingest.begin_replay_ingress(&a.stores,&a.child_composition,202,195,&document,altered_wire.len(),effect)}).unwrap().unwrap().unwrap();
    let mut offset=0;for _ in 0..10000{if offset==altered_wire.len(){break}let end=altered_wire.len().min(offset+65536);let(accepted,_)=semio_plugin_testing_laws::artifact_app_laws::run_fixture_effect(grant,|effect|{let a=&mut app;a.ingest.append_replay_ingress(&a.stores,&a.child_composition,202,generation,offset,altered_wire.len(),&altered_wire[offset..end],effect)}).unwrap().unwrap();offset+=accepted;}assert_eq!(offset,altered_wire.len());
    assert!(semio_plugin_testing_laws::artifact_app_laws::run_fixture_effect(grant,|effect|{let a=&mut app;a.ingest.seal_replay_ingress(&a.stores,&a.child_composition,202,generation,effect)}).unwrap().unwrap().is_some());
    let(mut refused,mut cancelled)=(false,false);for _ in 0..semio_plugin_testing_laws::OriginalFixtureCaller::maximum_turns(){semio_plugin_testing_laws::artifact_app_laws::fixture_renew_turn(&mut cx,fuel,turn_grant).unwrap();let status={let a=&mut app;a.ingest.poll_replay_ingress(&mut a.stores,&a.child_composition,202,generation,&mut cx).unwrap()};match status{ReplayIngressPoll::Running=>{},ReplayIngressPoll::Fault=>refused=true,ReplayIngressPoll::Cancelled=>{cancelled=true;break},ReplayIngressPoll::Ready(matched)=>panic!("altered actor received readiness: {matched}")}}assert!(refused&&cancelled);
    assert!(semio_plugin_testing_laws::artifact_app_laws::run_fixture_effect(grant,|effect|app.ingest.acknowledge_cancelled_replay_ingress(202,generation,effect)).unwrap().unwrap().is_some());
    for envelope in envelopes{app.stores.store.ingest_remote(envelope).await.unwrap();}assert_eq!(app.snapshot().unwrap(),before,"duplicate ingress must not apply twice");
    close_member_admission_app(&mut app,&mut cx);let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).unwrap();
}


#[semio_framework_async_macros::async_test]
async fn inspected_archive_undo_and_redo_replay_are_qualified_only_after_acknowledgement(){
    use semio_plugin_instance_app::ReplayIngressPoll;
    use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::set_count::SetCount;
    let law:serde_json::Value=serde_json::from_str(include_str!("../../🧵️instance/📄️docs/🦠️envelope/📥️staging/replay-coverage.json")).unwrap();
    assert!(law["cases"].as_array().unwrap().iter().any(|case|case["id"]=="undo-redo-transition"&&case["expected"]=="exact"));
    for redo in [false,true]{
    let mut caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().unwrap();let mut cx=caller.context();
    let mut app=Box::pin(VcsArtifactApp::<SingleDocumentApp,TestMembers>::new(SingleDocumentApp,protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()),semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(),&mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity())).await.unwrap();
    semio_plugin_testing_laws::artifact_app_laws::settle_store_constructor(&mut app,semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy());
    semio_plugin_testing_laws::with_authoring_identity!(|identity|Box::pin(app.stores.store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply{mutations:vec![TestMutation::SetCount(SetCount{value:17})],transaction:None},&mut identity)).await).unwrap();
    semio_plugin_testing_laws::with_authoring_identity!(|identity|Box::pin(app.stores.store.dispatch(store::os_store::store_schema::ArtifactCommand::Undo,&mut identity)).await).unwrap();if redo{semio_plugin_testing_laws::with_authoring_identity!(|identity|Box::pin(app.stores.store.dispatch(store::os_store::store_schema::ArtifactCommand::Redo,&mut identity)).await).unwrap();}
    let document=app.stores.store.envelope().id.clone();
    let key=app.stores.store.envelope().transitions.last_key().unwrap();let envelopes=vec![app.stores.store.envelope().transitions.get_key(key).unwrap().clone()];assert!(protocol::is_history_transition(&envelopes[0]));
    let wire=protocol::OpBinary::encode_op(&store::os_store::backbone::BackboneMessage::from_envelopes(&envelopes)).unwrap();let archive=Box::pin(PluginApp::document_archive(&app)).await.unwrap();
    semio_plugin_testing_laws::artifact_app_laws::admit_document_archive_inspection(&mut app,195,archive,&mut cx).unwrap();let status=Box::pin(drive_single_document_archive(&mut app,195,&mut cx)).await;assert_eq!(status.state,protocol::DocumentArchiveLoadState::Ready,"{}",archive_fault_text(&status));PluginApp::acknowledge_document_archive_load(&mut app,195).unwrap();
    let before=app.snapshot().unwrap();let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:128};
    let(generation,_)=semio_plugin_testing_laws::artifact_app_laws::run_fixture_effect(grant,|effect|{let a=&mut app;a.ingest.begin_replay_ingress(&a.stores,&a.child_composition,201,195,&document,wire.len(),effect)}).unwrap().unwrap().unwrap();
    let mut offset=0;for _ in 0..10000{if offset==wire.len(){break}let end=wire.len().min(offset+65536);let(accepted,_)=semio_plugin_testing_laws::artifact_app_laws::run_fixture_effect(grant,|effect|{let a=&mut app;a.ingest.append_replay_ingress(&a.stores,&a.child_composition,201,generation,offset,wire.len(),&wire[offset..end],effect)}).unwrap().unwrap();offset+=accepted;}assert_eq!(offset,wire.len());
    assert!(semio_plugin_testing_laws::artifact_app_laws::run_fixture_effect(grant,|effect|{let a=&mut app;a.ingest.seal_replay_ingress(&a.stores,&a.child_composition,201,generation,effect)}).unwrap().unwrap().is_some());
    let(fuel,(turn_grant,_))=(semio_plugin_testing_laws::OriginalFixtureCaller::turn_fuel(),cx.original_turn_ceiling());let mut observed=None;
    for _ in 0..semio_plugin_testing_laws::OriginalFixtureCaller::maximum_turns(){semio_plugin_testing_laws::artifact_app_laws::fixture_renew_turn(&mut cx,fuel,turn_grant).unwrap();let status={let a=&mut app;a.ingest.poll_replay_ingress(&mut a.stores,&a.child_composition,201,generation,&mut cx).unwrap()};match status{ReplayIngressPoll::Running=>{},ReplayIngressPoll::Ready(matched)=>{observed=Some(matched);break},other=>{let witness=app.ingest.strict_archive_witness(&app.stores,&app.child_composition,&document,195).is_some();let gate=app.stores.store.duplicate_readiness_scoped(&document,&envelopes[0].mutation_id.0,u64::MAX).result;panic!("unexpected replay poll: {other:?}; redo={redo}; witness={witness}; duplicate={gate:?}")}}}
    assert_eq!(observed,Some(true));assert_eq!(app.snapshot().unwrap(),before);
    let(matched,_)=semio_plugin_testing_laws::artifact_app_laws::run_fixture_effect(grant,|effect|{let a=&mut app;a.ingest.acknowledge_replay_ingress(&a.stores,&a.child_composition,201,generation,effect)}).unwrap().unwrap().unwrap();assert!(matched);assert!(app.ingest.replay_ingress_terminal_is_empty());
    for envelope in envelopes{app.stores.store.ingest_remote(envelope).await.unwrap();}assert_eq!(app.snapshot().unwrap(),before,"duplicate ingress must not apply twice");
    close_member_admission_app(&mut app,&mut cx);let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).unwrap();
    }
}

/// 🚪️ The lane that carries the effect must stamp it. The refresh poll is a real emission lane — a
/// tool run that finalizes into a whole-document replace leaves through it — and it handed the shell
/// the app's own unstamped log, which parent hydration then refused. Whatever the app mints, what
/// leaves here must already name the live store, so this round trip stamps nothing of its own.
#[semio_framework_async_macros::async_test]
async fn the_refresh_poll_lane_stamps_the_load_document_it_emits() {
    let mut caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original composition caller input");let mut cx=caller.context();
    let mut app = Box::pin(VcsArtifactApp::<SingleDocumentApp, TestMembers>::new(SingleDocumentApp, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity())).await.expect("the reference snapshot births");
    let effects = Box::pin(semio_plugin_testing_laws::artifact_app_laws::fixture_pending_effects(&mut app, None)).await.unwrap().expect("the refresh poll lane retained instead of publishing");
    let Some(Effect::LoadDocument { pack, spr }) = effects.first().cloned() else { panic!("the refresh poll lane dropped the LoadDocument effect: {effects:?}") };
    let archive = protocol::DocumentArchivePack { parent_pack: pack, parent_spr: spr, members: Vec::new() };
    semio_plugin_testing_laws::artifact_app_laws::admit_document_archive_load(&mut app, 94, archive, &mut cx).expect("polled archive admission");
    let status = Box::pin(drive_single_document_archive(&mut app, 94, &mut cx)).await;
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "the refresh poll lane emitted an unstamped LoadDocument: {}", archive_fault_text(&status));
    PluginApp::acknowledge_document_archive_load(&mut app, 94).expect("polled archive acknowledgement");
    assert_eq!(app.snapshot().expect("replaced projection").count, 42);
    close_member_admission_app(&mut app, &mut cx);

    let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).expect("original composition caller paid retirement");
}

/// 🪪️ The identity stamp is the WHOLE contract between an app's `Effect::LoadDocument` and this
/// loader: an app mints its log with `store::os_store::text_format::empty_document_spr`, which carries no composition
/// section, and hydration refuses such a log outright (`MemberOpenDiagnostic::Identity`) long before
/// any of the three replacement legs runs. Whichever dispatch lane carries the effect MUST stamp it.
#[semio_framework_async_macros::async_test]
async fn an_unstamped_whole_document_archive_is_refused_by_parent_hydration() {
    let mut caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original composition caller input");let mut cx=caller.context();
    let mut app = Box::pin(VcsArtifactApp::<SingleDocumentApp, TestMembers>::new(SingleDocumentApp, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity())).await.expect("the reference snapshot births");
    let live_id = app.stores.store.envelope().id.clone();
    let archive = Box::pin(raw_single_document_archive(&live_id, &TestSnapshot { count: 9, label: "unstamped".into(), slot: Vec::new() })).await;
    semio_plugin_testing_laws::artifact_app_laws::admit_document_archive_load(&mut app, 93, archive, &mut cx).expect("unstamped archive admission");
    let status = Box::pin(drive_single_document_archive(&mut app, 93, &mut cx)).await;
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Fault);
    assert!(archive_fault_text(&status).contains("Identity"), "an unstamped log must be refused as an identity mismatch: {}", archive_fault_text(&status));
    assert_eq!(app.snapshot().expect("retained projection").label, "initial");
    PluginApp::acknowledge_document_archive_load(&mut app, 93).expect("unstamped archive acknowledgement");
    close_member_admission_app(&mut app, &mut cx);

    let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).expect("original composition caller paid retirement");
}

/// 🧭️ The refusal must name its leg on the wire, not collapse into one sentence for eleven causes.
/// An archive whose SPR carries a foreign schema is refused by the app's own initialization job;
/// before this slice the host saw only "failed closure, authority, or retained publication
/// validation" and no `#[cfg(test)]`-free way to tell which.
#[semio_framework_async_macros::async_test]
async fn a_refused_whole_document_archive_names_the_leg_that_refused_it() {
    let mut caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original composition caller input");let mut cx=caller.context();
    let mut app = Box::pin(VcsArtifactApp::<SingleDocumentApp, TestMembers>::new(SingleDocumentApp, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity())).await.expect("the reference snapshot births");
    let envelope_id = app.stores.store.envelope().id.clone();
    let dialect: ArtifactDialect = SingleDocumentApp::DIALECT.into();
    let mut archive = Box::pin(stamped_single_document_archive(&app, &TestSnapshot { count: 7, label: "foreign".into(), slot: Vec::new() })).await;
    let foreign = Box::pin(store::os_store::text_format::empty_document_spr(&envelope_id, "semio.test.some-other-app/v1")).await;
    archive.parent_spr = Box::pin(store::os_store::text_format::stamp_document_spr_identity(&foreign, &envelope_id, "semio.test.some-other-app/v1", &dialect, None)).await.expect("foreign stamp");
    semio_plugin_testing_laws::artifact_app_laws::admit_document_archive_load(&mut app, 92, archive, &mut cx).expect("foreign-schema archive admission");
    let status = Box::pin(drive_single_document_archive(&mut app, 92, &mut cx)).await;
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Fault);
    let text = archive_fault_text(&status);
    assert!(
        !text.contains("failed closure, authority, or retained publication validation"),
        "the terminal report is still the opaque three-leg collapse: {text}"
    );
    assert_eq!(app.snapshot().expect("retained projection").label, "initial", "a refused archive must leave the live document untouched");
    PluginApp::acknowledge_document_archive_load(&mut app, 92).expect("foreign-schema archive acknowledgement");
    close_member_admission_app(&mut app, &mut cx);

    let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).expect("original composition caller paid retirement");
}

#[semio_framework_async_macros::async_test]
async fn original_lifecycle_archive_pending_status_observation_preserves_retained_source(){
    let mut caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original composition caller input");let mut cx=caller.context();
    let law:serde_json::Value=serde_json::from_str(include_str!("../🧾️document-archive-load-legs/🧫️fixtures/🔣️.json")).unwrap();
    let mut app=Box::pin(VcsArtifactApp::<SingleDocumentApp,TestMembers>::new(SingleDocumentApp,protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()),semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(),&mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity())).await.expect("the reference snapshot births");
    let operation=law["operation"].as_u64().unwrap();let archive=Box::pin(stamped_single_document_archive(&app,&TestSnapshot{count:42,label:"example".into(),slot:Vec::new()})).await;
    semio_plugin_testing_laws::artifact_app_laws::admit_document_archive_load(&mut app,operation,archive, &mut cx).unwrap();
    let mut identity=semio_plugin_testing_laws::artifact_app_laws::fixture_identity();
    let first=semio_framework_async::poll::resolve_ready(PluginApp::poll_document_archive_load(&mut app,operation,&mut identity, &mut cx)).unwrap();assert_eq!(first.state,protocol::DocumentArchiveLoadState::Pending);
    for _ in 0..law["observations"].as_u64().unwrap(){
        let(status,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||semio_framework_async::poll::resolve_ready(PluginApp::poll_document_archive_load(&mut app,operation,&mut identity, &mut cx)).unwrap());
        assert_eq!(status,first);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(app.snapshot().unwrap().count,0);
    }
    PluginApp::cancel_document_archive_load(&mut app,operation).unwrap();close_member_admission_app(&mut app, &mut cx);

    let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).expect("original composition caller paid retirement");
}/// 🪟️ A registry whose ONE interaction domain is `HierarchyProvider::Flat` — deliberately not
/// `interaction_registry`'s `Topology` twin: a `Flat` domain is omitted from
/// `build_full_interaction_topology`'s pruning map, so the pick this module dispatches survives
/// `validate_state` without seeding a document label first, and this law measures the surface route
/// instead of a typed-command factory proof.
async fn surface_routing_registry() -> AppActionRegistry {
    let builder = App::builder(test_app_surface_id().await, LocalizedLabel::data("Synthetic"))
            .await
            .document(["state"])
            .mode("edit", LocalizedLabel::data("Edit"), "pencil")
            .await
            .window_kind("main", LocalizedLabel::data("Main"), "synthetic.main", SurfaceKind::Canvas2d, IconName::AppWindow)
            .await
            .interaction(InteractionDefinition {
                id: "items".into(),
                label: LocalizedLabel::data("Items"),
                granularities: vec![GranularityDefinition { id: "item".into(), label: LocalizedLabel::data("Item"), icon_id: IconName::AppWindow }],
                hierarchy: HierarchyProvider::Flat,
                hover: HoverSpec::default(),
                selection: SelectionSpec { modes: vec![SelectionMode::Multiple, SelectionMode::Single], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace], transitive: false, broadcast: true },
            })
            .await
            .window_kind_interactions("main", vec![InteractionRef::new("items")])
            .await;
    let app = App::from_builder(declare_test_app_verbs(builder).interactive_jobs(InteractiveJobClassification::Migrated).await).await;
    AppActionRegistry::from_definition(&app.definition)
}

/// ♻️ Retires the ordered host-owned maps of a fixture view; an ordered root is never dropped live.
fn retire_surface_view(mut view: ViewModel) {
    std::mem::take(&mut view.active_utility_by_window_id).retire_cold();
    std::mem::take(&mut view.tool_run_trace_cursor_by_window_id).retire_cold();
}

/// 🪟️ Materializes ONE surface's mounted host view exactly as the shell builds it — the shared base
/// context of the refresh generation that mounted it, overlaid with that generation's own fields.
/// Mirrors `windowViewContext`/`panelViewContext` (`🛂️manifest/🟦️.ts`).
fn surface_routing_view(base: &Value, overrides: &Value) -> ViewModel {
    let mut merged = base.clone();
    for (key, value) in overrides.as_object().expect("surface view overrides") {
        merged[key] = value.clone();
    }
    serde_json::from_value(merged).expect("surface view context")
}

/// 🎯️ The projection a mounted surface MUST be rendered against: its own window instance, or the
/// panel projection when it names no window.
fn surface_routing_projection(view: &ViewModel) -> ViewModel {
    match view.window_id.as_deref() {
        Some(window) => view.for_window_instance(window).expect("mounted window instance"),
        None => view.for_panel(),
    }
}

fn surface_routing_release_render(
    runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<VcsArtifactApp<TestApp>>,
    cx: &mut semio_framework_job::StepContext<'_>,
) {
    cx.settle_receiving_scope().expect("render turn settles");
    let cell = runtime.instances.borrow().get(1).expect("live surface fixture").clone();
    let mut instance = cell.host_instance().expect("render owner is available");
    assert!((0..semio_plugin_testing_laws::OriginalFixtureCaller::maximum_turns()).any(|_| {
        instance.app.close_render_work_request(cx).expect("bounded fixture render retirement") == Some(true)
    }), "the fixture render tree retires before the next surface");
}

async fn surface_routing_render(
    runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<VcsArtifactApp<TestApp>>,
    surface: &str, expected: &ViewModel, node_key: &str, cx: &mut semio_framework_job::StepContext<'_>,
) {
    let mut presence = None;
    for _ in 0..semio_plugin_testing_laws::OriginalFixtureCaller::maximum_turns() {
        cx.settle_receiving_scope().expect("previous render turn settles");
        presence = semio_plugin_runtime_ops::ops_surface_render::plugin_render_surface(
            runtime, 1, surface, &mut |source, _| Ok(source.is_some()), cx,
        ).await.expect("mounted surface renders");
        if presence.is_some() { break; }
        if cx.should_yield() { break; }
    }
    let presence = presence.expect("the funded mounted render reaches its ready turn");
    surface_routing_release_render(runtime, cx);
    let (body, actual) = RENDER_CONTEXT_PROBE.with(|probe| probe.take()).expect("the app body was rendered");
    assert_eq!(
        serde_json::to_value(&actual).unwrap(),
        serde_json::to_value(expected).unwrap(),
        "surface {surface} (body {body}) was rendered against another surface's view state"
    );
    assert!(presence.iter().all(|update| update.surface.as_ref() == surface), "surface {surface} published presence addressed at another surface");
    assert!(presence.iter().any(|update| update.node_key == node_key && update.own.selected), "the pick must reach surface {surface}'s own render");
    retire_surface_view(actual);
}

/// 🪟️ THE route the browser renders every body through and no law ever covered:
/// `Event::SurfaceVisible` → `plugin_mount_surface` → `SurfaceContexts` → `plugin_render_surface`.
/// Mounts the three surfaces a split puzzle3d session mounts — two panes of the SAME window kind and the
/// Inspection panel — each with the host view of the refresh generation that mounted it, dispatches one
/// browser-shaped `interactionSelect`, renders every body, and then requires the SYNTHETIC `1:window`
/// surface to be refused by name.
///
/// 🚫️ WAVE B56 LAW: no surface named `window` is ever mounted for an app with window instances. The
/// host used to mint exactly that fourth surface, bound to the last pane
/// (`windowHostContextBindings`, `🔌️PluginRuntime/🟦️.tsx`, wave W-G3 §8.29), and its reconcile
/// reservation refusal left every real surface deferred with the reactor answering `more-work` for ever
/// (`reserve_refusal=1:window:registry-reservation-unavailable`, wave B54 §6.4). A mount request for that
/// name is now a named fault, not an alias.
///
/// 🎯️ ticket 26/09/02/PUZZLE-3D-END-TO-END wave B25: `SurfaceContexts` kept ONE `view_state` that
/// every mount overwrote, so a body's `ViewModel` was rebuilt from whichever sibling surface mounted
/// LAST — the Inspection panel rendered against the last pane's projection and the first pane
/// rendered against the alias's. B23 §3 named this as the one hop no testkit render helper
/// (`render_body`/`render_panel_body`/`render_window_refresh`/`render_window`/`render_composite`)
/// can reach, because every one of them calls `PluginApp::render` with a hand-built `ViewModel`.
///
/// 🕹️ The pick's own stamping pass already queued its presence; draining it here makes every
/// assertion below about the presence THAT surface's render produced.
///
/// 🧹 The reserved pick parks its worker-session retirement PROCESS-globally (maintenance stage
/// 23); left behind it pollutes the heap `a_settled_reactor_turn_retains_nothing_the_guest_cannot_afford`
/// measures — the same rule `close_fixture_app_to_terminal_emptiness` states for every fixture app.
#[semio_framework_async_macros::async_test]
async fn every_mounted_surface_renders_against_its_own_view_state_while_one_pick_reaches_every_body() {
    let _arena = semio_plugin_testing_laws::FixtureUiArena::admit();
    let mut caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original maintenance caller");let mut context=caller.context();let cx=&mut context;
    let fixture: Value = serde_json::from_str(include_str!("../../⚛️reactor/🪟️surfaces/🧪️tests/🧫️fixtures/🪟️surface-view-state-routing/🔣️.json")).expect("surface view-state routing fixture");
    let node_key = fixture["pickedNodeKey"].as_str().expect("picked node");
    let domain = fixture["domainId"].as_str().expect("domain");
    let mut identity = semio_plugin_testing_laws::artifact_app_laws::fixture_identity();
    let mut app = VcsArtifactApp::with_registry(TestApp::<false>::default(), surface_routing_registry().await, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), &mut identity).await.expect("the reference snapshot births");
    semio_plugin_testing_laws::artifact_app_laws::settle_store_constructor(&mut app, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy());
    PluginApp::bind_instance_id(&mut app, 1).await;
    reserved_action(&mut app, INTERACTION_SELECT_ACTION_ID, Some(&interaction_target_args(json!({ "domainId": domain, "merge": "replace", "method": "pick" }), node_key)), &mut identity, cx).await;
    assert_eq!(app.interaction_state().await.selection.get(domain).map(|selection| selection.ids.clone()), Some(vec![node_key.to_string()]), "the browser-shaped pick must be persisted before any surface renders");
    drop(PluginApp::take_pending_presence(&mut app).await);
    for _ in 0..(MAINTENANCE_STAGES as usize * ARTIFACT_LIVE_OUTPUT_SLOTS) {
        if !semio_framework_job_worker::worker_job_retirements_are_parked() {
            break;
        }
        let demand=PluginApp::maintenance_retirement_demands(&app,TYPED_OPERATION_RESULT_PAGE_BYTES,cx.fuel_remaining()).expect("original maintenance quote");let grant=semio_plugin_ownership::bounded_ownership::plugin_demand_grant(demand);let step=PluginApp::maintenance_step(&mut app,cx,grant).expect("bounded maintenance");if let PluginLifecycleStep::Progress(progress)|PluginLifecycleStep::Complete(progress)=step{assert!(progress.fits(grant));}
        semio_plugin_job::reserved_jobs::plugin_job_yield_once().await;
    }

    let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::new(semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::reactor_native_lifecycle_policy()).expect("explicit test mounted owner policy");
    runtime.instances.borrow_mut().insert_admitted(1, std::sync::Arc::new(semio_plugin_reactor_lifecycle::life_app_cell::RuntimeAppCell::new(AppInstance { id: 1, app, surface_contexts: Default::default() }, runtime.mounted_policy)));
    let cell = runtime.instances.borrow().get(1).expect("live surface fixture").clone();
    assert!(!cell.pending_effects.is_armed(), "no work is armed before a surface mounts");
    let surfaces = fixture["surfaces"].as_array().expect("surfaces");
    let mut expected: BTreeMap<String, ViewModel> = BTreeMap::new();
    for surface in surfaces {
        let id = surface["id"].as_str().expect("surface id");
        let mounted = surface_routing_view(&fixture["base"], &surface["view"]);
        semio_plugin_runtime_ops::ops_surface_render::plugin_mount_surface(&runtime, 1, id.into(), surface["bodyKey"].as_str().expect("body key").into(), &semio_plugin_plugin_program::encode_wire_serialized(&mounted)).await.expect("surface mounts");
        assert!(cell.pending_effects.is_armed(), "a mounted surface schedules the retained work owner");
        cell.pending_effects.publish();
        expected.insert(id.into(), surface_routing_projection(&mounted));
        retire_surface_view(mounted);
    }

    for surface in surfaces {
        let id = surface["id"].as_str().expect("surface id");
        surface_routing_render(&runtime, id, &expected[id], node_key, cx).await;
        assert!(cell.pending_effects.is_armed(), "every finished surface render schedules retained work, also of a section that belongs to no window");
        cell.pending_effects.publish();
    }

    let synthetic = &fixture["syntheticSurface"];
    let synthetic_id = synthetic["id"].as_str().expect("synthetic surface id");
    let synthetic_view = surface_routing_view(&fixture["base"], &synthetic["view"]);
    let refused = semio_plugin_runtime_ops::ops_surface_render::plugin_mount_surface(&runtime, 1, synthetic_id.into(), synthetic["bodyKey"].as_str().expect("body key").into(), &semio_plugin_plugin_program::encode_wire_serialized(&synthetic_view))
        .await
        .expect_err("the synthetic `window` surface must never mount for an app with window instances");
    assert!(refused.message.contains(fixture["syntheticRefusal"].as_str().expect("refusal")), "the refusal must name the synthetic surface rule: {}", refused.message);
    assert!(!cell.pending_effects.is_armed(), "a refused surface does not schedule retained work");
    assert!(semio_plugin_runtime_ops::ops_surface_render::plugin_render_surface(
        &runtime, 1, synthetic_id, &mut |source, _| Ok(source.is_some()), cx,
    ).await.is_err(), "a refused synthetic surface must have no host context to render from");
    retire_surface_view(synthetic_view);
    surface_routing_render(&runtime, fixture["pickedSurface"].as_str().expect("picked surface"), &expected[fixture["pickedSurface"].as_str().expect("picked surface")], node_key, cx).await;
    surface_routing_render(&runtime, fixture["inspectionSurface"].as_str().expect("inspection surface"), &expected[fixture["inspectionSurface"].as_str().expect("inspection surface")], node_key, cx).await;

    let refreshed = surface_routing_view(&fixture["base"], &fixture["refreshedView"]);
    let encoded = serde_json::to_string(&refreshed).expect("host view serializes");
    let mut ready = false;
    for _ in 0..semio_plugin_testing_laws::OriginalFixtureCaller::maximum_turns() {
        cx.settle_receiving_scope().expect("previous refresh turn settles");
        ready = semio_plugin_runtime_ops::ops_surface_render::plugin_render(&runtime, 1, "graph", &encoded, cx)
            .await.expect("host refresh renders").is_some();
        if ready || cx.should_yield() { break; }
    }
    assert!(ready, "the funded host refresh reaches its ready turn");
    surface_routing_release_render(&runtime, cx);
    if let Some((_, view)) = RENDER_CONTEXT_PROBE.with(|probe| probe.take()) { retire_surface_view(view); }
    for surface in surfaces {
        let id = surface["id"].as_str().expect("surface id");
        let rebound = match expected[id].window_id.as_deref() {
            Some(window) => refreshed.for_window_instance(window).expect("live window instance"),
            None => refreshed.for_panel(),
        };
        surface_routing_render(&runtime, id, &rebound, node_key, cx).await;
        retire_surface_view(rebound);
    }
    cell.pending_effects.publish();
    let hidden = fixture["pickedSurface"].as_str().expect("hidden surface");
    semio_plugin_runtime_ops::ops_surface_render::plugin_hide_surface(&runtime, 1, hidden).await.expect("surface hides");
    assert!(cell.pending_effects.is_armed(), "hiding a surface schedules retained work to reconcile");
    cx.settle_receiving_scope().expect("the last render turn settles");
    let mut instance = cell.host_instance().expect("the surface fixture instance is retired by its owner");
    let mut retired = false;
    for _ in 0..semio_plugin_testing_laws::OriginalFixtureCaller::maximum_turns() {
        semio_plugin_testing_laws::artifact_app_laws::fixture_next_host_turn(cx).expect("the surface retirement turn renews its host turn");
        if instance.surface_contexts.close_original_step(cx).expect("bounded surface projection retirement") { retired = true; break; }
    }
    assert!(retired && instance.surface_contexts.original_terminal_is_empty(), "every mounted surface projection retires within its turn bound");
    semio_plugin_testing_laws::artifact_app_laws::close_registered_fixture_app(&mut instance.app, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), cx).expect("original surface fixture paid terminal close");
    expected.into_values().for_each(retire_surface_view);
    retire_surface_view(refreshed);
    let fuel=cx.fuel_remaining();drop(context);caller.retire(fuel).expect("original maintenance caller paid terminal retirement");
}
