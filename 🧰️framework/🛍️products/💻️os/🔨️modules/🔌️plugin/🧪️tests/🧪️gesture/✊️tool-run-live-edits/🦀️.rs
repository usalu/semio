//! ✊️ Runtime laws of the live edit of a resident tool run job: the job is told every open interaction and every commit
//! without a restart, the preview never blanks, and an accept right after a move never overwrites that move. The corpus is
//! `liveEdits` of the tool run fixtures.

use super::{admit_gesture, retire_gesture_capture, NudgeTool};
use semio_framework_tool_machine::GesturePhase;
use semio_framework_tool_run::ToolRunState;
use semio_framework_value::DslValue;
use semio_plugin_decl_emission::{ActionMeta, HostEvent};
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_tests_06::tool_run_support_1::{advance_toy, close, fixture, number, run_arguments, set_target, start, text, tool_run_action, toy_app, toy_fixture_caller_policy, ToyApp, ToyFixtureCaller, ToyLive, TOY_LIVE_LOG, TOY_RESTATE, TOY_STALL};
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::set_count::SetCount;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::TestMutation;
use semio_plugin_testing_laws::artifact_app_laws;
use std::io::Read;
use store::os_store::store_schema::ArtifactCommand;

const WINDOW: &str = "main";

macro_rules! law {
    ($name:ident, $caller:ident, $body:block) => {
        #[semio_framework_async_macros::async_test]
        async fn $name() {
            TOY_LIVE_LOG.with(|log| log.borrow_mut().clear());
            TOY_RESTATE.set(false);
            TOY_STALL.set(false);
            let mut original_caller = semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original live edit caller");
            let mut context = original_caller.context();
            let (policy, maximum_identity_bytes) = toy_fixture_caller_policy();
            let mut observer = |_| true;
            let identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::<semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>>::new(maximum_identity_bytes, &mut observer).unwrap();
            let mut $caller = ToyFixtureCaller { context: &mut context, policy, identity, receipts: Vec::new() };
            $body
            let fuel = context.fuel_remaining();
            drop(context);
            original_caller.retire(fuel).expect("original live edit caller paid retirement");
        }
    };
}

fn corpus(key: &str) -> u64 {
    number(&fixture()["liveEdits"][key])
}

fn log() -> Vec<ToyLive> {
    TOY_LIVE_LOG.with(|log| log.borrow().clone())
}

fn in_window() -> ActionMeta {
    let view = semio_framework::ViewModel { window_id: Some(WINDOW.into()), window_instances: vec![semio_framework::ViewWindowInstance { id: WINDOW.into(), window_kind_id: WINDOW.into() }], ..semio_framework::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    ActionMeta { view_state: Some(semio_plugin_testing_laws::receive_view_fixture(view, semio_plugin_testing_laws::OriginalWorkFixture::stock())), ..artifact_app_laws::meta(text(&fixture()["actor"])) }
}

fn stream(app: &mut ToyApp, operation: u64, value: u64) {
    let base = app.stores.store.content_revision_now();
    let slot = admit_gesture(app, operation, &base, &in_window()).expect("funded original gesture admission");
    let committed = slot.drive::<NudgeTool>(None, "nudge", GesturePhase::Stream, Some(SetCount { value: value as i32 }.into()), "seed").expect("a stream tick is never refused");
    assert_eq!(committed, None);
    assert!(app.render_ctx().settle_gesture_slot(operation, true));
    retire_gesture_capture(slot);
}

fn end_gesture(app: &mut ToyApp) {
    app.render_ctx().end_window_gesture(&HostEvent::WindowBlurred { window_id: WINDOW.into() });
}

async fn turn(app: &mut ToyApp, caller: &mut ToyFixtureCaller<'_, '_, '_>) {
    while app.render_ref().tool_overlay_retirement_pending() {
        let (grant, _) = caller.context.original_turn_ceiling();
        artifact_app_laws::fixture_renew_turn(caller.context, semio_plugin_testing_laws::OriginalFixtureCaller::turn_fuel(), grant).expect("a renewed host turn");
        artifact_app_laws::ensure_fixture_cancellation_issuer(app, caller.context).expect("the program's cancellation issuer");
        caller.context.consume_fuel(1);
        let loan = caller.context.retained_grant();
        PluginApp::maintenance_step(app, caller.context, loan).expect("a maintenance turn");
    }
    advance_toy(app, caller).await.expect("a driver turn");
}

async fn pump(app: &mut ToyApp, what: &str, caller: &mut ToyFixtureCaller<'_, '_, '_>, done: impl Fn(&ToyApp) -> bool) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !done(app) {
        assert!(std::time::Instant::now() < deadline, "{what} never settled; state {:?}, log {:?}", app.tool_runs.state(), log());
        turn(app, caller).await;
    }
}

