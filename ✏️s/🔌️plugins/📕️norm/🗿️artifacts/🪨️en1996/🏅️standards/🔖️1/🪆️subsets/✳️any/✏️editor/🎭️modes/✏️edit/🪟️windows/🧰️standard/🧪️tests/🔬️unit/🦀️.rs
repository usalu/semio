use crate::modes::edit::windows::standard::*;
use crate::unit_tests::context;
use semio_framework_value::DslValue;
use semio_plugin::WindowConfigOwner;
use semio_s_plugin_norm_app_surface::StandardWindow;

#[semio_framework_async_macros::async_test]
async fn definitions_declare_the_body_keys_and_ids_of_the_standard_windows() {
    for window in StandardWindow::ALL {
        let definition = standard().definition(window, false);
        assert_eq!(definition.body_key, standard().body_key(window, false));
        assert_eq!(definition.id, standard().window_id(window));
    }
    assert_eq!(ChecksWindowConfigOwner::WINDOW_KIND_ID, standard().window_id(StandardWindow::Checks));
}

#[semio_framework_async_macros::async_test]
async fn renders_the_computed_checks_without_an_evaluate_command() {
    let mut app = context::app_with_registry().await;
    let rendered = context::render_settled(&mut app, standard().body_key(StandardWindow::Checks, false)).await;
    assert!(!rendered.contains("No checks computed."), "the default document must show its checks right after open: {rendered}");
    assert!(!context::is_pending(&rendered), "the live evaluation of the default document settles: {rendered}");
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_outliner_lists_the_first_entity_of_the_document_with_a_select_row() {
    let mut app = context::app_with_registry().await;
    let tree = semio_framework_value::ToValue::to_value(&app.snapshot().expect("projection"));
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
    let rendered = context::render(&mut app, standard().body_key(StandardWindow::Outliner, false)).await;
    assert!(rendered.contains(&id) && rendered.contains("select"), "outliner lists {id}: {rendered}");
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_properties_window_renders_the_typed_inspector() {
    let mut app = context::app_with_registry().await;
    assert!(context::render(&mut app, standard().body_key(StandardWindow::Properties, false)).await.contains(':'), "the properties body renders the typed inspector");
    context::close(&mut app);
}
