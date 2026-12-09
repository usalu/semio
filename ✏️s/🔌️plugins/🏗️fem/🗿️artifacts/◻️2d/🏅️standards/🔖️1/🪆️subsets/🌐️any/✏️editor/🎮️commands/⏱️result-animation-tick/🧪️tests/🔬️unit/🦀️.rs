use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::result_animation_tick::*;
use semio_s_fem_app_surface::FemResultsAnimation;
use semio_s_fem_app_surface::ANIMATION_TICK_SECONDS;
use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::set_result_animation::rearm_effect;
use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::set_result_animation::resting_step;
use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::set_result_animation::FemPlaybackStep;
use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::set_result_animation::FemPlaybackTransport;
use semio_s_artifact_fem_2d_results_state::transient::addressed_to;
use semio_s_artifact_fem_2d_results_state::transient::FemPlaybackClock;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::ViewModel;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::set_result_animation::SetResultAnimation;
use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::set_result_animation::TICK_ACTION;
use semio_s_artifact_fem_2d_editor_results_window::editor::fem2d::modes::edit::windows::results;
use crate::context::close;
use crate::context::dispatch;
use crate::context::fem2d_mounted_app;
use crate::context::Fem2dApp;
use semio_s_artifact_fem_2d_editor::editor::fem2d::Fem2dCommand;
use semio_plugin::Effect;
use semio_plugin::InvocationResult;
use semio_plugin::ViewWindowInstance;

const WINDOW: &str = "results-left";

fn blank() -> SetResultAnimation {
    SetResultAnimation { phase: None, playing: None, speed: None, loop_mode: None, waveform: None, field: None, value: None, window_id: None }
}

/// 🏷️ A transport gesture as the results panel tags it — naming its window, so the retained route
/// captures the window's running clock alongside its config.
fn tagged() -> SetResultAnimation {
    SetResultAnimation { window_id: Some(WINDOW.into()), ..blank() }
}

