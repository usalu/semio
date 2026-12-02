"""🧪 Compare borrowed XML patch identity with the actual validator and materializer."""

import json
from pathlib import Path
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
source_path = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🦀️.rs")
source = source_path.read_text()
identity = source_path.with_name("🪞️identity") / "🦀️.rs"
candidate = identity.read_text().split("use super::*;", 1)[1]
inferences = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🌿️xml-edits/🦀️.rs").read_text()
envelope_at = inferences.index("pub fn worksheet_document_patch")
envelope = inferences[envelope_at:inferences.index("\n}", envelope_at) + 2]
round_trip_at = inferences.index("pub fn worksheet_round_trip_preserves_source")
round_trip = inferences[round_trip_at:inferences.index("\n}", round_trip_at) + 2]
model = (ticket / "xlsx-sparse-absorb-harness.rs").read_text()
model = model[model.index("#[derive"):model.index("fn apply_node_diff")]
validate_at = source.index("fn validate_document(")
validation = source[validate_at:source.index("\n}", validate_at)]
apply_at = source.index("fn validate_xml_node(")
applier = source[apply_at:source.index("//#endregion 🔖️Apply", apply_at)]
composition = source[source.index("fn transform_index("):source.index("//#endregion 🔖️Absorb")]
absorb_at = source.index("impl protocol::ColdMutationDiff<XmlSnapshot> for XmlDiff")
absorb = source[absorb_at:source.index("\n\n    fn apply(", absorb_at)] + "\n}\n"
support = """
#![allow(dead_code)]
use std::borrow::Cow;
#[derive(Debug)]
struct MutationApplyError;
impl MutationApplyError {
    fn new(_code: &str, _detail: impl std::fmt::Display) -> Self { Self }
    fn under(self, _path: Vec<String>) -> Self { self }
}
impl std::fmt::Display for MutationApplyError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { out.write_str("invalid XML diff") }
}
type MutationApplyResult<T> = Result<T, MutationApplyError>;

#[derive(Default, Debug, PartialEq, Eq)]
struct XmlDocument {
    root: Option<XmlNode>, declaration: Option<String>, doctype: Option<String>,
    prolog: Vec<XmlNode>, epilog: Vec<XmlNode>,
}
#[derive(Clone, Default)]
struct XmlDiff {
    root: Option<XmlNodeDiff>, declaration: Option<Option<String>>, doctype: Option<Option<String>>,
    prolog: Option<Vec<XmlNode>>, epilog: Option<Vec<XmlNode>>,
}
mod protocol {
    pub trait ColdMutationDiff<P> { fn absorb(&mut self, other: Self); }
}
struct XmlSnapshot;
struct Worksheet { document: XmlDocument }
struct XlsxSnapshot { part: Worksheet, authority: bool }
const WORKSHEET_PATH: &str = "xl/worksheets/sheet1.xml";
impl XlsxSnapshot {
    fn xml_part(&self, part: &str) -> Option<&Worksheet> { (part == WORKSHEET_PATH).then_some(&self.part) }
    fn validate_authority(&self) -> Result<(), &'static str> { self.authority.then_some(()).ok_or("invalid package authority") }
}
#[derive(Default)]
struct XlsxDiff { opc: Option<()>, xml_parts: Option<Parts> }
#[derive(Default)]
struct Parts { removed: Vec<()>, inserted: Vec<()>, moved: Vec<()>, modified: Vec<Part> }
struct Part { id: String, patch: PartPatch }
struct PartPatch { content_type: Option<String>, document: Option<XmlDiff> }
fn envelope(flags: &[&str], expected: bool) {
    let part = "xl/worksheets/sheet1.xml";
    let has = |flag| flags.contains(&flag);
    let worksheet = Part {
        id: if has("wrongPart") { "xl/workbook.xml".into() } else { part.into() },
        patch: PartPatch {
            content_type: has("contentType").then(String::new),
            document: (!has("noDocument")).then(XmlDiff::default),
        },
    };
    let mut parts = Parts {
        removed: has("removed").then_some(()).into_iter().collect(),
        inserted: has("inserted").then_some(()).into_iter().collect(),
        moved: has("moved").then_some(()).into_iter().collect(),
        modified: (!has("zeroModified")).then_some(worksheet).into_iter().collect(),
    };
    if has("twoModified") {
        parts.modified.push(Part { id: "xl/workbook.xml".into(), patch: PartPatch { content_type: None, document: Some(XmlDiff::default()) } });
    }
    let diff = XlsxDiff { opc: has("opc").then_some(()), xml_parts: (!has("noParts")).then_some(parts) };
    assert_eq!(worksheet_document_patch(&diff, part).is_ok(), expected, "{:?}", flags);
}
fn validate_xml_boundary_parts(_: Option<&String>, _: &[XmlNode], _: Option<&String>, _: &[XmlNode]) -> Result<(), &'static str> { Ok(()) }

mod semio_s_artifact_stdio_contract {
    pub fn ordered_unique_descending(indices: &[usize]) -> Vec<usize> {
        let mut result = indices.to_vec();
        result.sort_unstable_by(|a, b| b.cmp(a));
        result.dedup();
        result
    }
}
fn cell(value: &str) -> XmlNode {
    XmlNode::Element { name: "v".into(), attrs: vec![], children: vec![XmlNode::Text { text: value.into() }] }
}
fn check(attrs: &[(&str, &str)], children: &[&str], removed: Vec<usize>, added: &[(usize, &str)], modified: &[(usize, Option<&str>)], order: Option<&[&str]>, expected: Option<bool>) {
    let attributes = attrs.iter().map(|(name, value)| XmlAttr { name: (*name).into(), value: (*value).into() }).collect();
    let base = XmlDocument { root: Some(XmlNode::Element { name: "row".into(), attrs: attributes, children: children.iter().map(|s| cell(s)).collect() }), ..Default::default() };
    let attributes = order.map(|names| XmlAttributesDiff { order: names.iter().map(|name| (*name).into()).collect(), ..Default::default() });
    let changes = XmlChildrenDiff {
        removed, added: added.iter().map(|(index, item)| XmlChildAdded { index: *index, item: cell(item) }).collect(),
        modified: modified.iter().map(|(index, item)| XmlChildModified { index: *index, diff: XmlNodeDiff::Replace { node: item.map(cell) } }).collect(),
    };
    let diff = XmlDiff { root: Some(XmlNodeDiff::Element(XmlElementDiff { name: None, attributes, children: Some(changes) })), ..Default::default() };
    let expected_apply = diff.validate_document(&base).ok().map(|_| apply_root_diff(base.root.as_ref(), diff.root.as_ref().unwrap()) == base.root);
    assert_eq!(expected_apply, expected);
    assert_eq!(diff.preserves_document(&base).ok(), expected);
}
fn check_composed(children: Vec<XmlNode>, forward: XmlChildrenDiff, reverse: XmlChildrenDiff, expected: Option<bool>) {
    let source = XmlDocument { root: Some(XmlNode::Element { name: "root".into(), attrs: vec![], children }), ..Default::default() };
    let wrap = |children| XmlNodeDiff::Element(XmlElementDiff { children: Some(children), ..Default::default() });
    let forward = XmlDiff { root: Some(wrap(forward)), ..Default::default() };
    assert!(forward.validate_document(&source).is_ok());
    let middle = XmlDocument { root: apply_root_diff(source.root.as_ref(), forward.root.as_ref().unwrap()), ..Default::default() };
    let reverse = XmlDiff { root: Some(wrap(reverse)), ..Default::default() };
    let naïve = reverse.validate_document(&middle).ok().map(|_| apply_root_diff(middle.root.as_ref(), reverse.root.as_ref().unwrap()) == source.root);
    assert_eq!(naïve, expected);
    let document_patch = |document| XlsxDiff { opc: None, xml_parts: Some(Parts {
        modified: vec![Part { id: WORKSHEET_PATH.into(), patch: PartPatch { content_type: None, document: Some(document) } }],
        ..Default::default()
    }) };
    let mut before = XlsxSnapshot { part: Worksheet { document: source }, authority: true };
    let staged = XlsxSnapshot { part: Worksheet { document: middle }, authority: true };
    let forward = document_patch(forward);
    let reverse = document_patch(reverse);
    assert_eq!(worksheet_round_trip_preserves_source(&before, &staged, WORKSHEET_PATH, &forward, &reverse).ok(), expected);
    if expected == Some(true) {
        before.authority = false;
        assert_eq!(worksheet_round_trip_preserves_source(&before, &staged, WORKSHEET_PATH, &forward, &reverse), Err("invalid package authority".into()));
    }
}
"""


