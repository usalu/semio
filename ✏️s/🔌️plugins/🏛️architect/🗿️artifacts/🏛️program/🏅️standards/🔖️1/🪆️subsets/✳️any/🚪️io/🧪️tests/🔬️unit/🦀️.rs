use crate::standards::v1::subsets::any::io::export::serializers::artifacts::csv::v_rfc4180::any as csv_out;
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::csv::v_rfc4180::any as csv_in;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::any as json_out;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::tsv::v_iana::any as tsv_out;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::xlsx::v_ecma_376::any as xlsx_out;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::zip::v2_0::any as zip_out;
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::tsv::v_iana::any as tsv_in;
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::xlsx::v_ecma_376::any as xlsx_in;
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::zip::v2_0::any as zip_in;
use crate::standards::v1::subsets::any::io::tables::{import_json_value, import_snapshot, register_grid, TableProblem};
use crate::standards::v1::subsets::any::schema::snapshot::{sample_plugin, ProgramSnapshot};
use semio_framework_test_fixtures::fixture_text;

static TABLE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../🚪️io/🧪️tests/🧫️fixtures/📊️registers/📊️.csv"));

/// 🔮️ The third-party `csv` reader (test-only) parses what the export writes, row for row.
#[test]
fn register_table_round_trips_through_a_third_party_reader() {
    let program = csv_in::deserialize_bytes((*TABLE).as_bytes()).expect("csv import");
    let bytes = csv_out::serialize_bytes(&program).expect("csv export");
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../🚪️io/🧪️tests/🧫️fixtures/📊️registers/🔣️.json")).expect("neutral register table");
    let mut reader = csv::Reader::from_reader(bytes.as_slice());
    let header = reader.headers().expect("header").iter().collect::<Vec<_>>();
    assert_eq!(serde_json::json!(header), fixture["header"]);
    let rows: Vec<csv::StringRecord> = reader.records().map(|r| r.expect("row")).collect();
    assert_eq!(serde_json::json!(rows.iter().map(|row| row.iter().collect::<Vec<_>>()).collect::<Vec<_>>()), fixture["rows"]);
    assert_eq!(csv_in::deserialize_bytes(&bytes).expect("re-import").stakeholders, program.stakeholders, "the registers survive a second round trip");
}

#[test]
fn a_foreign_table_is_refused_not_emptied() {
    assert!(csv_in::deserialize_bytes(b"a,b\n1,2\n").is_err());
}

/// 🗜️ Every program table as the archive export writes it: the all-fields comparison of two programs.
fn all_fields(program: &ProgramSnapshot) -> Vec<(String, Vec<u8>)> {
    zip_out::serialize(program).expect("archive").entries.into_iter().map(|entry| (entry.name, entry.data)).collect()
}

#[test]
fn unusable_rows_are_reported_by_row_number_and_the_others_imported() {
    let expected: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../🚪️io/🧪️tests/🧫️fixtures/🚫️rejected/🔣️.json")).expect("neutral diagnostics");
    let import = csv_in::import(&ProgramSnapshot::default(), fixture_text!("../../../../../🚪️io/🧪️tests/🧫️fixtures/🚫️rejected/📊️.csv").as_bytes()).expect("csv import");
    let reported: Vec<(String, Option<usize>)> = import.diagnostics.iter().map(|diagnostic| (format!("{:?}", diagnostic.problem), diagnostic.row)).collect();
    assert_eq!(serde_json::json!(reported), expected);
    assert_eq!(import.snapshot.stakeholders.len(), 1);
}

#[test]
fn a_reexported_sheet_changes_nothing_and_every_register_round_trips() {
    let program = sample_plugin();
    let (csv, _) = csv_out::export(&program).expect("csv export");
    assert!(csv_in::import(&program, csv.as_bytes()).expect("csv import").mutations.is_empty(), "an unchanged sheet is no edit");
    let (grid, _) = register_grid(&program).expect("grid");
    let imported = csv_in::import(&ProgramSnapshot::default(), csv.as_bytes()).expect("csv import").snapshot;
    assert_eq!(register_grid(&imported).expect("grid").0, grid);
}

#[test]
fn columns_map_by_name_and_merge_keeps_what_the_sheet_does_not_carry() {
    let program = sample_plugin();
    let element = program.elements[0].clone();
    let sheet = format!("name,id,register\nRenamed,{},elements\n", element.header.id);
    let import = csv_in::import(&program, sheet.as_bytes()).expect("csv import");
    assert_eq!(import.mutations.len(), 1);
    let mut expected = element;
    expected.header.name = "Renamed".into();
    assert_eq!(import.snapshot.elements[0], expected);
}

