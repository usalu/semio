// 🏁️ Lane priority, epoch yield and rings: the interactive grant before background grants, the epoch deadline yield, the fixed owner ring boundaries and the malformed frame terminal.

//#region 🔖️LanePriorityAndEpochYield
/// 🎯️ Admitted authorities of mixed lanes wait in the shard's rings and one bounded pump selects the
/// interactive authority first. A grant admits exactly one input, so the authorities are enqueued
/// against the actors' issued Kernel inputs.
#[semio_framework_async_macros::async_test]
async fn an_interactive_input_is_executed_before_background_inputs_queued_before_it() {
    const BACKGROUND_ACTORS: u64 = 5;
    let mock = Arc::new(MockGuestRuntime::new().await);
    let (transport, probe) = LoopbackTransport::paired().await;
    let mut kernel = KernelDriver::new(probe);
    let mut shard = ShardLoop::new(Arc::new(GuestRuntimes::Mock(mock.clone())), ShardTransports::Loopback(transport),semio_plugin_host_shard::test_identity_issuer()).await;

    let package = PackageRef { package: PackageId("lane-priority".to_string()), hash: PackageHash([90u8; 32]) };
    let compiled = mock.compile(&package, &[]).await.expect("mock compile");
    let mut queued = Vec::new();
    let mut background = Vec::new();
    for offset in 0..BACKGROUND_ACTORS {
        let actor = ActorId::new(0, 0, u32::try_from(200 + offset).expect("actor ordinal"), 0).await;
        let instance = mock.instantiate(&compiled, actor, &[], &Budget::original(semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 }, 1_000, semio_framework_job::default_now_us().unwrap_or(0), 4, 8, 4096, 1)).await.expect("mock instantiate");
        shard.register(actor, instance);
        mock.script_turn(actor, MockGuestRuntime::idle_turn(original_retained_turn()).await).await;
        queued.push((actor, semio_framework_actor::Lane::Background));
        background.push(actor.0);
    }

    let interactive_actor = ActorId::new(0, 0, 999, 0).await;
    let interactive_instance = mock.instantiate(&compiled, interactive_actor, &[], &Budget::original(semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 }, 1_000, semio_framework_job::default_now_us().unwrap_or(0), 4, 8, 4096, 1)).await.expect("mock instantiate");
    shard.register(interactive_actor, interactive_instance);
    let mut interactive_turn = MockGuestRuntime::idle_turn(original_retained_turn()).await;
    interactive_turn.fuel_used = 4242;
    mock.script_turn(interactive_actor, interactive_turn).await;
    queued.push((interactive_actor, semio_framework_actor::Lane::Interactive));

    kernel.grant_registered(&mut shard);
    for (actor, lane) in queued {
        shard.enqueue_authority(lane, DeferredAuthority::Event { actor: actor.0, event: Some(fixture_instance_close_event()) }, 1).expect("queued Event authority");
    }

    let mut turns = Vec::new();
    let mut calls = 0;
    for _ in 0..64 {
        let run = kernel.pump(&mut shard).await.expect("pump");
        calls += run.calls();
        for outcome in run.terminals() {
            match outcome {
                ShardOutcome::Turn { actor, result, .. } => turns.push((*actor, result.usage.fuel)),
                other => panic!("expected only Turn outcomes, got {other:?}"),
            }
        }
        if !shard.has_pending_work() {
            break;
        }
    }
    assert!(!shard.has_pending_work());
    assert!(calls >= 2 * (BACKGROUND_ACTORS as usize + 1), "every input is continued through admission and dispatch before it retires");
    assert_eq!(turns[0], (interactive_actor.0, 4242), "the Interactive-lane input must be answered first, despite every Background-lane input having been queued BEFORE it, and with its own scripted turn");
    let mut answered: Vec<u64> = turns[1..].iter().map(|(actor, _)| *actor).collect();
    answered.sort_unstable();
    background.sort_unstable();
    assert_eq!(answered, background, "every background input is answered exactly once");
}

