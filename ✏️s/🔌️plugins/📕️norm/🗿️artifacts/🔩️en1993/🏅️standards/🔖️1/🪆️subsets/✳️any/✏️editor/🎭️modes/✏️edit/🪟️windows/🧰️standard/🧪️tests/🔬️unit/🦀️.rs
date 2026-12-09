use crate::modes::edit::windows::standard::*;
use crate::unit_tests::context;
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
    let rendered = context::render(&mut app, standard().body_key(StandardWindow::Checks, false)).await;
    assert!(!rendered.contains("No checks computed."), "the default document must show its checks right after open: {rendered}");
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn renders_every_collection_with_a_select_row() {
    let mut app = context::app_with_registry().await;
    let body_key = standard().body_key(StandardWindow::Outliner, false);
    let rendered = context::render(&mut app, body_key).await;
    assert!(rendered.contains("member-b1") && rendered.contains("joint-j1"), "outliner lists entities: {rendered}");
    let projection = semio_framework_value::ToValue::to_value(&app.snapshot().expect("projection"));
    let groups: Vec<_> = standard().collections().iter().filter(|kind| matches!(projection.get(kind.path), Some(semio_framework_value::DslValue::Array(_)))).collect();
    assert!(rendered.contains(&format!("\"total\":{}", groups.len())), "the outliner declares all collection groups: {rendered}");
    let final_group = context::render_with_windows(&mut app, body_key, vec![semio_framework::TreeWindowRequest {
        body_key: body_key.into(),
        node_key: "norm-outliner-root".into(),
        open: Some(true),
        offset: (groups.len() - 1) as u32,
        rows: 1,
    }]).await;
    assert!(final_group.contains(groups.last().expect("outliner group").label_en), "the host can reach the final collection: {final_group}");
    assert!(!final_group.contains("member-b1"), "the final-group request only renders that group");
    context::close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_properties_window_renders_the_typed_inspector() {
    let mut app = context::app_with_registry().await;
    assert!(context::render(&mut app, standard().body_key(StandardWindow::Properties, false)).await.contains(':'), "the properties body renders the typed inspector");
    context::close(&mut app);
}
