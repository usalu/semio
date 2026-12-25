use super::*;
use semio_s_artifact_forms_forms_snapshot::forms_snapshot_with_state;

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("fixture json")
}

fn typed<T: FromValue>(value: &serde_json::Value) -> T {
    from_json_str(&value.to_string(), JsonMemberPolicy::Reject).expect("typed fixture")
}

fn document() -> FormsSnapshot {
    let fixture = fixture();
    let mut snapshot = forms_snapshot_with_state("forms.form".into(), "survey".into(), "1".into(), Some(typed(&fixture["title"])), &typed::<Vec<FormStep>>(&fixture["steps"]));
    snapshot.responses = typed(&fixture["responses"]);
    snapshot
}

fn empty() -> FormsSnapshot {
    forms_snapshot_with_state("forms.form".into(), "survey".into(), "1".into(), None, &[])
}

fn grid(value: &serde_json::Value) -> Vec<Vec<String>> {
    serde_json::from_value(value.clone()).expect("grid")
}

/// 🔮️ The third-party `csv` reader (test-only) as the independent view of a delimited file.
fn oracle_grid(bytes: &[u8], delimiter: u8) -> Vec<Vec<String>> {
    let mut reader = csv::ReaderBuilder::new().has_headers(false).delimiter(delimiter).quoting(delimiter == b',').from_reader(bytes);
    reader.records().map(|record| record.expect("record").iter().map(str::to_string).collect()).collect()
}

fn oracle_csv(rows: &[Vec<String>]) -> Vec<u8> {
    let mut writer = csv::Writer::from_writer(Vec::new());
    rows.iter().for_each(|row| writer.write_record(row).expect("row"));
    writer.into_inner().expect("bytes")
}

fn rows_of(merged: &Merged) -> Vec<usize> {
    let mut rows: Vec<usize> = merged.issues.iter().map(|issue| issue.en.split("row ").nth(1).and_then(|rest| rest.split(':').next()).and_then(|row| row.parse().ok()).expect("row number")).collect();
    rows.sort_unstable();
    rows
}

#[test]
fn definition_csv_is_read_by_a_third_party_reader() {
    let (file, issues) = export_file(&document(), "csv", None).expect("csv");
    assert!(issues.is_empty());
    assert_eq!(file.name, "survey.definition.csv");
    let grid = oracle_grid(&file.bytes, b',');
    assert_eq!(grid[0], self::grid(&serde_json::json!([fixture()["definitionHeader"]]))[0]);
    let keys: Vec<Vec<String>> = grid[1..].iter().map(|row| vec![row[0].clone(), row[3].clone()]).collect();
    assert_eq!(keys, self::grid(&fixture()["definitionKeys"]));
    assert_eq!(grid, definition_rows(&document()));
}

#[test]
fn responses_csv_holds_one_row_per_response() {
    let (file, _) = export_file(&document(), "csv", Some("responses")).expect("csv");
    assert_eq!(oracle_grid(&file.bytes, b','), grid(&fixture()["responsesGrid"]));
}

#[test]
fn tsv_reports_the_line_break_it_cannot_hold() {
    let (file, issues) = export_file(&document(), "tsv", Some("responses")).expect("tsv");
    assert_eq!(issues.len(), 1);
    assert_eq!(oracle_grid(&file.bytes, b'\t')[1][3], "Grace, \"G\" Hopper");
}

#[test]
fn xlsx_holds_both_tables_as_a_third_party_reader_sees_them() {
    use calamine::Reader;
    let (file, _) = export_file(&document(), "xlsx", None).expect("xlsx");
    let mut workbook: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(file.bytes)).expect("workbook");
    assert_eq!(workbook.sheet_names(), [DEFINITION_SHEET, RESPONSES_SHEET]);
    for (sheet, rows) in [(DEFINITION_SHEET, definition_rows(&document())), (RESPONSES_SHEET, response_table(&document()).0)] {
        let range = workbook.worksheet_range(sheet).expect("sheet");
        for (row, values) in rows.iter().enumerate() {
            for (column, value) in values.iter().enumerate() {
                assert_eq!(&range.get_value((row as u32, column as u32)).map(ToString::to_string).unwrap_or_default(), value, "{sheet} {row} {column}");
            }
        }
    }
}

#[test]
fn every_whole_document_format_round_trips_into_an_empty_form() {
    for format in ["xlsx", "json", "zip"] {
        let (file, _) = export_file(&document(), format, None).expect(format);
        let merged = import_file(&empty(), &file.name, &file.bytes).expect(format);
        assert_eq!(merged.steps, document().definition.steps, "{format}");
        assert_eq!(merged.responses, document().responses, "{format}");
        assert!(merged.issues.is_empty(), "{format}: {:?}", merged.issues);
    }
}

