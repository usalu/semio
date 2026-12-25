// 👻️ A finalized run's preview gives way to its published result, and dismissing it answers at once.

/// 🎛️ A host whose every phase grants what the interactive component grants maintenance, so each receipt names the loan its
/// turn ran under.
fn host_policy() -> semio_plugin_mounted_owner::MountedOwnerPolicyV1 {
    let grant = semio_plugin_mounted_owner::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance;
    semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: grant, maintenance: grant, close: grant }
}

/// 📨️ The lane `trace_delta` answers for `cursor`, decoded.
fn trace_of(app: &ToyApp, cursor: Option<ToolRunTraceCursor>) -> Option<ToolRunTraceDelta> {
    app.tool_run_trace_delta(cursor).map(|lane| ToolRunTraceDelta::decode(&base64_codec::base64_url_decode(&lane).expect("base64url")).expect("one ToolRunTraceDelta"))
}

/// 🚚️ Drives the run under the maintenance loan a host turn grants, as the receipts the fixture caller checks are issued, until
/// `done` holds.
async fn drive_until(app: &mut ToyApp, what: &str, done: impl Fn(&ToyApp) -> bool, caller:&mut ToyFixtureCaller<'_,'_,'_>) {
    for _ in 0..20_000_usize {
        if done(app) {
            return;
        }
        drive_turn(app, caller);
    }
    panic!("{what} never settled; state {:?}, completed {:?} provisional {}, gates {} {}", app.tool_runs.state(), app.tool_runs.presence().map(|presence| presence.completed), app.tool_runs.provisional().len(), semio_framework_job::StepLedger::silent_gate_text(), semio_framework_job::StepLedger::silent_gate_detail_text());
}

/// 🚚️ One driver turn under the maintenance loan.
fn drive_turn(app: &mut ToyApp, caller:&mut ToyFixtureCaller<'_,'_,'_>) {
    let maintenance = caller.policy.maintenance;
    artifact_app_laws::fixture_next_host_turn(caller.context).expect("host turn renews");
    caller.retain_original_receipts(app);
    let identity = &mut caller.identity;
    caller.context.with_retained_loan(maintenance, |same| { semio_framework_async::poll::resolve_ready(app.advance_typed_operation_publication(identity, same)).expect("driver turn"); Ok(()) }).expect("maintenance loan");
    caller.retain_original_receipts(app);
}

/// ⚖️ LAW: once a mutating run's publication is in the document, every window drops its trace in one clear, never before the
/// content is there; the run's records and steps stay readable until Dismiss.
#[semio_framework_async_macros::async_test]
async fn a_published_run_clears_its_preview_from_every_window_and_keeps_its_steps() {
    let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original external fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{
    let (mounted_policy,maximum_identity_bytes)=toy_fixture_caller_policy();
    let mut observer=|_|true;
    let identity:semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>=semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::<semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>>::new(maximum_identity_bytes,&mut observer).unwrap();
    let mut caller=ToyFixtureCaller{context:cx,policy:host_policy(),identity,receipts:Vec::new()};
    let fixture = fixture();
    let mut app = toy_app(number(&fixture["finalize"]["units"]), &mut caller).await;
    start(&mut app, text(&fixture["toolId"]), &mut caller).await;
    drive_until(&mut app, "run completes", |app| app.tool_runs.state() == Some(ToolRunState::Complete) && !app.tool_runs.has_pending_work(), &mut caller).await;
    let (_, first) = render_world(&mut app, None, &mut caller).await;
    let mut cursor = cursor_after(&first.expect("the previewing window receives the trace"));
    while let Some(next) = render_world(&mut app, Some(cursor), &mut caller).await.1 {
        cursor = cursor_after(&next);
    }
    assert!(cursor.page > 0, "the window holds the preview");
    let edits = app.stores.store.envelope().vcs.edits.len();
    let records = app.tool_runs.trace().expect("trace").len();
    assert!(records > 0);
    run_action(&mut app, "toolRunFinalize", &mut caller).await;
    for turn in 0.. {
        assert!(turn < 100_000, "the finalize settles");
        let released = trace_of(&app, Some(cursor)).is_some_and(|delta| delta.clear && delta.pages.is_empty() && delta.next == 0);
        let published = app.stores.store.envelope().vcs.edits.len() > edits;
        assert!(!released || published, "the preview left before its content arrived: an empty scene would flash");
        if app.tool_runs.state() == Some(ToolRunState::Finalized) {
            assert!(released && published, "a finalized run draws no preview");
            break;
        }
        drive_turn(&mut app, &mut caller);
    }
    let (_, cleared) = render_world(&mut app, Some(cursor), &mut caller).await;
    let cleared = cleared.expect("the window is told to clear");
    assert!(cleared.clear && cleared.pages.is_empty() && cleared.next == 0);
    assert!(render_world(&mut app, Some(cursor_after(&cleared)), &mut caller).await.1.is_none(), "a cleared window costs nothing more");
    assert!(app.tool_runs.trace().expect("trace").len() < records, "the published run's preview is on its way out");
    assert!(app.tool_runs.steps().is_some(), "the panel still reads the run's steps");
    close(&mut app, &mut caller);
    }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original external fixture paid terminal retirement");result
}

