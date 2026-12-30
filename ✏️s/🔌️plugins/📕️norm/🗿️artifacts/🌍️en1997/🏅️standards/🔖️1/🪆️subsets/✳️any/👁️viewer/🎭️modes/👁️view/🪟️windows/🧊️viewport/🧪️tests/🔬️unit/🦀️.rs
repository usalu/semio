use semio_s_plugin_norm_app_surface::assert_viewport_surface;
use crate::modes::view::windows::viewport::*;
use semio_ui_locale::Locale;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

#[semio_framework_async_macros::async_test]
async fn definition_declares_this_windows_body_key() {
    assert_eq!(definition().body_key, BODY_VIEWPORT);
    assert_eq!(definition().id, WINDOW_VIEWPORT);
}

#[semio_framework_async_macros::async_test]
async fn render_produces_a_surface_for_the_default_document() {
    assert_viewport_surface(|| render(&En1997Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), &live(), Locale::En));
    assert_viewport_surface(|| render(&semio_s_artifact_norm_en1997_model::noncompliant_demo(), &live(), Locale::De));
}

#[semio_framework_async_macros::async_test]
async fn render_with_scrubs_the_consolidation_track_at_a_fixed_time() {
    use semio_s_plugin_norm_app_surface::viewport3d::{playback::PlaybackState, toolbar::ViewportView};
    let view = ViewportView { playback: PlaybackState { track: Some("consolidation".into()), value: 0.0, ..Default::default() }, ..Default::default() };
    let mut document = semio_s_artifact_norm_en1997_model::compliant_demo();
    document.lab_tests[0].kind = semio_s_artifact_norm_en1997_model::LabTestKind::Oedometer;
    document.lab_tests[0].consolidation_time = 1800.0;
    assert_viewport_surface(|| render_with(&document, &live(), &view, Locale::En));
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