/// 🎯️ terra-shard-lane piece 2: a turn that raises `TurnFault::DeadlineExceeded` (what
/// `WasmtimeRuntime::execute_turn` raises when the epoch deadline armed from
/// `budget.deadline_ms` is hit — `📓️terra-shard-lane-report.md`) must surface as a graceful
/// `ShardOutcome::Turn{status: MoreWork}`, NEVER `ShardOutcome::Fault` — and the actor must stay
/// registered on the shard, ready to be re-granted on a later tick, exactly as a real epoch
/// interrupt (which lands at a wasm-bytecode safe point and leaves the `Store` usable) allows.
#[semio_framework_async_macros::async_test]
async fn a_turn_that_hits_its_epoch_deadline_yields_more_work_not_a_fault_and_stays_registered() {
    let mock = Arc::new(MockGuestRuntime::new().await);
    let actor = ActorId(91);
    let package = PackageRef { package: PackageId("epoch-yield".to_string()), hash: PackageHash([91u8; 32]) };
    let compiled = mock.compile(&package, &[]).await.expect("mock compile");
    let instance = mock.instantiate(&compiled, actor, &[], &Budget::original(semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 }, 1_000, semio_framework_job::default_now_us().unwrap_or(0), 2, 8, 4096, 1)).await.expect("mock instantiate");
    mock.script_deadline_exceeded(actor).await;

    let (transport, probe) = LoopbackTransport::paired().await;
    let mut shard = ShardLoop::new(Arc::new(GuestRuntimes::Mock(mock.clone())), ShardTransports::Loopback(transport),semio_plugin_host_shard::test_identity_issuer()).await;
    shard.register(actor, instance);
    let mut kernel = KernelDriver::new(probe);
    kernel.event(actor, 1, &fixture_instance_close_event()).await;

    let run = kernel.pump(&mut shard).await.expect("pump");
    assert_eq!(run.admissions(), [false, false, false, true], "the original admission takes four crossings and the last one is ready");
    assert_eq!((run.calls(), run.driven), (4, 5), "four admission crossings are continued and the cut dispatch ends the run");
    match run.terminal() {
        ShardOutcome::Turn { actor: reported, result, .. } => {
            assert_eq!(*reported, 91);
            assert_eq!(result.status, semio_framework_actor::TurnStatus::MoreWork, "a deadline-exceeded turn must yield MoreWork, not surface as a Fault the kernel would escalate/quarantine the actor for");
        }
        other => panic!("expected ShardOutcome::Turn{{status: MoreWork}}, got {other:?} — DeadlineExceeded must never become a Fault"),
    }
    assert!(shard.is_registered(actor).await, "the actor's instance must stay registered — an epoch interrupt does not lose state");
}

/// 💀️ A deterministic guest trap on an Event retires the instance, reaches the shell as one fault frame, frees the retry slot and hands the undelivered Event back through the terminal ring.
#[semio_framework_async_macros::async_test]
async fn a_trapped_guest_turn_emits_one_fault_frame_frees_the_retry_slot_and_returns_the_event() {
    let mock = Arc::new(MockGuestRuntime::new().await);
    let actor = ActorId(92);
    let package = PackageRef { package: PackageId("trap-fault".to_string()), hash: PackageHash([92u8; 32]) };
    let compiled = mock.compile(&package, &[]).await.expect("mock compile");
    let instance = mock.instantiate(&compiled, actor, &[], &Budget::original(semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 }, 1_000, semio_framework_job::default_now_us().unwrap_or(0), 2, 8, 4096, 1)).await.expect("mock instantiate");
    mock.script_fault(actor, "scripted deterministic trap").await;

    let (transport, probe) = LoopbackTransport::paired().await;
    let mut shard = ShardLoop::new(Arc::new(GuestRuntimes::Mock(mock.clone())), ShardTransports::Loopback(transport), semio_plugin_host_shard::test_identity_issuer()).await;
    shard.register(actor, instance);
    let mut kernel = KernelDriver::new(probe);
    kernel.event(actor, 1, &fixture_instance_close_event()).await;

    let run = kernel.pump(&mut shard).await.expect("a trapped turn is answered, not propagated");
    assert_eq!(run.admissions(), [false, false, false, true], "the original admission takes four crossings and the last one is ready");
    assert_eq!((run.calls(), run.driven), (4, 5), "four admission crossings are continued and the trapping dispatch ends the run");
    let outcome = run.terminal();
    assert!(matches!(outcome, ShardOutcome::Fault { actor: reported, message } if *reported == 92 && message.contains("scripted deterministic trap")), "trap outcome: {outcome:?}");
    assert!(!shard.is_registered(actor).await, "a trapped instance is retired");
    assert!(!shard.has_lifecycle_retry(), "the retry slot is freed");
    assert!(!shard.has_pending_work(), "nothing re-enters the poisoned guest");
    assert!(matches!(shard.take_terminal_completion(), Some((92, _))), "the undelivered Event returns through the terminal ring");
}