/// ⚖️ LAW: a run that ends without publishing keeps its preview until it is dismissed, as before.
#[semio_framework_async_macros::async_test]
async fn an_aborted_run_keeps_its_preview_until_it_is_dismissed() {
    let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original external fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{
    let (mounted_policy,maximum_identity_bytes)=toy_fixture_caller_policy();
    let mut observer=|_|true;
    let identity:semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>=semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::<semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>>::new(maximum_identity_bytes,&mut observer).unwrap();
    let mut caller=ToyFixtureCaller{context:cx,policy:host_policy(),identity,receipts:Vec::new()};
    let fixture = fixture();
    let mut app = toy_app(number(&fixture["finalize"]["units"]), &mut caller).await;
    start(&mut app, text(&fixture["toolId"]), &mut caller).await;
    drive_until(&mut app, "run completes", |app| app.tool_runs.state() == Some(ToolRunState::Complete) && !app.tool_runs.has_pending_work(), &mut caller).await;
    run_action(&mut app, "toolRunAbort", &mut caller).await;
    drive_until(&mut app, "abort settles", |app| app.tool_runs.state() == Some(ToolRunState::Aborted), &mut caller).await;
    assert!(trace_of(&app, None).is_some_and(|delta| delta.clear && !delta.pages.is_empty()), "an aborted run's preview stays drawn");
    close(&mut app, &mut caller);
    }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original external fixture paid terminal retirement");result
}

/// ⚖️ LAW: what a tool run owes the screen leaves the reactor while the run still retires its owners, one receipt a turn: the
/// scope is not held back until the last one.
#[semio_framework_async_macros::async_test]
async fn the_screen_is_answered_while_a_tool_run_still_retires() {
    let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original external fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{
    let (mounted_policy,maximum_identity_bytes)=toy_fixture_caller_policy();
    let mut observer=|_|true;
    let identity:semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>=semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::<semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>>::new(maximum_identity_bytes,&mut observer).unwrap();
    let mut caller=ToyFixtureCaller{context:cx,policy:host_policy(),identity,receipts:Vec::new()};
    let fixture = fixture();
    let mut app = toy_app(number(&fixture["finalize"]["units"]), &mut caller).await;
    start(&mut app, text(&fixture["toolId"]), &mut caller).await;
    drive_until(&mut app, "run completes", |app| app.tool_runs.state() == Some(ToolRunState::Complete) && !app.tool_runs.has_pending_work(), &mut caller).await;
    run_action(&mut app, "toolRunFinalize", &mut caller).await;
    drive_until(&mut app, "finalize completes", |app| app.tool_runs.state() == Some(ToolRunState::Finalized), &mut caller).await;
    assert!(app.tool_runs.has_pending_work(), "the finalized run still has owners to retire, and the scope of its release is owed");
    let mut pages = semio_plugin_reactor_lifecycle::result_publication::NativeResultPages::new();
    let instance = toy_meta().instance_id;
    let (mut answered, mut retired, mut waiting) = (None, None, 0_usize);
    let started = std::time::Instant::now();
    for turn in 0..1_000_000_usize {
        let output = semio_plugin_runtime_ops::ops_typed_operations::advance_typed_operation_output(&mut app, instance, &mut pages, &mut caller.identity, caller.context).expect("reactor turn");
        if answered.is_none() && !output.frames.is_empty() { answered = Some(turn); }
        if output.tool_run_receipt.is_some() { waiting += 1; }
        if !app.tool_runs.has_pending_work() { retired = Some(turn); break; }
    }
    eprintln!("finalized run: screen answered after {answered:?} turns, retired after {retired:?} turns ({waiting} with a receipt), {:?}", started.elapsed());
    assert!(answered.is_some_and(|turn| turn <= 4), "the screen waited {answered:?} turns behind a retirement of {retired:?}");
    let dismissed = std::time::Instant::now();
    assert_eq!(run_action(&mut app, "toolRunDismiss", &mut caller).await.get("toolRun").and_then(DslValue::as_str), Some("clearTrace"));
    let mut turns = 0_usize;
    while app.tool_runs.has_pending_work() {
        assert!(turns < 1_000_000, "the dismissed run retires");
        drive_turn(&mut app, &mut caller);
        turns += 1;
    }
    assert!(app.tool_runs.slot().is_none());
    eprintln!("dismissed run retired after {turns} turns in {:?}", dismissed.elapsed());
    close(&mut app, &mut caller);
    }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original external fixture paid terminal retirement");result
}
