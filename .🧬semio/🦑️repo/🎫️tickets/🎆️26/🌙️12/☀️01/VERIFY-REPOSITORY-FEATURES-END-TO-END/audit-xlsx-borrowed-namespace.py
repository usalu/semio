"""🏷️ Verify borrowed XLSX namespace and attribute cursors against ElementTree."""

import io
import json
from pathlib import Path
import subprocess
import tempfile
from xml.etree import ElementTree as ET
from xml.sax.saxutils import quoteattr

ticket = Path(__file__).resolve().parent
source = next(Path("✏️s").glob("**/💡️inferences/🧭️cell-address/🦀️.rs")).read_text()
names = (next(Path("✏️s").glob("**/💡️inferences/🧭️cell-address/🦀️.rs")).parents[2] / "🗣️vocabulary/🏷️qualified-names/🦀️.rs").read_text()
names = names[names.index('pub struct WorksheetQualifiedNameCursor'):]
attribute = source[source.index("pub struct WorksheetAttributeCursor"):source.index("/// 📄️ Resumable selection of the first named SpreadsheetML")]
derive = "#[derive(Clone, Copy, Debug, Default)]\n"
view = source[source.index("pub trait XmlRevisionView"):source.rfind("///", 0, source.index("pub struct RevisionFieldCursor"))]
combined = source[source.index("pub enum RevisionSharedStringIndexStatus"):source.index("fn referenced_shared_string_index")]
index_path = next(Path("✏️s").glob("**/💡️inferences/🧭️cell-address/🔤️shared-string-index/🦀️.rs"))
index = index_path.read_text().split("#[cfg(test)]", 1)[0]
index = index.replace("use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;", "use super::XmlNode;")
prefix = """
#![allow(dead_code)]
pub struct XmlAttr { name: String, value: String }
pub enum XmlNode {
    Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> },
    Text { text: String },
}
const OFFICE_RELATIONSHIP_NAMESPACES: [&str; 1] = ["unused"];
const SPREADSHEETML_NAMESPACES: [&str; 2] = ["http://schemas.openxmlformats.org/spreadsheetml/2006/main", "http://purl.oclc.org/ooxml/spreadsheetml/main"];
fn node(attrs: &[(&str, &str)]) -> XmlNode {
    XmlNode::Element { name: "n".into(), attrs: attrs.iter().map(|(name, value)| XmlAttr { name: (*name).into(), value: (*value).into() }).collect(), children: Vec::new() }
}
fn check(nodes: &[&XmlNode], prefix: &str, namespace: Option<&str>, target: Option<&str>) {
    let count = nodes.len();
    let scope = |index| nodes.get(index).copied();
    for grant in [1, 2, 7, 64] {
        let mut borrowed = WorksheetNamespaceCursor::default();
        let mut materialized = WorksheetNamespaceCursor::default();
        let mut complete = false;
        for _ in 0..4096 {
            let (work, done) = borrowed.advance_in(count, scope, prefix, grant);
            assert!(work <= grant);
            assert_eq!(materialized.advance(nodes, prefix, grant), (work, done));
            if done { complete = true; break; }
        }
        assert!(complete);
        assert_eq!(borrowed.namespace_in(scope), namespace);
        assert_eq!(borrowed.namespace_in(scope), materialized.namespace(nodes));

        let mut borrowed = WorksheetAttributeCursor::default();
        let mut materialized = WorksheetAttributeCursor::default();
        let mut complete = false;
        for _ in 0..4096 {
            let (work, done) = borrowed.advance_for_in(count, scope, "t", &[""], grant).unwrap();
            assert!(work <= grant);
            assert_eq!(materialized.advance_for(nodes, "t", &[""], grant).unwrap(), (work, done));
            if done { complete = true; break; }
        }
        assert!(complete);
        assert_eq!(borrowed.value(nodes[count - 1]), target);
        assert_eq!(borrowed.value(nodes[count - 1]), materialized.value(nodes[count - 1]));
    }
}
struct Borrowed<'a> {
    headers: &'a [&'a XmlNode],
    children: &'a [Vec<usize>],
}
impl XmlRevisionView for Borrowed<'_> {
    type Node = usize;
    fn root(&self) -> usize { 0 }
    fn header(&self, node: usize) -> (&XmlNode, Option<usize>) {
        let header = self.headers[node];
        (header, matches!(header, XmlNode::Element { .. }).then_some(self.children[node].len()))
    }
    fn child(&self, node: usize, index: usize) -> Option<usize> { self.children[node].get(index).copied() }
}
fn check_index(nodes: &[&XmlNode], value: &str, expected: Option<usize>) {
    let count = nodes.len();
    let value_node = node(&[("xmlns:v", SPREADSHEETML_NAMESPACES[1])]);
    let XmlNode::Element { attrs, .. } = value_node else { unreachable!() };
    let value_node = XmlNode::Element { name: "v:v".into(), attrs, children: Vec::new() };
    let prior = XmlNode::Text { text: "7".into() };
    let first = XmlNode::Text { text: "+".into() };
    let last = XmlNode::Text { text: value.into() };
    let mut headers = nodes.to_vec();
    headers.extend([&value_node, &prior, &value_node, &first, &last]);
    let mut children = (1..count).map(|child| vec![child]).collect::<Vec<_>>();
    children.extend([vec![count, count + 2], vec![count + 1], vec![], vec![count + 3, count + 4], vec![], vec![]]);
    let view = Borrowed { headers: &headers, children: &children };
    let path = vec![0; count - 1];
    let mut observed = None;
    for grant in [1, 2, 7, 64] {
        let mut cursor = RevisionSharedStringIndexCursor::default();
        let mut ancestors = Vec::new();
        for _ in 0..4096 {
            let (work, status) = cursor.advance_in(&view, &path, &mut ancestors, grant).unwrap();
            assert!(work <= grant);
            match status {
                RevisionSharedStringIndexStatus::NeedAncestors(needed) => {
                    assert_eq!((work, needed), (0, count));
                    ancestors.resize(needed, None);
                }
                RevisionSharedStringIndexStatus::Progress => {}
                RevisionSharedStringIndexStatus::Complete(index) => {
                    assert_eq!(cursor.advance_in(&view, &path, &mut ancestors, 0), Ok((0, status)));
                    observed = Some(index);
                    break;
                }
            }
        }
        assert_eq!(observed.take(), Some(expected));
    }
}
"""


