use semio_s_artifact_forms_forms_archive_codecs::standards::v1::subsets::any::io::tables::{definition_rows, response_table, DEFINITION_SHEET, RESPONSES_SHEET};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_framework_test_original_snapshot_owners::{original_grant, with_encoding};
use std::{future::Future, task::{Context, Poll, Waker}};
use semio_framework::{io_schema::IoOutcome, io_schema::IoPayload};
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::xlsx::v_ecma_376::any::*;
use crate::standards::v1::subsets::any::io::text::snapshot::onboarding_example_spec;

/// 🔮️ The third-party `calamine` reader (test-only) opens the exported workbook: the `Questions` and `Responses` sheets hold
/// exactly the definition and responses tables from column A.
#[semio_framework_async_macros::async_test]
async fn xlsx_is_a_real_workbook_of_both_tables_a_third_party_reader_agrees() {
    use calamine::Reader;
    let spec = onboarding_example_spec();
    let outcome = with_encoding(|owner| {
        let mut control = IoRunControl::encoding(owner.native(), original_grant());
        let children = ArchiveChildren::empty();
        let mut export = std::pin::pin!(FormsIntoXlsx::serialize(&spec, &children, &mut control));
        let Poll::Ready(outcome) = export.as_mut().poll(&mut Context::from_waker(Waker::noop())) else { panic!("xlsx export is ready") };
        outcome
    }).expect("xlsx");
    let IoOutcome { value: IoPayload::Binary(pack), .. } = outcome else { panic!("binary") };
    let snapshot = <semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&pack).expect("xlsx pack");
    let bytes = semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx(&snapshot).expect("xlsx bytes");
    let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).expect("calamine opens the workbook");
    assert_eq!(reference.sheet_names(), [DEFINITION_SHEET, RESPONSES_SHEET]);
    for (sheet, grid) in [(DEFINITION_SHEET, definition_rows(&spec)), (RESPONSES_SHEET, response_table(&spec).0)] {
        let range = reference.worksheet_range(sheet).expect("sheet");
        for (row, values) in grid.iter().enumerate() {
            for (col, value) in values.iter().enumerate() {
                assert_eq!(&range.get_value((row as u32, col as u32)).map(|cell| cell.to_string()).unwrap_or_default(), value, "{sheet} row {row} column {col}");
            }
        }
    }
}
