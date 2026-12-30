from io import BytesIO
from pathlib import Path
import json
import subprocess
import tempfile

from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.cell_range import CellRange

base = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base")
schema = base / "🧬️schema"
inference = schema / "💡️inferences"
address = inference / "🧭️cell-address"
path = address / "🧮️array-groups/🔗️merges"
fixture = json.loads((path / "merge-coverage.json").read_text())
clipboard = base / "✏️editor/📋️clipboard"
paste = json.loads((clipboard / "🧪️tests/🧫️fixtures/merged-paste.json").read_text())

def section(source, start, end):
    return source[source.index(start):source.index(end, source.index(start))]

def trimmed(path):
    source = path.read_text()
    return source[source.index("\n"):]

name_cursor = trimmed(schema / "🗣️vocabulary/🏷️qualified-names/🦀️.rs").replace("use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;", "")
range_cursor = section((inference / "🧮️array-formula/📐️range/🦀️.rs").read_text(), "#[derive(Clone, Copy", "#[cfg(test)]")
attribute = section((address / "🦀️.rs").read_text(), "#[derive(Clone, Copy, Debug, Default)]\npub struct WorksheetAttributeCursor", "/// 📄️ Resumable selection of the first named")
merges = "mod merges {\n" + trimmed(path / "🦀️.rs") + "\n}"
actual_copy = (clipboard / "🦀️.rs").read_text()
paste_block = section(actual_copy, "    let mut entries = BTreeMap::new();\n    for (row, column, value) in proposed", "    let mut working = Cow::Borrowed(snapshot);")
mutation = """
fn preflight(merges: &[Rectangle], proposed: Vec<(u32, u32, XlsxCellValue)>) -> Result<BTreeMap<(u32, u32), XlsxCellValue>, Fault> {
""" + paste_block + """
    Ok(entries)
}
"""

harness = """
use std::collections::BTreeMap;
use merges::{worksheet_merge_ranges, covered_merge_anchor, MergeOverlapCursor};
const XLSX_MAX_COLUMN: u32 = 16383;
const XLSX_MAX_ROW: u32 = 1048576;
const OFFICE_RELATIONSHIP_NAMESPACES: [&str; 2] = ["urn:transitional:r", "urn:strict:r"];
const REGULAR: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const STRICT: &str = "http://purl.oclc.org/ooxml/spreadsheetml/main";
pub type Rectangle = (u32, u32, u32, u32);
fn rectangle_intersects(a: Rectangle, b: Rectangle) -> bool { a.0 <= b.2 && b.0 <= a.2 && a.1 <= b.3 && b.1 <= a.3 }
pub struct Attr { name: String, value: String }
pub enum XmlNode { Element { name: String, attrs: Vec<Attr>, children: Vec<XmlNode> }, Other }
#[derive(Debug, PartialEq)]
enum XlsxCellValue { Number(u32), Empty }
#[derive(Debug, PartialEq)]
struct Fault;
fn xlsx_merged_cell_fault(_: Option<()>) -> Fault { Fault }
fn xml(name: &str, attrs: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element { name: name.into(), attrs: attrs.iter().map(|(name, value)| Attr { name: (*name).into(), value: (*value).into() }).collect(), children }
}
fn worksheet(namespace: &str, ranges: &[Option<&str>], foreign: Option<&str>) -> XmlNode {
    let mut groups = Vec::new();
    if let Some(reference) = foreign {
        groups.push(xml("m:mergeCells", &[("xmlns:m", "urn:foreign")], vec![xml("m:mergeCell", &[("ref", reference)], vec![])]));
    }
    let elements = ranges.iter().map(|value| xml("m:mergeCell", &value.map(|reference| vec![("ref", reference)]).unwrap_or_default(), vec![])).collect();
    groups.push(xml("m:mergeCells", &[("xmlns:m", namespace)], elements));
    xml("worksheet", &[("xmlns", namespace)], groups)
}
fn verify(root: &XmlNode, name: &str, expected: Result<&[Rectangle], &str>, points: &[((u32, u32), Option<(u32, u32)>)]) {
    let actual = worksheet_merge_ranges(root);
    assert_eq!(actual.as_deref().map_err(|error| *error), expected, "{name}");
    if let Ok(ref ranges) = actual {
        for &((row, column), anchor) in points {
            assert_eq!(covered_merge_anchor(ranges, row, column), anchor, "{name} {row}:{column}");
        }
    }
    for grant in [1, 2, 7] {
        let target = (2, 2, 2, 2);
        let mut cursor = MergeOverlapCursor::default();
        let mut complete = false;
        for _ in 0..2048 {
            match cursor.advance(root, target, grant) {
                Ok((used, done)) => {
                    assert!(used <= grant);
                    if done {
                        let found = expected.unwrap().iter().any(|bounds| rectangle_intersects(target, *bounds));
                        assert_eq!(cursor.overlaps(), found);
                        complete = true;
                        break;
                    }
                    assert!(!cursor.overlaps());
                }
                Err(message) => {
                    assert_eq!(Err(message), expected);
                    assert!(!cursor.overlaps());
                    complete = true;
                    break;
                }
            }
        }
        assert!(complete, "{name} grant {grant}");
    }
}
fn main() {
"""
def string(value):
    return json.dumps(value, ensure_ascii=False)

