#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/worksheet-title.rs"]
mod title;

#[test]
fn title_cursor_resumes_and_rejects_invalid_names() {
    use title::{WorksheetTitleCursor, WorksheetTitleStep};
    for (name, valid) in [("Plan", true), ("", false), ("  ", false), ("a/b", false), ("'Plan", false), ("12345678901234567890123456789012", false), ("😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀", false)] {
        let mut cursor = WorksheetTitleCursor::default();
        let mut state = WorksheetTitleStep::Pending;
        for _ in 0..64 {
            if state != WorksheetTitleStep::Pending { break; }
            state = cursor.advance(name, 1).1;
        }
        assert_eq!(state == WorksheetTitleStep::Valid, valid, "{name:?}");
    }
}
