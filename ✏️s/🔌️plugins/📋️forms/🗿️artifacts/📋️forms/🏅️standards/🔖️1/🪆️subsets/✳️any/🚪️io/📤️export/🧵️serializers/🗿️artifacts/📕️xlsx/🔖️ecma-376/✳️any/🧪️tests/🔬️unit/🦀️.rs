use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_framework_test_original_snapshot_owners::{original_grant, with_encoding};
use semio_framework_test_fixtures::fixture_text;
use std::{future::Future, task::{Context, Poll, Waker}};
use semio_framework::{io_schema::IoOutcome, io_schema::IoPayload};
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::xlsx::v_ecma_376::any::*;
use semio_s_artifact_forms_forms_snapshot::{forms_snapshot_with_state, FormsSnapshot, FORMS_DOCUMENT_SCHEMA};

/// 🔮️ The third-party `calamine` reader (test-only) opens the exported workbook: one `Questions` sheet whose cells are the
/// hand-written grid of the shared fixture.
#[test]
fn xlsx_is_a_real_workbook_of_the_shared_question_grid() {
    use calamine::Reader;
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../🚪️io/🧪️tests/🧫️fixtures/🔣️questions.json")).unwrap();
    let definition: crate::schema::definition::FormsDefinition = semio_framework_pack_json::from_json_str(&fixture["definition"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let spec = forms_snapshot_with_state(FORMS_DOCUMENT_SCHEMA.into(), "forms".into(), "1".into(), None, &definition.steps);
    let outcome = with_encoding(|owner| {
        let mut control = IoRunControl::encoding(owner.native(), original_grant());
        let children = ArchiveChildren::empty();
        let mut export = std::pin::pin!(<FormsIntoXlsx as Serializer<FormsSnapshot>>::serialize(&spec, &children, &mut control));
        let Poll::Ready(outcome) = export.as_mut().poll(&mut Context::from_waker(Waker::noop())) else { panic!("xlsx export is ready") };
        outcome
    }).expect("xlsx");
    let IoOutcome { value: IoPayload::Binary(pack), .. } = outcome else { panic!("binary") };
    let snapshot = <semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&pack).expect("xlsx pack");
    let bytes = semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx(&snapshot).expect("xlsx bytes");
    let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).expect("calamine opens the workbook");
    assert_eq!(reference.sheet_names(), ["Questions"]);
    let range = reference.worksheet_range("Questions").expect("the Questions sheet");
    let grid: Vec<Vec<String>> = serde_json::from_value(fixture["grid"].clone()).unwrap();
    assert_eq!(range.height(), grid.len());
    for (row, values) in grid.iter().enumerate() {
        for (col, value) in values.iter().enumerate() {
            assert_eq!(&range.get_value((row as u32, col as u32)).map(|cell| cell.to_string()).unwrap_or_default(), value, "row {row} column {col}");
        }
    }
}
