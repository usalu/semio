"""🧪 Compile the staged anchor against the live cold helper with minimal type stubs."""
from pathlib import Path
import os
import subprocess
import sys

ticket = Path(__file__).resolve().parent
repo = Path.cwd()
paths = list(repo.glob("✏️s/**/📕️xlsx/**/💡️inferences/🧮️cell-nodes/🦀️.rs"))
assert len(paths) == 1
source = paths[0].read_text()
start = source.index("pub fn text_element(")
end = source.index("/// 🔎️ The typed value the cell element")
helper = source[start:end]
start = source.index("pub fn new_cell(")
end = source.index("\n}", start) + 2
helper += "\n" + source[start:end]
inventory = list(repo.glob("✏️s/**/📕️xlsx/**/💡️inferences/📚️inventory/🦀️.rs"))
assert len(inventory) == 1
data = inventory[0].read_text()
start = data.index("pub fn qualified_like(")
end = data.index("\n}", start) + 2
qualified = data[start:end]
stubs = r'''
use std::borrow::Cow;
#[derive(Clone, Debug, PartialEq)]
pub struct XmlAttr { pub name: String, pub value: String }
#[derive(Clone, Debug, PartialEq)]
pub enum XmlNode { Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> }, Text { text: String } }
#[derive(Clone)]
pub enum XlsxCellValue { Number(f64), SharedString(u32), InlineString(String), Boolean(bool), Error(String), Formula { expr: String, cached: Option<Box<XlsxCellValue>> }, Empty }
fn namespace_scope(scope: &[(String,String)], _: &XmlNode) -> Vec<(String,String)> { scope.to_vec() }
fn element_matches(_: &XmlNode, _: &[(String,String)], _: &[&str], _: &str) -> Result<bool, String> { Ok(false) }
fn encode_cell_text(text: &str) -> Cow<'_, str> { Cow::Borrowed(text) }
'''
tests = r'''
fn parts(name: &str, expression: &str) -> ArrayAnchorParts {
    ArrayAnchorParts {
        cell_name: name.into(), formula_name: qualified_like(name, "f"),
        reference: XmlAttr { name: "r".into(), value: "B3".into() },
        array_type: XmlAttr { name: "t".into(), value: "array".into() },
        array_ref: XmlAttr { name: "ref".into(), value: "B3:C4".into() },
        expression: expression.into(),
        cell_attrs: Vec::with_capacity(1), formula_attrs: Vec::with_capacity(2),
        formula_children: Vec::with_capacity(1), cell_children: Vec::with_capacity(1),
    }
}
fn baseline(name: &str, expression: &str) -> XmlNode {
    let mut node = new_cell(name.into(), &[], "", "B3", &XlsxCellValue::Formula { expr: expression.into(), cached: None }).unwrap();
    let XmlNode::Element { children, .. } = &mut node else { panic!() };
    let XmlNode::Element { attrs, .. } = &mut children[0] else { panic!() };
    set_attr(attrs, "t", Some("array".into()));
    set_attr(attrs, "ref", Some("B3:C4".into()));
    node
}
fn main() {
    for name in ["c", "x:c"] {
        for expression in ["SUM(A1:A3)", "λ".repeat(8192).as_str()] {
            let input = parts(name, expression);
            let pointer = input.expression.as_ptr();
            let mut cursor = ArrayAnchorCursor::new(input).ok().unwrap();
            assert!(!cursor.advance(0));
            for _ in 0..5 { cursor.advance(1); }
            assert!(cursor.advance(0));
            let out = cursor.finish().ok().unwrap();
            assert_eq!(out, baseline(name, expression));
            let XmlNode::Element { children, .. } = &out else { panic!() };
            let XmlNode::Element { children, .. } = &children[0] else { panic!() };
            let XmlNode::Text { text } = &children[0] else { panic!() };
            assert_eq!(pointer, text.as_ptr());
            for prefix in 0..=5 {
                let input = parts(name, expression);
                let pointer = input.expression.as_ptr();
                let mut cursor = ArrayAnchorCursor::new(input).ok().unwrap();
                for _ in 0..prefix { cursor.advance(1); }
                let recovered = cursor.cancel();
                assert_eq!(recovered.expression, expression);
                assert_eq!(recovered.expression.as_ptr(), pointer);
                assert_eq!(recovered.cell_name, name);
                assert_eq!(recovered.formula_name, qualified_like(name, "f"));
                assert_eq!(recovered.reference.value, "B3");
                assert_eq!(recovered.array_type.value, "array");
                assert_eq!(recovered.array_ref.value, "B3:C4");
                assert!(recovered.cell_attrs.is_empty() && recovered.formula_attrs.is_empty() && recovered.formula_children.is_empty() && recovered.cell_children.is_empty());
            }
        }
    }
    for value in [XlsxCellValue::Number(1.0), XlsxCellValue::Boolean(true), XlsxCellValue::Formula { expr: "A1".into(), cached: Some(Box::new(XlsxCellValue::Number(2.0))) }] {
        let _ = new_cell("c".into(), &[], "", "A1", &value).unwrap();
    }
}
'''
gen = ticket / "🗑️generated"
gen.mkdir(exist_ok=True)
harness = gen / "xlsx-array-anchor-harness.rs"
binary = gen / "xlsx-array-anchor-harness"
staged = gen / "xlsx-array-anchor-staged.rs"
try:
    harness.write_text(stubs + qualified + "\n" + helper + "\n" + (ticket / "xlsx-array-anchor-cursor.rs").read_text() + "\n" + tests)
    subprocess.run(["rustc", "--edition=2024", "-Awarnings", str(harness), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
    subprocess.run([sys.executable, str(ticket / "stage-xlsx-array-anchor.py"), str(staged)], check=True)
    subprocess.run(["rustc", "--edition=2024", "-Zunpretty=ast-tree", str(staged)], env={**os.environ, "RUSTC_BOOTSTRAP": "1"}, stdout=subprocess.DEVNULL, check=True)
finally:
    for p in (harness, binary, staged):
        p.unlink(missing_ok=True)
print("live cold anchor parity, ownership, cancellation prefixes, scalar/cache smoke and source syntax passed")
