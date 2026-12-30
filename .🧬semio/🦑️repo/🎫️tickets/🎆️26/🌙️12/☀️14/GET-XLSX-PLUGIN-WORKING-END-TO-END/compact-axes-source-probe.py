"""🪟 Check the live coordinate-band and row-index source against a modeled visitor."""
import json
import subprocess
import sys
from pathlib import Path

source_dir = Path(sys.argv[1])
source = (source_dir / "🦀️.rs").read_text(encoding="utf-8")
index = source[source.index("#[derive(Clone, Copy)]\nstruct WorksheetRowCheckpoint"):source.index("/// 🪟️ Worksheet metadata")]
visit = source[source.index("    pub fn visit_coordinates("):source.index("    fn visit_row_band(")]
cases = []
for case in json.loads((source_dir / "row-window.json").read_text(encoding="utf-8"))["cases"]:
    if "coordinates" not in case:
        continue
    groups = [(run.get("implicit", 1), run.get("row", 0)) for run in case["rows"]]
    groups = ", ".join(f"({count}, {row})" for count, row in groups)
    expected = ", ".join(f"({row}, {index})" for row, index in case["expected"])
    cases.append(f'check(&[{groups}], &{case["coordinates"]}, &[{expected}], {case["maxVisited"]});')

model = r"""
use std::{cell::Cell, ops::{ControlFlow, Range}};
const XLSX_MAX_ROW: u32 = 1_048_576;
const XLSX_MAX_COLUMN: u32 = 16_383;
#[derive(Debug)]
enum XlsxError { Malformed(String) }
struct XlsxCell { row: u32, col: u32 }
struct Rows { values: Vec<u32>, visits: Cell<usize> }
struct PreparedWorksheet<'a> {
    root: &'a Rows,
    path: String,
    shared_strings: Vec<String>,
    masters: (),
    row_index: WorksheetRowIndex,
}
fn visit_projected_cells(
    root: &Rows, _: &str, _: usize, _: &(), start: (usize, Option<u32>),
    mut rows: impl FnMut(usize, u32) -> ControlFlow<(), bool>,
    mut selects: impl FnMut(u32, u32) -> bool, unique: bool,
    mut visit: impl FnMut(XlsxCell, [usize; 3]),
) -> Result<(), XlsxError> {
    assert!(unique);
    let mut seen = std::collections::BTreeSet::new();
    for (index, &row) in root.values.iter().enumerate().skip(start.0) {
        root.visits.set(root.visits.get() + 1);
        match rows(index, row) {
            ControlFlow::Break(()) => break,
            ControlFlow::Continue(true) if selects(row, 0) && seen.insert(row) => {
                visit(XlsxCell { row, col: 0 }, [0, index, 0]);
            }
            ControlFlow::Continue(_) => (),
        }
    }
    Ok(())
}
fn check(groups: &[(usize, u32)], offsets: &[usize], expected: &[(u32, usize)], max_visits: usize) {
    let mut values = Vec::new();
    let mut previous = 0;
    for &(count, row) in groups {
        for _ in 0..count {
            previous = if row == 0 { previous + 1 } else { row };
            values.push(previous);
        }
    }
    let root = Rows { values, visits: Cell::new(0) };
    let mut row_index = WorksheetRowIndex::new();
    for (index, &row) in root.values.iter().enumerate() {
        row_index.observe(index, row);
    }
    let prepared = PreparedWorksheet { root: &root, path: String::new(), shared_strings: vec![], masters: (), row_index };
    let mut cells = Vec::new();
    prepared.visit_coordinates(offsets, &[0], offsets.len(), |cell, path| {
        assert_eq!(cell.col, 0);
        cells.push((cell.row, path[1]));
    }).unwrap();
    assert_eq!(cells, expected);
    assert!(root.visits.get() <= max_visits, "{} visits exceeds {max_visits}", root.visits.get());
    let refused = prepared.visit_coordinates(&[2, 1], &[0], 2, |_, _| unreachable!());
    assert!(matches!(refused, Err(XlsxError::Malformed(detail)) if detail.contains("coordinates")));
    assert!(prepared.visit_coordinates(offsets, &[0], 0, |_, _| unreachable!()).is_err());
    prepared.visit_coordinates(&[], &[0], 0, |_, _| unreachable!()).unwrap();
}
"""
directory = Path(__file__).parent / "🗑️generated"
directory.mkdir(exist_ok=True)
generated = directory / "compact-axes-probe.rs"
binary = directory / "compact-axes-probe"
generated.write_text(model + index + "impl PreparedWorksheet<'_> {\n" + visit + "}\nfn main() {\n" + "\n".join(cases) + "\n}\n", encoding="utf-8")
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
subprocess.run([rustc, "--edition=2024", "-o", binary, generated], check=True)
subprocess.run([binary], check=True)
print(f"{len(cases)} actual coordinate-source cases passed with the modeled worksheet visitor")
