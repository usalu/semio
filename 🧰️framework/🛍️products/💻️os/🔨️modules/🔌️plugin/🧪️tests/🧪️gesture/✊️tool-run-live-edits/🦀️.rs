//! ✊️ Runtime laws of the live edit of a resident tool run job: the job is told every open interaction and every commit
//! without a restart, the preview never blanks, and an accept right after a move never overwrites that move. The corpus is
//! `liveEdits` of the tool run fixtures.

use super::{admit_gesture, retire_gesture_capture, NudgeTool};
use semio_framework_tool_machine::GesturePhase;
use semio_framework_tool_run::ToolRunState;
use semio_framework_value::DslValue;
use semio_plugin_decl_emission::{ActionMeta, HostEvent};
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_tests_06::tool_run_support_1::{host_turn, advance_toy, close, computed_ops, fixture, number, run_arguments, set_target, start, text, tool_run_action, toy_app, toy_fixture_caller_policy, ToyApp, ToyCommand, ToyFixtureCaller, ToyLive, TOY_LIVE_LOG, TOY_RESTATE, TOY_STALL, TOY_PARENT_GUARD, TOY_OPTIONAL_PARENT, TOY_JSON_PAYLOAD, TOY_SOURCE_PROBE, TOY_SOURCE_HOLD, TOY_SOURCE_TURNS, TOY_SOURCE_FIRST, TOY_SOURCE_HOST_TURN, TOY_SOURCE_CLOSED, TOY_RECEIPT_ENABLED, TOY_RECEIPT_ACCEPT, TOY_RECEIPT_ATTEMPTS, TOY_RECEIPT};
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::set_count::SetCount;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::TestMutation;
use semio_plugin_testing_laws::artifact_app_laws;
use std::io::Read;
use store::os_store::store_schema::ArtifactCommand;

const WINDOW: &str = "main";

