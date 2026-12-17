"""Cross-check the staged ordinal scanner against namespace-aware XML."""
from pathlib import Path
from xml.dom import minidom
import json
import subprocess
import sys

ticket = Path(sys.argv[1])
model = Path(sys.argv[2]) / "🧬️schema"
out = ticket / "🗑️generated" / "ordinal-address"
if len(sys.argv) > 3:
    out = out / sys.argv[3]
sml = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
strict = "http://purl.oclc.org/ooxml/spreadsheetml/main"
relationship = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
strict_relationship = "http://purl.oclc.org/ooxml/officeDocument/relationships"
cases = [
    ("<sheets><sheet name='Data' r:id='one'/><sheet name='Data' r:id='two'/></sheets>", sml),
    ("<t:sheets/><sheets>text<!--note--><t:sheet name='foreign' r:id='no'/><sheet name='A' r:id='one'/><sheet name='B' t:r='skip' r:id='two'/></sheets>", sml),
    ("<sheets><sheet name='A' r:id='one'/><sheet name='B'/></sheets>", sml),
    ("<sheets><sheet name='A' r:id='one'/><sheet t:name='B' r:id='two'/></sheets>", sml),
    ("<t:sheets>text<t:sheet name='A' u:id='one'/><sheet name='foreign' r:id='skip'/><t:sheet name='B' r:id='two'/></t:sheets>", strict),
    ("<sheets/><sheets><sheet name='second' r:id='ignored'/></sheets>", sml),
    ("<t:sheets><t:sheet name='foreign' r:id='ignored'/></t:sheets>", sml),
    ("<sheets><sheet name='A' xmlns:r='urn:wrong' r:id='ignored'/></sheets>", sml),
]
asserts = []


def string(value):
    return json.dumps(value, ensure_ascii=False).replace("\\u0000", "\\0")


def rust_node(node):
    if node.nodeType != node.ELEMENT_NODE:
        return "XmlNode::Other"
    attributes = ",".join(
        "XmlAttr { name: " + string(attr.name) + ".into(), value: " + string(attr.value) + ".into() }"
        for attr in node.attributes.values()
    )
    children = ",".join(map(rust_node, node.childNodes))
    return "XmlNode::Element { name: " + string(node.tagName) + ".into(), attrs: vec![" + attributes + "], children: vec![" + children + "] }"


for children, namespace in cases:
    prefix = "t:" if namespace == strict else ""
    xml = f"""<{prefix}workbook xmlns="{sml}" xmlns:t="{strict}" xmlns:r="{relationship}" xmlns:u="{strict_relationship}">{children}</{prefix}workbook>"""
    root = minidom.parseString(xml).documentElement
    ordered = []
    error = None
    sheets = next((node for node in root.childNodes if node.nodeType == node.ELEMENT_NODE and (node.namespaceURI, node.localName) == (namespace, "sheets")), None)
    if sheets is None:
        error = "workbook sheets missing"
    else:
        for index, sheet in enumerate(sheets.childNodes):
            if sheet.nodeType != sheet.ELEMENT_NODE or (sheet.namespaceURI, sheet.localName) != (namespace, "sheet"):
                continue
            if not sheet.hasAttributeNS(None, "name"):
                error = "worksheet name missing"
                break
            if not any(sheet.hasAttributeNS(ns, "id") for ns in (relationship, strict_relationship)):
                error = "worksheet relationship ID missing"
                break
            ordered.append(index)
    expression = rust_node(root)
    for ordinal in range(4):
        expected = "Err(" + string(error) + ")" if error else "Ok(" + (f"Some({ordered[ordinal]})" if ordinal < len(ordered) else "None") + ")"
        asserts.append("verify(&" + expression + ", " + string(namespace) + ", " + str(ordinal) + ", " + expected + ");")

qualified = (model / "🗣️vocabulary/🏷️qualified-names/🦀️.rs").read_text()
qualified = qualified[qualified.index("///", qualified.index("use semio")):]
address = (out / "address.rs").read_text()
scanner = address[address.index("/// 📚️ Resumable selection"):address.index("fn worksheet_root_matches")]
code = """
#![allow(dead_code)]
pub struct XmlAttr {name: String, value: String}
pub enum XmlNode { Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> }, Other }
""" + f'const SPREADSHEETML_NAMESPACES: [&str; 2] = [{string(sml)}, {string(strict)}];\n' + f'const OFFICE_RELATIONSHIP_NAMESPACES: [&str; 2] = [{string(relationship)}, {string(strict_relationship)}];\n' + qualified + scanner + """
fn scan(root: &XmlNode, namespace: &str, ordinal: usize, work: usize) -> Result<Option<usize>, &'static str> {
    let XmlNode::Element { children, .. } = root else { unreachable!() };
    let mut list = WorkbookSheetsCursor::default();
    let mut found = false;
    for _ in 0..10_000 {
        let (used, done) = list.advance_for(root, "sheets", &[namespace], work)?;
        assert!(used <= work);
        if done { found = true; break; }
        assert!(used > 0);
    }
    assert!(found);
    let sheets = children.get(list.child_index().ok_or("workbook sheets missing")?).unwrap();
    let mut selector = WorkbookSheetCursor::default();
    assert_eq!(selector.advance_lookup(root, sheets, WorkbookSheetLookup::Ordinal { index: ordinal, namespace }, 0)?, (0, false));
    for _ in 0..100_000 {
        assert_eq!(selector.child_index(), None);
        assert_eq!(selector.advance_lookup(root, sheets, WorkbookSheetLookup::Ordinal { index: ordinal, namespace }, 0)?, (0, false));
        let (used, done) = selector.advance_lookup(root, sheets, WorkbookSheetLookup::Ordinal { index: ordinal, namespace }, work)?;
        assert!(used <= work);
        if done { return Ok(selector.child_index()); }
        assert!(used > 0);
    }
    panic!("ordinal selection did not terminate");
}

fn verify(root: &XmlNode, namespace: &str, ordinal: usize, expected: Result<Option<usize>, &'static str>) {
    for work in [1, 2, 7, 128] {
        assert_eq!(scan(root, namespace, ordinal, work), expected);
    }
}

fn main() {
""" + "\n".join(asserts) + f'\nprintln!("{len(asserts) * 4} ordinal and XML namespace comparisons passed");\n}}\n'
fixture = out / "fixture.rs"
fixture.write_text(code)
rustc = next((Path.home() / ".rustup/toolchains").glob("nightly-2026-07-20-*/bin/rustc"))
binary = (out / "fixture").resolve()
subprocess.run([str(rustc), "--crate-name", "worksheet_ordinal_fixture", "--edition=2021", str(fixture), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