def pairs(attributes):
    """🔠 Encode fixture attributes as Rust string literals."""
    return ", ".join(f"({json.dumps(name)}, {json.dumps(value)})" for name, value in attributes)


def option(value):
    """🎛️ Encode an optional independently evaluated string."""
    return "None" if value is None else f"Some({json.dumps(value)})"


checks = []
for number, case in enumerate(json.loads((ticket / "xlsx-borrowed-namespace.json").read_text())["cases"]):
    ancestry = [list(declarations.items()) for declarations in case["declarations"]]
    ancestry[-1].extend(case["attributes"])
    opening = "".join("<n" + "".join(f" {name}={quoteattr(value)}" for name, value in attrs) + ">" for attrs in ancestry)
    xml = opening + "</n>" * len(ancestry)
    declarations = {}
    cell = None
    for event, item in ET.iterparse(io.StringIO(xml), events=("start-ns", "start")):
        if event == "start-ns":
            name, value = item
            declarations[name] = value
        else:
            cell = item
    assert cell is not None
    namespace = declarations.get(case["prefix"])
    target = cell.attrib.get("t")
    assert namespace == case["namespace"] and target == case["target"]
    for position, attrs in enumerate(ancestry):
        checks.append(f"let n{number}_{position} = node(&[{pairs(attrs)}]);")
    nodes = ", ".join(f"&n{number}_{position}" for position in range(len(ancestry)))
    checks.append(f"check(&[{nodes}], {json.dumps(case['prefix'])}, {option(namespace)}, {option(target)});")
    for value in ("42", "not-an-index"):
        values = ET.fromstring(f'<c xmlns:s="http://purl.oclc.org/ooxml/spreadsheetml/main"><s:v>7</s:v><s:v>+{value}</s:v></c>')
        lexical = values[-1].text
        expected = f"Some({int(lexical)})" if target == "s" and lexical[1:].isdigit() else "None"
        checks.append(f"check_index(&[{nodes}], {json.dumps(value)}, {expected});")


with tempfile.TemporaryDirectory(prefix="borrowed-namespace-", dir=ticket / "🗑️generated") as temporary:
    directory = Path(temporary)
    program = directory / "main.rs"
    binary = directory / "namespace-check"
    index_module = "mod shared_string_index {\n" + index + "\n}\n"
    status_derive = "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\n"
    program.write_text(prefix + derive + names + derive + attribute + view + index_module + status_derive + combined + "fn main() {\n" + "\n".join(checks) + "\n}\n")
    subprocess.run(["rustc", "--edition=2021", str(program), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("4 namespace and 8 borrowed shared-string ElementTree comparisons passed with grants 1, 2, 7 and 64")
