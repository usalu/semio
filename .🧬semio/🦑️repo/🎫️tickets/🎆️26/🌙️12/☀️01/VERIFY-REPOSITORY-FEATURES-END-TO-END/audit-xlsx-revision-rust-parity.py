"""🔬 Compare production Rust revision cursor bytes with the independent overlay fixture."""

import json
from pathlib import Path
import runpy
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
fixture = json.loads((ticket / "xlsx-revision-leaf-overlay.json").read_text())
source = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/🧭️revision/🦀️.rs").read_text()
cursor = source[source.index("pub struct RevisionHashStream") :]
root = {**fixture["root"], "children": [fixture["replacement"], fixture["insertion"], fixture["root"]["children"][1]]}
reference = runpy.run_path(str(ticket / "xlsx-revision-leaf-overlay.py"))
reduced = {**root, "children": root["children"][:2]}
encode_header = reference["encode_header"]
encoded = encode_header(reduced) + fixture["target"].to_bytes(8, "little")
encoded += b"".join(map(encode_header, reduced["children"]))
encoded += reference["encode_tree"](reduced["children"][fixture["target"]])
reduced_revision = reference["reference_hash"](encoded)


def string(value):
    """🔤 Emit the fixture's UTF-8 string as a Rust literal."""
    return json.dumps(value, ensure_ascii=False) + ".into()"


def node(value):
    """🌿 Emit the fixture's borrowed test representation as a canonical XML shape."""
    if "text" in value:
        return "XmlNode::Text { text: " + string(value["text"]) + " }"
    attrs = ", ".join(f"XmlAttr {{ name: {string(k)}, value: {string(v)} }}" for k, v in value["attrs"])
    children = ", ".join(node(child) for child in value["children"])
    return f"XmlNode::Element {{ name: {string(value['name'])}, attrs: vec![{attrs}], children: vec![{children}] }}"


prefix = """
#![allow(dead_code)]
pub struct XmlAttr { name: String, value: String }
pub enum XmlNode {
    Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> },
    Text { text: String },
    CData { text: String },
    Comment { text: String },
    ProcessingInstruction { target: String, data: String },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
"""
harness = """
struct Overlay<'a> {
    base: &'a XmlNode,
    children: &'a [&'a XmlNode],
}

impl<'a> XmlRevisionView for Overlay<'a> {
    type Node = &'a XmlNode;

    fn root(&self) -> Self::Node { self.base }

    fn header(&self, node: Self::Node) -> (&XmlNode, Option<usize>) {
        let count = if std::ptr::eq(node, self.base) { Some(self.children.len()) } else {
            match node { XmlNode::Element { children, .. } => Some(children.len()), _ => None }
        };
        (node, count)
    }

    fn child(&self, node: Self::Node, index: usize) -> Option<Self::Node> {
        if std::ptr::eq(node, self.base) { return self.children.get(index).copied(); }
        match node { XmlNode::Element { children, .. } => children.get(index), _ => None }
    }
}

fn verify(view: &impl XmlRevisionView, expected: &str) {
    let mut borrowed = RevisionHashStream::default();
    borrowed.append_address_in(view, &[@TARGET@]).unwrap();
    assert_eq!(borrowed.revision(), expected);

    for initial in [1, 2, 7, 64, 4096] {
        let mut cursor = RevisionAddressCursor::default();
        let mut hash = RevisionHashStream::default();
        let mut frames = vec![RevisionTreeFrame::default()];
        let mut budget = initial;
        let mut complete = false;
        for _ in 0..4096 {
            let (work, status) = cursor.advance_in(&mut hash, view, &[@TARGET@], &mut frames, budget).unwrap();
            assert!(work <= budget);
            match status {
                RevisionTreeStatus::Complete => { complete = true; break; }
                RevisionTreeStatus::NeedFrames(required) => frames.resize(required, RevisionTreeFrame::default()),
                RevisionTreeStatus::NeedBudget(required) => { budget = initial.max(required); continue; }
                RevisionTreeStatus::Progress => {}
            }
            budget = initial;
        }
        assert!(complete);
        assert_eq!(hash.revision(), expected);
        println!("Rust canonical revision {} with initial work grant {initial}", hash.revision());
    }
}

fn main() {
    let root = @ROOT@;
    verify(&MaterializedRevisionView(&root), "@REVISION@");
    let base = @BASE@;
    let replacement = @REPLACEMENT@;
    let insertion = @INSERTION@;
    let XmlNode::Element { children, .. } = &base else { unreachable!() };
    let patched = [&replacement, &insertion, &children[1]];
    verify(&Overlay { base: &base, children: &patched }, "@REVISION@");
    verify(&Overlay { base: &base, children: &patched[..2] }, "@REDUCED@");
    let missing = RevisionAddressCursor::default().advance(&mut RevisionHashStream::default(), &root, &[99], &mut [], 64);
    assert_eq!(missing, Err("revision address child is missing"));
}
"""
values = {
    "ROOT": node(root), "BASE": node(fixture["root"]), "TARGET": str(fixture["target"]),
    "REPLACEMENT": node(fixture["replacement"]), "INSERTION": node(fixture["insertion"]),
    "REVISION": fixture["revision"], "REDUCED": reduced_revision,
}
for key, value in values.items():
    harness = harness.replace(f"@{key}@", value)

with tempfile.TemporaryDirectory(prefix="revision-", dir=ticket / "🗑️generated") as temporary:
    directory = Path(temporary)
    program = directory / "main.rs"
    binary = directory / "revision-check"
    program.write_text(prefix + cursor + harness, encoding="utf-8")
    subprocess.run(["rustc", "--edition=2021", str(program), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
