use crate::editor::sourcing::commands::files::{export_curation_file, import_curation_file};
use crate::editor::sourcing::SourcingCurationCommand;
use crate::editor_unit_tests::context::{dispatch, new_app, undo};
use crate::schema::curated_count;
use semio_plugin::PluginApp;

#[semio_framework_async_macros::async_test]
async fn a_file_import_is_one_undoable_edit() {
    let mut app = new_app().await;
    let ids: Vec<String> = app.snapshot().expect("snapshot").stock_extra.iter().take(3).map(|extra| extra.id.clone()).collect();
    let payload = format!("objectId,count\r\n{},1\r\n{},1\r\n{},1\r\n", ids[0], ids[1], ids[2]);
    let counts = |app: &crate::editor_unit_tests::context::SourcingTestApp| ids.iter().map(|id| curated_count(&app.snapshot().expect("snapshot"), id)).collect::<Vec<_>>();
    let before = counts(&app);
    assert_eq!(before, [0, 0, 0]);
    dispatch(&mut app, SourcingCurationCommand::ImportCurationFile(import_curation_file::ImportCurationFile { name: "curation.csv".into(), payload })).await;
    assert_eq!(counts(&app), [1, 1, 1]);
    undo(&mut app).await;
    assert_eq!(counts(&app), before);
}

#[semio_framework_async_macros::async_test]
async fn an_export_leaves_the_document_unchanged() {
    let mut app = new_app().await;
    let before = app.snapshot().expect("snapshot");
    let result = dispatch(&mut app, SourcingCurationCommand::ExportCurationFile(export_curation_file::ExportCurationFile { format: "xlsx".into() })).await;
    assert!(result.mutations.is_empty());
    assert_eq!(app.snapshot().expect("snapshot"), before);
}
