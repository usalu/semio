use semio_s_plugin_norm_app_surface::assert_viewport_surface;
use crate::windows::viewport::*;
use semio_ui_locale::Locale;
use semio_s_plugin_norm_app_surface::viewport3d::playback::PlaybackState;
use semio_s_plugin_norm_app_surface::viewport3d::toolbar::ViewportView;
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;

#[semio_framework_async_macros::async_test]
async fn definition_declares_this_windows_body_key() {
    assert_eq!(definition().body_key, BODY_VIEWPORT);
    assert_eq!(definition().id, WINDOW_VIEWPORT);
}

#[semio_framework_async_macros::async_test]
async fn render_produces_a_surface_for_the_default_document() {
    assert_viewport_surface(|| render(&Iso16757Snapshot::default(), &live(), Locale::En));
    assert_viewport_surface(|| render(&Iso16757Snapshot::broken_fixture(), &live(), Locale::De));
}

#[semio_framework_async_macros::async_test]
async fn render_with_a_playing_track_at_a_fixed_parameter_is_ok() {
    let document = Iso16757Snapshot::default();
    let view = ViewportView { playback: PlaybackState { track: Some("fire".into()), value: 5e+03, ..Default::default() }, ..Default::default() };
    assert_viewport_surface(|| render_with(&document, &live(), &view, Locale::En));
    assert_viewport_surface(|| render_with(&document, &live(), &view, Locale::De));
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