def optional(value):
    return "None" if value is None else f"Some({string(value)})"

def tuple_of(values):
    return "(" + ", ".join(map(str, values)) + ")"

checks = []
for case in fixture:
    cases = ", ".join(optional(value) for value in case["ranges"])
    root = f'worksheet({"STRICT" if case.get("strict") else "REGULAR"}, &[{cases}], {optional(case.get("foreign"))})'
    expected = f'Err({string(case["error"])})' if "error" in case else "Ok(&[" + ", ".join(map(tuple_of, case["bounds"])) + "])"
    points = ", ".join(f'({tuple_of(cell["point"])}, ' + ("None" if cell["anchor"] is None else f'Some({tuple_of(cell["anchor"])})') + ")" for cell in case.get("cells", []))
    checks.append(f'verify(&{root}, {string(case["name"])}, {expected}, &[{points}]);')

ar, ac = paste["anchor"]
cr, cc = paste["covered"]
vr, vc = paste["vacant"]
replacement = paste["replacement"]
checks.append(f"""
    let merged = worksheet_merge_ranges(&worksheet(REGULAR, &[Some({string(paste["merge"])})], None)).unwrap();
    let conflict = preflight(&merged, vec![({ar}, {ac}, XlsxCellValue::Number({replacement})), ({cr}, {cc}, XlsxCellValue::Number(99))]);
    assert_eq!(conflict, Err(Fault));
    let safe = preflight(&merged, vec![({ar}, {ac}, XlsxCellValue::Number({replacement})), ({cr}, {cc}, XlsxCellValue::Empty), ({vr}, {vc}, XlsxCellValue::Empty)]).unwrap();
    assert_eq!(safe, BTreeMap::from([(({ar}, {ac}), XlsxCellValue::Number({replacement}))]));
""")
checks.append('println!("Six actual merge parser cases and clipboard overwrite preflight passed");')
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    directory = Path(work)
    rs = directory / "merge.rs"
    rs.write_text("\n".join((name_cursor, range_cursor, attribute, merges, mutation, harness, *checks, "}")))
    binary = directory / "merge"
    subprocess.run([Path.home() / ".cargo/bin/rustc", "--edition=2024", "-o", binary, rs], check=True)
    subprocess.run([binary], check=True)

for case in fixture:
    if "error" in case:
        invalid = case["ranges"][-1]
        if invalid is not None:
            try:
                CellRange(invalid)
            except ValueError:
                pass
            else:
                raise AssertionError(case["name"])
        continue
    ranges = [CellRange(reference) for reference in case["ranges"]]
    result = [[r.min_row, r.min_col - 1, r.max_row, r.max_col - 1] for r in ranges]
    assert result == case["bounds"]
    for cell in case["cells"]:
        row, column = cell["point"]
        anchors = [[r.min_row, r.min_col - 1] for r in ranges if r.min_row <= row <= r.max_row and r.min_col <= column + 1 <= r.max_col]
        assert next((anchor for anchor in anchors if anchor != cell["point"]), None) == cell["anchor"]
book = Workbook()
sheet = book.active
sheet.merge_cells(paste["merge"])
sheet.cell(ar, ac + 1, replacement)
try:
    sheet.cell(cr, cc + 1, 99)
except AttributeError:
    pass
else:
    raise AssertionError("merged child accepted a value")
stream = BytesIO()
book.save(stream)
stream.seek(0)
sheet = load_workbook(stream).active
assert sheet.cell(ar, ac + 1).value == replacement
assert sheet.cell(cr, cc + 1).value is None
assert paste["merge"] in sheet.merged_cells
print("Independent openpyxl merge bounds, inaccessible covered value and save/reopen passed")
