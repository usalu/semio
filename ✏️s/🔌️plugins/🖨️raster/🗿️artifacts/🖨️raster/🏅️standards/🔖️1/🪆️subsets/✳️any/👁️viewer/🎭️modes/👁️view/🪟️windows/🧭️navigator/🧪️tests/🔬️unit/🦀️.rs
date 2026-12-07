use super::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_a_paint2d_navigator_window() {
    let def = definition();
    assert_eq!(def.id, RASTER_VIEW_WINDOW_NAVIGATOR);
    assert_eq!(def.body_key, RASTER_VIEW_BODY_NAVIGATOR);
    assert_eq!(def.surface_kind, SurfaceKind::Paint2d);
}

