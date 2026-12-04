/// ⏩️ Crossing batching: one Step attempt crosses a running guest repeatedly, coalesces its progress and still stops within one crossing on cancel or fault.

async fn run_step_attempt(handle: &PluginInstanceHandle, cancel: &semio_framework_async::CancelToken, mut admitted_crossings: usize) -> GuestRelayCompletion {
    let mut guest = GuestInstanceLease::acquire(Arc::clone(&handle.instance), b"crossing batching test".to_vec()).expect("lease the mounted instance");
    step_guest_crossings(&handle.runtime, &mut guest, cancel, &AtomicBool::new(false), 1, move || {
        admitted_crossings = admitted_crossings.saturating_sub(1);
        admitted_crossings > 0
    })
    .await
}

fn running(progress: Option<&[u8]>) -> JobStep {
    JobStep::Running { progress: progress.map(<[u8]>::to_vec) }
}

#[semio_framework_async_macros::async_test]
async fn one_attempt_crosses_a_running_guest_several_times_and_coalesces_progress() {
    let mock = Arc::new(MockGuestRuntime::new().await);
    let actor = RuntimeActorId(8_101);
    let handle = mounted_handle(Arc::clone(&mock), actor).await;
    for step in [running(Some(b"p0")), running(Some(b"p1")), running(None), running(Some(b"unreached"))] {
        mock.script_job_step(actor, step).await;
    }
    let completion = run_step_attempt(&handle, &semio_framework_async::CancelToken::root_now(), 3).await;
    assert_eq!(mock.step_admissions(), 3, "the attempt budget admits exactly three crossings under one lease");
    let GuestRelayCompletion::Stepped(Ok(GuestRelayStepCompletion::Running { progress: Some(progress) })) = completion else { panic!("a budget-limited attempt of a running guest reports Running") };
    assert_eq!(progress.into_source(), b"p1", "only the latest progress survives and a later empty crossing does not erase it");
    assert!(handle.instance.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_available());
}

#[semio_framework_async_macros::async_test]
async fn a_terminal_crossing_ends_the_attempt_and_supersedes_progress() {
    let mock = Arc::new(MockGuestRuntime::new().await);
    let actor = RuntimeActorId(8_102);
    let handle = mounted_handle(Arc::clone(&mock), actor).await;
    for step in [running(Some(b"p0")), JobStep::Done { output: b"end".to_vec() }, running(Some(b"unreached"))] {
        mock.script_job_step(actor, step).await;
    }
    let completion = run_step_attempt(&handle, &semio_framework_async::CancelToken::root_now(), 64).await;
    assert_eq!(mock.step_admissions(), 2);
    assert!(matches!(completion, GuestRelayCompletion::Stepped(Ok(GuestRelayStepCompletion::Done { output })) if output.into_source() == b"end"));
}

#[semio_framework_async_macros::async_test]
async fn cancel_stops_a_running_attempt_within_one_crossing() {
    let mock = Arc::new(MockGuestRuntime::new().await);
    let actor = RuntimeActorId(8_103);
    let handle = mounted_handle(Arc::clone(&mock), actor).await;
    for _ in 0..4 {
        mock.script_job_step(actor, running(Some(b"p"))).await;
    }
    let cancel = semio_framework_async::CancelToken::root_now();
    cancel.cancel_now();
    let completion = run_step_attempt(&handle, &cancel, 64).await;
    assert!(mock.step_admissions() <= 1, "a cancelled caller is crossed at most once more");
    assert!(matches!(completion, GuestRelayCompletion::Stepped(Ok(GuestRelayStepCompletion::Running { .. })) | GuestRelayCompletion::Cancelled));
}

#[semio_framework_async_macros::async_test]
async fn a_guest_fault_stops_the_attempt_at_the_failing_crossing() {
    let mock = Arc::new(MockGuestRuntime::new().await);
    let actor = RuntimeActorId(8_104);
    let handle = mounted_handle(Arc::clone(&mock), actor).await;
    mock.script_job_step(actor, running(Some(b"p0"))).await;
    mock.script_fault(actor, "scripted crossing fault").await;
    mock.script_job_step(actor, running(Some(b"unreached"))).await;
    let completion = run_step_attempt(&handle, &semio_framework_async::CancelToken::root_now(), 64).await;
    assert_eq!(mock.step_admissions(), 2);
    assert!(matches!(completion, GuestRelayCompletion::Stepped(Err(_))));
    assert!(!handle.instance.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_available(), "the faulted crossing leaves the instance in cleanup");
}

#[test]
fn the_attempt_budget_stays_below_the_interactive_ceiling_with_one_crossing_of_margin() {
    assert_eq!(GUEST_RELAY_ATTEMPT_WALL_US + semio_framework_job::USER_VISIBLE_LANE_WALL_US, semio_framework_job::INTERACTIVE_STEP_CEILING_US);
    assert!(!relay_attempt_admits_crossing(None), "an unbound clock admits no further crossing");
    assert!(relay_attempt_admits_crossing(semio_framework_job::default_now_us()), "a fresh attempt admits its next crossing");
    assert!(!relay_attempt_admits_crossing(semio_framework_job::default_now_us().map(|now| now.saturating_sub(GUEST_RELAY_ATTEMPT_WALL_US))), "a spent attempt admits none");
}
