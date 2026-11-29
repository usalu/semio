use crate::schema::snapshot::SemioBrepSnapshot;
use semio_plugin::MeshWindowKit;
use crate::editor::modes::edit::windows::main::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_editable_mesh_window_kit() {
    let def = definition();
    assert_eq!(def.id, MeshWindowKit::KIND_ID);
    assert!(def.actions.is_empty(), "set-vertex is an app command, never a window action");
}

#[semio_framework_async_macros::async_test]
async fn render_produces_a_scene_node_for_the_default_document() {
    let document = SemioBrepSnapshot::default();
    let _node = render(&document, semio_plugin::Locale::En);
}
