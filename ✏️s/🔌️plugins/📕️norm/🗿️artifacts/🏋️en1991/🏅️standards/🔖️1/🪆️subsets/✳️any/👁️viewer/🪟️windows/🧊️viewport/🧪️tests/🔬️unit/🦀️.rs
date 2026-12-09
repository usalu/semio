use semio_s_plugin_norm_app_surface::assert_viewport_surface;
use crate::windows::viewport::*;
use semio_ui_locale::Locale;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

#[semio_framework_async_macros::async_test]
async fn definition_declares_this_windows_body_key() {
    assert_eq!(definition().body_key, BODY_VIEWPORT);
    assert_eq!(definition().id, WINDOW_VIEWPORT);
}

#[semio_framework_async_macros::async_test]
async fn render_produces_a_surface_for_the_default_document() {
    assert_viewport_surface(|| render(&En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), &live(), Locale::En));
    assert_viewport_surface(|| render(&En1991Snapshot::full_showcase(), &live(), Locale::De));
}

#[semio_framework_async_macros::async_test]
async fn render_with_a_fire_frame_is_ok() {
    use semio_s_plugin_norm_app_surface::viewport3d::{playback::PlaybackState, toolbar::ViewportView};
    let view = ViewportView { playback: PlaybackState { track: Some("fire-time".into()), value: 1800.0, ..Default::default() }, ..Default::default() };
    assert_viewport_surface(|| render_with(&En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), &live(), &view, Locale::En));
    assert_viewport_surface(|| render_with(&En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), &live(), &view, Locale::De));
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