#[test]
fn tsv_is_read_by_a_third_party_and_reports_what_it_cannot_hold() {
    let mut program = sample_plugin();
    program.elements[0].header.name = "A\tB".into();
    let (tsv, diagnostics) = tsv_out::export(&program).expect("tsv export");
    assert!(diagnostics.iter().any(|diagnostic| diagnostic.problem == TableProblem::Unrepresentable));
    let mut reader = csv::ReaderBuilder::new().delimiter(b'\t').quoting(false).from_reader(tsv.as_bytes());
    assert_eq!(reader.records().map(|record| record.expect("row")).count(), register_grid(&program).expect("grid").0.len() - 1);
    let imported = tsv_in::import(&ProgramSnapshot::default(), tsv.as_bytes()).expect("tsv import").snapshot;
    assert_eq!(imported.elements[0].header.name, "A B");
}

#[test]
fn the_workbook_carries_every_field_both_ways() {
    let program = sample_plugin();
    let bytes = xlsx_out::serialize_raw_bytes(&program).expect("xlsx export");
    let unchanged = xlsx_in::import(&program, &bytes).expect("xlsx import");
    assert_eq!((unchanged.mutations.len(), unchanged.diagnostics), (0, Vec::new()));
    let imported = xlsx_in::import(&ProgramSnapshot::default(), &bytes).expect("xlsx import");
    assert_eq!(imported.diagnostics, Vec::new());
    assert_eq!(all_fields(&imported.snapshot), all_fields(&program));
}

/// 🔮️ A register sheet packaged by the third-party `zip` writer, with inline strings.
#[test]
fn a_foreign_register_workbook_is_imported() {
    use std::io::Write;
    let row = |number: usize, cells: &[&str]| format!("<row r=\"{number}\">{}</row>", cells.iter().zip('A'..).map(|(cell, column)| format!("<c r=\"{column}{number}\" t=\"inlineStr\"><is><t>{cell}</t></is></c>")).collect::<String>());
    let sheet = format!("<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData>{}{}</sheetData></worksheet>", row(1, &["register", "id", "name"]), row(2, &["stakeholders", "s1", "Owner"]));
    let parts = [
        ("[Content_Types].xml", "<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/><Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/></Types>"),
        ("_rels/.rels", "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>"),
        ("xl/workbook.xml", "<workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"><sheets><sheet name=\"Sheet1\" sheetId=\"1\" r:id=\"rId1\"/></sheets></workbook>"),
        ("xl/_rels/workbook.xml.rels", "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet1.xml\"/></Relationships>"),
        ("xl/worksheets/sheet1.xml", sheet.as_str()),
    ];
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, text) in parts {
        writer.start_file(name, zip::write::SimpleFileOptions::default()).expect("part");
        writer.write_all(text.as_bytes()).expect("part bytes");
    }
    let bytes = writer.finish().expect("workbook").into_inner();
    let import = xlsx_in::import(&ProgramSnapshot::default(), &bytes).expect("xlsx import");
    assert_eq!(import.diagnostics, Vec::new());
    assert_eq!(import.snapshot.stakeholders[0].header.name, "Owner");
}

#[test]
fn the_archive_round_trips_and_a_third_party_reads_it() {
    let program = sample_plugin();
    let bytes = zip_out::serialize_raw_bytes(&program).expect("zip export");
    assert!(zip::ZipArchive::new(std::io::Cursor::new(&bytes)).expect("third-party zip reader").len() > 1);
    let imported = zip_in::import(&ProgramSnapshot::default(), &bytes).expect("zip import");
    assert_eq!(imported.diagnostics, Vec::new());
    assert_eq!(all_fields(&imported.snapshot), all_fields(&program));
}

#[test]
fn json_and_architect_text_import_as_mutations() {
    let program = sample_plugin();
    let bytes = json_out::serialize_bytes(&program).expect("json export");
    let document: serde_json::Value = serde_json::from_slice(&bytes).expect("third-party json reader");
    assert!(document.is_object());
    let document = semio_framework_pack_json::from_json_str(std::str::from_utf8(&bytes).expect("utf-8"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("document");
    let imported = import_json_value(&ProgramSnapshot::default(), document).expect("json import");
    assert_eq!(imported.diagnostics, Vec::new());
    assert_eq!(all_fields(&imported.snapshot), all_fields(&program));
    let parsed = import_snapshot(&ProgramSnapshot::default(), &program).expect("program import");
    assert_eq!(all_fields(&parsed.snapshot), all_fields(&program));
}
