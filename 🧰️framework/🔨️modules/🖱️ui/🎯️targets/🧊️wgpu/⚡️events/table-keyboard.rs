//! ⌨️ A text editor yields navigation only at a clean caret boundary.

#[derive(Clone, Copy)]
pub(super) struct TableKeyInput<'a> {
    pub key: &'a str,
    pub row: u32,
    pub column: u32,
    pub rows: u32,
    pub columns: u32,
    pub end: Option<(u32, u32)>,
    pub ctrl: bool,
    pub meta: bool,
    pub shift: bool,
    pub alt: bool,
    pub dirty: bool,
    pub composing: bool,
    pub caret: usize,
    pub anchor: usize,
    pub length: usize,
}

pub(super) fn table_key_target(input: TableKeyInput<'_>) -> Option<(u32, u32)> {
    let TableKeyInput { key, row, column, rows, columns, end, ctrl, meta, shift, alt, dirty, composing, caret, anchor, length } = input;
    if row >= rows || column >= columns || dirty || composing || shift || alt || caret != anchor { return None; }
    match key {
        "Home" if ctrl || meta => Some((0, 0)),
        "End" if ctrl || meta => {
            let (r, c) = end.unwrap_or((rows - 1, columns - 1));
            Some((r.min(rows - 1), c.min(columns - 1)))
        }
        _ if ctrl || meta => None,
        "ArrowUp" => Some((row.saturating_sub(1), column)),
        "ArrowDown" => Some(((row + 1).min(rows - 1), column)),
        "ArrowLeft" if caret == 0 => Some((row, column.saturating_sub(1))),
        "ArrowRight" if caret == length => Some((row, (column + 1).min(columns - 1))),
        _ => None,
    }
}

#[test]
fn caret_and_input_method_own_unfinished_edits() {
    let field = TableKeyInput { key: "ArrowRight", row: 1, column: 1, rows: 4, columns: 4, end: Some((2, 1)), ctrl: false, meta: false, shift: false, alt: false, dirty: false, composing: false, caret: 3, anchor: 3, length: 3 };
    assert_eq!(table_key_target(field), Some((1, 2)));
    assert_eq!(table_key_target(TableKeyInput { key: "ArrowLeft", ..field }), None);
    assert_eq!(table_key_target(TableKeyInput { anchor: 0, ..field }), None);
    assert_eq!(table_key_target(TableKeyInput { key: "ArrowDown", anchor: 0, ..field }), None);
    assert_eq!(table_key_target(TableKeyInput { key: "ArrowDown", dirty: true, ..field }), None);
    assert_eq!(table_key_target(TableKeyInput { key: "Home", ctrl: true, ..field }), Some((0, 0)));
    let jump = TableKeyInput { key: "End", meta: true, ..field };
    assert_eq!(table_key_target(jump), Some((2, 1)));
    assert_eq!(table_key_target(TableKeyInput { dirty: true, ..jump }), None);
    assert_eq!(table_key_target(TableKeyInput { composing: true, ..jump }), None);
}
