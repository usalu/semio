//! 🧪 Neutral indexed worksheet discovery law for the shared cursor.

use crate::sheet_target::{WorksheetDiscoveryCursor, WorksheetTargetStep};
use semio_s_artifact_stdio_xlsx_base_workbook_source::workbook_source::{WorkbookDiscoveryCursor, WorkbookSourceStep};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxSheet, XlsxWorkbook}};

#[test]
fn worksheet_cursor_resolves_neutral_sheet_order() {
    let names: Vec<_> = include_str!("../../../../🧪️tests/🧫️fixtures/📚️workbook-discovery/sheets.txt").lines().collect();
    let snapshot = build_minimal_xlsx(XlsxWorkbook {
        sheets: names.iter().map(|name| XlsxSheet { name: (*name).into(), cells: Vec::new() }).collect(),
        ..Default::default()
    });
    let mut workbook = WorkbookDiscoveryCursor::default();
    let mut workbook_path = vec![0; 1];
    let mut actual = Vec::new();
    for _ in 0..32768 {
        match workbook.status(&snapshot, &workbook_path).unwrap() {
            WorkbookSourceStep::NeedPathBytes(required) => workbook_path.resize(required, 0),
            WorkbookSourceStep::Entry => {
                let (index, name, id) = workbook.entry(&snapshot).unwrap().unwrap();
                let owner = workbook.workbook_path(&workbook_path).unwrap().unwrap();
                let mut worksheet = Some(WorksheetDiscoveryCursor::default());
                let mut path = vec![0; 1];
                for _ in 0..32768 {
                    let mut current = worksheet.take().unwrap();
                    match current.status(&snapshot, owner, &path).unwrap() {
                        WorksheetTargetStep::NeedPathBytes(required) => path.resize(required, 0),
                        WorksheetTargetStep::Ready => { worksheet = Some(current); break; },
                        WorksheetTargetStep::Progress => current.advance(&snapshot, owner, id, &mut path).unwrap(),
                        WorksheetTargetStep::Waiting => panic!("pure cursor cannot wait"),
                    }
                    worksheet = Some(current);
                }
                let current = worksheet.unwrap();
                let (_, part_path, _) = current.part(&snapshot, &path).unwrap().unwrap();
                assert!(!part_path.is_empty());
                assert_eq!(index, actual.len());
                actual.push(name.to_string());
                workbook.acknowledge(&snapshot).unwrap();
            },
            WorkbookSourceStep::Complete => break,
            WorkbookSourceStep::Progress => workbook.advance(&snapshot, &mut workbook_path).unwrap(),
            WorkbookSourceStep::Waiting => panic!("pure cursor cannot wait"),
        }
    }
    assert_eq!(workbook.status(&snapshot, &workbook_path).unwrap(), WorkbookSourceStep::Complete);
    assert_eq!(actual, names);
}
