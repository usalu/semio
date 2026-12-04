//! 🧪️ Shared profile law for the registered editor, Store history, and natural codec.

use super::{create_profile_editor, ProfileEditor, WORKSHEET_NAMESPACE};
use pack::snapshot::ArtifactPack;
use semio_plugin::{App, ArtifactEditor, EditorApp, PluginApp as _, VcsArtifactApp};
use semio_plugin::artifact_app_laws as laws;
use semio_plugin::app::TypedOperationResultLane;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCellValue, XlsxSnapshot, STDIO_XLSX_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{cell_address::{xlsx_cell_vacancy_address, xlsx_worksheet_address}, XlsxMutation};
use std::io::{Cursor, Read};

#[path = "../../../../🧱️base/✏️editor/🧪️tests/🔌️mounted-store/publish.rs"]
mod publish;

struct Mounted(VcsArtifactApp<EditorApp<ProfileEditor>>, laws::OriginalFixtureScope);
impl Drop for Mounted {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            laws::close_registered_fixture_app(&mut self.0, laws::fixture_mounted_policy(), self.1.cx()).expect("profile owner close");
        }
    }
}

fn manifest() -> App { App { definition: create_profile_editor(), examples: Vec::new() } }
async fn mounted() -> Mounted {
    let scope = laws::OriginalFixtureScope::admit();
    let mut app = laws::new_app_with_registry::<EditorApp<ProfileEditor>>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), laws::fixture_mounted_policy(), &mut laws::fixture_identity()).await;
    app.bind_instance_id(laws::meta("local").instance_id).await;
    Mounted(app, scope)
}
async fn mount_snapshot(snapshot: XlsxSnapshot) -> Mounted {
    let pack = snapshot.encode_pack();
    let envelope = semio_os_kernel::os_store::document_materialize::create_document_envelope::<XlsxSnapshot, XlsxMutation>(STDIO_XLSX_DOCUMENT_SCHEMA, "xlsx", snapshot, None, &semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).into_owners();
    let spr = semio_os_kernel::os_store::text_format::print_document_spr(&envelope).await.unwrap();
    let files = semio_os_kernel::os_store::serialization::ArtifactPackFiles { pack, spr, ops: String::new() };
    let mut app = mounted().await;
    laws::load_document(&mut app.0, &files, &mut laws::fixture_identity(), app.1.cx()).await.expect("profile workbook load");
    app
}

async fn settle(app: &mut Mounted) {
    let receipt = laws::settle_registered_typed_operation(&mut app.0, laws::meta("local").instance_id, laws::fixture_mounted_policy(), &mut laws::fixture_identity(), app.1.cx()).await.expect("profile operation settles");
    assert!(!receipt.lanes.contains(&TypedOperationResultLane::Fault));
    assert!(!app.0.has_pending_typed_operations());
}
async fn dispatch(app: &mut Mounted, action: &str, value: Option<serde_json::Value>) {
    let admitted = laws::dispatch_fixture_action(&mut app.0, action, value.as_ref().map(semio_framework_value::DslValue::from), &laws::meta("local"), &mut laws::fixture_identity(), app.1.cx(), laws::fixture_mounted_policy().close).await.expect("profile action admitted");
    if value.is_none() {
        laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("profile history admitted");
    }
    settle(app).await;
}
fn assert_natural(snapshot: &XlsxSnapshot, sheet: &str, part: &str, present: bool) {
    let bytes = ProfileEditor::encode_natural_file(snapshot).expect("profile natural save");
    let decoded = ProfileEditor::decode_natural_file(&bytes).expect("profile natural reopen");
    let address = xlsx_worksheet_address(&decoded, sheet).expect("reopened worksheet");
    assert_eq!(address.part_path, part);
    let mut archive = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
    let mut xml = String::new();
    archive.by_name(part).unwrap().read_to_string(&mut xml).unwrap();
    assert!(xml.contains(WORKSHEET_NAMESPACE), "profile worksheet namespace");
    let workbook = decoded.project_workbook().unwrap();
    let cells = &workbook.sheets.iter().find(|candidate| candidate.name == sheet).unwrap().cells;
    if present {
        assert_eq!(cells.len(), 1);
        assert_eq!(cells[0].value, XlsxCellValue::Number(42.0));
    } else {
        assert!(cells.is_empty());
    }
}

