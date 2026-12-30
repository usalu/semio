"""📦 Check worksheet removal's slot construction and inverse ordering."""

import io
import json
import pathlib
import subprocess
import sys
import tempfile

import openpyxl
import xlsxwriter

ticket = pathlib.Path(__file__).parent
base = pathlib.Path(sys.argv[1])
mutations = base / "🧬️schema/🧬️mutations"
fixture = json.loads((mutations / "🧪️tests/🔬️unit/worksheet-removal-roundtrip.json").read_text())

output = io.BytesIO()
with xlsxwriter.Workbook(output, {"in_memory": True}) as writer:
    data, temporary, totals = (writer.add_worksheet(name) for name in fixture["sheets"])
    data.write("A1", fixture["sourceCell"])
    for row in range(fixture["temporaryRows"]):
        temporary.write(row, 0, row + 1)
    totals.write_formula("A1", "=" + fixture["formula"], None, fixture["result"])
payload = output.getvalue()
assert openpyxl.load_workbook(io.BytesIO(payload), data_only=True)["Totals"]["A1"].value == fixture["result"]
workbook = openpyxl.load_workbook(io.BytesIO(payload))
assert workbook[fixture["removed"]].max_row == fixture["temporaryRows"]
workbook.remove(workbook[fixture["removed"]])
removed = io.BytesIO()
workbook.save(removed)
after = openpyxl.load_workbook(io.BytesIO(removed.getvalue()))
assert after.sheetnames == fixture["surviving"]
assert after["Totals"]["A1"].value == "=" + fixture["formula"]

canonical = (mutations / "🧭️canonical-edit/🦀️.rs").read_text()
canonical = canonical[canonical.index("pub(super) fn remove_sheet_plan"):]
start = canonical.index("    let inverse = if make_inverse")
structural = canonical[start:canonical.index("    let owners", start)]
recalc = (mutations / "🧮️recalculation/🦀️.rs").read_text()
followups = recalc[recalc.index("fn append_sheet_followup"):recalc.index("fn sheet_run")]
append = next(line for line in followups.splitlines() if "inverse_groups.push(undo)" in line)
flatten = next(line for line in recalc.splitlines() if "let followup_inverse = inverse_groups" in line)
support = r"""
use std::sync::atomic::{AtomicUsize, Ordering};
static COPIED_CELLS: AtomicUsize = AtomicUsize::new(0);

struct Cells(Vec<u32>);
impl Clone for Cells {
    fn clone(&self) -> Self {
        COPIED_CELLS.fetch_add(self.0.len(), Ordering::Relaxed);
        Self(self.0.clone())
    }
}
enum XmlNode { Element { attrs: Vec<String> }, Other }
enum XlsxMutation { InsertSheet(insert_sheet::InsertSheet) }
struct XlsxSheet { name: String, cells: Vec<u32> }
struct Entry { physical: usize }
struct Sheets { children: Vec<XmlNode> }
struct Part { content_type: String, document: Cells }
struct Package;
impl Package { fn relationships_for(&self, _: &str) -> &[String] { &[] } }
struct Snapshot { opc: Package }

mod insert_sheet {
    use super::*;
    pub struct XlsxSheetPlacement {
        pub sheet_child_index: usize, pub relationship_index: usize, pub part_index: usize,
        pub override_index: Option<usize>, pub override_content_type: Option<String>, pub owner_index: Option<usize>,
    }
    pub struct XlsxSheetSlot {
        pub attrs: Vec<String>, pub relationship: String, pub part_path: String, pub content_type: String,
        pub document: Cells, pub part_relationships: Vec<String>, pub workbook_metadata: Vec<String>,
        pub placement: Option<XlsxSheetPlacement>,
    }
    pub struct InsertSheet { pub sheet: XlsxSheet, pub index: Option<usize>, pub slot: Option<XlsxSheetSlot> }
}

fn structural(make_inverse: bool, rows: u32) -> Vec<XlsxMutation> {
    let name = "Temporary";
    let entry = Entry { physical: 0 };
    let sheets = Sheets { children: vec![XmlNode::Element { attrs: vec!["sheetId=2".into()] }] };
    let relationship = "rId2".to_string();
    let worksheet_path = "xl/worksheets/sheet2.xml".to_string();
    let part = Part { content_type: "worksheet".into(), document: Cells((1..=rows).collect()) };
    let snapshot = Snapshot { opc: Package };
    let restore_metadata = vec!["view".into()];
    let (relationship_at, part_at, logical) = (1, 2, 1);
    let overrides = [("path", String::from("mime"))];
    let (override_index, owner_at) = (Some(0), None);
"""
verification = r"""
    inverse
}

fn main() {
    let rows = ROWS;
    assert!(structural(false, rows).is_empty());
    assert_eq!(COPIED_CELLS.load(Ordering::Relaxed), 0);
    let inverse = structural(true, rows);
    assert_eq!(COPIED_CELLS.load(Ordering::Relaxed), rows as usize);
    let [XlsxMutation::InsertSheet(insert)] = inverse.as_slice() else { panic!("exact inverse should restore one sheet") };
    assert_eq!(insert.sheet.name, "Temporary");
    assert_eq!(insert.index, Some(1));
    let slot = insert.slot.as_ref().unwrap();
    assert_eq!(slot.document.0.last(), Some(&rows));
    assert_eq!(slot.workbook_metadata, ["view"]);

    let mut previous = Vec::new();
    let mut inverse_groups = Vec::new();
    for undo in [vec![11, 12], vec![], vec![21], vec![31, 32, 33]] {
        previous.splice(0..0, undo.clone());
        APPEND
    }
    FLATTEN
    let followup_inverse: Vec<i32> = followup_inverse;
    assert_eq!(followup_inverse, previous);
}
"""
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = pathlib.Path(scratch) / "probe.rs"
    tail = verification.replace("ROWS", str(fixture["temporaryRows"])).replace("APPEND", append).replace("FLATTEN", flatten)
    path.write_text(support + structural + tail)
    binary = path.parent / "probe"
    subprocess.run([rustc, "--edition=2021", "-A", "dead_code", str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("Actual inverse slot copied zero cells forward and all cells for undo; follow-up order and independent XLSX fixture matched")
