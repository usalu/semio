"""📋 Compile the live clipboard coordinator against lightweight planner test types."""

import os
from pathlib import Path
import re
import subprocess


ROOT = Path(__file__).resolve().parent
CLIPBOARD = Path.cwd() / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🦀️.rs"
STUBS = r'''
use std::collections::BTreeMap;
type Fault = String;
const XLSX_MAX_COLUMN: u32 = 16383;
#[derive(Clone, Debug)]
struct Group { first_row: u32, first_col: u32, last_row: u32, last_col: u32 }
impl Group {
    fn is_single(&self) -> bool { self.first_row == self.last_row && self.first_col == self.last_col }
    fn contains(&self, row: u32, col: u32) -> bool {
        (self.first_row..=self.last_row).contains(&row) && (self.first_col..=self.last_col).contains(&col)
    }
}
#[derive(Clone)]
struct XlsxSnapshot { groups: Vec<Group> }
struct Worksheet { part_path: String }
#[derive(Debug)]
struct ArrayCellValue { row: u32, column: u32, value: String }
struct ReplaceArrayCells {
    worksheet: Worksheet,
    first_row: u32, first_col: u32, last_row: u32, last_col: u32,
    cells: Vec<ArrayCellValue>, restore: Option<()>,
}
enum XlsxMutation { ReplaceArrayCells(ReplaceArrayCells), Ordinary(u32, u32, String) }
fn xlsx_worksheet_address(_: &XlsxSnapshot, _: &str) -> Result<Worksheet, String> { Ok(Worksheet {part_path: "sheet".into()}) }
fn xlsx_array_groups_in_part(s: &XlsxSnapshot, _: &str) -> Result<Vec<Group>, String> { Ok(s.groups.clone()) }
fn xlsx_partial_array_fault(_: Option<()>) -> Fault { "partial array".into() }
fn xlsx_cell_target_revision(_: &XlsxSnapshot, _: &str, _: u32, _: u32) -> Result<String, String> { Ok("bound".into()) }
fn parse_xlsx_cell_value(s: &str, _: Option<()>) -> String { s.into() }
fn xlsx_set_cell_plan(_: &XlsxSnapshot, _: &str, row: u32, col: u32, _: &str, text: &str, _: Option<()>, _: &str) -> Result<Vec<XlsxMutation>, Fault> {
    Ok(vec![XlsxMutation::Ordinary(row, col, text.into())])
}
fn apply_checked(_: &mut XlsxSnapshot, _: &XlsxMutation) -> Option<()> { Some(()) }
fn xlsx_with_recalculated_caches(_: &XlsxSnapshot, planned: Vec<XlsxMutation>) -> Vec<XlsxMutation> { planned }
'''

SCENARIOS = r'''
fn main() {
    let multi = Group { first_row: 2, first_col: 1, last_row: 4, last_col: 1 };
    let single = Group { first_row: 2, first_col: 3, last_row: 2, last_col: 3 };
    let snapshot = XlsxSnapshot { groups: vec![multi, single] };
    let selected = Range { sheet: "Sheet1", top: 2, left: 1, bottom: 4, right: 1 };
    let cut = write(&snapshot, "Sheet1", [(2, 1, String::new()), (4, 1, String::new())], Some(&selected), "xlsx").unwrap();
    let [XlsxMutation::ReplaceArrayCells(cleared)] = cut.as_slice() else { panic!("whole sparse cut must be one aggregate operation") };
    assert_eq!((cleared.first_row, cleared.first_col, cleared.last_row, cleared.last_col), (2,1,4,1));
    assert_eq!(cleared.cells.iter().map(|c| (c.row,c.column,c.value.as_str())).collect::<Vec<_>>(), vec![(2,1,""),(3,1,""),(4,1,"")]);
    let replacement = [(2, 1, "10".into()), (3, 1, "20".into()), (4, 1, "30".into()), (2, 3, "singleton".into())];
    let result = write(&snapshot, "Sheet1", replacement, None, "xlsx").unwrap();
    let [XlsxMutation::ReplaceArrayCells(pasted), XlsxMutation::Ordinary(2, 3, value)] = result.as_slice() else { panic!("complete paste must produce the group plus ordinary edits") };
    assert_eq!(pasted.cells.iter().map(|c| c.value.as_str()).collect::<Vec<_>>(), vec!["10","20","30"]);
    assert_eq!(value, "singleton");
    assert!(matches!(write(&snapshot, "Sheet1", [(3, 1, "10".into())], None, "xlsx"), Err(message) if message == "partial array"));
    let partial = Range { bottom: 3, ..selected };
    assert!(matches!(write(&snapshot, "Sheet1", [], Some(&partial), "xlsx"), Err(message) if message == "partial array"));
    println!("Sparse full cut, mixed full paste and partial refusal passed");
}
'''


def main():
    """🧪 Exercise clipboard coverage and mutation routing in isolation."""
    source = CLIPBOARD.read_text(encoding="utf-8")
    grid = source[source.index("struct Range<'a>"):source.index("fn range(ids")]
    write = re.search(r"^fn write\(snapshot:.*?^\}", source, re.MULTILINE | re.DOTALL).group()
    generated = ROOT / "🗑️generated"
    harness = generated / "xlsx-array-clipboard-planning.rs"
    binary = generated / ("xlsx-array-clipboard-planning.exe" if os.name == "nt" else "xlsx-array-clipboard-planning")
    harness.write_text("#![allow(dead_code)]\n" + STUBS + grid + write + SCENARIOS, encoding="utf-8")
    subprocess.run(["rustc", "--crate-name", "xlsx_array_clipboard_planning", "--edition=2024", str(harness), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)


if __name__ == "__main__":
    main()
