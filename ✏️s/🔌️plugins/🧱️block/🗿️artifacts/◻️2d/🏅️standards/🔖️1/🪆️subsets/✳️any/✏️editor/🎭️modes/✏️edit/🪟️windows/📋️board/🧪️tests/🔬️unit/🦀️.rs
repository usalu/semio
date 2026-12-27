
#[allow(unused_imports)] use semio_plugin::plugin_app_close_prelude::{column, text};
use semio_plugin::{Buildable, HasBase, HasChildren};
#[allow(unused_imports)] use semio_plugin::SurfaceKind;
#[allow(unused_imports)] use semio_s_artifact_block_2d_editor::modes::edit::windows::board::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_board_surface_and_body_key() {
    let definition = definition();
    assert_eq!(definition.body_key, BLOCK2D_BODY_BOARD);
    assert!(matches!(definition.surface_kind, SurfaceKind::Canvas2d));
}
