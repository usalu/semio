use semio_s_plugin_norm_app_surface::assert_viewport_surface;
use crate::windows::viewport::*;
use semio_ui_locale::Locale;
use semio_s_artifact_norm_din4108_model::Din4108Snapshot;

#[semio_framework_async_macros::async_test]
async fn definition_declares_this_windows_body_key() {
    assert_eq!(definition().body_key, BODY_VIEWPORT);
    assert_eq!(definition().id, WINDOW_VIEWPORT);
}

#[semio_framework_async_macros::async_test]
async fn render_produces_a_surface_for_the_default_document() {
    assert_viewport_surface(|| render(&Din4108Snapshot::default(), &live(), Locale::En));
    assert_viewport_surface(|| render(&Din4108Snapshot::failing_thin_insulation(), &live(), Locale::De));
}

#[semio_framework_async_macros::async_test]
async fn renders_the_toolbar_and_a_frame_at_a_fixed_mode() {
    use semio_s_plugin_norm_app_surface::viewport3d::playback::PlaybackState;
    use semio_s_plugin_norm_app_surface::viewport3d::toolbar::ViewportView;
    let view = ViewportView { playback: PlaybackState { track: Some("mode".into()), value: 2.0, ..Default::default() }, ..Default::default() };
    assert_viewport_surface(|| render_with(&Din4108Snapshot::failing_thin_insulation(), &live(), &view, Locale::En));
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
