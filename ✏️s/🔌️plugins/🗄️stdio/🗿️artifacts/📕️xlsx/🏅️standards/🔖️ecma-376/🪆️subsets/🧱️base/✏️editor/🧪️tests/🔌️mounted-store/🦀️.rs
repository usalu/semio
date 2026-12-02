//! 🧪️ The Base XLSX editor reaches its real mounted Store through the registered host.

extern crate semio_os_kernel as store;

use semio_plugin::ArtifactEditor;
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::{create_xlsx_editor, XlsxEditor};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxSheet, XlsxSnapshot, XlsxWorkbook, STDIO_XLSX_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{cell_address::xlsx_cell_vacancy_address, XlsxMutation};
use semio_plugin::artifact_app_laws as mounted_laws;
use semio_plugin::{App, EditorApp, PluginApp as _, VcsArtifactApp};
use semio_plugin::app::TypedOperationResultLane;

struct MountedXlsx(VcsArtifactApp<EditorApp<XlsxEditor>>, mounted_laws::OriginalFixtureScope);

fn mounted_xlsx_manifest() -> App {
    App { definition: create_xlsx_editor(), examples: Vec::new() }
}

async fn mounted_xlsx() -> MountedXlsx {
    let scope = mounted_laws::OriginalFixtureScope::admit();
    let mut app = mounted_laws::new_app_with_registry::<EditorApp<XlsxEditor>>(
        mounted_xlsx_manifest,
        semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()),
        mounted_laws::fixture_mounted_policy(),
        &mut mounted_laws::fixture_identity(),
    ).await;
    app.bind_instance_id(mounted_laws::meta("local").instance_id).await;
    MountedXlsx(app, scope)
}

impl Drop for MountedXlsx {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            mounted_laws::close_registered_fixture_app(&mut self.0, mounted_laws::fixture_mounted_policy(), self.1.cx()).expect("mounted owner close");
        }
    }
}

async fn mounted_dispatch(app: &mut MountedXlsx, action: &str, args: serde_json::Value) {
    mounted_laws::dispatch_fixture_action(
        &mut app.0, action, Some(semio_framework_value::DslValue::from(&args)),
        &mounted_laws::meta("local"), &mut mounted_laws::fixture_identity(), app.1.cx(),
        semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close,
    ).await.expect("real mounted action admission");
}

async fn mounted_settle(app: &mut MountedXlsx) -> mounted_laws::TypedOperationFixtureReceipt {
    mounted_laws::settle_registered_typed_operation(
        &mut app.0, mounted_laws::meta("local").instance_id, mounted_laws::fixture_mounted_policy(),
        &mut mounted_laws::fixture_identity(), app.1.cx(),
    ).await.expect("real mounted operation settles and retires")
}

async fn mounted_edits(app: &mut MountedXlsx) -> usize {
    app.0.history_snapshot().await.expect("history").upserts.iter().filter(|e| e.kind == "mutation" && e.applied).count()
}

async fn mounted_load_workbook(app: &mut MountedXlsx, case: &serde_json::Value) {
    use pack::snapshot::ArtifactPack;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
    let count = case["sheetCount"].as_u64().unwrap() as usize;
    let snapshot = build_minimal_xlsx(XlsxWorkbook {
        sheets: (0..count).map(|i| XlsxSheet { name: format!("Sheet {i}"), cells: Vec::new() }).collect(),
        ..Default::default()
    });
    let pack = snapshot.encode_pack();
    let envelope = store::os_store::document_materialize::create_document_envelope::<XlsxSnapshot, XlsxMutation>(
        STDIO_XLSX_DOCUMENT_SCHEMA, "xlsx", snapshot, None,
        &semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer,
    ).into_owners();
    let spr = store::os_store::text_format::print_document_spr(&envelope).await.expect("workbook SPR");
    let files = store::os_store::serialization::ArtifactPackFiles { pack, spr, ops: String::new() };
    mounted_laws::load_document(&mut app.0, &files, &mut mounted_laws::fixture_identity(), app.1.cx()).await.expect("workbook crosses Store archive door");
}

/// 🧪️ The neutral workbook and a scalar action cross the actual mounted registry and Store.
#[semio_framework_async_macros::async_test]
async fn mounted_xlsx_fixture_scalar_smoke() {
    use calamine::{Data, Reader};
    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
    let mut app = mounted_xlsx().await;
    mounted_load_workbook(&mut app, &case).await;
    let before = app.0.snapshot().unwrap();
    let sheet = case["targetSheet"].as_str().unwrap();
    let vacancy = xlsx_cell_vacancy_address(&before, sheet, 1, 0).unwrap();
    let edits = mounted_edits(&mut app).await;
    mounted_dispatch(&mut app, "set-cell", serde_json::json!({"sheetName": sheet, "row": 1, "column": 0, "revision": vacancy.worksheet.revision, "value": "42", "locale": "en"})).await;
    let receipt = mounted_settle(&mut app).await;
    assert!(!receipt.lanes.contains(&TypedOperationResultLane::Fault));
    assert!(!app.0.has_pending_typed_operations());
    assert_eq!(mounted_edits(&mut app).await, edits + 1);
    let after = app.0.snapshot().unwrap();
    assert_ne!(before, after);
    let bytes = XlsxEditor::encode_natural_file(&after).unwrap();
    let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(oracle.sheet_names().len(), case["sheetCount"].as_u64().unwrap() as usize);
    assert!(matches!(oracle.worksheet_range(sheet).unwrap().get_value((0, 0)), Some(Data::Float(v)) if *v == 42.0));
}
