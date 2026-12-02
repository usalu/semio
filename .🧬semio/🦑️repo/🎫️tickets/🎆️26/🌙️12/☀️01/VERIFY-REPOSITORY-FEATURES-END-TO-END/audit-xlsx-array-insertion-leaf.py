"""🧪 Compare retained array insertion leaves with the live canonical branch expressions."""
from pathlib import Path
import os
import re
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
artifacts = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts")
xml_schema = artifacts / "📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema"
xlsx_schema = artifacts / "📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema"
xml = (xml_schema / "🔺️diff/🦀️.rs").read_text()
snapshot = (xml_schema / "📸️snapshot/🦀️.rs").read_text()
placement = (xlsx_schema / "💡️inferences/📐️cell-placement/🦀️.rs").read_text()
canonical = (xlsx_schema / "🧬️mutations/🧭️canonical-edit/🦀️.rs").read_text()
vocabulary = (xlsx_schema / "🗣️vocabulary/🦀️.rs").read_text()

def declaration(source, name):
    matches = re.findall(rf"^pub (?:struct|enum) {name} {{\n.*?^}}", source, re.M | re.S)
    assert len(matches) == 1, name
    body = re.sub(r"^\s*#\[(?!default\]).*\n", "", matches[0], flags=re.M)
    return ("#[derive(Clone, Debug, PartialEq, Default)]\n" if name in {"XmlQuote", "XmlDiff"} else "#[derive(Clone, Debug, PartialEq)]\n") + body

model = [declaration(snapshot, x) for x in ("XmlAttr", "XmlNode", "XmlDoctype", "XmlExternalId", "XmlDtdDeclaration", "XmlQuote", "XmlDeclaration")]
model += [declaration(xml, x) for x in ("XmlDiff", "XmlNodeDiff", "XmlElementDiff", "XmlAttributesDiff", "XmlAttrModified", "XmlAttrAdded", "XmlChildrenDiff", "XmlChildModified", "XmlChildAdded")]
probe = re.findall(r"^pub struct WorksheetInsertionProbe \{.*?^}\n\nfn validate_insertion_next\(.*?^}", placement, re.M | re.S)
assert len(probe) == 1
probe = "#[derive(Clone, Copy, Debug, Default)]\n" + probe[0]
leaf = re.findall(r"^fn children_leaf\(.*?^}", canonical, re.M | re.S)
assert len(leaf) == 1
row_expr = 'XmlNode::Element { name: row_name, attrs: vec![XmlAttr { name: "r".into(), value: row_number.to_string() }], children: vec![cell] }'
existing_expr = 'children_leaf(Vec::new(), modified, vec![XmlChildAdded { index, item: cell }])'
absent_expr = 'children_leaf(Vec::new(), Vec::new(), vec![XmlChildAdded { index, item: row }])'
for expr in (row_expr, existing_expr, absent_expr):
    assert canonical.count(expr) == 1, expr
