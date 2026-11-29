use crate::panels::document::*;
use crate::unit_tests::context;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;

#[semio_framework_async_macros::async_test]
async fn definition_binds_the_framework_document_tab_to_this_body_key() {
    assert_eq!(definition().body_key.as_deref(), Some(BODY_ARTIFACT));
    assert_eq!(definition().id(), FRAMEWORK_PANEL_TAB_ARTIFACT_ID);
}

#[semio_framework_async_macros::async_test]
async fn renders_the_entity_tree_and_no_status_summary() {
    let mut app = context::app_with_registry().await;
    let host = crate::Host::live(app.snapshot().expect("projection"));
    let tree = crate::modes::edit::windows::outliner::tree(&host);
    let first = crate::modes::edit::windows::outliner::collections().iter().find_map(|kind| match tree.get(kind.path) {
        Some(semio_framework_value::DslValue::Array(items)) => items.first().and_then(|item| match item.get("id") {
            Some(semio_framework_value::DslValue::String(id)) => Some(id.clone()),
            _ => None,
        }),
        _ => None,
    });
    let rendered = context::render(&mut app, BODY_ARTIFACT).await;
    assert!(rendered.contains("norm-artifact-tree"), "{rendered}");
    match first {
        Some(id) => assert!(rendered.contains(&id) && !rendered.contains("No entities"), "the tree lists {id}: {rendered}"),
        None => assert!(rendered.contains("No entities"), "an empty document shows the one hint: {rendered}"),
    }
    for status in ["worst u", "failing", "warnings", "passing", "complies"] {
        assert!(!rendered.contains(status), "no status text {status}: {rendered}");
    }
    context::close(&mut app);
}
