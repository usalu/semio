use super::*;

#[semio_framework_async_macros::async_test]
async fn create_xlsx_strict_viewer_builds_a_definition_for_the_viewer_role() {
    let def = create_xlsx_strict_viewer();
    assert_eq!(def.role, semio_plugin::AppRole::Viewer);
    assert_eq!(def.dialect, XLSX_STRICT_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<XlsxStrictViewer as ArtifactViewer>::DIALECT, XLSX_STRICT_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn viewer_declares_the_main_window() {
    let def = create_xlsx_strict_viewer();
    assert!(def.window_kinds.iter().any(|w| w.id == main::WINDOW_KIND_ID));
}

#[semio_framework_async_macros::async_test]
async fn worksheet_navigator_and_grid_are_distinct_registered_windows() {
    let definition = create_xlsx_strict_viewer();
    for id in ["framework.window.tree", "framework.window.table"] {
        let window = definition.window_kinds.iter().find(|window| window.id == id).expect("separate worksheet window is registered");
        assert!(window.interactions.iter().any(|interaction| interaction.as_str() == "worksheets"));
    }
}
