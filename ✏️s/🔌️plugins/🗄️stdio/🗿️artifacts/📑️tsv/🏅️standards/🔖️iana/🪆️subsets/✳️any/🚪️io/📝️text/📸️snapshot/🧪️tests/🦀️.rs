//! 🧪️ Shared cursor vectors and independent TSV oracle.
use super::{decode_tsv, TsvCursor, TsvCursorEvent, TsvCursorStage};
use crate::standards::iana::subsets::any::schema::snapshot::LineEnding;
use serde_json::Value;
use std::sync::Arc;

#[test]
fn shared_cursor_vectors_match_snapshot_and_independent_parser() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️cursor.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap();
        let expected: Vec<Vec<String>> = serde_json::from_value(case["records"].clone()).unwrap();
        let decoded = decode_tsv(text);
        assert_eq!(decoded.records, expected, "{}", case["name"]);
        assert_eq!(decoded.line_ending, if case["lineEnding"] == "crlf" { LineEnding::Crlf } else { LineEnding::Lf });
        assert_eq!(decoded.trailing_newline, case["trailingNewline"].as_bool().unwrap());
        for grant in fixture["budgets"].as_array().unwrap() {
            let budget = grant.as_u64().unwrap() as usize;
            let mut cursor = TsvCursor::new(Arc::<str>::from(text));
            let mut rows = Vec::new();
            let mut row = Vec::new();
            loop {
                let next = cursor.advance(budget);
                assert!(next.work > 0 && next.work <= budget);
                match next.event {
                    Some(TsvCursorEvent::Field { start, end }) => row.push(cursor.source()[start..end].to_owned()),
                    Some(TsvCursorEvent::Row) => rows.push(std::mem::take(&mut row)),
                    Some(TsvCursorEvent::End { line_ending, trailing_newline }) => { assert_eq!(line_ending, decoded.line_ending); assert_eq!(trailing_newline, decoded.trailing_newline); break; }
                    None => {}
                }
            }
            assert_eq!(rows, expected, "{} budget {budget}", case["name"]);
            assert_eq!(cursor.progress().0, TsvCursorStage::Done);
        }
        if case["oracle"] == true && !text.starts_with('\u{feff}') {
            let mut reader = csv::ReaderBuilder::new().delimiter(b'\t').has_headers(false).flexible(true).quoting(false).from_reader(text.as_bytes());
            let rows: Vec<Vec<String>> = reader.records().map(|record| record.unwrap().iter().map(str::to_owned).collect()).collect();
            assert_eq!(rows, expected, "independent parser: {}", case["name"]);
        }
    }
}

#[test]
fn large_field_work_is_bounded_and_cancelable() {
    let source = format!("{}\nsecond", "雪".repeat(50_000));
    let mut cursor = TsvCursor::new(source.as_str());
    assert_eq!(cursor.advance(0).work, 0);
    let mut fields = Vec::new();
    loop {
        let next = cursor.advance(37);
        assert!(next.work > 0 && next.work <= 37);
        match next.event {
            Some(TsvCursorEvent::Field { start, end }) => fields.push(&source[start..end]),
            Some(TsvCursorEvent::End { .. }) => break,
            _ => {}
        }
    }
    assert_eq!(fields, vec![&source[..150_000], "second"]);
    let mut canceled = TsvCursor::new(source.as_str());
    assert_eq!(canceled.advance(7).event, None);
    assert_eq!(canceled.progress(), (TsvCursorStage::Detect, 7, source.len()));
}
