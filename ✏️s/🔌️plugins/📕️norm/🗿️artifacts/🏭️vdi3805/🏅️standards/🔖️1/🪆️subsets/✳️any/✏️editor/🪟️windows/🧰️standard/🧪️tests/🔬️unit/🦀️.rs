use crate::windows::standard::*;
use crate::unit_tests::context;
use semio_framework_value::DslValue;
use semio_plugin::WindowConfigOwner;
use semio_s_plugin_norm_app_surface::StandardWindow;

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_body_key_and_id_of_the_checks_window() {
    let definition = standard().definition(StandardWindow::Checks, false);
    assert_eq!(definition.body_key, standard().body_key(StandardWindow::Checks, false));
    assert_eq!(definition.id, standard().window_id(StandardWindow::Checks));
    assert_eq!(ChecksWindowConfigOwner::WINDOW_KIND_ID, standard().window_id(StandardWindow::Checks));
}

#[semio_framework_async_macros::async_test]
async fn renders_the_computed_checks_without_an_evaluate_command() {
    let mut app = context::app_with_registry().await;
    let rendered = context::render_settled(&mut app, standard().body_key(StandardWindow::Checks, false)).await;
    assert!(!rendered.contains("No checks computed."), "the default document must show its checks right after open: {rendered}");
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn lists_the_first_entity_of_every_collection_with_its_id() {
    let mut app = context::app_with_registry().await;
    let host = crate::Host::live(app.snapshot().expect("projection"), &live());
    let tree = tree(&host);
    for kind in standard().collections() {
        let Some(DslValue::Array(items)) = tree.get(kind.path) else { panic!("{} is a row list", kind.path) };
        assert!(items.first().is_some_and(|item| matches!(item.get("id"), Some(DslValue::String(_)))), "{} rows carry an id", kind.path);
    }
    context::close(&mut app);
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
