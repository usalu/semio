//! 🧪 Original-issued held-cell custody and absence certificate law.
extern crate semio_os_kernel as store;

use semio_plugin::ArtifactEditor;
use semio_plugin::artifact_app_laws as mounted_laws;
use semio_plugin::{App, EditorApp, PluginApp as _, VcsArtifactApp};
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::{create_xlsx_editor, XlsxEditor};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxSheet, XlsxSnapshot, XlsxWorkbook, STDIO_XLSX_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;

#[path = "../🔌️mounted-store/mounted-fixture.rs"]
mod mounted_fixture;
use mounted_fixture::*;
#[path = "../🔌️mounted-store/array-command-fixture.rs"]
mod array_command_fixture;
#[path = "../🔌️mounted-store/owned-cells-law.rs"]
mod owned_cells_law;

#[semio_framework_async_macros::async_test]
async fn original_held_cell_absence_and_paid_handback() {
    array_command_fixture::mounted_worksheet_command_owner(true, true, None, None, true).await;
}
