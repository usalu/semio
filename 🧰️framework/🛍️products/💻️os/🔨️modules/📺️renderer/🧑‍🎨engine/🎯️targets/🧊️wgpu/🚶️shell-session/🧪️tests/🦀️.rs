//! 🚶️ Unit tests of shell-session; the work package moves the tests of its sources here.

#[test]
fn scoped_live_views_retire_on_success_error_and_future_cancellation() {
    use super::LiveViewState;
    use std::{future::{Future, pending}, task::{Context, Poll}};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️view-custody.json")).unwrap();
    let windows = fixture["windows"].as_array().unwrap();
    let mut source = semio_framework::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    for id in windows {
        let id = id.as_str().unwrap();
        source.active_utility_by_window_id.insert(id.into(), Some("utility".into()));
        source.window_instances.push(semio_framework::ViewWindowInstance { id: id.into(), window_kind_id: fixture["body"].as_str().unwrap().into() });
    }
    source.tool_run_trace_cursor_by_window_id.insert(fixture["traceWindow"].as_str().unwrap().into(), Default::default());
    let original = LiveViewState(source);
    let mut replaced = original.clone();
    super::retire_view_roots(&mut replaced);
    replaced.active_utility_by_window_id.insert("new".into(), Some("other".into()));
    replaced.tool_run_trace_cursor_by_window_id.insert("new".into(), Default::default());
    drop(replaced);
    assert_eq!(original.active_utility_by_window_id.len(), 7);
    assert_eq!(original.tool_run_trace_cursor_by_window_id.len(), 1);
    let render = |fail: bool| -> Result<(), ()> {
        let window = LiveViewState(original.for_window_instance("w0").unwrap());
        let panel = LiveViewState(original.for_panel());
        assert_eq!(window.active_utility_by_window_id.len(), 7);
        assert_eq!(panel.tool_run_trace_cursor_by_window_id.len(), 1);
        if fail { return Err(()); }
        Ok(())
    };
    assert!(render(false).is_ok());
    assert!(render(true).is_err());
    let jobs = vec![LiveViewState(original.for_window_instance("w1").unwrap()), LiveViewState(original.for_panel()), original.clone()];
    let mut future = Box::pin(async move { let _jobs = jobs; pending::<()>().await });
    let mut cx = Context::from_waker(std::task::Waker::noop());
    assert!(matches!(future.as_mut().poll(&mut cx), Poll::Pending));
    drop(future);
    assert_eq!(original.active_utility_by_window_id.len(), 7);
    assert_eq!(original.tool_run_trace_cursor_by_window_id.len(), 1);
}
