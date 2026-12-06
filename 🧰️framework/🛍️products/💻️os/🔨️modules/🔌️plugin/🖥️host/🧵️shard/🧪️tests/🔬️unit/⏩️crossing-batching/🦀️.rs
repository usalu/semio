/// ⏩️ Crossing batching: one live job step runs consecutive guest crossings, coalesces progress, ends on terminal, fault or cancel, and a replay turn runs exactly the recorded count.

async fn crossing_fixture(actor: ActorId) -> (Arc<MockGuestRuntime>, GuestRuntimes, semio_plugin_host_guest_runtime::GuestInstance) {
    let mock = Arc::new(MockGuestRuntime::new().await);
    let package = PackageRef { package: PackageId("crossings".to_string()), hash: PackageHash([5u8; 32]) };
    let compiled = mock.compile(&package, &[]).await.expect("mock compile");
    let instance = mock.instantiate(&compiled, actor, &[], &Budget::original(semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 }, 1_000, semio_framework_job::default_now_us().unwrap_or(0), 4, 8, 4096, 1)).await.expect("mock instantiate");
    (Arc::clone(&mock), GuestRuntimes::Mock(mock), instance)
}

fn crossing_funds(job: u64) -> semio_plugin_host_guest_runtime::JobFunds {
    semio_plugin_host_guest_runtime::JobFunds::self_issued(job, semio_framework_job::default_now_us, 1_000_000, 1 << 24, 6_000_000).expect("self-issued crossing funds")
}

