from io import BytesIO
from pathlib import Path
import json
import subprocess
import tempfile

from openpyxl import Workbook, load_workbook
from openpyxl.utils.cell import coordinate_to_tuple

base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard")
fixture = json.loads((base / "🧪️tests/🧫️fixtures/sparse-paste-placement.json").read_text())
source = (base / "🦀️.rs").read_text()

def section(start, end):
    return source[source.index(start):source.index(end, source.index(start))]

actual = "\n".join((
    section("pub fn parse_id", "#[derive(Clone)]"),
    section("struct Range<'a>", "/// 🧭️ The direction"),
    section("fn active_worksheet", "fn active_cells"),
    section("pub fn placement_active", "fn decode_text_rows"),
)).replace("semio_plugin::app::TableCellPick", "TableCellPick").replace("semio_plugin::app::InteractionView", "InteractionView").replace("semio_plugin::FaultOrigin", "FaultOrigin")

harness = """
use std::collections::HashSet;
const XLSX_MAX_COLUMN: u32 = 16383;
const XLSX_MAX_ROW: u32 = 1048576;
const MAX_CELLS: usize = 16384;
const CELLS_DOMAIN: &str = "cells";
const CLIPBOARD_DISJOINT_SELECTION: &str = "disjoint";
const CLIPBOARD_DISJOINT_SELECTION_EN: &str = "disjoint";
#[derive(Debug)]
enum ClipboardError { EmptySelection, ParseFailed(String), Refused(Fault) }
#[derive(Debug)]
struct Fault;
enum FaultOrigin { App }
impl Fault { fn new(_: FaultOrigin, _: &str, _: &str) -> Self { Self } }
fn invalid(message: impl std::fmt::Display) -> ClipboardError { ClipboardError::ParseFailed(message.to_string()) }
#[derive(Clone, Copy)]
struct TableCellPick<'a> { scope: &'a str, row: u32, column: u32 }
impl<'a> TableCellPick<'a> { fn parse(_: &'a str) -> Option<Self> { None } }
fn column_index(letters: &str) -> Option<u32> {
    letters.bytes().try_fold(0u32, |value, digit| digit.is_ascii_uppercase().then(|| value * 26 + u32::from(digit - b'A' + 1)))?.checked_sub(1)
}
pub struct XlsxSnapshot { index: Vec<(String, String)> }
pub struct WorksheetPin;
pub struct InteractionView<'a> { selection: DomainSelection<'a> }

pub struct DomainSelection<'a> { ids: &'a [String] }
impl<'a> InteractionView<'a> {
    fn selection(&self, domain: &str) -> &DomainSelection<'a> {
        assert_eq!(domain, CELLS_DOMAIN);
        &self.selection
    }
}
fn displayed_index(_: &XlsxSnapshot, index: &[(String, String)], _: Option<&WorksheetPin>, _: &InteractionView<'_>) -> Option<usize> {
    index.len().checked_sub(1)
}
fn project_worksheet_index(snapshot: &XlsxSnapshot) -> Result<Vec<(String, String)>, &'static str> { Ok(snapshot.index.clone()) }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PastePlacement { position: Option<[f64; 3]>, anchor: PasteAnchor }
#[derive(Clone, Debug, Default, PartialEq)]
enum PasteAnchor { #[default] TopLeft, BottomRight }
fn verify(name: &str, ids: &[&str], expected: [u32; 3], error: &str) {
    let snapshot = XlsxSnapshot { index: vec![("rId1".into(), "Sheet1".into())] };
    let ids = ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();
    let view = InteractionView { selection: DomainSelection { ids: &ids } };
    let resolved = placement_active(&snapshot, None, &view, PastePlacement::default());
    assert_eq!(resolved.position, Some(expected.map(f64::from)), "{name}");
    assert_eq!(placement(&snapshot, &ids, PastePlacement::default()), resolved);
    match clipboard_rectangle(&ids).err().unwrap() {
        ClipboardError::ParseFailed(message) => assert_eq!(message, error),
        ClipboardError::Refused(_) => assert_eq!(error, "disjoint"),
        ClipboardError::EmptySelection => panic!("missing selection")
    }
    let explicit = PastePlacement { position: Some([4., 7., 0.]), anchor: PasteAnchor::BottomRight };
    assert_eq!(placement_active(&snapshot, None, &view, explicit.clone()), explicit);
    let mut mixed = ids.clone();
    mixed.insert(0, "rIdOld!A1".into());
    mixed.push("rId1!B1048577".into());
    mixed.push("rId1!XFE1".into());
    let split = InteractionView { selection: DomainSelection { ids: &mixed } };
    let second = XlsxSnapshot { index: vec![("rIdOld".into(), "Old".into()), ("rId1".into(), "Sheet1".into())] };
    assert_eq!(placement_active(&second, None, &split, PastePlacement::default()).position, Some([f64::from(expected[0]), f64::from(expected[1]), 1.]));
    let empty = InteractionView { selection: DomainSelection { ids: &mixed[..1] } };
    assert_eq!(placement_active(&second, None, &empty, PastePlacement::default()).position, Some([0., 1., 1.]));
    let [column, row, ordinal] = resolved.position.unwrap();
    println!("{column} {row} {ordinal}");
}
fn main() {
"""
checks = [
    f'verify({json.dumps(case["name"])}, &{json.dumps(case["cells"])}, {case["position"]}, {json.dumps(case["copyError"])});'
    for case in fixture
]
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as temporary:
    directory = Path(temporary)
    rust = directory / "clipboard.rs"
    rust.write_text("\n".join((actual, harness, *checks, "}")))
    binary = directory / "clipboard"
    subprocess.run(["rustc", "--edition=2024", "-A", "dead_code", "-o", binary, rust], check=True)
    positions = subprocess.check_output([binary], text=True).splitlines()

for case, received in zip(fixture, positions, strict=True):
    points = [coordinate_to_tuple(cell.split("!", 1)[1]) for cell in case["cells"]]
    workbook = Workbook()
    sheet = workbook.active
    sheet["A1"] = "untouched origin"
    for row, column in points:
        sheet.cell(row, column, f"before {row}:{column}")
    column, row, sheet_index = map(int, received.split())
    workbook.worksheets[sheet_index].cell(row, column + 1, 42)
    payload = BytesIO()
    workbook.save(payload)
    payload.seek(0)
    saved = load_workbook(payload).active
    expected_row = min(point[0] for point in points)
    expected_column = min(point[1] for point in points)
    assert saved.cell(expected_row, expected_column).value == 42
    assert saved["A1"].value == "untouched origin"
    other_col, other_row = case["untouched"]
    assert saved.cell(other_row, other_col + 1).value == f"before {other_row}:{other_col + 1}"
print(f"Actual Rust clipboard placement and independent openpyxl output agree for {len(fixture)} sparse selections")
