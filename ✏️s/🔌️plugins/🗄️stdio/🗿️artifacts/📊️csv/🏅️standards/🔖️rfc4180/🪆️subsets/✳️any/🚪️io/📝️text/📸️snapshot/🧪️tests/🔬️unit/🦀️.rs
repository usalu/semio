use super::{decode_csv_with, CsvCursorState, CsvParseInput, CsvRecordCursor};

const CASES: &str = include_str!("../🧫️fixtures/cursor.json");

#[test]
fn csv_cursor_obeys_shared_vectors_and_bounded_byte_grants() {
    let fixture: serde_json::Value = serde_json::from_str(CASES).expect("fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let text = case["text"].as_str().expect("text");
        let expected_rows: Vec<Vec<String>> = serde_json::from_value(case["rows"].clone()).expect("rows");
        let expected_quoted: Vec<Vec<bool>> = serde_json::from_value(case["quoted"].clone()).expect("quoted");
        let full = decode_csv_with(text, false);
        assert_eq!(full.records.iter().map(|record| record.fields.iter().map(|field| field.value.clone()).collect::<Vec<_>>()).collect::<Vec<_>>(), expected_rows, "{}", case["id"]);
        assert_eq!(full.records.iter().map(|record| record.fields.iter().map(|field| field.quoted).collect::<Vec<_>>()).collect::<Vec<_>>(), expected_quoted, "{}", case["id"]);
        for width in fixture["grants"].as_array().expect("grants") {
            let width = width.as_u64().expect("grant") as usize;
            let mut cursor = CsvRecordCursor::new(CsvParseInput::Borrowed(text), text.len()).expect("input");
            assert_eq!(cursor.advance(0), CsvCursorState::Pending);
            let mut records = Vec::new();
            loop {
                let before = cursor.consumed();
                let state = cursor.advance(width);
                assert!(cursor.consumed() - before <= width);
                records.extend(cursor.take_records());
                if state == CsvCursorState::Complete { break; }
                assert_eq!(state, CsvCursorState::Pending);
            }
            assert_eq!(records, full.records, "{} grant {width}", case["id"]);
        }
        if case["oracle"].as_bool() == Some(true) {
            let mut reader = csv::ReaderBuilder::new().has_headers(false).flexible(true).from_reader(text.as_bytes());
            let rows: Vec<Vec<String>> = reader.records().map(|row| row.expect("record").iter().map(str::to_string).collect()).collect();
            assert_eq!(rows, expected_rows, "{}", case["id"]);
        }
    }
}

#[test]
fn csv_cursor_enforces_input_limit_and_discards_cancelled_output() {
    assert!(CsvRecordCursor::new(CsvParseInput::Borrowed("abcd"), 3).is_err());
    let mut cursor = CsvRecordCursor::new(CsvParseInput::Owned("a,b\nc,d".into()), 7).expect("input");
    assert_eq!(cursor.advance(3), CsvCursorState::Pending);
    cursor.cancel();
    assert_eq!(cursor.advance(8), CsvCursorState::Cancelled);
    assert!(cursor.take_records().is_empty());
}

#[test]
fn csv_cursor_owned_range_skips_prefix_without_copying_input() {
    let source = "\u{feff}\u{feff}a,é\r\n".to_string();
    let start = source.len() - source.trim_start_matches('\u{feff}').len();
    let end = source.len();
    let mut cursor = CsvRecordCursor::new_range(CsvParseInput::Owned(source.clone()), start..end, end).expect("range");
    assert_eq!(cursor.consumed(), 0);
    while cursor.advance(1) == CsvCursorState::Pending {}
    assert_eq!(cursor.take_records()[0].fields.iter().map(|field| field.value.as_str()).collect::<Vec<_>>(), ["a", "é"]);
    assert!(matches!(cursor.into_input(), CsvParseInput::Owned(input) if input == source));
    assert!(CsvRecordCursor::new_range(CsvParseInput::Borrowed("é"), 1..2, 2).is_err());
    assert!(CsvRecordCursor::new_range(CsvParseInput::Borrowed("abc"), 2..4, 3).is_err());
}
