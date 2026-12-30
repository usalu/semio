#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/worksheet-part-ordinal.rs"]
mod ordinal;

use ordinal::{WorksheetPartOrdinalCursor, WorksheetPartOrdinalStatus as Status};

#[test]
fn paid_path_bytes() {
    let prefix = b"xl/worksheets/sheet";
    for (path, expected) in [("xl/worksheets/sheet1.xml", Status::Occupied(1)), ("XL/WORKSHEETS/SHEET24.XML", Status::Other), ("xl/worksheets/sheet24.xml", Status::Occupied(24)), ("xl/worksheets/sheet01.xml", Status::Other), ("xl/worksheets/sheet0.xml", Status::Other), ("xl/worksheets/sheet9.xml.rels", Status::Other), ("xl/worksheets/sheet.xml", Status::Other), ("xl/worksheets/sheet999999999999999999999999999999.xml", Status::Other)] {
        for grant in [1, 2, 7, usize::MAX] {
            let mut cursor = WorksheetPartOrdinalCursor::default();
            let mut total = 0;
            loop {
                let (spent, status) = cursor.advance(prefix, path.as_bytes(), grant);
                assert!(spent <= grant);
                total += spent;
                if status != Status::Pending { assert_eq!(status, expected); break; }
            }
            assert!(total <= path.len());
        }
    }
}