#[test]
fn fixed_owner_ring_hands_back_items_and_bytes_at_the_exact_boundary() {
    let mut items = FixedOwnerRing::<u64, 2>::new(16);
    items.try_push(11, 8).expect("first exact owner");
    items.try_push(12, 8).expect("item and byte caps exactly full");
    let rejected = items.try_push(13, 0).expect_err("capacity plus one");
    assert_eq!(rejected.limit, AdmissionLimit::Items);
    assert_eq!(rejected.owner, 13, "the exact rejected owner is handed back");
    assert_eq!(items.pop_front().map(|(_, owner)| owner), Some(11));
    assert_eq!(items.len(), 1, "one scheduling grant pops one FIFO owner and leaves the next retained");

    let mut bytes = FixedOwnerRing::<u64, 2>::new(8);
    bytes.try_push(21, 8).expect("exact byte cap");
    let rejected = bytes.try_push(22, 1).expect_err("byte cap plus one");
    assert_eq!(rejected.limit, AdmissionLimit::Bytes);
    assert_eq!(rejected.owner, 22, "bytes plus one returns the exact authority");
}

#[test]
fn fixed_owner_ring_generation_rejects_an_aba_key_after_slot_reuse() {
    let mut ring = FixedOwnerRing::<u64, 1>::new(8);
    let stale = ring.try_push(31, 1).expect("first generation");
    assert_eq!(ring.pop_front().map(|(_, owner)| owner), Some(31));
    let current = ring.try_push(32, 1).expect("reused physical slot");
    assert!(!ring.contains(stale), "an ABA-stale generation must not address current work");
    assert!(ring.contains(current));
}

#[test]
fn interrupted_close_ring_releases_one_authority_per_grant() {
    let mut closes = FixedOwnerRing::<CancelCursor, 2>::new(2 * size_of::<CancelCursor>());
    closes.try_push(CancelCursor { actor: 41, after_job: None, owner_bytes: size_of::<CancelCursor>() }, size_of::<CancelCursor>()).expect("first close");
    closes.try_push(CancelCursor { actor: 42, after_job: None, owner_bytes: size_of::<CancelCursor>() }, size_of::<CancelCursor>()).expect("second close");
    assert!(closes.pop_front().is_some());
    assert_eq!(closes.len(), 1, "one scheduling grant releases exactly one close authority");
}

#[semio_framework_async_macros::async_test]
async fn malformed_frame_terminalizes_once_without_self_resubmission_readiness() {
    let raw = vec![0xff, 0x7f, 0x01];
    let (transport, probe) = LoopbackTransport::paired().await;
    probe.push_inbound(raw.clone()).await;
    let runtime = Arc::new(GuestRuntimes::Mock(Arc::new(MockGuestRuntime::new().await)));
    let mut shard = ShardLoop::new(runtime, ShardTransports::Loopback(transport),semio_plugin_host_shard::test_identity_issuer()).await;

    match shard.drive_one().await {
        ShardDrive::Fault { consumed_epoch: Some(1), work_remains: false, terminal_frame: true, .. } => {}
        _ => panic!("malformed ingress must consume epoch one and terminalize without retained work"),
    }
    assert_eq!(shard.take_terminal_frame(), Some(raw), "terminal retrieval transfers the exact raw frame");
    assert!(shard.take_terminal_frame().is_none(), "one terminal owner is retrieved exactly once");
    assert!(!shard.has_pending_work(), "terminal ownership is observable, not a hot-resubmit readiness condition");
}
//#endregion 🔖️LanePriorityAndEpochYield