def pairs(items):
    """🔠 Encode structured pairs as Rust literals."""
    return ", ".join(f"({json.dumps(x)}, {json.dumps(y)})" for x, y in items)


fixtures = json.loads((ticket / "xlsx-restore-reverse-identity-cases.json").read_text())
check_lines = []
for case in fixtures["cases"]:
    attributes = f"&[{pairs(case.get('attrs', []))}]"
    children = f"&{json.dumps(case['children'])}"
    order = f"Some(&{json.dumps(case['order'])})" if "order" in case else "None"
    expected = "None" if case["expected"] is None else f"Some({str(case['expected']).lower()})"
    edits = [(index, "None" if value is None else f"Some({json.dumps(value)})") for index, value in case.get("modified", [])]
    modified = ", ".join(f"({index}, {value})" for index, value in edits)
    check_lines.append(f"check({attributes}, {children}, vec!{case.get('removed', [])}, &[{pairs(case.get('added', []))}], &[{modified}], {order}, {expected});")


def node(value):
    """🌿 Turn a neutral child element into the Rust XML model."""
    attrs = ", ".join(f"XmlAttr {{ name: {json.dumps(name)}.into(), value: {json.dumps(text)}.into() }}" for name, text in value.get("attrs", []))
    return f"XmlNode::Element {{ name: {json.dumps(value['name'])}.into(), attrs: vec![{attrs}], children: vec![XmlNode::Text {{ text: {json.dumps(value['value'])}.into() }}] }}"


