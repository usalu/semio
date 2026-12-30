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
fn responses_csv_keeps_the_first_value_for_a_repeated_answer_identity() {
    let mut snapshot = document();
    snapshot.responses[0].answers.push(typed(&fixture()["laterAnswer"]));
    let (file, issues) = export_file(&snapshot, "csv", Some("responses")).expect("csv with repeated identity");
    let (_, original_issues) = export_file(&document(), "csv", Some("responses")).expect("original csv");
    assert_eq!(oracle_grid(&file.bytes, b','), grid(&fixture()["responsesGrid"]));
    assert_eq!(issues.len(), original_issues.len());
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

#[test]
fn response_identity_index_preserves_order_at_scale() {
    let template = document().responses[0].clone();
    let mut base = empty();
    base.responses = (0..5_000).map(|index| FormsResponse { id: format!("held-{index}"), ..template.clone() }).collect();
    let mut incoming: Vec<_> = (0..5_000).map(|index| FormsResponse { id: format!("new-{index}"), ..template.clone() }).collect();
    incoming.push(incoming[0].clone());
    let mut conflicting = incoming[0].clone();
    conflicting.definition_version.push_str("-different");
    incoming.push(conflicting);
    let merged = TableMerge::answers(incoming).complete(&base);
    assert_eq!(merged.responses.len(), 5_000);
    assert!(merged.responses.iter().enumerate().all(|(index, response)| response.id == format!("new-{index}")));
    assert_eq!(merged.issues.len(), 1);
    assert_eq!(base.responses.first().expect("held").id, "held-0");
    assert_eq!(base.responses.last().expect("held").id, "held-4999");
}

#[test]
fn response_table_identities_keep_first_and_refuse_duplicate_rows() {
    let case = fixture()["tableIdentities"].clone();
    let rows = grid(&case["rows"]);
    let bytes = oracle_csv(&rows);
    assert_eq!(oracle_grid(&bytes, b','), rows);
    let mut base = document();
    let mut shadow = base.responses[0].clone();
    shadow.answers[0].value = DslValue::String("different".into());
    base.responses.insert(1, shadow);
    let merged = import_file(&base, "answers.csv", &bytes).expect("merge");
    assert_eq!(serde_json::json!(merged.responses.iter().map(|response| &response.id).collect::<Vec<_>>()), case["added"]);
    assert_eq!(rows_of(&merged), serde_json::from_value::<Vec<usize>>(case["issueRows"].clone()).expect("rows"));
}

#[test]
fn response_table_matches_held_ids_at_scale() {
    let template = document().responses[0].clone();
    let mut base = document();
    base.responses = (0..5_000).map(|index| FormsResponse { id: format!("held-{index}"), ..template.clone() }).collect();
    let mut rows = vec![vec!["responseId".into(), "submittedAt".into(), "name".into()]];
    rows.extend(base.responses.iter().map(|response| vec![response.id.clone(), response.submitted_at.to_string(), value_cell(&response.answers[0].value, &response.answers[0].kind)]));
    let bytes = oracle_csv(&rows);
    let merged = import_file(&base, "answers.csv", &bytes).expect("merge");
    assert!(merged.responses.is_empty());
    assert!(merged.issues.is_empty());
}

#[test]
fn response_table_parser_cursor_boundary_laws_match_the_current_owner() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/table-import-cursor.json")).expect("fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let text = case["text"].as_str().expect("text");
        let expected = grid(&case["rows"]);
        let actual = match case["format"].as_str() {
            Some("csv") => csv_grid(text),
            Some("tsv") => tsv_grid(text),
            _ => panic!("unknown fixture format"),
        };
        assert_eq!(actual, expected, "{}", case["id"]);
        if case["thirdParty"].as_bool() == Some(true) {
            assert_eq!(oracle_grid(text.trim_start_matches('\u{feff}').as_bytes(), if case["format"] == "csv" { b',' } else { b'\t' }), expected, "{}", case["id"]);
        }
    }
}

#[test]
fn retained_delimited_reader_matches_the_synchronous_import_for_shared_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/table-import-cursor.json")).expect("fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let bytes = case["text"].as_str().expect("text").as_bytes().to_vec();
        let mut base = document();
        base.responses.clear();
        let name = format!("responses.{}", case["format"].as_str().expect("format"));
        let expected = import_file(&base, &name, &bytes).expect("synchronous merge");
        if case["id"] == "csv-quoted-multiline" || case["id"] == "tsv-crlf" {
            assert!(expected.responses.iter().any(|response| response.answers.iter().any(|answer| answer.question_id == "name")));
        }
        for grant in [1, 2, 3, 7, 64] {
            let mut reader = DelimitedTableReader::new(&name, bytes.clone()).expect("reader");
            let mut turns = 0;
            loop {
                turns += 1;
                assert!(turns <= bytes.len().saturating_mul(5).saturating_add(16), "cursor stalled");
                if reader.advance(grant).expect("parse") { break; }
            }
            assert_eq!(reader.finish().expect("merge").complete(&base), expected, "{} grant {grant}", case["id"]);
        }
    }
}

