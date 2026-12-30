"""📑 Verify sparse insertion metadata diffs against independent XML processing."""
import json
import pathlib
import subprocess
import sys
import tempfile
from lxml import etree

ticket = pathlib.Path(__file__).parent
owner = pathlib.Path(sys.argv[1])
cases = json.loads((owner / "insertion-cases.json").read_text())
source = (owner / "🦀️.rs").read_text()
sml = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
rust = lambda value: json.dumps(value, ensure_ascii=False)

def node(element):
    if not isinstance(element.tag, str):
        return "XmlNode::Other"
    attrs = [f"XmlAttr {{ name: {rust(name)}.into(), value: {rust(value)}.into() }}" for name, value in element.attrib.items()]
    children = [node(child) for child in element]
    return f"XmlNode::Element {{name: {rust(element.tag)}.into(), attrs: vec![{', '.join(attrs)}], children: vec![{', '.join(children)}]}}"

rows = []
for case in cases:
    before = etree.fromstring(case["xml"].encode())
    parent_name = etree.QName(before).localname
    names, attrs = ("definedName", ("localSheetId",)) if parent_name == "definedNames" else ("workbookView", ("activeTab", "firstSheet"))
    changes = []
    error = None
    for index, child in enumerate(before):
        if child.tag != f"{{{sml}}}{names}":
            continue
        for attribute in attrs:
            old = child.get(attribute)
            if old is None:
                continue
            current = int(old)
            if names == "definedName" and current >= case["count"]:
                error = "defined-name sheet index is outside the workbook"
                break
            if current < case["position"]:
                continue
            prefix = "+" if old.startswith("+") else ""
            digits = old.removeprefix("+")
            padding = len(digits) - len(str(current))
            value = prefix + "0" * padding + str(current + 1)
            child.set(attribute, value)
            changes.append(f"({index}, {rust(attribute)}.into(), {rust(value)}.into())")
        if error:
            break
    assert error == case.get("error"), case
    if not error:
        expected = etree.fromstring(case["expected"].encode())
        assert etree.tostring(expected, method="c14n") == etree.tostring(before, method="c14n"), case
    original = node(etree.fromstring(case["xml"].encode()))
    outcome = f"Err({rust(error)}.into())" if error else f"Ok(vec![{', '.join(changes)}])"
    rows.append(f"assert_eq!(check(&{original}, {case['position']}, {case['count']}), {outcome});")

support = r"""
struct XmlAttr { name: String, value: String }
pub enum XmlNode {
    Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> },
    Other,
}
#[derive(Debug)]
pub enum XmlNodeDiff { Element(XmlElementDiff) }
#[derive(Debug, Default)]
struct XmlElementDiff { name: Option<String>, attributes: Option<XmlAttributesDiff>, children: Option<XmlChildrenDiff> }
#[derive(Debug, Default)]
struct XmlAttributesDiff { order: Vec<String>, modified: Vec<XmlAttrModified> }
#[derive(Debug)]
struct XmlAttrModified { name: String, value: String }
#[derive(Debug, Default)]
struct XmlChildrenDiff { modified: Vec<XmlChildModified> }
#[derive(Debug)]
struct XmlChildModified { index: usize, diff: XmlNodeDiff }
fn namespace_scope(_: &[(String,String)], _: &XmlNode) -> Vec<(String, String)> { Vec::new() }
fn element_matches(node: &XmlNode, _: &[(String,String)], namespaces: &[&str], local: &str) -> Result<bool, String> {
    let XmlNode::Element { name, .. } = node else { return Ok(false); };
    Ok(namespaces.iter().any(|namespace| *name == format!("{{{namespace}}}{local}")))
}

fn check(node: &XmlNode, position: usize, count: usize) -> Result<Vec<(usize, String, String)>, String> {
    let Some(XmlNodeDiff::Element(diff)) = insertion_metadata_diff(node, &[], "http://schemas.openxmlformats.org/spreadsheetml/2006/main", position, count)? else { return Ok(Vec::new()); };
    let mut changes = Vec::new();
    for edit in diff.children.unwrap().modified {
        let XmlNodeDiff::Element(child) = edit.diff;
        assert!(child.name.is_none() && child.children.is_none());
        let attrs = child.attributes.unwrap();
        assert!(!attrs.order.is_empty());
        changes.extend(attrs.modified.into_iter().map(|attribute| (edit.index, attribute.name, attribute.value)));
    }
    Ok(changes)
}
"""
prefix = source[source.index("/// 🔢 Preserves the authored decimal spelling"):source.index("/// ➖️ Rebases")]
rows.append('assert_eq!(SheetIndexText::from_parsed("+0009", 9, 10).to_string(), "+00010");')
rows.append('assert_eq!(SheetIndexText::from_parsed("0000", 0, 1).padding, 3);')
rows.append('assert_eq!(SheetIndexText::from_parsed(&format!("{}9", "0".repeat(10_000)), 9, 10).to_string(), format!("{}10", "0".repeat(10_000)));')
start = source.index("/// ➕️ Builds a sparse edit")
implementation = source[start:source.index("/// 🧭️ The diff", start)]
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = pathlib.Path(scratch) / "probe.rs"
    path.write_text(support + prefix + implementation + "fn main() {" + "\n".join(rows) + "}")
    binary = path.parent / "probe"
    subprocess.run([rustc, "--edition=2021", "-A", "private_interfaces", str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print(f"Actual sparse metadata planner and lxml matched {len(cases)} cases")
