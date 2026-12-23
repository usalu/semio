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
    assert_eq!(row(0), crate::standards::v1::subsets::any::io::table::VCS_RECORD_COLUMNS);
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

use crate::standards::v1::subsets::any::io::exchange::{export_vcs_file, import_vcs_file, VcsFileError, VCS_FILE_EXTENSIONS};

/// 🔮️ The third-party `csv` crate writes a table with `delimiter`.
fn third_party_table(rows: &[Vec<String>], delimiter: u8) -> Vec<u8> {
    let mut writer = csv::WriterBuilder::new().delimiter(delimiter).flexible(true).from_writer(Vec::new());
    for row in rows {
        writer.write_record(row).expect("row");
    }
    writer.into_inner().expect("table bytes")
}

/// ⚖️ LAW: the language-neutral table cases import the same from csv, tsv and xlsx.
#[test]
fn table_cases_import_by_header_and_report_by_row() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧾️table-import/🔣️.json")).expect("fixture");
    let document = |value: &serde_json::Value| semio_framework_pack_json::from_json_str::<VcsSnapshot>(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("document");
    let current = document(&fixture["current"]);
    for case in fixture["cases"].as_array().expect("cases") {
        let rows: Vec<Vec<String>> = serde_json::from_value(case["rows"].clone()).expect("rows");
        let expected = document(&case["expected"]);
        let sheet = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::XlsxTextSheet { name: "Any".into(), rows: rows.clone() };
        let workbook = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_text_xlsx(&[sheet]);
        let xlsx = semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx(&workbook).expect("xlsx");
        for (name, bytes) in [("t.csv", third_party_table(&rows, b',')), ("t.tsv", third_party_table(&rows, b'\t')), ("t.xlsx", xlsx)] {
            let (next, issues) = import_vcs_file(&current, name, &bytes).expect("import");
            assert_eq!(next, expected, "{} {name}", case["id"]);
            let found: Vec<_> = issues.iter().map(|issue| serde_json::json!([issue.code(), issue.row()])).collect();
            assert_eq!(serde_json::Value::Array(found), case["issues"], "{} {name}", case["id"]);
        }
    }
    assert_eq!(import_vcs_file(&current, "t.csv", b"owner\nx\n"), Err(VcsFileError::NoKnownColumn));
}

/// ⚖️ LAW: every exported file imports back into the same document.
#[test]
fn every_format_round_trips_as_a_file() {
    let document = VcsSnapshot { notes: "one line".into(), ..sample() };
    let current = VcsSnapshot { schema: document.schema.clone(), ..VcsSnapshot::default() };
    for format in VCS_FILE_EXTENSIONS {
        let (file, issues) = export_vcs_file(&document, format).expect("export");
        assert!(issues.is_empty(), "{format}: {issues:?}");
        assert_eq!(import_vcs_file(&current, &file.name, &file.bytes).expect("import"), (document.clone(), Vec::new()), "{format}");
    }
}

/// 🔮️ The third-party `csv` crate reads the tsv export; line breaks tsv cannot hold are reported.
#[test]
fn tsv_export_is_read_by_a_third_party_and_reports_line_breaks() {
    let (file, issues) = export_vcs_file(&sample(), "tsv").expect("tsv");
    assert_eq!(issues.iter().map(|issue| issue.code()).collect::<Vec<_>>(), ["vcs.table.control-character"]);
    let row = csv::ReaderBuilder::new().delimiter(b'\t').from_reader(file.bytes.as_slice()).records().next().expect("a value row").expect("row");
    assert_eq!((&row[1], &row[3], &row[5]), ("Release, final", "line one line two", "a;b"));
}
