use super::visit_complete_rows;
use std::io::Cursor;

/// 🧪️ Only whole lines are consumed: a put, a delete and a row without sha256 or a released row are told apart and a half written last line stays for the next read.
#[test]
fn rows_stop_at_the_last_whole_line() {
    let text = concat!(
        "{\"hlc\":\"1\",\"path\":\"a\",\"sha256\":\"x\",\"base\":\"b\",\"head\":\"h\"}\n",
        "{\"hlc\":\"2\",\"path\":\"a\",\"operation\":\"delete\"}\n",
        "{\"hlc\":\"3\",\"path\":\"a\",\"sha256\":\"x\",\"reason\":\"released\"}\n",
        "{\"hlc\":\"4\",\"path\":\"a\"}\n",
        "not json\n",
        "{\"hlc\":\"5\",\"path\":\"c\",\"sha256\":\"y\"",
    );
    let mut rows = Vec::new();
    let end = visit_complete_rows(&mut Cursor::new(text.as_bytes()), 10, |row| rows.push(row));
    let whole = text.rfind("{\"hlc\":\"5\"").unwrap() as u64;
    assert_eq!(end, 10 + whole);
    assert_eq!(rows, vec![
        ("1".to_owned(), "a".to_owned(), Some("x".to_owned()), Some("b".to_owned()), Some("h".to_owned())),
        ("2".to_owned(), "a".to_owned(), None, None, None),
    ]);
}
