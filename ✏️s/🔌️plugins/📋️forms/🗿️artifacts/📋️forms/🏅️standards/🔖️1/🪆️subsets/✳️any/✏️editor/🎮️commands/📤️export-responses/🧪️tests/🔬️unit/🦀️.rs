use crate::editor::forms::commands::export_responses::workbook;
use semio_framework_test_fixtures::fixture_text;

/// 🔮️ `calamine` (test-only) opens the response workbook and reads the hand-written rows of the shared export fixture.
#[test]
fn response_workbook_holds_the_shared_rows_as_text() {
    use calamine::Reader;
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🚪️io/📝️text/📸️snapshot/📨️response/📤️export/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let rows: Vec<Vec<String>> = serde_json::from_value(fixture["parts"]["rows"].clone()).unwrap();
    let mut book: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(workbook(&rows).expect("workbook"))).expect("calamine opens the workbook");
    assert_eq!(book.sheet_names(), ["Responses"]);
    let range = book.worksheet_range("Responses").expect("the Responses sheet");
    for (row, values) in rows.iter().enumerate() {
        for (column, value) in values.iter().enumerate() {
            assert_eq!(&range.get_value((row as u32, column as u32)).map(|cell| cell.to_string()).unwrap_or_default(), value, "row {row} column {column}");
        }
    }
    let formulas = book.worksheet_formula("Responses").expect("formulas");
    assert!(formulas.used_cells().all(|(_, _, formula)| formula.is_empty()), "no cell runs as a formula");
}
