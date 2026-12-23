use super::*;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::{csv as csv_export, tsv as tsv_export, xlsx as xlsx_export};
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::{csv as csv_import, tsv as tsv_import, xlsx as xlsx_import};
use calamine::Reader;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("tables fixture")
}

fn text_of(value: &Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), str::to_string)
}

fn table(value: &Value) -> Vec<Vec<String>> {
    value.as_array().expect("table").iter().map(|row| row.as_array().expect("row").iter().map(text_of).collect()).collect()
}

fn items(value: &Value) -> Vec<CuratedItem> {
    value.as_array().expect("curated").iter().map(|row| CuratedItem { object_id: text_of(&row[0]), count: row[1].as_u64().expect("count") as u32 }).collect()
}

fn document(curated: Vec<CuratedItem>) -> CurationSnapshot {
    let (stock, issues) = read_stock_table(&table(&fixture()["stockTable"]));
    assert_eq!(issues, Vec::new());
    crate::curation_snapshot_from_stock(&stock, curated)
}

fn authored() -> CurationSnapshot {
    document(items(&fixture()["curated"]))
}

fn applied(mut document: CurationSnapshot, decisions: Vec<CurationDecision>) -> Vec<CuratedItem> {
    for decision in decisions {
        match decision {
            CurationDecision::NoOp => {}
            CurationDecision::Create(item) => document.curated.push(item),
            CurationDecision::ChangeCount { object_id, new_count } => document.curated.iter_mut().filter(|item| item.object_id == object_id).for_each(|item| item.count = new_count),
            CurationDecision::Delete { object_id } => document.curated.retain(|item| item.object_id != object_id),
        }
    }
    document.curated
}

fn third_party_delimited(text: &str, delimiter: u8) -> Vec<Vec<String>> {
    let mut reader = ::csv::ReaderBuilder::new().delimiter(delimiter).has_headers(false).from_reader(text.as_bytes());
    reader.records().map(|record| record.expect("record").iter().map(str::to_string).collect()).collect()
}

#[test]
fn tables_of_a_document_are_the_fixture_tables() {
    assert_eq!(curated_table(&authored()), table(&fixture()["curatedTable"]));
    assert_eq!(stock_table(&authored()), (table(&fixture()["stockTable"]), Vec::new()));
}

#[test]
fn csv_export_is_the_fixture_text_and_a_third_party_reader_agrees() {
    let (text, issues) = csv_export::v_rfc4180::any::serialize(&authored());
    assert_eq!(text, fixture()["csv"].as_str().expect("csv"));
    assert_eq!(issues.iter().map(TableIssue::code).collect::<Vec<_>>(), ["sourcing.table.catalogue-left-out"]);
    assert_eq!(third_party_delimited(&text, b','), table(&fixture()["curatedTable"]));
}

#[test]
fn tsv_export_is_read_by_a_third_party_reader() {
    let (text, _) = tsv_export::iana::any::serialize(&authored());
    assert_eq!(third_party_delimited(&text, b'\t'), table(&fixture()["curatedTable"]));
}

#[test]
fn xlsx_export_holds_both_sheets_for_a_third_party_reader() {
    let (bytes, issues) = xlsx_export::v_ecma_376::any::serialize_raw_bytes(&authored()).expect("xlsx");
    assert_eq!(issues, Vec::new());
    let mut workbook: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).expect("calamine opens the workbook");
    for (sheet, expected) in [(CURATED_SHEET, "curatedTable"), (STOCK_SHEET, "stockTable")] {
        let read: Vec<Vec<String>> = workbook.worksheet_range(sheet).expect("sheet").rows().map(|row| row.iter().map(ToString::to_string).collect()).collect();
        assert_eq!(read, table(&fixture()[expected]), "{sheet}");
    }
}

#[test]
fn every_table_format_round_trips_the_curated_selection() {
    let (csv_text, _) = csv_export::v_rfc4180::any::serialize(&authored());
    let (tsv_text, _) = tsv_export::iana::any::serialize(&authored());
    let (xlsx_bytes, _) = xlsx_export::v_ecma_376::any::serialize_raw_bytes(&authored()).expect("xlsx");
    for tables in [csv_import::v_rfc4180::any::tables(&csv_text), tsv_import::iana::any::tables(&tsv_text), xlsx_import::v_ecma_376::any::tables(&xlsx_bytes).expect("xlsx")] {
        let (decisions, issues) = plan_import(&document(Vec::new()), &tables);
        assert_eq!(issues, Vec::new());
        assert_eq!(applied(document(Vec::new()), decisions), authored().curated);
    }
}

#[test]
fn an_import_merges_by_id_and_reports_every_skipped_row() {
    let tables = CurationTables { curated: table(&fixture()["import"]["table"]), stock: None, issues: Vec::new() };
    let (decisions, issues) = plan_import(&authored(), &tables);
    let expected: Vec<(String, usize)> = fixture()["import"]["issues"].as_array().expect("issues").iter().map(|row| (text_of(&row[0]), row[1].as_u64().expect("row") as usize)).collect();
    assert_eq!(issues.iter().map(|issue| (issue.code().to_string(), issue.row.expect("row"))).collect::<Vec<_>>(), expected);
    assert_eq!(applied(authored(), decisions), items(&fixture()["import"]["curated"]));
    for issue in issues {
        assert_ne!(issue.text(Locale::En), issue.text(Locale::De));
    }
}

#[test]
fn a_csv_written_by_a_third_party_writer_imports() {
    let mut writer = ::csv::Writer::from_writer(Vec::new());
    for row in table(&fixture()["curatedTable"]) {
        writer.write_record(row.iter().rev()).expect("record");
    }
    let text = String::from_utf8(writer.into_inner().expect("bytes")).expect("utf-8");
    let (decisions, issues) = plan_import(&document(Vec::new()), &csv_import::v_rfc4180::any::tables(&text));
    assert_eq!(issues, Vec::new());
    assert_eq!(applied(document(Vec::new()), decisions), authored().curated);
}
