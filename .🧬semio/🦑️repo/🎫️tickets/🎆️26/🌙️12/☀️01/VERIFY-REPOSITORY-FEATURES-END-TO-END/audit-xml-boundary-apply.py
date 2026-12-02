"""🧪 Run current XML document field application with instrumented clone owners."""

import os
from pathlib import Path
import subprocess
import sys


SHIMS = r'''
#![allow(dead_code, private_interfaces)]
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

static ROOT_CLONES: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug, PartialEq)]
enum XmlNode { Element { name: String }, Text { text: String }, Comment { text: String }, ProcessingInstruction { target: String } }
impl Clone for XmlNode {
    fn clone(&self) -> Self {
        match self {
            Self::Element { name } => { ROOT_CLONES.fetch_add(1, Relaxed); Self::Element { name: name.clone() } },
            Self::Text { text } => Self::Text { text: text.clone() },
            Self::Comment { text } => Self::Comment { text: text.clone() },
            Self::ProcessingInstruction { target } => Self::ProcessingInstruction { target: target.clone() },
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct XmlDeclaration;
#[derive(Clone, Debug, PartialEq)]
struct XmlDoctype { prolog_position: u64 }
#[derive(Clone, Default, Debug, PartialEq)]
struct XmlDocument {
    root: Option<XmlNode>, prolog: Vec<XmlNode>, epilog: Vec<XmlNode>,
    declaration: Option<XmlDeclaration>, doctype: Option<XmlDoctype>,
}
#[derive(Clone, Default, Debug, PartialEq)]
struct XmlSnapshot { doc: XmlDocument }
enum XmlNodeDiff { Replace { node: Option<XmlNode> }, Invalid }
#[derive(Default)]
struct XmlDiff {
    root: Option<XmlNodeDiff>, prolog: Option<Vec<XmlNode>>, epilog: Option<Vec<XmlNode>>,
    declaration: Option<Option<XmlDeclaration>>, doctype: Option<Option<XmlDoctype>>,
}
mod protocol { pub struct ApplyCapability; }
#[derive(Debug, PartialEq)]
struct MutationApplyError { code: &'static str, detail: String }
impl MutationApplyError {
    fn new(code: &'static str, detail: impl Into<String>) -> Self { Self { code, detail: detail.into() } }
}
type MutationApplyResult<T> = Result<T, MutationApplyError>;
fn validate_xml_declaration_boundary(_: Option<&XmlDeclaration>) -> Result<(), String> { Ok(()) }
fn validate_xml_node(_: Option<&XmlNode>, diff: &XmlNodeDiff) -> MutationApplyResult<()> {
    match diff {
        XmlNodeDiff::Replace { .. } => Ok(()),
        XmlNodeDiff::Invalid => Err(MutationApplyError::new("kind", "invalid node kind")),
    }
}
fn inverse_node_diff(current: Option<&XmlNode>, _: &XmlNodeDiff) -> XmlNodeDiff {
    XmlNodeDiff::Replace { node: current.cloned() }
}
fn apply_root_diff(_: Option<&XmlNode>, diff: &XmlNodeDiff) -> Option<XmlNode> {
    match diff { XmlNodeDiff::Replace { node } => node.clone(), XmlNodeDiff::Invalid => unreachable!() }
}
'''

CHECK = r'''
fn main() {
    let mut snapshot = XmlSnapshot::default();
    snapshot.doc.root = Some(XmlNode::Element { name: "workbook".into() });
    let valid = XmlDiff { prolog: Some(vec![XmlNode::Comment { text: "ok".into() }]), doctype: Some(Some(XmlDoctype { prolog_position: 1 })), ..Default::default() };
    let undo = valid.inverse_document(&snapshot.doc);
    assert_eq!(undo.prolog, Some(vec![]));
    assert!(matches!(undo.doctype, Some(None)));
    assert!(undo.root.is_none());
    assert_eq!(ROOT_CLONES.load(Relaxed), 0);
    valid.apply(&mut snapshot, protocol::ApplyCapability).unwrap();
    assert_eq!(ROOT_CLONES.load(Relaxed), 0);
    let staged = XmlDiff { root: Some(XmlNodeDiff::Replace { node: None }), ..Default::default() };
    let without_root = staged.stage_document(&snapshot.doc, protocol::ApplyCapability).unwrap();
    assert!(without_root.root.is_none() && snapshot.doc.root.is_some());
    assert_eq!(ROOT_CLONES.load(Relaxed), 0);
    let invalid = XmlDiff { root: Some(XmlNodeDiff::Replace { node: None }), prolog: Some(vec![]), ..Default::default() };
    let error = invalid.apply(&mut snapshot, protocol::ApplyCapability).unwrap_err();
    assert_eq!(invalid.stage_document(&snapshot.doc, protocol::ApplyCapability).unwrap_err(), error);
    assert_eq!(error.code, "mutation.apply.invalid-document-boundary");
    assert_eq!(error.detail, "DOCTYPE prolog position 1 exceeds prolog length 0");
    assert_eq!(snapshot.doc.prolog.len(), 1);
    assert_eq!(snapshot.doc.root, Some(XmlNode::Element { name: "workbook".into() }));
    assert_eq!(ROOT_CLONES.load(Relaxed), 0);
    let invalid = XmlDiff { root: Some(XmlNodeDiff::Invalid), prolog: Some(vec![XmlNode::Text { text: "bad".into() }]), ..Default::default() };
    assert_eq!(invalid.apply(&mut snapshot, protocol::ApplyCapability).unwrap_err().code, "kind");
    let clear = XmlDiff { declaration: Some(None), root: Some(XmlNodeDiff::Replace { node: None }), ..Default::default() };
    let restore = clear.inverse_document(&snapshot.doc);
    assert_eq!(ROOT_CLONES.load(Relaxed), 1);
    clear.apply(&mut snapshot, protocol::ApplyCapability).unwrap();
    assert!(snapshot.doc.root.is_none());
    restore.apply(&mut snapshot, protocol::ApplyCapability).unwrap();
    assert_eq!(snapshot.doc.root, Some(XmlNode::Element { name: "workbook".into() }));
}
'''


def main():
    """🔬 Compile actual application and boundary validation, then check refusal order."""
    source = Path(sys.argv[1]).read_text(encoding="utf-8")
    a = source.index("    fn apply(&self, unpublished: &mut XmlSnapshot,")
    b = source.index("\n}\n", a)
    apply = source[a:b]
    a = source.index("impl XmlDiff {", source.index("//#region 🔖️Apply"))
    b = source.index("\nimpl MutationDiff<XmlSnapshot>", a)
    staging = source[a:b]
    source = Path(sys.argv[2]).read_text(encoding="utf-8")
    a = source.index("pub fn validate_xml_document_boundaries")
    b = source.index("\n#[path", a)
    boundary = source[a:b]
    folder = Path(__file__).resolve().parent / "🗑️generated"
    harness = folder / "xml-boundary-apply.rs"
    binary = folder / ("xml-boundary-apply.exe" if os.name == "nt" else "xml-boundary-apply")
    harness.write_text(f"{SHIMS}\n{boundary}\n{staging}\nimpl XmlDiff {{\n{apply}\n}}\n{CHECK}\n", encoding="utf-8")
    subprocess.run(["rustc", "--edition=2021", str(harness), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
    print("XML document field application preserves root ownership, borrowed staging, inverse and refusal order")


if __name__ == "__main__":
    main()
