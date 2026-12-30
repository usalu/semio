#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/sheet-id.rs"]
mod sheet_id;
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🧭️canonical-edit/sheet-slot-identity.rs"]
mod slot;
use std::io::{self, BufRead};

fn main() {
    let (id, path, target) = slot::sheet_slot_identity("xl/workbook.xml", [1, 3].into_iter(), ["xl/worksheets/sheet2.xml"].into_iter());
    assert_eq!((id, path.as_str(), target.as_str()), (2, "xl/worksheets/sheet1.xml", "worksheets/sheet1.xml"));
    let (id, path, target) = slot::sheet_slot_identity("workbook.xml", [1].into_iter(), ["worksheets/sheet1.xml"].into_iter());
    assert_eq!((id, path.as_str(), target.as_str()), (2, "worksheets/sheet2.xml", "worksheets/sheet2.xml"));
    for line in io::stdin().lock().lines() {
        let text = line.unwrap(); let expected = text.parse::<u64>().ok();
        assert_eq!(sheet_id::parse_sheet_id(&text).ok(), expected);
        for budget in [1, 2, 7, 64] {
            let mut cursor = sheet_id::SheetIdCursor::default();
            assert_eq!(cursor.advance(&text, 0), (0, sheet_id::SheetIdStatus::Pending));
            loop {
                let (work, status) = cursor.advance(&text, budget); assert!(work <= budget);
                if status != sheet_id::SheetIdStatus::Pending {
                    assert_eq!(status, expected.map_or(sheet_id::SheetIdStatus::Invalid, sheet_id::SheetIdStatus::Value));
                    assert_eq!(cursor.advance(&text, budget), (0, status)); break;
                }
            }
        }
        println!("{}", expected.map_or_else(|| "invalid".to_string(), |value| value.to_string()));
    }
}
