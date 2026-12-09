use crate::windows::diagrams::*;
use crate::unit_tests::context;

#[semio_framework_async_macros::async_test]
async fn definition_declares_this_windows_body_key() {
    assert_eq!(definition().body_key, BODY_DIAGRAMS);
    assert_eq!(definition().id, WINDOW_DIAGRAMS);
}

#[semio_framework_async_macros::async_test]
async fn renders_the_plan_and_elevation_of_the_geometry_objects() {
    let mut app = context::app_with_registry().await;
    let rendered = context::render(&mut app, BODY_DIAGRAMS).await;
    assert!(rendered.contains("Plan view") || rendered.contains("Grundriss"), "the diagrams body must show the plan view: {rendered}");
    assert!(rendered.contains("Elevation") || rendered.contains("Ansicht"), "the diagrams body must show the elevation: {rendered}");
    context::close(&mut app);
}