#[test]
fn retained_delimited_reader_cancels_without_a_partial_merge() {
    for name in ["responses.csv", "responses.tsv"] {
        let mut reader = DelimitedTableReader::new(name, format!("responseId,name\r\nr1,\"{}\"", "x".repeat(150_000)).into_bytes()).expect("reader");
        assert!(!reader.advance(64).expect("parse"));
        reader.cancel();
        assert!(reader.advance(64).is_err());
        assert!(reader.finish().is_err());
    }
}

#[test]
fn retained_delimited_reader_preserves_invalid_utf8_and_zero_grants() {
    for name in ["table.csv", "table.tsv"] {
        let bytes = vec![0xff];
        let expected = import_file(&empty(), name, &bytes).err().expect("invalid UTF-8");
        let actual = DelimitedTableReader::new(name, bytes).err().expect("invalid UTF-8");
        assert_eq!(actual, expected);
        let mut reader = DelimitedTableReader::new(name, b"id,name\nr1,A\n".to_vec()).expect("reader");
        assert!(!reader.advance(0).expect("zero grant"));
        assert!(reader.finish().is_err());
    }
}

fn turned(base: &FormsSnapshot, name: &str, bytes: &[u8], grant: usize) -> (Merged, usize) {
    let mut merge = TableMerge::read(name, bytes).expect("read");
    let mut turns = 1;
    loop {
        if let Some(merged) = merge.advance(base, grant) {
            assert!(merge.advance(base, grant).is_none(), "a merge is handed out once");
            return (merged, turns);
        }
        turns += 1;
    }
}

#[test]
fn a_merge_in_granted_turns_keeps_the_order_the_shared_fixtures_name() {
    let fixture = fixture();
    for (rows, added, issue_rows) in [("tableIdentities", "added", "issueRows"), ("answers", "added", "issueRows")] {
        let case = &fixture[rows];
        let bytes = oracle_csv(&grid(&case["rows"]));
        for grant in [1, 7, 64, 65_536] {
            let (merged, turns) = turned(&document(), "answers.csv", &bytes, grant);
            assert_eq!(serde_json::json!(merged.responses.iter().map(|response| &response.id).collect::<Vec<_>>()), case[added], "{rows} {grant}");
            assert_eq!(rows_of(&merged), serde_json::from_value::<Vec<usize>>(case[issue_rows].clone()).expect("rows"), "{rows} {grant}");
            assert_eq!(grant == 65_536, turns == 1, "{rows} {grant}: {turns}");
        }
    }
}

#[test]
fn every_format_merges_the_same_at_every_grant() {
    let mut base = document();
    base.responses.truncate(1);
    let mut files: Vec<(String, Vec<u8>)> = vec![("edit.csv".into(), oracle_csv(&grid(&fixture()["edit"]["definition"])))];
    for format in ["csv", "tsv", "xlsx", "json", "zip"] {
        let (file, _) = export_file(&document(), format, Some("responses")).expect(format);
        files.push((file.name, file.bytes));
    }
    for (name, bytes) in &files {
        let expected = import_file(&base, name, bytes).expect(name);
        for grant in [1, 2, 3, 7, 64] {
            assert_eq!(turned(&base, name, bytes, grant).0, expected, "{name} {grant}");
        }
    }
}

#[test]
fn a_cancelled_merge_never_hands_out_a_result() {
    let case = fixture()["answers"].clone();
    let mut merge = TableMerge::read("answers.csv", &oracle_csv(&grid(&case["rows"]))).expect("read");
    assert!(merge.advance(&document(), 1).is_none());
    merge.cancel();
    assert!(merge.advance(&document(), usize::MAX).is_none());
}

/// 📋️ The label-only question tables shared with TypeScript, read by us and counted by the `csv` crate.
#[test]
fn question_tables_match_the_shared_vectors() {
    use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::csv::v_rfc4180::any::{questions_from_csv, CsvQuestionError};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔣️questions.json")).expect("question fixture");
    for table in fixture["tables"].as_array().expect("tables") {
        let text = table["csv"].as_str().expect("csv");
        let read: Vec<serde_json::Value> = questions_from_csv(text).expect("question table").iter().map(|row| serde_json::json!({ "stepId": row.step_id, "question": serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&row.question)).expect("question JSON") })).collect();
        assert_eq!(serde_json::Value::Array(read), table["questions"], "{}", table["name"]);
        let mut oracle = csv::ReaderBuilder::new().flexible(true).from_reader(text.trim_start_matches('\u{feff}').as_bytes());
        assert_eq!(oracle.records().filter(|record| record.as_ref().is_ok_and(|record| record.iter().any(|field| !field.trim().is_empty()))).count(), table["questions"].as_array().expect("questions").len(), "{}", table["name"]);
    }
    for refusal in fixture["refusals"].as_array().expect("refusals") {
        let CsvQuestionError { code, line, column } = questions_from_csv(refusal["csv"].as_str().expect("csv")).expect_err("refused");
        assert_eq!(serde_json::json!({ "csv": refusal["csv"], "code": code, "line": line, "column": column }), *refusal);
    }
}