async fn commit_count(app: &mut ToyApp, value: u64, caller: &mut ToyFixtureCaller<'_, '_, '_>) {
    let command = TestMutation::from(SetCount { value: value as i32 });
    let meta = artifact_app_laws::meta(text(&fixture()["actor"]));
    artifact_app_laws::dispatch_original_fixture_command(app, &command, &meta, caller.policy, &mut caller.identity, caller.context).await.expect("dispatch the move");
}

fn payload(app: &ToyApp) -> Option<u32> {
    let view = app.tool_runs.original_view_for(None)?;
    let mut bytes = Vec::new();
    view.payload?.reader()?.read_to_end(&mut bytes).expect("payload reads");
    Some(u32::from_le_bytes(bytes.try_into().expect("four payload bytes")))
}

fn committed(app: &ToyApp) -> u64 {
    app.snapshot().expect("committed").count as u64
}

fn generation(app: &ToyApp) -> u32 {
    app.tool_runs.slot().expect("slot").generation
}

async fn completed_run(caller: &mut ToyFixtureCaller<'_, '_, '_>) -> ToyApp {
    let mut app = toy_app(corpus("units"), caller).await;
    start(&mut app, text(&fixture()["liveEdits"]["toolId"]), caller).await;
    pump(&mut app, "the resident job completes", caller, |app| app.tool_runs.state() == Some(ToolRunState::Complete) && !app.tool_runs.has_pending_work()).await;
    app
}

async fn abort_and_close(app: &mut ToyApp, caller: &mut ToyFixtureCaller<'_, '_, '_>) {
    let arguments = run_arguments(app);
    tool_run_action(app, "toolRunAbort", arguments, caller).await;
    pump(app, "abort", caller, |app| app.tool_runs.state() == Some(ToolRunState::Aborted) && !app.tool_runs.has_pending_work()).await;
    close(app, caller);
}

law!(a_rebind_hands_the_job_the_new_base_and_keeps_lending_the_last_payload, caller, {
    let mut app = completed_run(&mut caller).await;
    assert_eq!(payload(&app), Some(corpus("units") as u32));
    commit_count(&mut app, corpus("movedCount"), &mut caller).await;
    pump(&mut app, "the rebind", &mut caller, |app| generation(app) == 1 && !app.tool_runs.has_pending_work()).await;
    assert_eq!(log(), vec![ToyLive::Rebind(corpus("movedCount") as i32)]);
    assert_eq!(payload(&app), Some(corpus("units") as u32), "the last payload stays lent until a tick replaces it");
    abort_and_close(&mut app, &mut caller).await;
});

law!(open_leaves_reach_a_parked_job_on_stream_and_abort_without_moving_the_generation, caller, {
    let mut app = completed_run(&mut caller).await;
    let streamed: Vec<i32> = fixture()["liveEdits"]["streamed"].as_array().expect("streamed").iter().map(|value| number(value) as i32).collect();
    for (index, value) in streamed.iter().enumerate() {
        app.tool_runs.port().expect("port").wait();
        stream(&mut app, 900 + index as u64, *value as u64);
        pump(&mut app, "the streamed leaf", &mut caller, |_| log().last() == Some(&ToyLive::Hold(vec![*value]))).await;
        assert!(!app.tool_runs.port().expect("port").is_waiting(), "a parked job wakes for what the user holds");
    }
    end_gesture(&mut app);
    pump(&mut app, "the release", &mut caller, |_| log().last() == Some(&ToyLive::Hold(Vec::new()))).await;
    assert_eq!(log(), streamed.iter().map(|value| ToyLive::Hold(vec![*value])).chain([ToyLive::Hold(Vec::new())]).collect::<Vec<_>>());
    assert_eq!((generation(&app), committed(&app)), (0, 0), "an open interaction neither rebinds nor commits");
    abort_and_close(&mut app, &mut caller).await;
});