fn results_view() -> ViewModel {
    ViewModel { window_id: Some(WINDOW.into()), window_instances: vec![ViewWindowInstance { id: WINDOW.into(), window_kind_id: results::WINDOW_KIND_ID.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }
}

/// 🎚️ The transport the addressed results window ended up with, read back off its own config partition.
async fn published(app: &mut Fem2dApp) -> FemResultsAnimation {
    semio_plugin::artifact_app_laws::capture_fixture_window_config::<results::config::Fem2dResultsWindowConfigOwner, _, _>(app, &results_view()).await.expect("capture results window config").unwrap_or_default().animation
}

/// 🫧️ The running clock of the addressed results window, read back off its own transient partition.
fn clock(app: &mut Fem2dApp) -> Option<FemPlaybackClock> {
    let snapshot = app.window_transient_snapshot(&results_view()).expect("capture results window transient");
    results::transient::captured_clock::<results::transient::Fem2dResultsWindowTransientOwner>(snapshot.as_ref(), WINDOW)
}

/// 🔁️ Drives the publication the dispatch opened all the way into the stores, the way the plugin
/// host's own continuation does — a read before the settle would see the PREVIOUS frame.
async fn settle(app: &mut Fem2dApp) -> Vec<Effect> {
    semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, 1, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("settle the typed operation").effects
}

/// 🔁️ How many playback re-arms one gesture asked the host for. Counted off BOTH the dispatch's own
/// answer and the settled receipt, because either surface may be the one that carries them.
fn rearms(dispatched: &InvocationResult, settled: &[Effect]) -> usize {
    let count = |effects: &[Effect]| effects.iter().filter(|effect| matches!(effect, Effect::DispatchAction { action, .. } if action == TICK_ACTION)).count();
    count(&dispatched.requested_effects).max(count(settled))
}

/// ⏯️ Dispatches one playback gesture at the results window; answers its re-arm count.
async fn play(app: &mut Fem2dApp, command: SetResultAnimation) -> usize {
    let result = dispatch(app, Fem2dCommand::SetResultAnimation(command)).await;
    let settled = settle(app).await;
    rearms(&result, &settled)
}

/// ⏱️ One clock tick at the results window; answers its re-arm count.
async fn tick(app: &mut Fem2dApp) -> usize {
    let result = dispatch(app, Fem2dCommand::ResultAnimationTick(ResultAnimationTick { window_id: WINDOW.into() })).await;
    let settled = settle(app).await;
    rearms(&result, &settled)
}

/// ⏱️ LAW: a tick on a running window advances the CLOCK by exactly one frame and re-arms itself —
/// the frame lands in the window's transient, and neither the document nor the window config moves.
#[semio_framework_async_macros::async_test]
async fn result_animation_tick_advances_the_clock_and_rearms_while_playing() {
    let mut app = fem2d_mounted_app();
    play(&mut app, SetResultAnimation { phase: Some(0.0), playing: Some(true), speed: Some(1.0), ..blank() }).await;
    let before = app.snapshot().expect("snapshot");
    let config_generation = app.window_config_generation(&results_view()).await.expect("config generation");
    assert_eq!(clock(&mut app), None, "the clock only exists once a frame landed");
    assert_eq!(tick(&mut app).await, 1, "a playing tick owes the next frame");
    assert_eq!(app.snapshot().expect("snapshot"), before, "the playback clock never touches the document");
    drop(before);
    let running = clock(&mut app).expect("a frame landed in the transient");
    assert!((running.phase - ANIMATION_TICK_SECONDS).abs() < 1e-9, "{running:?}");
    let state = published(&mut app).await;
    assert_eq!(state.phase, 0.0, "a frame never amends the window config");
    assert!(state.playing);
    assert_eq!(app.window_config_generation(&results_view()).await.expect("config generation"), config_generation);
    close(&mut app);
}

/// 🛑️ LAW: a tick that finds the window stopped PARKS a running clock — its phase becomes the
/// resting phase of the transport, the transient is cleared — and re-arms nothing; a tick with no
/// clock to park writes nothing at all. That is the ONE thing that keeps a paused window (or a
/// second chain that raced the first) from spinning the guest.
#[semio_framework_async_macros::async_test]
async fn result_animation_tick_parks_the_clock_when_stopped() {
    let mut app = fem2d_mounted_app();
    assert_eq!(tick(&mut app).await, 0);
    assert_eq!(published(&mut app).await, FemResultsAnimation::default());
    assert_eq!(clock(&mut app), None);
    play(&mut app, SetResultAnimation { phase: Some(0.0), playing: Some(true), speed: Some(1.0), ..blank() }).await;
    assert_eq!(tick(&mut app).await, 1);
    assert_eq!(tick(&mut app).await, 1);
    assert_eq!(play(&mut app, SetResultAnimation { playing: Some(false), ..blank() }).await, 0, "the keyboard pause carries no window tag, so the clock is still running");
    assert!(clock(&mut app).is_some());
    assert_eq!(tick(&mut app).await, 0, "the tick arriving after the pause parks the clock and dies out");
    assert_eq!(clock(&mut app), None);
    let state = published(&mut app).await;
    assert!(!state.playing);
    assert!((state.phase - 2.0 * ANIMATION_TICK_SECONDS).abs() < 1e-9, "the transport rests where the animation was: {state:?}");
    assert_eq!(tick(&mut app).await, 0, "nothing left to park");
    close(&mut app);
}

/// 🔚️ LAW: a `Once` run parks at the end and stops ITSELF — the last tick stops the transport at
/// phase 1, clears the clock and owes no next frame.
#[semio_framework_async_macros::async_test]
async fn result_animation_tick_stops_itself_at_the_end_of_a_once_run() {
    let mut app = fem2d_mounted_app();
    play(&mut app, SetResultAnimation { phase: Some(0.99), playing: Some(true), speed: Some(4.0), loop_mode: Some("once".into()), ..blank() }).await;
    assert_eq!(tick(&mut app).await, 0, "the final frame of a once run must not re-arm");
    let state = published(&mut app).await;
    assert_eq!(state.phase, 1.0);
    assert!(!state.playing);
    assert_eq!(clock(&mut app), None);
    close(&mut app);
}

/// ⏸️ LAW: a transport gesture the panel tagged with its window rests exactly where the running
/// clock is — a pause keeps the frame on screen, a play resumes from it — and clears the clock so
/// the chain restarts from the published transport instead of a stale frame.
#[semio_framework_async_macros::async_test]
async fn tagged_transport_gestures_rest_where_the_clock_runs() {
    let mut app = fem2d_mounted_app();
    assert_eq!(play(&mut app, SetResultAnimation { phase: Some(0.0), playing: Some(true), speed: Some(1.0), ..tagged() }).await, 1);
    for _ in 0..3 {
        assert_eq!(tick(&mut app).await, 1);
    }
    assert_eq!(play(&mut app, SetResultAnimation { playing: Some(false), ..tagged() }).await, 0);
    assert_eq!(clock(&mut app), None, "the pause cleared the clock itself");
    let paused = published(&mut app).await;
    assert!(!paused.playing);
    assert!((paused.phase - 3.0 * ANIMATION_TICK_SECONDS).abs() < 1e-9, "{paused:?}");
    assert_eq!(tick(&mut app).await, 0, "no clock left for the straggling tick to park");
    assert_eq!(play(&mut app, SetResultAnimation { playing: Some(true), ..tagged() }).await, 1, "resuming arms one chain");
    assert_eq!(tick(&mut app).await, 1);
    let resumed = clock(&mut app).expect("the chain runs again");
    assert!((resumed.phase - 4.0 * ANIMATION_TICK_SECONDS).abs() < 1e-9, "the run resumes from the parked phase: {resumed:?}");
    assert_eq!(play(&mut app, SetResultAnimation { field: Some("speed".into()), value: Some("2".into()), ..tagged() }).await, 0, "retuning mid-playback arms nothing");
    assert_eq!(clock(&mut app), None, "the retune cleared the clock so the next frame starts from the published phase");
    let retuned = published(&mut app).await;
    assert!(retuned.playing);
    assert!((retuned.phase - 4.0 * ANIMATION_TICK_SECONDS).abs() < 1e-9, "the retune published the frame the user saw: {retuned:?}");
    assert_eq!(tick(&mut app).await, 1);
    let next = clock(&mut app).expect("the chain runs on");
    assert!((next.phase - 6.0 * ANIMATION_TICK_SECONDS).abs() < 1e-9, "one frame at the new speed from the published phase: {next:?}");
    close(&mut app);
}

/// 🎚️ One wire dispatch of `setResultAnimation` at the results window, `args` as the host sends them (a dragged slider
/// adds its press's `gesture` and `commit`, a host cancel its `abort` reason); a cancel is settled by the runtime itself.
async fn transport_wire(app: &mut Fem2dApp, args: serde_json::Value) {
    use semio_plugin::PluginApp as _;
    let aborting = args.get("abort").is_some();
    let mut meta = semio_plugin::artifact_app_laws::meta("local");
    use semio_plugin::artifact_app_laws::{OriginalWorkFixture, receive_view_fixture};
    meta.view_state = Some(receive_view_fixture(results_view(), OriginalWorkFixture::stock()));
    let args = semio_plugin::DslValue::from(&args);
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "setResultAnimation", Some(args.clone()), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::artifact_app_laws::fixture_mounted_policy().close).await.unwrap_or_else(|fault| panic!("setResultAnimation: {fault:?}"));
    if !aborting {
        settle(app).await;
    }
}

/// 🧾️ The history rows that carry an applied edit.
async fn history_rows(app: &mut Fem2dApp) -> usize {
    use semio_plugin::PluginApp as _;
    app.history_snapshot().await.expect("history").upserts.iter().filter(|row| row.applied && !row.op_lines.is_empty()).count()
}

/// 🪢️ LAW (design §20.1, no amend on any lane): a transport press is ONE plain window-config edit; a dragged phase slider
/// (a `gesture` press over the wire) publishes nothing per tick and ONE edit on its release; a cancelled press publishes
/// nothing; no playback edit is ever a history row; and the batch route refuses a tick it has no transient for.
#[semio_framework_async_macros::async_test]
async fn playback_presses_are_one_config_edit_and_never_a_history_row() {
    let doc = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotRetiring::new(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::default_fem2d_snapshot().expect("bundled demo loads"));
    let history = semio_plugin::HistoryView::empty();
    let view = ArtifactView::new(&*doc, &history);
    let config = NoConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    assert!(handle_window(&ResultAnimationTick { window_id: WINDOW.into() }, &view, &cfg, &results_view()).is_err(), "the batch route has no transient to land a frame in");
    let mut app = fem2d_mounted_app();
    let rows = history_rows(&mut app).await;
    play(&mut app, SetResultAnimation { playing: Some(true), ..tagged() }).await;
    let opened = app.window_config_generation(&results_view()).await.expect("config generation").expect("the press opened the window's config partition");
    play(&mut app, SetResultAnimation { playing: Some(false), ..tagged() }).await;
    let pressed = opened + 1;
    assert_eq!(app.window_config_generation(&results_view()).await.expect("config generation"), Some(pressed), "every transport press is ONE edit of its own");
    for value in ["0.25", "0.4"] {
        transport_wire(&mut app, serde_json::json!({ "field": "phase", "value": value, "windowId": WINDOW, "gesture": "fem2d-play-results.phase:1", "commit": false })).await;
    }
    assert_eq!(app.window_config_generation(&results_view()).await.expect("config generation"), Some(pressed), "slider ticks publish no edit");
    transport_wire(&mut app, serde_json::json!({ "field": "phase", "value": "0.5", "windowId": WINDOW, "gesture": "fem2d-play-results.phase:1", "commit": true })).await;
    assert_eq!(app.window_config_generation(&results_view()).await.expect("config generation"), Some(pressed + 1), "the release publishes ONE edit");
    assert_eq!(published(&mut app).await.phase, 0.5);
    transport_wire(&mut app, serde_json::json!({ "field": "phase", "value": "0.75", "windowId": WINDOW, "gesture": "fem2d-play-results.phase:2", "commit": false })).await;
    transport_wire(&mut app, serde_json::json!({ "windowId": WINDOW, "gesture": "fem2d-play-results.phase:2", "abort": "blur" })).await;
    assert_eq!(app.window_config_generation(&results_view()).await.expect("config generation"), Some(pressed + 1), "a cancelled press publishes nothing");
    assert_eq!(published(&mut app).await.phase, 0.5, "the cancelled seek left zero trace");
    assert_eq!(history_rows(&mut app).await, rows, "playback edits are never history rows");
    close(&mut app);
}

/// 🧾️ LAW: a playback run never touches the window-config store — its 64-item applied ledger and
/// its 1 024-slot displaced-owner queue are not in the frame's path at all. The frames land in the
/// transient partition, and the config generation after a run past the ledger capacity is the one
/// the play gesture left.
#[semio_framework_async_macros::async_test]
async fn result_animation_frames_never_touch_the_window_config_ledger() {
    let mut app = fem2d_mounted_app();
    play(&mut app, SetResultAnimation { phase: Some(0.0), playing: Some(true), speed: Some(0.25), loop_mode: Some("loop".into()), ..blank() }).await;
    let config_generation = app.window_config_generation(&results_view()).await.expect("config generation");
    let frames = semio_os_kernel::os_vcs::ARTIFACT_HISTORY_LEDGER_CAPACITY + 16;
    for frame in 0..frames {
        assert_eq!(tick(&mut app).await, 1, "frame {frame}: the clock keeps re-arming well past the ledger capacity");
    }
    assert_eq!(app.window_config_generation(&results_view()).await.expect("config generation"), config_generation, "no frame amended the window config");
    assert!(!semio_plugin::PluginApp::maintenance_under_pressure(&*app), "no frame displaced a config-lane owner");
    let running = clock(&mut app).expect("the clock runs");
    let expected = (frames as f64 * ANIMATION_TICK_SECONDS * 0.25).rem_euclid(1.0);
    assert!((running.phase - expected).abs() < 1e-6, "every one of the {frames} frames landed: phase {} vs {expected}", running.phase);
    close(&mut app);
}

/// 🚀️ Opens one command at the results window WITHOUT settling it — the host's interleaving, where a
/// press lands while the previous frame's retained operation is still in flight.
async fn open(app: &mut Fem2dApp, command: Fem2dCommand) {
    let mut meta = semio_plugin::artifact_app_laws::meta("local");
    meta.view_state = Some(semio_plugin::artifact_app_laws::receive_view_fixture(results_view(), semio_plugin::artifact_app_laws::OriginalWorkFixture::stock()));
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("open the command");
}

/// ⏸️ LAW (W2): a Pause that lands while a frame's tick is still in flight retires every shared alias — nothing
/// panics, the transport rests paused, Step +/- still moves the resting phase, and the runtime closes cleanly.
#[semio_framework_async_macros::async_test]
async fn pause_over_an_inflight_tick_retires_every_alias_and_steps_still_work() {
    let mut app = fem2d_mounted_app();
    play(&mut app, SetResultAnimation { phase: Some(0.0), playing: Some(true), speed: Some(1.0), ..tagged() }).await;
    assert_eq!(tick(&mut app).await, 1);
    open(&mut app, Fem2dCommand::ResultAnimationTick(ResultAnimationTick { window_id: WINDOW.into() })).await;
    open(&mut app, Fem2dCommand::SetResultAnimation(SetResultAnimation { playing: Some(false), ..tagged() })).await;
    settle(&mut app).await;
    settle(&mut app).await;
    assert!(!published(&mut app).await.playing, "the press paused the transport");
    assert_eq!(tick(&mut app).await, 0, "a straggling tick parks nothing and re-arms nothing");
    let rested = published(&mut app).await.phase;
    play(&mut app, SetResultAnimation { field: Some("phaseStep".into()), value: Some("0.1".into()), ..tagged() }).await;
    assert!((published(&mut app).await.phase - (rested + 0.1).rem_euclid(1.0)).abs() < 1e-9, "Step + moves the resting phase");
    play(&mut app, SetResultAnimation { field: Some("phaseStep".into()), value: Some("-0.1".into()), ..tagged() }).await;
    assert!((published(&mut app).await.phase - rested).abs() < 1e-9, "Step - returns to it");
    close(&mut app);
}

/// 🔌️ LAW (W2, wire route): the panel's own wire gestures — Play, ticks, a tick in flight, Pause, Step +, Step - — all as the host
/// sends them (`field`/`value`/`windowId` args), leave no shared alias unretired and close the runtime cleanly.
#[semio_framework_async_macros::async_test]
async fn panel_wire_play_pause_and_step_leave_no_alias_behind() {
    let mut app = fem2d_mounted_app();
    transport_wire(&mut app, serde_json::json!({ "field": "playing", "value": "true", "windowId": WINDOW })).await;
    assert!(published(&mut app).await.playing, "Play pressed the transport");
    for _ in 0..8 {
        assert_eq!(tick(&mut app).await, 1);
    }
    open(&mut app, Fem2dCommand::ResultAnimationTick(ResultAnimationTick { window_id: WINDOW.into() })).await;
    transport_wire(&mut app, serde_json::json!({ "field": "playing", "value": "false", "windowId": WINDOW })).await;
    settle(&mut app).await;
    let paused = published(&mut app).await;
    assert!(!paused.playing, "Pause rested the transport");
    transport_wire(&mut app, serde_json::json!({ "field": "phaseStep", "value": "0.05", "windowId": WINDOW })).await;
    assert!((published(&mut app).await.phase - (paused.phase + 0.05).rem_euclid(1.0)).abs() < 1e-9, "Step + moved the resting phase");
    transport_wire(&mut app, serde_json::json!({ "field": "phaseStep", "value": "-0.05", "windowId": WINDOW })).await;
    assert!((published(&mut app).await.phase - paused.phase).abs() < 1e-9, "Step - moved it back");
    close(&mut app);
}

/// ⌨️ LAW (R7): the bare `space` chord, which names neither a field nor a window tag, toggles play and pause over the wire, a tick chain follows it, and the next chord pauses again.
#[semio_framework_async_macros::async_test]
async fn the_space_chord_toggles_playback_and_a_second_press_pauses() {
    let mut app = fem2d_mounted_app();
    transport_wire(&mut app, serde_json::json!({})).await;
    assert!(published(&mut app).await.playing, "the first chord plays");
    assert_eq!(tick(&mut app).await, 1, "a playing tick owes the next frame");
    assert_eq!(tick(&mut app).await, 1);
    transport_wire(&mut app, serde_json::json!({})).await;
    assert!(!published(&mut app).await.playing, "the second chord pauses");
    assert_eq!(tick(&mut app).await, 0, "the straggling tick parks the clock");
    close(&mut app);
}

/// ⏳️ Laws that drive hundreds of frames through the mounted harness — under the `long` profile.
mod long {
    use super::*;

    /// 🧾️ LAW: the cost of a frame does not grow with the frames already played. The clock used to
    /// live in the window config: every frame amended ONE coalesced edit, but that edit accumulated
    /// every frame's operation and the store re-digested the whole edit on each amend, so the tick
    /// went from 0.2 ms to 240 ms inside 300 frames (and the browser's tick period tripled inside a
    /// minute). On the transient partition a frame is one root swap. 1 200 frames under the
    /// reactor's real maintenance budget — one fair step per frame — with the last fifth of the run
    /// costing no more host turns than its first fifth (a deterministic count, not wall time), no maintenance pressure ever reported, and the
    /// window config untouched.
    #[semio_framework_async_macros::async_test]
    async fn result_animation_frame_cost_stays_flat_across_a_long_run() {
        let mut app = fem2d_mounted_app();
        play(&mut app, SetResultAnimation { phase: Some(0.0), playing: Some(true), speed: Some(0.25), loop_mode: Some("loop".into()), ..blank() }).await;
        let config_generation = app.window_config_generation(&results_view()).await.expect("config generation");
        let frames = 1_200usize;
        let fifth = frames / 5;
        let mut first = 0usize;
        let mut last = 0usize;
        for frame in 0..frames {
            let (rearms, turns) = tick_turns(&mut app).await;
            assert_eq!(rearms, 1, "frame {frame}: the clock keeps re-arming");
            if frame < fifth {
                first += turns;
            } else if frame >= frames - fifth {
                last += turns;
            }
            semio_plugin::PluginApp::maintenance_step(&mut app.0, app.1.cx(), semio_plugin::artifact_app_laws::fixture_mounted_policy().maintenance).expect("one fair maintenance step per frame");
            assert!(!semio_plugin::PluginApp::maintenance_under_pressure(&*app), "frame {frame}: a frame never displaces a store owner");
        }
        assert_eq!(app.window_config_generation(&results_view()).await.expect("config generation"), config_generation, "no frame amended the window config");
        assert!(last <= first, "the last {fifth} frames took {last} host turns against {first} for the first {fifth}: the frame cost grows with the run");
        let running = clock(&mut app).expect("the clock runs");
        let expected = (frames as f64 * ANIMATION_TICK_SECONDS * 0.25).rem_euclid(1.0);
        assert!((running.phase - expected).abs() < 1e-6, "every one of the {frames} frames landed: phase {} vs {expected}", running.phase);
        close(&mut app);
    }

    /// ⏱️ One clock tick that also answers the number of host turns its settlement took.
    async fn tick_turns(app: &mut Fem2dApp) -> (usize, usize) {
        let result = dispatch(app, Fem2dCommand::ResultAnimationTick(ResultAnimationTick { window_id: WINDOW.into() })).await;
        let (settled, turns) = semio_plugin::artifact_app_laws::settle_registered_typed_operation_within(&mut app.0, 1, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::artifact_app_laws::OriginalFixtureCaller::maximum_turns()).await.expect("settle the typed operation");
        (rearms(&result, &settled.effects), turns)
    }

    /// ♾️ LAW: playback runs forever. Ten thousand frames cost the fixture's one issued stock nothing net: once the first
    /// frames warmed the retained frame buffers, the remaining copy, capacity, release and item stock after the last frame
    /// is within a fixed allowance of what it was a thousand frames in, and no frame ever takes more turns than the warm one did.
    #[semio_framework_async_macros::async_test]
    async fn playback_runs_forever_on_flat_stock_and_bounded_turns() {
        const FRAMES: usize = 10_000;
        const WARM: usize = 1_000;
        const ALLOWANCE: usize = 64 * 1024;
        let mut app = fem2d_mounted_app();
        play(&mut app, SetResultAnimation { phase: Some(0.0), playing: Some(true), speed: Some(0.25), loop_mode: Some("loop".into()), ..blank() }).await;
        let mut warm = None;
        let mut turns_cap = 0usize;
        let mut worst = 0usize;
        for frame in 0..FRAMES {
            let (rearm, turns) = tick_turns(&mut app).await;
            assert_eq!(rearm, 1, "frame {frame}: the clock keeps re-arming");
            if frame < WARM {
                turns_cap = turns_cap.max(turns);
            }
            worst = worst.max(turns);
            if frame + 1 == WARM {
                warm = Some(app.1.cx().retained_grant());
            }
        }
        let warm = warm.expect("the warm mark was crossed");
        let end = app.1.cx().retained_grant();
        eprintln!("[stock] warm {warm:?} end {end:?} turns cap {turns_cap} worst {worst}");
        assert!(worst <= turns_cap, "a frame took {worst} turns against {turns_cap} while warming: turns per frame are not bounded");
        assert!(warm.maximum_copy_bytes - end.maximum_copy_bytes <= ALLOWANCE, "copy stock drained: {warm:?} -> {end:?}");
        assert!(warm.maximum_capacity_bytes - end.maximum_capacity_bytes <= ALLOWANCE, "capacity stock drained: {warm:?} -> {end:?}");
        assert!(warm.maximum_release_bytes - end.maximum_release_bytes <= ALLOWANCE, "release stock drained: {warm:?} -> {end:?}");
        assert!(warm.maximum_items - end.maximum_items <= ALLOWANCE, "item stock drained: {warm:?} -> {end:?}");
        close(&mut app);
    }
}
