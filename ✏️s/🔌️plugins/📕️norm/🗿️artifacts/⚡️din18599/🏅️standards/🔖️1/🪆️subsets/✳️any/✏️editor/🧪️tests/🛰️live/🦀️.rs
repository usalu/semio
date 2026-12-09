//! 🛰️ Editor live wiring: compiled input rows, retained evaluation and entity selection.

pub use semio_s_artifact_norm_din18599_editor::*;

#[path = "."]
pub(crate) mod unit_tests {
    #[path = "../🧰️context/🦀️.rs"]
    pub(crate) mod context;
}

use crate::unit_tests::context;
use semio_plugin::PluginApp;
use semio_s_artifact_norm_din18599_editor::commands::set_field;
use semio_s_artifact_norm_din18599_editor::windows::standard::standard;
use semio_s_plugin_norm_app_surface::StandardWindow;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

#[test]
fn compiled_input_metadata_matches_all_native_schema_rows() {
    let findings = semio_s_plugin_norm_app_surface::norm_compiled_input_findings::<Din18599PlayApp>();
    assert!(findings.is_empty(), "{}", findings.join("\n"));
}

//#region 🛰️LiveWiring
#[semio_framework_async_macros::async_test]
async fn render_right_after_an_edit_shows_updated_checks_without_evaluate() {
    let mut app = context::app_with_registry().await;
    context::dispatch(&mut app, Din18599Command::SetField(set_field::SetField { path: "deltaUWbWM2k".into(), value_json: "0.2".into() })).await;
    let edited = app.snapshot().expect("projection");
    let expected = semio_s_artifact_norm_din18599_inferences::evaluate(&edited);
    assert_eq!(*<DinV18599Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(&edited, &live()), expected, "the retained session equals the full fold");
    let worst = expected.checks.iter().max_by(|a, b| a.utilization.total_cmp(&b.utilization)).expect("the edited document still has checks");
    let rendered = context::render(&mut app, standard().body_key(StandardWindow::Checks, false)).await;
    assert!(!rendered.contains("No checks computed"), "no evaluate command was dispatched: {rendered}");
    let escaped = worst.title.en.replace('\\', "\\\\").replace('"', "\\\"");
    assert!(rendered.contains(&escaped), "the checks window shows the edited report: {rendered}");
    context::close(&mut app);
}

#[test]
fn a_picked_entity_selects_its_governing_check_in_every_window() {
    let document = Din18599Snapshot::default();
    let report = semio_s_artifact_norm_din18599_inferences::evaluate(&document);
    let entity = report.checks.iter().find(|check| !check.subject.entity_id.is_empty() && check.status != semio_s_plugin_norm_compliance::CheckStatus::NotApplicable).map(|check| check.subject.entity_id.clone()).expect("a check with an entity");
    let live = semio_s_plugin_norm_app_surface::LiveView::<DinV18599Family>::new(document, None, &[entity.clone()], &live());
    assert!(live.selection.contains(&entity));
    assert_eq!(live.focus.as_deref(), Some(entity.as_str()));
    assert!(live.selection.checks_selected().is_some());
    assert!(live.selection.outliner_state().selected.contains(&entity));
}
//#endregion 🛰️LiveWiring

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
