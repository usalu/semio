use super::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_frozen_image_window_kind() {
    let def = definition();
    assert_eq!(def.id, ImageWindowKit::KIND_ID);
    assert_eq!(def.body_key, ImageWindowKit::KIND_ID);
    assert_eq!(def.surface_kind, semio_plugin::SurfaceKind::Paint2d);
}

