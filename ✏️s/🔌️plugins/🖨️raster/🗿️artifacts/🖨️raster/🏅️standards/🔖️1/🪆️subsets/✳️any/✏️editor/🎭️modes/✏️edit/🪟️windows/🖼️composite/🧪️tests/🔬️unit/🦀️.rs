use super::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_paint2d_surface_and_body_key() {
    let definition = definition();
    assert_eq!(definition.body_key, RASTER_PLAY_BODY_COMPOSITE);
    assert!(matches!(definition.surface_kind, SurfaceKind::Paint2d));
    assert!(definition.options.measures.is_empty(), "measures are config-derived per frame, never frozen into the manifest");
}

#[semio_framework_async_macros::async_test]
async fn selection_merge_is_an_exact_window_option() {
    let measures = window_measures("intersect", &crate::terminology::RasterPlayLabels::NATIVE_EN);
    let [WindowMeasure::Select { value, items, on_change, .. }] = measures.as_slice() else { panic!("selection options") };
    assert_eq!(value, "intersect");
    assert_eq!(on_change.action, "setSelectionMerge");
    assert_eq!(items.iter().map(|item| item.value.as_str()).collect::<Vec<_>>(), ["replace", "add", "subtract", "intersect"]);
}
