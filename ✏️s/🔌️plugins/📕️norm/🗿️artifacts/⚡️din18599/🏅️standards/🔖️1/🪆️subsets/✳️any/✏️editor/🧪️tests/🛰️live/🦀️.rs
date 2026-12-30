//! 🛰️ Editor live wiring: compiled input rows, retained evaluation and entity selection.

pub use semio_s_artifact_norm_din18599_editor::*;

#[path = "."]
pub(crate) mod unit_tests {
    #[path = "../🧰️context/🦀️.rs"]
    pub(crate) mod context;
}

use crate::unit_tests::context;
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
    let rendered = context::render_settled(&mut app, standard().body_key(StandardWindow::Checks, false)).await;
    assert!(!context::is_pending(&rendered), "the evaluation settles: {rendered}");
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

/// 🏗️ The scaled document of the latency bench, checked for content in every build: it reaches the size of the bench, the live scene holds the same entities as the one projected from scratch, and a handle with a free range commits an edit.
#[test]
fn the_scaled_bench_document_projects_alike_live_and_in_full_and_commits_a_drag() {
    use semio_s_plugin_norm_app_surface::direct_manipulation::writes_for;
    use semio_s_plugin_norm_app_surface::{instance_request, latency_bench, live_set_fields, viewport3d::picking::granularity, NormLiveEditor};
    let document = latency_bench::scaled::<Din18599PlayApp>(&Din18599Snapshot::default());
    let report = semio_s_artifact_norm_din18599_inferences::evaluate(&document);
    let ids = |scene: &semio_s_plugin_norm_structural_scene::StructuralScene| scene.entities.iter().map(|entity| (granularity(entity.entity.kind), entity.entity.id.clone())).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids(&windows::viewport::scene_of(&document, &report)), ids(&windows::viewport::full_scene_of(&document, &report)));
    let entities = <Din18599PlayApp as NormLiveEditor>::live_entities(&document, &instance_request());
    assert!(entities.len() >= latency_bench::MIN_ENTITIES, "{} entities", entities.len());
    let (entity, handle, lo, hi) = entities
        .iter()
        .find_map(|entity| {
            <Din18599PlayApp as NormLiveEditor>::live_handles(&document, std::slice::from_ref(entity), &instance_request()).into_iter().find_map(|handle| {
                let (lo, hi) = handle.limits.as_ref().map_or((0.0, 1.0), |limits| (limits.clamp(-1.0e9), limits.clamp(1.0e9)));
                (writes_for(&handle, lo) != writes_for(&handle, hi)).then_some((entity, handle, lo, hi))
            })
        })
        .expect("a handle with a free range");
    let commits = |s: f64, origin: f64| {
        let gesture = format!(r#"{{"entity":{{"kind":"{}","id":"{}"}},"handle":"{}","s":{s},"origin":{origin},"phase":"commit"}}"#, granularity(entity.kind), entity.id, handle.id);
        !live_set_fields::<Din18599PlayApp>(&document, "[]", Some(&gesture), None, &instance_request()).expect("the drag commits").artifact_mutations.is_empty()
    };
    assert!(commits(hi, lo) || commits(lo, hi), "a drag of {} edits the document", handle.id);
}
//#endregion 🛰️LiveWiring

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