/// 🧷️ A profile's registered editor persists and replays its own natural workbook.
#[semio_framework_async_macros::async_test]
async fn mounted_profile_scalar_history_reopens() {
    let snapshot = ProfileEditor::reference_birth().unwrap()().unwrap();
    let workbook = snapshot.project_workbook().unwrap();
    assert_eq!(workbook.sheets.len(), 1);
    let sheet = workbook.sheets[0].name.clone();
    assert!(workbook.sheets[0].cells.is_empty());
    let address = xlsx_cell_vacancy_address(&snapshot, &sheet, 1, 0).unwrap();
    let part = address.worksheet.part_path.clone();
    let mut app = mount_snapshot(snapshot).await;
    let before = app.0.snapshot().unwrap();
    assert_natural(&before, &sheet, &part, false);
    dispatch(&mut app, "set-cell", Some(serde_json::json!({"sheetName": sheet, "row": 1, "column": 0, "revision": address.worksheet.revision, "value": "42", "locale": "en"}))).await;
    let after = app.0.snapshot().unwrap();
    assert_ne!(before, after);
    assert_natural(&after, &sheet, &part, true);
    dispatch(&mut app, "undo", None).await;
    assert_eq!(app.0.snapshot().unwrap(), before);
    assert_natural(&before, &sheet, &part, false);
    dispatch(&mut app, "redo", None).await;
    assert_eq!(app.0.snapshot().unwrap(), after);
    assert_natural(&after, &sheet, &part, true);
    let archive = app.0.stores.store.snapshot_pack().await.expect("profile history save");
    let mut reopened = mounted().await;
    laws::load_document(&mut reopened.0, &archive, &mut laws::fixture_identity(), reopened.1.cx()).await.expect("profile history reopen");
    assert_eq!(reopened.0.snapshot().unwrap(), after);
    dispatch(&mut reopened, "undo", None).await;
    assert_eq!(reopened.0.snapshot().unwrap(), before);
}

/// 🧮 Requests calculation through the registered profile and replays its saved history.
#[semio_framework_async_macros::async_test]
async fn mounted_profile_calculation_history_reopens() {
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::calculation_properties::plan_array_calculation_on_load;
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

    let mut snapshot = ProfileEditor::reference_birth().unwrap()().unwrap();
    let part = snapshot.workbook_part_path().unwrap();
    let root = snapshot.xml_part_mut(&part).unwrap().document.root.as_mut().unwrap();
    let XmlNode::Element { children, .. } = root else { panic!("workbook element") };
    children.retain(|child| !matches!(child, XmlNode::Element { name, .. } if name.rsplit(':').next() == Some("calcPr")));

    let mut app = mount_snapshot(snapshot).await;
    let before = app.0.snapshot().unwrap();
    let mutation = plan_array_calculation_on_load(&before).unwrap().expect("profile calculation request");
    assert!(mutation.uses_retained_package_preparation(), "retained profile calculation preparation");
    publish::publish_mutation(&mut app.0.stores.store, &mut app.1, mutation);
    let after = app.0.snapshot().unwrap();
    assert!(plan_array_calculation_on_load(&after).unwrap().is_none());

    let bytes = ProfileEditor::encode_natural_file(&after).unwrap();
    let decoded = ProfileEditor::decode_natural_file(&bytes).unwrap();
    assert_eq!(decoded.workbook_part_path().as_deref(), Some(part.as_str()));
    assert!(plan_array_calculation_on_load(&decoded).unwrap().is_none());
    let mut archive = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
    let mut xml = String::new();
    archive.by_name(&part).unwrap().read_to_string(&mut xml).unwrap();
    assert!(xml.contains(WORKSHEET_NAMESPACE) && xml.contains(r#"fullCalcOnLoad="1""#));

    dispatch(&mut app, "undo", None).await;
    assert_eq!(app.0.snapshot().unwrap(), before);
    dispatch(&mut app, "redo", None).await;
    assert_eq!(app.0.snapshot().unwrap(), after);
    let archive = app.0.stores.store.snapshot_pack().await.unwrap();
    let mut reopened = mounted().await;
    laws::load_document(&mut reopened.0, &archive, &mut laws::fixture_identity(), reopened.1.cx()).await.unwrap();
    assert_eq!(reopened.0.snapshot().unwrap(), after);
    dispatch(&mut reopened, "undo", None).await;
    assert_eq!(reopened.0.snapshot().unwrap(), before);
}
