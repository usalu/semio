
use super::*;

#[semio_framework_async_macros::async_test]
async fn renders_compiled_dag_editor() {
    let mut app = crate::unit_tests::context::app_with_registry().await;
    let json = crate::unit_tests::context::render_body(&mut app, S_PLAY_BODY_COMPILED_DAG).await;
    assert!(json.contains("text-editor"));
    let wire = compiled_dag_wire_literal(&demo_space_projection().await).await;
    assert!(wire.contains("appInstance") || wire.contains("draw"));
    crate::unit_tests::context::close_app(&mut app);
}