def child_changes(shape):
    """🔧 Encode independent neutral sparse edit rows for the production composer."""
    additions = ", ".join(f"XmlChildAdded {{ index: {index}, item: {node(value)} }}" for index, value in shape.get("added", []))
    modifications = []
    for index, edit in shape.get("modified", []):
        if "replacement" in edit:
            patch = f"XmlNodeDiff::Replace {{ node: Some({node(edit['replacement'])}) }}"
        else:
            attrs = edit["attributes"]
            order = ", ".join(f"{json.dumps(name)}.into()" for name in attrs["order"])
            removed = ", ".join(f"{json.dumps(name)}.into()" for name in attrs.get("removed", []))
            added = ", ".join(f"XmlAttrAdded {{ name: {json.dumps(name)}.into(), value: {json.dumps(value)}.into() }}" for name, value in attrs.get("added", []))
            patch = f"XmlNodeDiff::Element(XmlElementDiff {{ attributes: Some(XmlAttributesDiff {{ removed: vec![{removed}], added: vec![{added}], order: vec![{order}], ..Default::default() }}), ..Default::default() }})"
        modifications.append(f"XmlChildModified {{ index: {index}, diff: {patch} }}")
    return f"XmlChildrenDiff {{ removed: vec!{shape.get('removed', [])}, modified: vec![{', '.join(modifications)}], added: vec![{additions}] }}"


for case in fixtures["composed"]:
    children = ", ".join(map(node, case["base"]))
    expected = "None" if case["expected"] is None else f"Some({str(case['expected']).lower()})"
    check_lines.append(f"check_composed(vec![{children}], {child_changes(case['forward'])}, {child_changes(case['reverse'])}, {expected});")

for case in fixtures["envelopes"]:
    check_lines.append(f"envelope(&{json.dumps(case['flags'])}, {str(case['expected']).lower()});")

with tempfile.TemporaryDirectory(prefix="reverse-identity-", dir=ticket / "🗑️generated") as temporary:
    directory = Path(temporary)
    program = directory / "main.rs"
    binary = directory / "reverse-identity"
    program.write_text(support + model + f"impl XmlDiff {{ {validation} }}\n" + applier + composition + absorb + candidate + envelope + "\n" + round_trip + "\nfn main() {\n" + "\n".join(check_lines) + "\n}\n")
    subprocess.run(["rustc", "--edition=2024", str(program), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)

print(f"Passed {len(check_lines)} reverse identity and envelope cases with production routines")
