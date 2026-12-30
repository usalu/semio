use crate::modes::edit::windows::diagrams::*;
use crate::unit_tests::context;

#[semio_framework_async_macros::async_test]
async fn definition_declares_this_windows_body_key() {
    assert_eq!(definition().body_key, BODY_DIAGRAMS);
    assert_eq!(definition().id, WINDOW_DIAGRAMS);
}

#[semio_framework_async_macros::async_test]
async fn renders_the_buckling_diagram_of_the_member_of_the_selected_check() {
    let mut app = context::app_with_registry().await;
    let checks = crate::modes::edit::windows::standard::standard().body_key(semio_s_plugin_norm_app_surface::StandardWindow::Checks, false);
    context::render_settled(&mut app, checks).await;
    let report = semio_s_artifact_norm_en1993_inferences::evaluate(&app.snapshot().expect("projection"));
    let check = report.checks.iter().find(|check| check.id.starts_with("en1993.6.3.1.nb.")).expect("the default document has a buckling check");
    context::dispatch(&mut app, crate::En1993Command::SetSelectedCheckId(crate::commands::selected_check::SetSelectedCheckId { id: Some(check.id.clone()) })).await;
    let rendered = context::render(&mut app, BODY_DIAGRAMS).await;
    assert!(rendered.contains(&format!("{BODY_DIAGRAMS}.buckling.")), "the diagrams body must show the buckling diagram of the selected check: {rendered}");
    context::close(&mut app);
}
