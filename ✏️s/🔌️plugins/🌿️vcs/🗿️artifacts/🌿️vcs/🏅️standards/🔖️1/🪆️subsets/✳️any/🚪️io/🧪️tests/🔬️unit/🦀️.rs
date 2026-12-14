use crate::standards::v1::subsets::any::io::export::serializers::artifacts::{csv::v_rfc4180::any::VcsIntoCsv, xlsx::v_ecma_376::any::VcsIntoXlsx, zip::v2_0::any::VcsIntoZip};
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::{csv::v_rfc4180::any::CsvIntoVcs, xlsx::v_ecma_376::any::XlsxIntoVcs, zip::v2_0::any::ZipIntoVcs};
use crate::VcsSnapshot;
use semio_os_kernel::io::io_mechanism::{Deserializer, Serializer};
use semio_framework::io_schema::IoPayload;
use std::io::Read;

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn sample() -> VcsSnapshot {
    VcsSnapshot { schema: "vcs.demo".into(), title: "Release, final".into(), counter: 42, notes: "line one\nline two".into(), status: "open".into(), tags: vec!["a".into(), "b".into()] }
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn binary(payload: &IoPayload) -> &[u8] {
    let IoPayload::Binary(bytes) = payload else { panic!("binary payload") };
    bytes
}

/// 🔮️ The third-party `csv` reader (test-only) parses the one-record table.
#[semio_framework_async_macros::async_test]
async fn csv_round_trips_and_a_third_party_reader_agrees() {
    let payload = semio_framework_test_original_snapshot_owners::with_encoding(|owner| semio_framework_async::poll::resolve_ready(VcsIntoCsv::serialize(&sample(), &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), &mut semio_os_kernel::io::io_mechanism::IoRunControl::encoding(owner.native(), semio_framework_test_original_snapshot_owners::original_grant())))).expect("csv").value;
    let text = semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::encode_csv(&<semio_s_artifact_stdio_csv::CsvSnapshot as pack::snapshot::ArtifactPack>::decode_pack(binary(&payload)).expect("pack"));
    let mut reader = csv::Reader::from_reader(text.as_bytes());
    let row = reader.records().next().expect("a value row").expect("row");
    assert_eq!((&row[1], &row[2], &row[3], &row[5]), ("Release, final", "42", "line one\nline two", "a;b"));
    assert_eq!(semio_framework_test_original_snapshot_owners::with_decoding(|owner| semio_framework_async::poll::resolve_ready(CsvIntoVcs::deserialize(&payload, &mut semio_os_kernel::io::io_mechanism::IoRunControl::decoding(owner.native(), semio_framework_test_original_snapshot_owners::original_grant())))).expect("csv back").value, sample());
}

/// 🔮️ The third-party `calamine` reader (test-only) opens the exported workbook: one `Vcs` sheet, the header row and the
/// values row beneath it from column A.
#[semio_framework_async_macros::async_test]
async fn xlsx_round_trips_and_a_third_party_reader_agrees() {
    use calamine::Reader;
    let payload = semio_framework_test_original_snapshot_owners::with_encoding(|owner| semio_framework_async::poll::resolve_ready(VcsIntoXlsx::serialize(&sample(), &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), &mut semio_os_kernel::io::io_mechanism::IoRunControl::encoding(owner.native(), semio_framework_test_original_snapshot_owners::original_grant())))).expect("xlsx").value;
    let snapshot = <semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot as pack::snapshot::ArtifactPack>::decode_pack(binary(&payload)).expect("pack");
    let bytes = semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx(&snapshot).expect("xlsx bytes");
    let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).expect("calamine opens the workbook");
    assert_eq!(reference.sheet_names(), ["Vcs"]);
    let range = reference.worksheet_range("Vcs").expect("the Vcs sheet");
    let row = |at: u32| (0..6).map(|col| range.get_value((at, col)).map(|value| value.to_string()).unwrap_or_default()).collect::<Vec<_>>();
    assert_eq!(row(0), crate::standards::v1::subsets::any::io::VCS_RECORD_COLUMNS);
    assert_eq!(row(1), ["vcs.demo", "Release, final", "42", "line one\nline two", "open", "a;b"]);
    assert_eq!(semio_framework_test_original_snapshot_owners::with_decoding(|owner| semio_framework_async::poll::resolve_ready(XlsxIntoVcs::deserialize(&payload, &mut semio_os_kernel::io::io_mechanism::IoRunControl::decoding(owner.native(), semio_framework_test_original_snapshot_owners::original_grant())))).expect("xlsx back").value, sample());
}

/// 🔮️ The third-party `zip` reader (test-only) opens the document archive.
#[semio_framework_async_macros::async_test]
async fn zip_is_a_real_archive_of_the_exact_document() {
    let payload = semio_framework_test_original_snapshot_owners::with_encoding(|owner| semio_framework_async::poll::resolve_ready(VcsIntoZip::serialize(&sample(), &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), &mut semio_os_kernel::io::io_mechanism::IoRunControl::encoding(owner.native(), semio_framework_test_original_snapshot_owners::original_grant())))).expect("zip").value;
    let bytes = semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::encode_zip(&<semio_s_artifact_stdio_zip::ZipSnapshot as pack::snapshot::ArtifactPack>::decode_pack(binary(&payload)).expect("pack")).expect("zip bytes");
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("the zip crate opens the archive");
    let mut member = String::new();
    archive.by_name(&semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::document_archive_member::<VcsSnapshot>()).expect("dsl member").read_to_string(&mut member).expect("utf-8");
    assert_eq!(member, <VcsSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&sample()));
    assert_eq!(semio_framework_test_original_snapshot_owners::with_decoding(|owner| semio_framework_async::poll::resolve_ready(ZipIntoVcs::deserialize(&payload, &mut semio_os_kernel::io::io_mechanism::IoRunControl::decoding(owner.native(), semio_framework_test_original_snapshot_owners::original_grant())))).expect("zip back").value, sample());
}