law!(a_release_by_commit_reaches_the_job_after_the_rebind_of_that_commit, caller, {
    let mut app = completed_run(&mut caller).await;
    let moved = corpus("movedCount");
    stream(&mut app, 900, moved);
    pump(&mut app, "the streamed leaf", &mut caller, |_| log().last() == Some(&ToyLive::Hold(vec![moved as i32]))).await;
    commit_count(&mut app, moved, &mut caller).await;
    pump(&mut app, "the commit is under way", &mut caller, |app| app.render_ref().tools.document_publication_in_flight()).await;
    end_gesture(&mut app);
    pump(&mut app, "the release", &mut caller, |_| log().last() == Some(&ToyLive::Hold(Vec::new()))).await;
    assert_eq!(log(), vec![ToyLive::Hold(vec![moved as i32]), ToyLive::Rebind(moved as i32), ToyLive::Hold(Vec::new())]);
    abort_and_close(&mut app, &mut caller).await;
});

law!(an_accept_right_after_a_move_publishes_one_edit_over_the_moved_document, caller, {
    for dispatched in [true, false] {
        TOY_RESTATE.set(true);
        let mut app = completed_run(&mut caller).await;
        let edits = app.edit_transactions().len();
        let moved = corpus("movedCount");
        if dispatched {
            commit_count(&mut app, moved, &mut caller).await;
        } else {
            let apply = ArtifactCommand::Apply { mutations: vec![SetCount { value: moved as i32 }.into()], transaction: None };
            app.stores.store.dispatch(apply, &mut caller.identity).await.expect("a committed move the driver has not seen");
        }
        let arguments = run_arguments(&app);
        tool_run_action(&mut app, "toolRunFinalize", arguments, &mut caller).await;
        pump(&mut app, "finalize", &mut caller, |app| app.tool_runs.state() == Some(ToolRunState::Finalized) && !app.tool_runs.has_pending_work()).await;
        assert_eq!(committed(&app), corpus("countAfterAccept"), "dispatched={dispatched}: the accepted units follow the moved document");
        assert_eq!(app.edit_transactions().len() - edits, corpus("editsAddedByMoveAndAccept") as usize, "dispatched={dispatched}: the move and ONE accept");
        app.stores.store.dispatch(ArtifactCommand::Undo, &mut caller.identity).await.expect("undo the accept");
        assert_eq!(committed(&app), moved, "one undo restores the moved document");
        close(&mut app, &mut caller);
    }
});

async fn paused_run(caller: &mut ToyFixtureCaller<'_, '_, '_>) -> (ToyApp, u64) {
    let mut app = toy_app(corpus("units"), caller).await;
    set_target(&mut app, corpus("runningTarget"), caller).await;
    start(&mut app, text(&fixture()["liveEdits"]["toolId"]), caller).await;
    let ops_per_unit = number(&fixture()["opsPerUnit"]);
    let wanted = corpus("restatedUnits") * ops_per_unit;
    pump(&mut app, "enough units", caller, |app| app.tool_runs.provisional().len() as u64 >= wanted).await;
    let arguments = run_arguments(&app);
    tool_run_action(&mut app, "toolRunPause", arguments, caller).await;
    pump(&mut app, "the pause", caller, |app| app.tool_runs.state() == Some(ToolRunState::Paused) && !app.tool_runs.has_pending_work()).await;
    let units = app.tool_runs.provisional().len() as u64 / ops_per_unit;
    (app, units)
}

async fn accept(app: &mut ToyApp, caller: &mut ToyFixtureCaller<'_, '_, '_>) {
    let arguments = run_arguments(app);
    tool_run_action(app, "toolRunFinalize", arguments, caller).await;
    pump(app, "finalize", caller, |app| app.tool_runs.state() == Some(ToolRunState::Finalized) && !app.tool_runs.has_pending_work()).await;
}

law!(an_accept_right_after_a_move_waits_for_a_restatement_spread_over_ticks, caller, {
    TOY_RESTATE.set(true);
    let (mut app, units) = paused_run(&mut caller).await;
    let moved = corpus("movedCount");
    commit_count(&mut app, moved, &mut caller).await;
    accept(&mut app, &mut caller).await;
    assert_eq!(committed(&app), moved + units, "every computed unit is restated over the moved document before the accept");
    close(&mut app, &mut caller);
});