#[test]
fn delimited_tables_round_trip_and_importing_twice_changes_nothing() {
    for format in ["csv", "tsv"] {
        let (file, _) = export_file(&document(), format, None).expect(format);
        let merged = import_file(&empty(), &file.name, &file.bytes).expect(format);
        assert_eq!(merged.steps, document().definition.steps, "{format}");
        let again = import_file(&document(), &file.name, &file.bytes).expect(format);
        assert_eq!((again.steps, again.responses.len(), again.issues.len()), (document().definition.steps, 0, 0), "{format}");
    }
}

#[test]
fn a_third_party_written_definition_merges_by_id_and_keeps_what_it_does_not_carry() {
    let edit = fixture()["edit"].clone();
    let merged = import_file(&document(), "edit.csv", &oracle_csv(&grid(&edit["definition"]))).expect("merge");
    let order: Vec<(String, Vec<String>)> = merged.steps.iter().map(|step| (step.id.clone(), step.blocks.iter().map(|block| block.id.clone()).collect())).collect();
    assert_eq!(order, serde_json::from_value::<Vec<(String, Vec<String>)>>(edit["steps"].clone()).expect("steps"));
    let color = merged.steps.iter().flat_map(|step| &step.blocks).find(|block| block.id == "color").expect("color");
    let before = document().definition.steps[0].blocks[2].clone();
    assert_eq!(color, &before);
    assert_eq!(merged.steps[0].title, "About you");
    assert_eq!(rows_of(&merged), serde_json::from_value::<Vec<usize>>(edit["issueRows"].clone()).expect("rows"));
    assert!(merged.issues.iter().all(|issue| issue.de.contains("Zeile")));
}

#[test]
fn responses_are_added_by_id_and_stored_submissions_stay_as_they_are() {
    let case = fixture()["answers"].clone();
    let merged = import_file(&document(), "answers.csv", &oracle_csv(&grid(&case["rows"]))).expect("merge");
    assert_eq!(merged.responses.iter().map(|response| response.id.clone()).collect::<Vec<_>>(), serde_json::from_value::<Vec<String>>(case["added"].clone()).expect("added"));
    assert_eq!(merged.responses[0].answers.len(), 2);
    assert_eq!(rows_of(&merged), serde_json::from_value::<Vec<usize>>(case["issueRows"].clone()).expect("rows"));
    assert_eq!(merged.steps, document().definition.steps);
}

#[test]
fn a_file_that_is_no_table_is_refused_or_reported() {
    assert!(import_file(&document(), "form.pdf", b"x").is_err());
    assert_eq!(import_file(&document(), "x.csv", b"a,b\r\n1,2\r\n").expect("merge").issues.len(), 1);
}

#[test]
fn a_cell_that_would_run_as_a_formula_is_written_neutralised_and_reads_back() {
    let cases: Vec<(String, String)> = serde_json::from_value(fixture()["formulas"].clone()).expect("formulas");
    for (plain, written) in &cases {
        assert_eq!(&guard_cell(plain.clone()), written, "{plain:?}");
        assert_eq!(unguard_cell(written), plain, "{written:?}");
    }
    let mut snapshot = document();
    snapshot.definition.steps[0].title = "=HYPERLINK(\"x\")".into();
    snapshot.responses[0].answers[0].value = DslValue::String("@SUM(1)".into());
    for (table, row, column, expected) in [("definition", 1, 1, "'=HYPERLINK(\"x\")"), ("responses", 1, 3, "'@SUM(1)")] {
        let (file, _) = export_file(&snapshot, "csv", Some(table)).expect("csv");
        assert_eq!(oracle_grid(&file.bytes, b',')[row][column], expected);
    }
    let (file, _) = export_file(&snapshot, "xlsx", None).expect("xlsx");
    let merged = import_file(&empty(), &file.name, &file.bytes).expect("merge");
    assert_eq!(merged.steps, snapshot.definition.steps);
    assert_eq!(merged.responses, snapshot.responses);
}

#[test]
fn answer_files_merge_as_the_shared_fixtures_say() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../🔗️sharing/🧫️fixtures/🔣️answers.json")).expect("fixtures");
    for case in cases.as_array().expect("cases") {
        let mut base = empty();
        base.responses = typed(&case["held"]);
        let file = case["file"].as_str().expect("file");
        if case["refused"].as_bool() == Some(true) {
            assert!(answer_file(file).is_none_or(|read| read.is_err()), "{}", case["name"]);
            continue;
        }
        let merged = import_file(&base, "answers.json", file.as_bytes()).expect("merged");
        assert_eq!(serde_json::json!(merged.responses.iter().map(|response| &response.id).collect::<Vec<_>>()), case["added"], "{}", case["name"]);
        assert_eq!(merged.issues.len(), case["conflicting"].as_array().expect("conflicting").len(), "{}", case["name"]);
    }
}