thread_local! {
    static SCRIPTED_NOW_US: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static SCRIPTED_STEP_US: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// 🕰️ Deterministic host clock: every read returns the current scripted time, then advances it by the scripted step, so a test chooses exactly how long each crossing "takes".
fn scripted_clock() -> Option<u64> {
    let now = SCRIPTED_NOW_US.with(|now| now.get());
    SCRIPTED_NOW_US.with(|cell| cell.set(now + SCRIPTED_STEP_US.with(|step| step.get())));
    Some(now)
}

fn script_clock(step_us: u64) {
    SCRIPTED_NOW_US.with(|now| now.set(0));
    SCRIPTED_STEP_US.with(|step| step.set(step_us));
}

fn clock_at_4000() -> Option<u64> { Some(4_000) }
fn clock_at_4001() -> Option<u64> { Some(4_001) }
fn unbound_clock() -> Option<u64> { None }

fn running(progress: Option<&[u8]>) -> JobStep {
    JobStep::Running { progress: progress.map(<[u8]>::to_vec) }
}

async fn script_running_then_done(mock: &MockGuestRuntime, actor: ActorId) {
    for step in [running(Some(b"p0")), running(Some(b"p1")), running(None), JobStep::Done { output: b"end".to_vec() }] {
        mock.script_job_step(actor, step).await;
    }
}

#[semio_framework_async_macros::async_test]
async fn a_live_attempt_crosses_a_running_guest_until_its_terminal_step() {
    let actor = ActorId(61);
    let (mock, runtime, mut instance) = crossing_fixture(actor).await;
    script_running_then_done(&mock, actor).await;
    script_clock(1_000);
    let (step, crossings) = step_job_crossings(&runtime, &mut instance, &mut crossing_funds(1), 1, 0, scripted_clock, || false).await;
    assert_eq!(crossings, 4);
    assert_eq!(mock.step_admissions(), 4);
    assert!(matches!(step, Ok(JobStep::Done { output }) if output == b"end"));
}

#[semio_framework_async_macros::async_test]
async fn the_wall_budget_ends_a_live_attempt_after_exactly_the_crossings_that_fit() {
    let actor = ActorId(67);
    let (mock, runtime, mut instance) = crossing_fixture(actor).await;
    for step in [running(Some(b"a")), running(Some(b"b")), running(Some(b"c")), running(Some(b"d"))] {
        mock.script_job_step(actor, step).await;
    }
    script_clock(1_500);
    let (step, crossings) = step_job_crossings(&runtime, &mut instance, &mut crossing_funds(1), 1, 0, scripted_clock, || false).await;
    assert_eq!(crossings, 3, "elapsed 1.5 ms and 3.0 ms leave a full 2 ms slice inside 6 ms, elapsed 4.5 ms does not");
    assert_eq!(mock.step_admissions(), 3);
    assert!(matches!(step, Ok(JobStep::Running { progress: Some(progress) }) if progress == b"c"));
}

#[semio_framework_async_macros::async_test]
async fn an_exact_attempt_runs_the_recorded_crossings_and_coalesces_progress() {
    let actor = ActorId(62);
    let (mock, runtime, mut instance) = crossing_fixture(actor).await;
    script_running_then_done(&mock, actor).await;
    script_clock(0);
    let (step, crossings) = step_job_crossings(&runtime, &mut instance, &mut crossing_funds(1), 1, 3, scripted_clock, || true).await;
    assert_eq!(crossings, 3, "a replay turn ignores cancel polling and the clock and runs exactly its count");
    assert_eq!(mock.step_admissions(), 3);
    assert!(matches!(step, Ok(JobStep::Running { progress: Some(progress) }) if progress == b"p1"), "only the latest progress survives and an empty crossing does not erase it");
}

#[semio_framework_async_macros::async_test]
async fn replaying_the_recorded_count_reproduces_the_live_attempt() {
    let actor = ActorId(63);
    let (live_mock, live_runtime, mut live_instance) = crossing_fixture(actor).await;
    let (replay_mock, replay_runtime, mut replay_instance) = crossing_fixture(actor).await;
    for mock in [&live_mock, &replay_mock] {
        for step in [running(Some(b"a")), running(None), running(Some(b"c")), running(None), running(Some(b"e"))] {
            mock.script_job_step(actor, step).await;
        }
    }
    script_clock(1_500);
    let (live, recorded) = step_job_crossings(&live_runtime, &mut live_instance, &mut crossing_funds(1), 1, 0, scripted_clock, || false).await;
    assert_eq!(recorded, 3, "the live attempt is the budget-limited one");
    script_clock(0);
    let (replay, replayed) = step_job_crossings(&replay_runtime, &mut replay_instance, &mut crossing_funds(1), 1, recorded, scripted_clock, || false).await;
    assert_eq!(replayed, recorded);
    assert_eq!(replay_mock.step_admissions(), live_mock.step_admissions(), "the replayed guest consumed exactly the live crossings");
    match (live, replay) {
        (Ok(JobStep::Running { progress: live }), Ok(JobStep::Running { progress: replay })) => {
            assert_eq!(live.as_deref(), Some(&b"c"[..]));
            assert_eq!(live, replay, "the replayed step publishes the same coalesced progress");
        }
        other => panic!("a running guest stays running for both attempts: {}", other.0.is_ok()),
    }
}

#[semio_framework_async_macros::async_test]
async fn cancel_stops_a_live_attempt_after_one_crossing_and_a_fault_ends_it_at_the_failing_crossing() {
    let actor = ActorId(64);
    let (mock, runtime, mut instance) = crossing_fixture(actor).await;
    for step in [running(Some(b"p")), running(Some(b"q")), running(Some(b"r"))] {
        mock.script_job_step(actor, step).await;
    }
    script_clock(0);
    let (step, crossings) = step_job_crossings(&runtime, &mut instance, &mut crossing_funds(1), 1, 0, scripted_clock, || true).await;
    assert_eq!((crossings, mock.step_admissions()), (1, 1));
    assert!(matches!(step, Ok(JobStep::Running { progress: Some(progress) }) if progress == b"p"));

    let faulting = ActorId(65);
    let (fault_mock, fault_runtime, mut fault_instance) = crossing_fixture(faulting).await;
    fault_mock.script_job_step(faulting, running(Some(b"p"))).await;
    fault_mock.script_fault(faulting, "scripted crossing fault").await;
    fault_mock.script_job_step(faulting, running(Some(b"unreached"))).await;
    script_clock(0);
    let (step, crossings) = step_job_crossings(&fault_runtime, &mut fault_instance, &mut crossing_funds(1), 1, 0, scripted_clock, || false).await;
    assert_eq!((crossings, fault_mock.step_admissions()), (2, 2));
    assert!(step.is_err());
}

#[test]
fn the_live_attempt_budget_stays_below_the_interactive_ceiling_with_one_crossing_of_margin() {
    assert_eq!(JOB_STEP_ATTEMPT_WALL_US + semio_framework_job::USER_VISIBLE_LANE_WALL_US, semio_framework_trace::INTERACTIVE_STEP_CEILING_US);
    assert!(!job_step_attempt_admits_crossing(None, clock_at_4000));
    assert!(!job_step_attempt_admits_crossing(Some(0), unbound_clock));
    assert!(job_step_attempt_admits_crossing(Some(0), clock_at_4000), "4 ms elapsed still leaves one full 2 ms slice");
    assert!(!job_step_attempt_admits_crossing(Some(0), clock_at_4001), "one microsecond more does not");
}

#[semio_framework_async_macros::async_test]
async fn a_live_pump_records_its_crossing_count_in_the_publication_turn() {
    let _replay_authority = replay_test_authority();
    let mock = Arc::new(MockGuestRuntime::new().await);
    let actor = ActorId(66);
    let package = PackageRef { package: PackageId("remodel".to_string()), hash: PackageHash([9u8; 32]) };
    let compiled = mock.compile(&package, &[]).await.expect("mock compile");
    let instance = mock.instantiate(&compiled, actor, &[], &Budget::original(semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 }, 1_000, semio_framework_job::default_now_us().unwrap_or(0), 4, 8, 4096, 1)).await.expect("mock instantiate");
    let job_id = 778u64;
    let mut spawning_turn = MockGuestRuntime::idle_turn(original_retained_turn()).await;
    spawning_turn.effects.push(Effect::SpawnJob { job: job_id, kind: "remodel.reconstruct".to_string(), input: b"seed-frames".to_vec(), placement: JobPlacement::Isolated });
    mock.script_turn(actor, spawning_turn).await;
    for step in [running(None), running(Some(b"halfway")), JobStep::Done { output: b"done".to_vec() }] {
        mock.script_job_step(actor, step).await;
    }
    let (transport, probe) = LoopbackTransport::paired().await;
    probe.push_inbound(encode_event_envelope(actor, 1, &fixture_instance_close_event()).await).await;
    let mut shard = ShardLoop::new(Arc::new(GuestRuntimes::Mock(mock.clone())), ShardTransports::Loopback(transport), semio_plugin_host_shard::test_identity_issuer()).await;
    shard.register(actor, instance);
    assert_eq!(pump(&mut shard).await.expect("spawn pump"), 1);
    let authority = retain_replay_seed(&mut shard, actor, job_id).await.live();
    probe.push_inbound(encode_payload_envelope(actor, 2, Payload::JobStep { turn: authority }).await).await;
    assert_eq!(pump(&mut shard).await.expect("batched step"), 1);
    let crossed = mock.step_admissions();
    assert!(crossed >= 1);
    let published: Vec<JobPublication> = decode_outcomes(&probe.take_outbound().await).await.into_iter().filter_map(|outcome| match outcome {
        ShardOutcome::Job { publication, .. } if publication.turn.job == job_id => Some(publication),
        _ => None,
    }).collect();
    assert_eq!(published.len(), 1, "three crossings are one published step");
    assert_eq!(published[0].turn.crossings as usize, crossed, "the publication records the crossings actually run");
    assert_eq!(published[0].turn.step_sequence, 0);
    assert_eq!(matches!(&published[0].outcome, JobStepOutcome::Complete { candidate } if candidate.output == b"done"), crossed == 3);
}