law!(an_accept_right_after_an_aborted_drag_never_publishes_the_dragged_value, caller, {
    TOY_RESTATE.set(true);
    let (mut app, units) = paused_run(&mut caller).await;
    let dragged = corpus("movedCount");
    stream(&mut app, 900, dragged);
    pump(&mut app, "the job states its units over the dragged value", &mut caller, |app| {
        log().last() == Some(&ToyLive::Hold(vec![dragged as i32])) && app.tool_runs.provisional().first() == Some(&TestMutation::from(SetCount { value: dragged as i32 + 1 })) && !app.tool_runs.has_pending_work()
    })
    .await;
    end_gesture(&mut app);
    accept(&mut app, &mut caller).await;
    assert_eq!(committed(&app), units, "the aborted drag leaves no trace in the accepted units");
    close(&mut app, &mut caller);
});

law!(an_accept_of_a_job_that_never_catches_up_is_refused_by_name, caller, {
    TOY_RESTATE.set(true);
    TOY_STALL.set(true);
    let mut app = completed_run(&mut caller).await;
    let moved = corpus("movedCount");
    commit_count(&mut app, moved, &mut caller).await;
    let arguments = run_arguments(&app);
    tool_run_action(&mut app, "toolRunFinalize", arguments, &mut caller).await;
    pump(&mut app, "the refusal", &mut caller, |app| app.tool_runs.state() == Some(ToolRunState::Complete) && !app.tool_runs.has_pending_work()).await;
    assert_eq!(committed(&app), moved, "a refused accept publishes nothing");
    assert!(app.tool_runs.steps().is_some_and(|steps| steps.iter().any(|step| step.reason == semio_framework_tool_run::TOOL_RUN_REASON_ACCEPT_STALLED)));
    close(&mut app, &mut caller);
});

fn milliseconds(mut samples: Vec<std::time::Duration>) -> (f64, f64) {
    samples.sort_unstable();
    let at = |share: usize| samples[(samples.len() - 1) * share / 100].as_secs_f64() * 1000.0;
    (at(50), at(95))
}

async fn next_frame(app: &mut ToyApp, caller: &mut ToyFixtureCaller<'_, '_, '_>) -> std::time::Duration {
    let (before, since) = (payload(app), std::time::Instant::now());
    pump(app, "the next preview", caller, |app| payload(app).is_some() && payload(app) != before).await;
    since.elapsed()
}

law!(a_measured_running_run_reports_its_preview_rate_and_edit_delays, caller, {
    let mut app = toy_app(corpus("units"), &mut caller).await;
    set_target(&mut app, corpus("runningTarget"), &mut caller).await;
    start(&mut app, text(&fixture()["liveEdits"]["toolId"]), &mut caller).await;
    pump(&mut app, "the first preview", &mut caller, |app| payload(app).is_some()).await;
    let mut frames = Vec::new();
    for _ in 0..50 {
        frames.push(next_frame(&mut app, &mut caller).await);
    }
    let (mut streamed, mut committed_moves) = (Vec::new(), Vec::new());
    for round in 0..10u64 {
        let told = log().len();
        let since = std::time::Instant::now();
        stream(&mut app, 900 + round, corpus("movedCount") + round);
        pump(&mut app, "the streamed leaf", &mut caller, |_| log().len() > told).await;
        next_frame(&mut app, &mut caller).await;
        streamed.push(since.elapsed());
        end_gesture(&mut app);
        let told = log().len();
        let since = std::time::Instant::now();
        commit_count(&mut app, corpus("movedCount") + round, &mut caller).await;
        pump(&mut app, "the rebind", &mut caller, |_| log()[told..].iter().any(|entry| matches!(entry, ToyLive::Rebind(_)))).await;
        next_frame(&mut app, &mut caller).await;
        committed_moves.push(since.elapsed());
    }
    let mean = frames.iter().sum::<std::time::Duration>().as_secs_f64() / frames.len() as f64;
    let ((frame_p50, frame_p95), (stream_p50, stream_p95), (move_p50, move_p95)) = (milliseconds(frames), milliseconds(streamed), milliseconds(committed_moves));
    println!("[STATS] preview rate {:.1}/s; frame interval p50 {frame_p50:.2} ms p95 {frame_p95:.2} ms; streamed leaf to next preview p50 {stream_p50:.2} ms p95 {stream_p95:.2} ms; committed move to next preview p50 {move_p50:.2} ms p95 {move_p95:.2} ms", 1.0 / mean);
    let arguments = run_arguments(&app);
    tool_run_action(&mut app, "toolRunAbort", arguments, &mut caller).await;
    pump(&mut app, "abort", &mut caller, |app| app.tool_runs.state() == Some(ToolRunState::Aborted) && !app.tool_runs.has_pending_work()).await;
    close(&mut app, &mut caller);
});