cold = """
fn cold(existing: bool, index: usize, row_number: u32, row_name: String, cell: XmlNode) -> XmlNodeDiff {
    if existing {
        let modified = Vec::new();
        EXISTING
    } else {
        let row = ROW;
        ABSENT
    }
}
""".replace("EXISTING", existing_expr).replace("ROW", row_expr).replace("ABSENT", absent_expr)
axis = vocabulary[vocabulary.index("pub const XLSX_MAX_ROW:"):vocabulary.index("/// 🧩️ Carries the logical coordinate")]
path_diff = re.findall(r"^pub fn diff_at_path\(.*?^}", xml, re.M | re.S)
assert len(path_diff) == 1
law = r'''
fn anchor() -> XmlNode {
    XmlNode::Element { name: "s:c".into(), attrs: vec![XmlAttr { name: "r".into(), value: "B3".into() }], children: vec![XmlNode::Text { text: "anchor".into() }] }
}
fn inputs(existing: bool) -> ArrayInsertionParts {
    ArrayInsertionParts {
        anchor: Some(anchor()),
        row: if existing { None } else { Some(ArrayInsertionRow { name: "s:row".into(), reference: XmlAttr { name: "r".into(), value: "3".into() }, attrs: Vec::with_capacity(1), children: Vec::with_capacity(1) }) },
        added: Vec::with_capacity(1),
    }
}

fn array_formula_anchor() -> XmlNode {
    let attribute = |name: &str, value: &str| XmlAttr { name: name.into(), value: value.into() };
    let mut cursor = ArrayAnchorCursor::new(ArrayAnchorParts {
        cell_name: "s:c".into(), formula_name: "s:f".into(),
        reference: attribute("r", "B3"), array_type: attribute("t", "array"),
        array_ref: attribute("ref", "B3:B5"), expression: "SUM(A1:A3)".into(),
        cell_attrs: Vec::with_capacity(1), formula_attrs: Vec::with_capacity(2),
        formula_children: Vec::with_capacity(1), cell_children: Vec::with_capacity(1),
    }).ok().unwrap();
    for _ in 0..5 { cursor.advance(1); }
    cursor.finish().ok().unwrap()
}
fn forward_chain_matches_cold(existing: bool) {
    let row_index = if existing { Some(7) } else { None };
    let target = if existing { 1 } else { 3 };
    let mut probe = WorksheetInsertionProbe::default();
    probe.record(0, target - 1, true, target);
    probe.record(4, target + 1, false, target);
    let anchor = array_formula_anchor();
    let XmlNode::Element { attrs, children, .. } = &anchor else { panic!("cell") };
    assert_eq!((attrs[0].name.as_str(), attrs[0].value.as_str()), ("r", "B3"));
    let XmlNode::Element { name, attrs, children } = &children[0] else { panic!("formula") };
    assert_eq!(name, "s:f");
    assert_eq!((&attrs[0].name[..], &attrs[0].value[..], &attrs[1].name[..], &attrs[1].value[..]),
               ("t", "array", "ref", "B3:B5"));
    assert_eq!(children, &[XmlNode::Text { text: "SUM(A1:A3)".into() }]);
    let expected_leaf = cold(existing, 4, 3, "s:row".into(), anchor.clone());
    let mut parts = inputs(existing);
    parts.anchor = Some(anchor);
    let mut insertion = ArrayInsertionLeaf::new(row_index, probe, 3, 1, parts).ok().unwrap();
    while !insertion.advance(1) {}
    let (parent, leaf) = insertion.finish().ok().unwrap();
    let path: &[usize] = match parent { Some(7) => &[2, 7], None => &[2], _ => panic!("wrong parent") };
    let mut wrapping = XmlPathDiffCursor::new(path, leaf);
    while wrapping.needs_slot() { wrapping.advance(1, Vec::with_capacity(1)).unwrap(); }
    assert_eq!(wrapping.finish().ok().unwrap(), diff_at_path(path, expected_leaf));
}
fn main() {
    forward_chain_matches_cold(false);
    forward_chain_matches_cold(true);

    for existing in [false, true] {
        for successor in [false, true] {
            let mut probe = WorksheetInsertionProbe::default();
            let target = if existing { 1 } else { 3 };
            let prev = if existing { 0 } else { 1 };
            probe.record(0, prev, true, target);
            if successor { probe.record(4, target + 1, true, target); }
            let expected_index = if successor { 4 } else { 1 };
            let row_index = if existing { Some(7) } else { None };
            let max = if existing { 1 } else { 3 };
            let mut cursor = ArrayInsertionLeaf::new(row_index, probe, 3, 1, inputs(existing)).ok().unwrap();
            assert!(!cursor.advance(0));
            for _ in 0..max { cursor.advance(1); }
            assert!(cursor.advance(0));
            let (parent, out) = cursor.finish().ok().unwrap();
            assert_eq!(parent, row_index);
            assert_eq!(out, cold(existing, expected_index, 3, "s:row".into(), anchor()));
            for n in 0..=max {
                let input = inputs(existing);
                let pointer = input.added.as_ptr();
                let mut cursor = ArrayInsertionLeaf::new(row_index, probe, 3, 1, input).ok().unwrap();
                for _ in 0..n { cursor.advance(1); }
                let recovered = cursor.cancel();
                assert_eq!(recovered.anchor, Some(anchor()));
                assert!(recovered.added.is_empty());
                assert_eq!(recovered.added.as_ptr(), pointer);
                if let Some(row) = recovered.row { assert_eq!(row.name, "s:row"); assert_eq!(row.reference.value, "3"); assert!(row.attrs.is_empty() && row.children.is_empty()); }
            }
        }
        let mut occupied = WorksheetInsertionProbe::default();
        let target = if existing { 1 } else { 3 };
        occupied.record(4, target, true, target);
        let result = ArrayInsertionLeaf::new(if existing { Some(7) } else { None }, occupied, 3, 1, inputs(existing));
        assert_eq!(result.err().unwrap().0, "XLSX insertion would overwrite or move a worksheet coordinate");
    }
}
'''
gen = ticket / "🗑️generated"
gen.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="array-leaf-", dir=gen) as work:
    source = Path(work) / "law.rs"
    source.write_text("\n".join([*model, axis, probe, leaf[0], cold, *path_diff, *( (ticket / path).read_text() for path in ("xlsx-array-anchor-cursor.rs", "xlsx-array-insertion-leaf.rs", "xml-path-diff-cursor.rs") ), law]))
    exe = Path(work) / ("law.exe" if sys.platform == "win32" else "law")
    subprocess.run([shutil.which("rustc"), "--edition=2024", "-Awarnings", str(source), "-o", str(exe)], check=True, timeout=60)
    subprocess.run([str(exe)], check=True, timeout=10)
    staged = Path(work) / "staged.rs"
    subprocess.run([sys.executable, str(ticket / "stage-xlsx-array-insertion-leaf.py"), str(staged)], check=True)
    subprocess.run(["rustc", "--edition=2024", "-Zunpretty=ast-tree", str(staged)], env={**os.environ, "RUSTC_BOOTSTRAP": "1"}, stdout=subprocess.DEVNULL, check=True, timeout=60)
print("anchor, insertion and XML path chain matched cold output under explicit and implicit successors")
