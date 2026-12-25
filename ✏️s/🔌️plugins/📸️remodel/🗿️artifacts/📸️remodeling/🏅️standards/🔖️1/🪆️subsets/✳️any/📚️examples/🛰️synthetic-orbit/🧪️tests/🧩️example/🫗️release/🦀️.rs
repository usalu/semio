// 🫗️ Dismiss and a new run while the preview of a finished run is still being released.

//#region 🫗️Release
use crate::editor::remodeling::unit_tests::context::{host_turn, run_presence};

/// 🔎️ The keys of the attempt rows in a projected Run body.
fn attempt_rows(node: &serde_json::Value, rows: &mut Vec<String>) {
    if let Some(key) = node["key"].as_str().filter(|key| key.contains(".trace.")) {
        rows.push(key.to_string());
    }
    match node {
        serde_json::Value::Object(object) => object.values().for_each(|child| attempt_rows(child, rows)),
        serde_json::Value::Array(children) => children.iter().for_each(|child| attempt_rows(child, rows)),
        _ => {}
    }
}

/// 🗒️ The attempt rows the Run panel lists now.
async fn listed_attempts(app: &mut RemodelingApp) -> Vec<String> {
    let mut rows = Vec::new();
    attempt_rows(&render_json(app, semio_plugin::FRAMEWORK_TOOL_RUN_BODY_KEY).await, &mut rows);
    rows.sort();
    rows
}

/// 🫗️ Whether a preview is still on its way out.
fn releasing(app: &RemodelingApp) -> bool {
    app.0.tool_runs.released_traces.iter().any(Option::is_some)
}

/// ⚖️ LAW: after finalize the preview is released in the background and the panel keeps its attempts; Dismiss pressed while
/// that is still going on is answered within a few turns and removes the run; a new run starts without waiting for the
/// release, and an aborted one is dismissed as before; in the end nothing is left to release.
#[semio_framework_async_macros::async_test]
async fn a_dismiss_during_release_answers_at_once_and_a_new_run_starts() {
    let mut app = imported_app().await;
    start_reconstruction(&mut app).await;
    let complete = pump_run(&mut app, "the run rests", |run| matches!(run.state.wire_name(), "complete" | "faulted")).await;
    assert_eq!(complete.state.wire_name(), "complete", "{complete:?}");
    settle(&mut app, "the completed run").await;
    let records = app.0.tool_runs.trace().expect("trace").len();
    let attempts = listed_attempts(&mut app).await;
    assert!(records > 0 && !attempts.is_empty(), "the finished run lists attempts");
    let arguments = run_arguments(&mut app).await;
    run_action(&mut app, semio_framework_tool_run::TOOL_RUN_FINALIZE_ACTION_ID, arguments).await;
    pump_run(&mut app, "finalize settles", |run| run.state.wire_name() == "finalized").await;
    let mut waited = 0_usize;
    while !releasing(&app) {
        assert!(waited < 10_000, "the release of {records} records never began, or ended before it could be seen");
        waited += 1;
        host_turn(&mut app).await;
    }
    assert_eq!(listed_attempts(&mut app).await, attempts, "the panel keeps its attempts");
    assert!(app.0.tool_runs.steps().is_some(), "and its messages");
    assert!(releasing(&app), "Dismiss must meet a release that is still going on");

    let arguments = run_arguments(&mut app).await;
    semio_plugin::artifact_app_laws::take_action_turn_gates();
    run_action(&mut app, semio_framework_tool_run::TOOL_RUN_DISMISS_ACTION_ID, arguments).await;
    let answered = semio_plugin::artifact_app_laws::take_action_turn_gates().len() + 1;
    let mut gone = 0_usize;
    while run_presence(&app).is_some() {
        assert!(gone < 64, "the dismissed run is still there after {gone} turns");
        gone += 1;
        host_turn(&mut app).await;
    }
    eprintln!("[release] Dismiss answered in {answered} turns, run gone after {gone} more; still releasing {}", releasing(&app));
    assert!(answered <= 8, "Dismiss took {answered} turns");
    assert!(listed_attempts(&mut app).await.is_empty(), "and its panel is gone");

    start_reconstruction(&mut app).await;
    let mut starting = 0_usize;
    while run_presence(&app).is_none_or(|run| run.state.wire_name() == "starting") {
        assert!(starting < 20_000, "the new run is still waiting after {starting} turns, releasing {}", releasing(&app));
        starting += 1;
        host_turn(&mut app).await;
    }
    eprintln!("[release] new run running after {starting} turns; still releasing {}", releasing(&app));
    let arguments = run_arguments(&mut app).await;
    run_action(&mut app, semio_framework_tool_run::TOOL_RUN_ABORT_ACTION_ID, arguments).await;
    pump_run(&mut app, "the abort settles", |run| run.state.wire_name() == "aborted").await;
    let arguments = run_arguments(&mut app).await;
    run_action(&mut app, semio_framework_tool_run::TOOL_RUN_DISMISS_ACTION_ID, arguments).await;
    let mut left = 0_usize;
    while app.0.tool_runs.has_pending_work() || releasing(&app) {
        assert!(left < 5_000_000, "something is never released");
        left += 1;
        host_turn(&mut app).await;
    }
    eprintln!("[release] nothing left after {left} more turns");
    close(app);
}
//#endregion 🫗️Release