macro_rules! law {
    ($name:ident, $caller:ident, { $($body:tt)* }) => {
        #[semio_framework_async_macros::async_test]
        async fn $name() {
            TOY_LIVE_LOG.with(|log| log.borrow_mut().clear());
            TOY_RESTATE.set(false);
            TOY_STALL.set(false);
            TOY_PARENT_GUARD.set(false);
            TOY_OPTIONAL_PARENT.set(false);
            TOY_JSON_PAYLOAD.set(false);
            TOY_SOURCE_PROBE.set(false);
            TOY_SOURCE_HOLD.set(false);
            TOY_SOURCE_TURNS.set(0);
            TOY_SOURCE_FIRST.set(0);
            TOY_SOURCE_HOST_TURN.set(0);
            TOY_SOURCE_CLOSED.set(false);
            TOY_RECEIPT_ENABLED.set(false);
            TOY_RECEIPT_ACCEPT.set(true);
            TOY_RECEIPT_ATTEMPTS.set(0);
            TOY_RECEIPT.set(None);
            let mut original_caller = semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original live edit caller");
            let mut context = original_caller.context();
            let (_, maximum_identity_bytes) = toy_fixture_caller_policy();
            let policy = artifact_app_laws::fixture_mounted_policy();
            let mut observer = |_| true;
            let identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::<semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>>::new(maximum_identity_bytes, &mut observer).unwrap();
            let mut $caller = ToyFixtureCaller { context: &mut context, policy, identity, receipts: Vec::new() };
            { $($body)* };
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

async fn pump(app: &mut ToyApp, what: &str, caller: &mut ToyFixtureCaller<'_, '_, '_>, done: impl Fn(&ToyApp) -> bool) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !done(app) {
        assert!(std::time::Instant::now() < deadline, "{what} never settled; state {:?}, log {:?}", app.tool_runs.state(), log());
        if TOY_SOURCE_PROBE.get() { TOY_SOURCE_HOST_TURN.set(TOY_SOURCE_HOST_TURN.get().saturating_add(1)); }
        host_turn(app, caller).await;
    }
}

async fn commit_count(app: &mut ToyApp, value: u64, caller: &mut ToyFixtureCaller<'_, '_, '_>) {
    let command = ToyCommand(TestMutation::from(SetCount { value: value as i32 }));
    let meta = artifact_app_laws::meta(text(&fixture()["actor"]));
    artifact_app_laws::dispatch_original_fixture_command(app, &command, &meta, caller.policy, &mut caller.identity, caller.context).await.expect("dispatch the move");
}

fn payload(app: &ToyApp) -> Option<u32> {
    let view = app.tool_runs.original_view_for(None, app.child_composition.child_content_generation)?;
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

law!(guarded_child_refuses_an_already_admitted_unsettled_gesture, caller, {
    let mut app = completed_run(&mut caller).await;
    let base = app.stores.store.content_revision_now();
    let gesture = admit_gesture(&mut app, 902, &base, &in_window()).expect("funded unrelated gesture");
    let parent = app.tool_runs.child_publication_parent().expect("live parent");
    assert!(app.tool_runs.child_publication_parent_is_current(parent));
    TOY_PARENT_GUARD.set(true);
    let command = ToyCommand(TestMutation::from(SetCount { value: corpus("movedCount") as i32 }));
    let meta = artifact_app_laws::meta(text(&fixture()["actor"]));
    let result = artifact_app_laws::dispatch_original_fixture_command(&mut app, &command, &meta, caller.policy, &mut caller.identity, caller.context).await;
    assert!(result.is_err(), "an admitted unsettled gesture prevents child admission");
    assert_eq!(committed(&app), 0);
    assert!(app.render_ctx().settle_gesture_slot(902, false));
    retire_gesture_capture(gesture);
    TOY_PARENT_GUARD.set(false);
    abort_and_close(&mut app, &mut caller).await;
});

law!(guarded_child_refuses_a_later_held_gesture, caller, {
    let mut app = completed_run(&mut caller).await;
    let edits = app.edit_transactions().len();
    TOY_PARENT_GUARD.set(true);
    commit_count(&mut app, corpus("movedCount"), &mut caller).await;
    assert_eq!(committed(&app), 0, "fixture must stop before the child publishes");
    let base = app.stores.store.content_revision_now();
    let gesture = admit_gesture(&mut app, 903, &base, &in_window()).expect("funded later gesture");
    let held = gesture.drive::<NudgeTool>(None, "nudge", GesturePhase::Stream, Some(SetCount { value: corpus("movedCount") as i32 }.into()), "seed").expect("held mutation");
    assert_eq!(held, None);
    pump(&mut app, "the overtaken child retires", &mut caller, |app| app.render_ref().tools.tool_operations.occupied == 0 && app.render_ref().tools.latest_wins_commands.occupied == 0).await;
    assert_eq!(committed(&app), 0);
    assert_eq!(app.edit_transactions().len(), edits);
    assert!(app.render_ctx().settle_gesture_slot(903, false));
    retire_gesture_capture(gesture);
    TOY_PARENT_GUARD.set(false);
    abort_and_close(&mut app, &mut caller).await;
});

law!(optional_parent_admits_idle_publication, caller, {
    let mut app = toy_app(corpus("units"), &mut caller).await;
    TOY_OPTIONAL_PARENT.set(true);
    commit_count(&mut app, corpus("movedCount"), &mut caller).await;
    pump(&mut app, "idle command publishes without a parent", &mut caller, |app| committed(app) == corpus("movedCount")).await;
    assert!(app.tool_runs.child_publication_parent().is_none());
    TOY_OPTIONAL_PARENT.set(false);
    close(&mut app, &mut caller);
});

law!(optional_parent_fences_the_matching_run, caller, {
    let mut app = completed_run(&mut caller).await;
    let parent = app.tool_runs.child_publication_parent().expect("ordinary parent");
    TOY_OPTIONAL_PARENT.set(true);
    commit_count(&mut app, corpus("movedCount"), &mut caller).await;
    pump(&mut app, "matching parent receives its rebind", &mut caller, |app| committed(app) == corpus("movedCount") && generation(app) == 1 && !app.tool_runs.has_pending_work()).await;
    assert_eq!(app.tool_runs.child_publication_parent().unwrap().id, parent.id);
    TOY_OPTIONAL_PARENT.set(false);
    abort_and_close(&mut app, &mut caller).await;
});

fn receipt_cases() -> serde_json::Value {
    serde_json::from_str(include_str!("child-receipt.json")).expect("neutral receipt cases")
}

law!(idle_optional_child_does_not_send_a_parent_receipt, caller, {
    TOY_RECEIPT_ENABLED.set(true);
    let mut app = toy_app(corpus("units"), &mut caller).await;
    let value = number(&receipt_cases()["value"]);
    TOY_OPTIONAL_PARENT.set(true);
    commit_count(&mut app, value, &mut caller).await;
    pump(&mut app, "idle child commit", &mut caller, |app| committed(app) == value && app.render_ref().tools.tool_operations.occupied == 0 && app.render_ref().tools.latest_wins_commands.occupied == 0).await;
    assert_eq!(TOY_RECEIPT_ATTEMPTS.get(), 0);
    assert_eq!(TOY_RECEIPT.get(), None);
    TOY_OPTIONAL_PARENT.set(false);
    close(&mut app, &mut caller);
    TOY_RECEIPT_ENABLED.set(false);
});

async fn running_json_parent(caller: &mut ToyFixtureCaller<'_, '_, '_>) -> ToyApp {
    TOY_STALL.set(true);
    let mut app = toy_app(corpus("units"), caller).await;
    start(&mut app, text(&fixture()["liveEdits"]["toolId"]), caller).await;
    pump(&mut app, "running parent publishes its original JSON", caller, |app| {
        app.tool_runs.state() == Some(ToolRunState::Running)
            && app.tool_runs.original_view_for(None, app.child_composition.child_content_generation)
                .and_then(|view| view.payload).is_some_and(|payload| payload.complete())
    }).await;
    app
}

law!(mounted_retained_work_preserves_captured_parent_and_source_epoch, caller, {
    TOY_JSON_PAYLOAD.set(true);
    let mut app = running_json_parent(&mut caller).await;
    let parent = app.tool_runs.child_publication_parent().expect("ordinary parent");
    TOY_PARENT_GUARD.set(true); TOY_SOURCE_PROBE.set(true); TOY_SOURCE_HOLD.set(true);
    commit_count(&mut app, corpus("movedCount"), &mut caller).await;
    pump(&mut app, "two retained source turns", &mut caller, |_| TOY_SOURCE_TURNS.get() >= 2).await;
    assert!(app.tool_runs.child_publication_parent_is_current(parent));
    let fixture: serde_json::Value = serde_json::from_str(include_str!("captured-json-session.json")).unwrap();
    assert_eq!(TOY_SOURCE_FIRST.get(), fixture["payload"].as_str().unwrap().as_bytes()[0]);
    assert_eq!(committed(&app), 0);
    TOY_SOURCE_HOLD.set(false);
    pump(&mut app, "same-source command publishes", &mut caller, |app| committed(app) == corpus("movedCount") && app.render_ref().tools.tool_operations.occupied == 0).await;
    assert!(TOY_SOURCE_TURNS.get() >= 2);
    assert!(TOY_SOURCE_CLOSED.get());
    TOY_SOURCE_PROBE.set(false); TOY_PARENT_GUARD.set(false); TOY_JSON_PAYLOAD.set(false); TOY_STALL.set(false);
    abort_and_close(&mut app, &mut caller).await;
});

law!(mounted_retained_work_refuses_a_replaced_parent_and_closes, caller, {
    TOY_JSON_PAYLOAD.set(true);
    let mut app = running_json_parent(&mut caller).await;
    let parent = app.tool_runs.child_publication_parent().expect("first parent");
    TOY_PARENT_GUARD.set(true); TOY_SOURCE_PROBE.set(true); TOY_SOURCE_HOLD.set(true);
    commit_count(&mut app, corpus("movedCount"), &mut caller).await;
    pump(&mut app, "retained command holds the original capture", &mut caller, |_| TOY_SOURCE_TURNS.get() >= 2).await;
    let slot = app.tool_runs.slot().expect("parent slot");
    app.tool_runs.apply_event(semio_framework_tool_run::ToolRunEvent::Abort { run: slot.run, generation: slot.generation, publishing: false }).expect("abort old parent");
    pump(&mut app, "old parent abort", &mut caller, |app| app.tool_runs.state() == Some(ToolRunState::Aborted) && !app.tool_runs.has_pending_work()).await;
    assert!(!app.tool_runs.child_publication_parent_is_current(parent));
    assert_ne!(app.render_ref().tools.tool_operations.occupied, 0, "the original child is still held");
    TOY_STALL.set(false);
    start(&mut app, text(&fixture()["liveEdits"]["toolId"]), &mut caller).await;
    pump(&mut app, "replacement parent", &mut caller, |app| app.tool_runs.state() == Some(ToolRunState::Complete) && !app.tool_runs.has_pending_work()).await;
    let replacement = app.tool_runs.child_publication_parent().expect("replacement parent");
    assert_ne!(replacement, parent);
    assert_ne!(app.render_ref().tools.tool_operations.occupied, 0, "the stale child remains held after replacement");
    TOY_SOURCE_HOLD.set(false);
    pump(&mut app, "stale retained command closes", &mut caller, |app| app.render_ref().tools.tool_operations.occupied == 0 && app.render_ref().tools.latest_wins_commands.occupied == 0).await;
    assert_eq!(committed(&app), 0, "stale capture cannot publish under the replacement");
    assert!(TOY_SOURCE_CLOSED.get());
    TOY_SOURCE_PROBE.set(false); TOY_PARENT_GUARD.set(false); TOY_JSON_PAYLOAD.set(false); TOY_STALL.set(false);
    abort_and_close(&mut app, &mut caller).await;
});

law!(mounted_retained_work_closes_a_held_capture_on_cancellation, caller, {
    TOY_JSON_PAYLOAD.set(true);
    let mut app = running_json_parent(&mut caller).await;
    let parent = app.tool_runs.child_publication_parent().expect("running parent");
    TOY_PARENT_GUARD.set(true); TOY_SOURCE_PROBE.set(true); TOY_SOURCE_HOLD.set(true);
    commit_count(&mut app, corpus("movedCount"), &mut caller).await;
    pump(&mut app, "retained capture reaches a legal held prefix", &mut caller, |_| TOY_SOURCE_TURNS.get() >= 2).await;
    assert!(app.tool_runs.child_publication_parent_is_current(parent));
    assert_eq!(committed(&app), 0);
    close(&mut app, &mut caller);
    assert!(TOY_SOURCE_CLOSED.get(), "held work must enter close before the captured context retires");
    TOY_SOURCE_PROBE.set(false); TOY_SOURCE_HOLD.set(false); TOY_PARENT_GUARD.set(false); TOY_JSON_PAYLOAD.set(false); TOY_STALL.set(false);
});

fn wake_expected(case: &str) -> bool {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("published-wake.json")).unwrap();
    fixture["cases"].as_array().unwrap().iter().find(|row| row["case"].as_str() == Some(case)).unwrap()["wakes"].as_bool().unwrap()
}

fn paid_json_turn<T>(grant: semio_framework_value::RetainedCloneGrant, run: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> T) -> T {
    let mut pump = semio_framework_job::OriginalRetirementPump::new();
    pump.turn(1 << 20, u64::MAX, || Some(0), grant).unwrap().with_effect(run).unwrap().unwrap().0
}

fn retire_json_owner<T: semio_framework_value::retirement::RetireOwned>(owner: T, grant: semio_framework_value::RetainedCloneGrant) {
    let mut source = Some(owner);
    let (cursor, _) = paid_json_turn(grant, |effect| semio_framework_value::admit_owned_retirement(&mut source, effect)).result.unwrap().unwrap();
    let mut cursor = Some(cursor);
    for _ in 0..100_000 {
        if cursor.is_none() { return; }
        let step = paid_json_turn(grant, |effect| semio_framework_value::close_factory_ticket(&mut cursor, grant.maximum_copy_bytes, effect));
        if let semio_framework_value::RetainedWorkPoll::Complete(turn) = step { turn.result.unwrap(); }
    }
    panic!("captured JSON owner did not retire");
}

law!(captured_json_session_uses_the_real_payload_and_retires_on_cancel, caller, {
    use semio_plugin_decl_app::tool_run_contract::{CapturedJsonSession, CapturedPayloadJsonSource, JsonPaidSessionStep, JsonReadLimits};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("captured-json-session.json")).unwrap();
    let oracle: serde_json::Value = serde_json::from_str(fixture["payload"].as_str().unwrap()).unwrap();
    assert_eq!(oracle, fixture["expected"]);
    TOY_JSON_PAYLOAD.set(true);
    let mut app = completed_run(&mut caller).await;
    let parent = app.tool_runs.child_publication_parent().expect("live parent");
    let index = app.tool_runs.entries.iter().position(|entry| entry.slot.run == parent.id.run).unwrap();
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
    for cancel in [false, true] {
        let capture = paid_json_turn(grant, |effect| app.tool_runs.entries[index].native.capture(parent, ToolRunState::Complete, effect)).unwrap().unwrap().0;
        let (source, receipt) = paid_json_turn(grant, |effect| {
            assert!(effect.performed(1).unwrap());
            CapturedPayloadJsonSource::admit(capture, parent, effect.grant())
        }).unwrap_or_else(|_| panic!("funded captured source"));
        assert!(receipt.fits(grant));
        let mut source = Some(Box::new(source));
        let allowed = std::cell::Cell::new(true);
        let mut callback = |_| allowed.get();
        let mut control = semio_framework_value::NativeDecodeControl::new_retained(&mut callback);
        let denied = paid_json_turn(grant, |effect| {
            let mut short = effect.nested_within(semio_framework_value::RetainedCloneGrant { maximum_items: 0, ..grant }, 1 << 20);
            CapturedJsonSession::admit(&mut source, JsonReadLimits { maximum_bytes: 1024, maximum_allocation_bytes: 1024, maximum_depth: 16, maximum_items: 128 }, &mut control, &mut short)
        });
        assert!(denied.result.unwrap().is_none());
        assert!(source.is_some());
        let turn = paid_json_turn(grant, |effect| CapturedJsonSession::admit(&mut source, JsonReadLimits { maximum_bytes: 1024, maximum_allocation_bytes: 1024, maximum_depth: 16, maximum_items: 128 }, &mut control, effect));
        let (mut driver, receipt) = turn.result.unwrap().unwrap();
        assert!(receipt.fits(grant));
        assert!(source.is_none());
        for _ in 0..2 {
            let demand = driver.next_demand().unwrap().unwrap();
            let work = demand.exact_work.expect("owner birth has an exact quote");
            let turn = paid_json_turn(grant, |effect| driver.advance(&mut control, effect));
            assert_eq!(turn.work, u128::from(work));
            assert!(matches!(turn.result.unwrap(), JsonPaidSessionStep::Progress(_)));
        }
        if cancel {
            allowed.set(false);
            let turn = paid_json_turn(grant, |effect| driver.advance(&mut control, effect));
            assert!(!matches!(turn.result, Ok(JsonPaidSessionStep::Ready)));
        } else {
            let mut ready = false;
            for _ in 0..10_000 {
                let quote = driver.next_demand().unwrap();
                let turn = paid_json_turn(grant, |effect| driver.advance(&mut control, effect));
                if let Some(work) = quote.and_then(|quote| quote.exact_work) { assert_eq!(turn.work, u128::from(work)); }
                match turn.result.unwrap() {
                    JsonPaidSessionStep::Ready => { ready = true; break; }
                    JsonPaidSessionStep::Progress(progress) => assert!(progress.fits(grant)),
                    JsonPaidSessionStep::Fault(_) => panic!("valid captured JSON failed"),
                    JsonPaidSessionStep::Yielded => panic!("funded captured JSON stalled"),
                }
            }
            assert!(ready);
            assert!(driver.handoff_demand().is_some());
            let turn = paid_json_turn(grant, |effect| driver.take_output(&mut control, effect));
            let (output, receipt) = turn.result.unwrap().unwrap();
            assert!(receipt.fits(grant));
            assert_eq!(output.as_u64(), oracle.as_u64());
            retire_json_owner(output, grant);
        }
        retire_json_owner(driver, grant);
    }
    TOY_JSON_PAYLOAD.set(false);
    abort_and_close(&mut app, &mut caller).await;
});

law!(published_child_wakes_only_its_live_run_once, caller, {
    let mut app = completed_run(&mut caller).await;
    let parent = app.tool_runs.child_publication_parent().expect("live parent");
    let index = app.tool_runs.entries.iter().position(|entry| entry.slot.run == parent.id.run).unwrap();
    let authority = (parent.id.app_instance_id, parent.id.run, parent.generation, parent.base_revision, 0);
    let fence = Some(semio_plugin_decl_app::ChildPublicationFence::Live(authority));
    let mut settled = false;
    app.tool_runs.entries[index].port.wait();
    assert!(app.tool_runs.wake_published_child(fence, (1,parent.base_revision), (1,parent.base_revision), &mut settled, caller.context).unwrap());
    assert!(settled);
    assert_eq!(!app.tool_runs.entries[index].port.is_waiting(), wake_expected("live"));
    app.tool_runs.entries[index].port.wait();
    assert!(app.tool_runs.wake_published_child(fence, (1,parent.base_revision), (1,parent.base_revision), &mut settled, caller.context).unwrap());
    assert_eq!(!app.tool_runs.entries[index].port.is_waiting(), wake_expected("replay"), "replay cannot wake a later wait");
    let mut advanced = false;
    let newer = [parent.base_revision[0].wrapping_add(1); 32];
    assert!(app.tool_runs.wake_published_child(fence, (1,parent.base_revision), (2,newer), &mut advanced, caller.context).unwrap());
    assert_eq!(!app.tool_runs.entries[index].port.is_waiting(), wake_expected("advanced"), "an advanced store is not this receipt");
    let absent = Some(semio_plugin_decl_app::ChildPublicationFence::Live((parent.id.app_instance_id, parent.id.run + 1, parent.generation, parent.base_revision, 0)));
    let mut missing = false;
    assert!(app.tool_runs.wake_published_child(absent, (1,parent.base_revision), (1,parent.base_revision), &mut missing, caller.context).unwrap());
    assert!(missing);
    assert_eq!(!app.tool_runs.entries[index].port.is_waiting(), wake_expected("gone"), "an absent parent cannot wake this run");
    let slot = app.tool_runs.slot().expect("parent slot");
    app.tool_runs.apply_event(semio_framework_tool_run::ToolRunEvent::Abort { run: slot.run, generation: slot.generation, publishing: false }).expect("parent abort");
    let mut gone = false;
    assert!(app.tool_runs.wake_published_child(fence, (1,parent.base_revision), (1,parent.base_revision), &mut gone, caller.context).unwrap());
    assert!(gone);
    assert_eq!(!app.tool_runs.entries[index].port.is_waiting(), wake_expected("aborted"), "an aborted parent is not woken");
    pump(&mut app, "abort", &mut caller, |app| app.tool_runs.state() == Some(ToolRunState::Aborted) && !app.tool_runs.has_pending_work()).await;
    close(&mut app, &mut caller);
});

law!(published_child_receipt_waits_for_owner_and_survives_parent_abort, caller, {
    TOY_RECEIPT_ENABLED.set(true);
    let mut app = completed_run(&mut caller).await;
    let parent = app.tool_runs.child_publication_parent().expect("live parent");
    let value = number(&receipt_cases()["value"]);
    TOY_PARENT_GUARD.set(true);
    TOY_RECEIPT_ACCEPT.set(false);
    commit_count(&mut app, value, &mut caller).await;
    pump(&mut app, "published receipt offered", &mut caller, |app| committed(app) == value && TOY_RECEIPT_ATTEMPTS.get() > 0).await;
    let before = TOY_RECEIPT_ATTEMPTS.get();
    for _ in 0..number(&receipt_cases()["declinedTurns"]) { host_turn(&mut app, &mut caller).await; }
    assert!(TOY_RECEIPT_ATTEMPTS.get() > before, "a declining owner is retried");
    assert_eq!(TOY_RECEIPT.get(), None);
    assert_ne!(app.render_ref().tools.tool_operations.occupied, 0, "receipt ownership remains retained while declined");
    let slot = app.tool_runs.slot().expect("parent slot");
    app.tool_runs.apply_event(semio_framework_tool_run::ToolRunEvent::Abort { run: slot.run, generation: slot.generation, publishing: false }).expect("parent abort");
    host_turn(&mut app, &mut caller).await;
    assert_eq!(committed(&app), value, "a Published child is not revoked");
    assert_eq!(TOY_RECEIPT.get(), None);
    TOY_RECEIPT_ACCEPT.set(true);
    pump(&mut app, "receipt accepted", &mut caller, |app| TOY_RECEIPT.get().is_some() && app.render_ref().tools.tool_operations.occupied == 0 && app.render_ref().tools.latest_wins_commands.occupied == 0).await;
    let receipt = TOY_RECEIPT.get().expect("acknowledged receipt");
    assert_eq!((receipt.parent.0, receipt.parent.1, receipt.parent.2, receipt.parent.3), (parent.id.app_instance_id, parent.id.run, parent.generation, parent.base_revision));
    assert_eq!(receipt.instance_id, artifact_app_laws::meta(text(&fixture()["actor"])).instance_id);
    assert_eq!(receipt.generation, app.stores.store.generation_now());
    assert_eq!(receipt.revision, app.stores.store.content_revision_now());
    let attempts = TOY_RECEIPT_ATTEMPTS.get();
    host_turn(&mut app, &mut caller).await;
    assert_eq!(TOY_RECEIPT_ATTEMPTS.get(), attempts, "accepted receipt is not delivered twice");
    TOY_PARENT_GUARD.set(false);
    close(&mut app, &mut caller);
    TOY_RECEIPT_ENABLED.set(false);
});

law!(guarded_retained_child_refuses_without_a_live_parent, caller, {
    let mut app = toy_app(corpus("units"), &mut caller).await;
    TOY_PARENT_GUARD.set(true);
    let command = ToyCommand(TestMutation::from(SetCount { value: corpus("movedCount") as i32 }));
    let meta = artifact_app_laws::meta(text(&fixture()["actor"]));
    let result = artifact_app_laws::dispatch_original_fixture_command(&mut app, &command, &meta, caller.policy, &mut caller.identity, caller.context).await;
    assert!(result.is_err(), "guarded child must not start without its parent");
    assert_eq!(committed(&app), 0);
    TOY_PARENT_GUARD.set(false);
    close(&mut app, &mut caller);
});

law!(guarded_retained_child_publishes_under_unchanged_live_parent, caller, {
    let mut app = completed_run(&mut caller).await;
    let parent = app.tool_runs.child_publication_parent().expect("live parent");
    TOY_PARENT_GUARD.set(true);
    commit_count(&mut app, corpus("movedCount"), &mut caller).await;
    pump(&mut app, "guarded child commit and parent rebind", &mut caller, |app| committed(app) == corpus("movedCount") && generation(app) == 1 && !app.tool_runs.has_pending_work()).await;
    assert!(!app.tool_runs.child_publication_parent_is_current(parent));
    assert_eq!(log(), vec![ToyLive::Rebind(corpus("movedCount") as i32)]);
    let index = app.tool_runs.entries.iter().position(|entry| entry.slot.run == parent.id.run).unwrap();
    app.tool_runs.entries[index].port.wait();
    let fence = Some(semio_plugin_decl_app::ChildPublicationFence::Live((parent.id.app_instance_id, parent.id.run, parent.generation, parent.base_revision, 0)));
    let frontier = (app.stores.store.generation_now(), app.stores.store.content_revision_now());
    let mut settled = false;
    assert!(app.tool_runs.wake_published_child(fence, frontier, frontier, &mut settled, caller.context).unwrap());
    assert_eq!(!app.tool_runs.entries[index].port.is_waiting(), wake_expected("rebound"), "the published frontier can wake the rebound run");
    TOY_PARENT_GUARD.set(false);
    let arguments = run_arguments(&app);
    tool_run_action(&mut app, "toolRunAbort", arguments, &mut caller).await;
    pump(&mut app, "abort after child publication", &mut caller, |app| app.tool_runs.state() == Some(ToolRunState::Aborted) && !app.tool_runs.has_pending_work()).await;
    assert_eq!(committed(&app), corpus("movedCount"), "an accepted child remains committed after parent abort");
    close(&mut app, &mut caller);
});

law!(guarded_retained_child_does_not_publish_after_parent_abort, caller, {
    let mut app = completed_run(&mut caller).await;
    let edits = app.edit_transactions().len();
    let parent = app.tool_runs.slot().expect("live parent");
    TOY_PARENT_GUARD.set(true);
    commit_count(&mut app, corpus("movedCount"), &mut caller).await;
    assert_eq!(committed(&app), 0, "fixture must stop before the child publishes");
    app.tool_runs.apply_event(semio_framework_tool_run::ToolRunEvent::Abort { run: parent.run, generation: parent.generation, publishing: false }).expect("parent abort");
    pump(&mut app, "the rejected child retires", &mut caller, |app| app.render_ref().tools.tool_operations.occupied == 0 && app.render_ref().tools.latest_wins_commands.occupied == 0).await;
    assert_eq!(committed(&app), 0, "an aborted parent cannot publish its child");
    assert_eq!(app.edit_transactions().len(), edits);
    TOY_PARENT_GUARD.set(false);
    close(&mut app, &mut caller);
});

law!(child_publication_parent_tracks_rebind_abort_and_replacement, caller, {
    let mut app = completed_run(&mut caller).await;
    let original = app.tool_runs.child_publication_parent().expect("live mutating parent");
    assert!(app.tool_runs.child_publication_parent_is_current(original));
    commit_count(&mut app, corpus("movedCount"), &mut caller).await;
    pump(&mut app, "the parent rebind", &mut caller, |app| generation(app) == 1 && !app.tool_runs.has_pending_work()).await;
    assert!(!app.tool_runs.child_publication_parent_is_current(original));
    let rebound = app.tool_runs.child_publication_parent().expect("rebound parent");
    assert!(app.tool_runs.child_publication_parent_is_current(rebound));
    let arguments = run_arguments(&app);
    tool_run_action(&mut app, "toolRunAbort", arguments, &mut caller).await;
    pump(&mut app, "the parent abort", &mut caller, |app| app.tool_runs.state() == Some(ToolRunState::Aborted) && !app.tool_runs.has_pending_work()).await;
    assert!(!app.tool_runs.child_publication_parent_is_current(rebound));
    assert!(app.tool_runs.child_publication_parent().is_none());
    start(&mut app, text(&fixture()["liveEdits"]["toolId"]), &mut caller).await;
    pump(&mut app, "the replacement", &mut caller, |app| app.tool_runs.state() == Some(ToolRunState::Complete) && !app.tool_runs.has_pending_work()).await;
    let replacement = app.tool_runs.child_publication_parent().expect("replacement parent");
    assert_ne!(replacement.id, rebound.id);
    assert!(!app.tool_runs.child_publication_parent_is_current(rebound));
    assert!(app.tool_runs.child_publication_parent_is_current(replacement));
    abort_and_close(&mut app, &mut caller).await;
});

law!(parent_identity_alone_does_not_detect_an_admitted_unsettled_gesture, caller, {
    let mut app = completed_run(&mut caller).await;
    let parent = app.tool_runs.child_publication_parent().expect("live parent");
    let operation = 901;
    let base = app.stores.store.content_revision_now();
    let slot = admit_gesture(&mut app, operation, &base, &in_window()).expect("funded original gesture admission");
    assert!(app.render_ref().tool_machines.gesture_operations.iter().flatten().any(|entry| entry.operation == operation && !entry.settled));
    assert!(app.tool_runs.child_publication_parent_is_current(parent), "parent identity does not record admitted gestures");
    assert_eq!(committed(&app), 0);
    let value = corpus("movedCount");
    let result = slot.drive::<NudgeTool>(None, "nudge", GesturePhase::Stream, Some(SetCount { value: value as i32 }.into()), "seed").expect("streamed held edit");
    assert_eq!(result, None);
    assert!(app.tool_runs.child_publication_parent_is_current(parent), "unsettled held mutation has no parent generation change");
    assert_eq!(committed(&app), 0);
    assert!(app.render_ctx().settle_gesture_slot(operation, true));
    retire_gesture_capture(slot);
    end_gesture(&mut app);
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
            semio_plugin_testing_laws::with_authoring_identity!(|identity| app.stores.store.dispatch(apply, &mut identity).await).expect("a committed move the driver has not seen");
        }
        let arguments = run_arguments(&app);
        tool_run_action(&mut app, "toolRunFinalize", arguments, &mut caller).await;
        pump(&mut app, "finalize", &mut caller, |app| app.tool_runs.state() == Some(ToolRunState::Finalized) && !app.tool_runs.has_pending_work()).await;
        assert_eq!(committed(&app), corpus("countAfterAccept"), "dispatched={dispatched}: the accepted units follow the moved document");
        assert_eq!(app.edit_transactions().len() - edits, corpus("editsAddedByMoveAndAccept") as usize, "dispatched={dispatched}: the move and ONE accept");
        semio_plugin_testing_laws::with_authoring_identity!(|identity| app.stores.store.dispatch(ArtifactCommand::Undo, &mut identity).await).expect("undo the accept");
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
    pump(&mut app, "enough units", caller, |app| computed_ops(app) >= wanted).await;
    let arguments = run_arguments(&app);
    tool_run_action(&mut app, "toolRunPause", arguments, caller).await;
    pump(&mut app, "the pause", caller, |app| app.tool_runs.state() == Some(ToolRunState::Paused) && !app.tool_runs.has_pending_work()).await;
    let units = computed_ops(&app) / ops_per_unit;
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
        log().last() == Some(&ToyLive::Hold(vec![dragged as i32])) && app.tool_runs.entries.iter().all(|entry| entry.overlay.count as u64 == dragged + units) && !app.tool_runs.has_pending_work()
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
    for _ in 0..corpus("measuredFrames") {
        frames.push(next_frame(&mut app, &mut caller).await);
    }
    let (mut streamed, mut committed_moves) = (Vec::new(), Vec::new());
    for round in 0..corpus("measuredRounds") {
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
