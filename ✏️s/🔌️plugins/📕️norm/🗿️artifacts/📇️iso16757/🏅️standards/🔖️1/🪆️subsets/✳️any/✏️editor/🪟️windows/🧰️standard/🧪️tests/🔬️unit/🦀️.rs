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
    assert!(!context::is_pending(&rendered), "the evaluation must settle: {rendered}");
    assert!(!rendered.contains("No checks computed."), "the default document must show its checks once they are computed: {rendered}");
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn lists_the_first_entity_of_the_document() {
    let mut app = context::app_with_registry().await;
    let tree = tree_of(&app.snapshot().expect("projection"));
    let id = standard()
        .collections()
        .iter()
        .find_map(|kind| match tree.get(kind.path) {
            Some(DslValue::Array(items)) => items.first().and_then(|item| match item.get("id") {
                Some(DslValue::String(id)) => Some(id.clone()),
                _ => None,
            }),
            _ => None,
        })
        .expect("the reference document has an entity");
    assert!(!id.is_empty(), "the reference document lists an entity");
    context::close(&mut app);
}
