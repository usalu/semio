//! 🧪️ Clipboard uses the editor window owner after page deletion.
use crate::{clipboard::{copy,window_page},protocol};
use semio_plugin::AppOperationContext;
use semio_s_artifact_layout_layout_editor_commands::config::LayoutConfig;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;

fn operation(document: &str, seed: &str) -> AppOperationContext {
    AppOperationContext {
        app_instance_id: 1,
        parent_document_id: document.into(),
        operation_id: 1,
        generation: 1,
        canonical_base_revision: [0; 32],
        retained: Default::default(),
        authoring_seed: seed.into(),
    }
}


#[semio_framework_async_macros::async_test]
async fn clipboard_targets_the_visible_page_after_the_window_page_is_deleted() {
    use crate::LayoutPlayApp;
    use semio_plugin::{ArtifactEditor, ArtifactView, ConfigView, WindowConfigOwnerRegistry};
    use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::{blueprint, preview};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("📋️clipboard/🧪️tests/🔣️.json")).unwrap();
    let law = &fixture["deletedPageWindow"];
    let configured = law["configured"].as_str().unwrap();
    let fallback = law["fallback"].as_str().unwrap();
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let fragment = copy(&document, configured, &["frame-1".into()]).unwrap();
    let mut registry = WindowConfigOwnerRegistry::new(protocol::ActorId("clipboard-test".to_owned().into()));
    blueprint::config::register(&mut registry).unwrap();
    preview::config::register(&mut registry).unwrap();
    for row in law["kinds"].as_array().unwrap() {
        let kind = row.as_str().unwrap();
        registry.fixture_partition_authority(kind, kind).await.unwrap();
        let authority = registry.snapshot(kind, kind).unwrap();
        assert_eq!(window_page(&document, Some(&authority)).unwrap().id, configured);
        let mut after_delete = document.clone();
        after_delete.pages.retain(|page| page.id != configured);
        let operation = operation("layout-a", "clipboard:17");
        let history = semio_plugin::HistoryView::empty();
        let view = ArtifactView::with_operation(&after_delete, &history, operation);
        let config = ConfigView { snapshot: &LayoutConfig::default(), window: Some(&authority) };
        let emit = LayoutPlayApp::paste_emit(&view, &config, &fragment, &Default::default()).unwrap();
        let created = emit.artifact_mutations.iter().find_map(|mutation| match mutation {
            LayoutMutation::CreateFrame(create) => Some(create),
            _ => None,
        }).unwrap();
        assert_eq!(created.page_id, fallback);
    }
    document.pages.clear();
    let kind = law["kinds"][0].as_str().unwrap();
    let authority = registry.snapshot(kind, kind).unwrap();
    assert!(window_page(&document, Some(&authority)).is_err());
    drop(authority);
    registry.fixture_close();
}

