"""🧪 Verify staged XLSX inverse rows against live authored order and source authority."""
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
patch = runpy.run_path(str(ticket / "stage-xlsx-preview-transfer.py"))
staged = patch["transform"]()
address = staged[patch["address"]]
authority = address[address.index("pub struct XlsxWorksheetAuthority"):address.index("/// 📦️ Owns all traversal state")]
canonical = staged[patch["preview"]]
plan = canonical[canonical.index("fn finish_array_formula_plan("):canonical.index("/// 🧮️ Rewrites an array anchor")]
push = next(line.strip() for line in plan.splitlines() if line.strip().startswith("inverse.push(XlsxMutation::ReplaceArrayCells("))
prepend = next(line.strip() for line in plan.splitlines() if line.strip().startswith("inverse.splice(0..0,"))
replace_source = (patch["preview"].parent.parent / "🧮️replace-array-cells/🦀️.rs").read_text()
calculation_source = (patch["preview"].parent.parent / "🔁️calculation-properties/🦀️.rs").read_text()
xml_schema = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema")
xml = (xml_schema / "📸️snapshot/🦀️.rs").read_text()


def declaration(source, name):
    """🔎 Read the current domain shape with only language-native derives."""
    choices = re.findall(rf"^pub (?:struct|enum) {name} {{\n.*?^}}", source, re.M | re.S)
    assert len(choices) == 1, name
    body = re.sub(r"^\s*#\[.*?\]\s*\n", "", choices[0], flags=re.M)
    return "#[derive(Clone, Debug, PartialEq)]\n" + body


model = [declaration(xml, name) for name in ("XmlAttr", "XmlNode")]
model += [declaration(address, "XlsxWorksheetAddress"), declaration(replace_source, "ReplaceArrayCells"), declaration(calculation_source, "SetCalculationProperties")]
stage = (ticket / "xlsx-array-inverse-rows-stage.rs").read_text().split("\n", 2)[2]
header = r"""
pub struct XlsxSnapshot { _allocation: u8 }
#[derive(Clone, Debug, PartialEq)] pub struct ArrayCellValue;
#[derive(Clone, Debug, PartialEq)] pub enum XlsxMutation {
    SetCalculationProperties(SetCalculationProperties),
    ReplaceArrayCells(ReplaceArrayCells),
}
mod cell_address { pub use super::XlsxWorksheetAddress; }
mod replace_array_cells { pub use super::ReplaceArrayCells; }
struct Creation { first_row: u32, first_col: u32, last_row: u32, last_col: u32 }
struct CalculationPlan { inverse: Vec<XlsxMutation> }
"""
cold = r"""
fn expected(worksheet: XlsxWorksheetAddress, original: &XmlNode, create: &Creation, property: Option<SetCalculationProperties>) -> Vec<XlsxMutation> {
    let mut inverse = Vec::new();
    __ARRAY__
    if let Some(property) = property {
        let calculation = CalculationPlan { inverse: vec![XlsxMutation::SetCalculationProperties(property)] };
        __CALC__
    }
    inverse
}
""".replace("__ARRAY__", push).replace("__CALC__", prepend)
law = r"""
fn worksheet(revision: &str) -> XlsxWorksheetAddress {
    XlsxWorksheetAddress { part_path: "xl/worksheets/sheet1.xml".into(), node_path: vec![1], namespace_uri: "sml".into(), local_name: "sheetData".into(), revision: revision.into() }
}
fn original() -> XmlNode {
    XmlNode::Element { name: "sheetData".into(), attrs: vec![], children: vec![
        XmlNode::Text { text: "original å".into() },
    ]}
}
fn parts(post: &Arc<XlsxSnapshot>, property: bool, capacity: usize) -> ArrayCreationInverseParts {
    ArrayCreationInverseParts {
        calculation: property.then(|| SetCalculationProperties { part_path: "xl/workbook.xml".into(), node: None, index: None }),
        worksheet: Some(XlsxWorksheetAuthority { snapshot: Arc::downgrade(post), address: worksheet("post"), part_index: 1 }),
        original_sheet_data: Some(original()), bounds: (2,1,4,1), rows: Vec::with_capacity(capacity),
    }
}
fn text_pointer(node: &XmlNode) -> *const u8 {
    let XmlNode::Element { children, .. } = node else { panic!("sheetData") };
    let XmlNode::Text { text } = &children[0] else { panic!("original text") };
    text.as_ptr()
}
#[test]
fn same_rows_and_order_as_live_array_inverse() {
    let post = Arc::new(XlsxSnapshot { _allocation: 0 });
    for property in [false, true] {
        let original = parts(&post, property, 2);
        let expectation = expected(worksheet("post"), original.original_sheet_data.as_ref().unwrap(),
            &Creation { first_row: 2, first_col: 1, last_row: 4, last_col: 1 }, original.calculation.clone());
        let backing = text_pointer(original.original_sheet_data.as_ref().unwrap());
        let mut cursor = ArrayCreationInverseCursor::new(&post, original).ok().unwrap();
        assert_eq!(cursor.advance(&post, 0), Ok(false));
        if property { assert_eq!(cursor.advance(&post, 1), Ok(false)); }
        assert_eq!(cursor.advance(&post, 1), Ok(true));
        let result = cursor.finish().ok().unwrap();
        assert_eq!(result, expectation);
        let XlsxMutation::ReplaceArrayCells(restore) = result.last().unwrap() else { panic!("restore row is last") };
        assert_eq!(text_pointer(restore.restore.as_ref().unwrap()), backing);
        assert_eq!(restore.worksheet.revision, "post");
    }
}
#[test]
fn refuses_other_workbook_and_preserves_every_cancelled_prefix() {
    let post = Arc::new(XlsxSnapshot { _allocation: 0 });
    let other = Arc::new(XlsxSnapshot { _allocation: 0 });
    assert!(ArrayCreationInverseCursor::new(&other, parts(&post, true, 2)).is_err());
    assert!(ArrayCreationInverseCursor::new(&post, parts(&post, true, 1)).is_err());
    for steps in 0..=2 {
        let input = parts(&post, true, 2);
        let backing = text_pointer(input.original_sheet_data.as_ref().unwrap());
        let mut cursor = ArrayCreationInverseCursor::new(&post, input).ok().unwrap();
        assert_eq!(cursor.advance(&other, 1), Err("array inverse post owner changed"));
        for _ in 0..steps { cursor.advance(&post, 1).unwrap(); }
        let retained = cursor.cancel();
        assert_eq!(retained.rows.len(), steps);
        let node = retained.original_sheet_data.as_ref().or_else(|| {
            match retained.rows.last() {
                Some(XlsxMutation::ReplaceArrayCells(restore)) => restore.restore.as_ref(), _ => None,
            }
        }).unwrap();
        assert_eq!(text_pointer(node), backing);
    }
}
"""
rustc = shutil.which("rustc")
assert rustc is not None
with tempfile.TemporaryDirectory(prefix="array-inverse-", dir=ticket / "🗑️generated") as work:
    source = Path(work) / "law.rs"
    source.write_text("\n".join([header, *model, authority, cold, stage, law]), encoding="utf-8")
    exe = Path(work) / ("law.exe" if sys.platform == "win32" else "law")
    subprocess.run([rustc, "--edition=2021", "--test", str(source), "-o", str(exe)], check=True, timeout=30)
    subprocess.run([str(exe), "--nocapture"], check=True, timeout=10)
