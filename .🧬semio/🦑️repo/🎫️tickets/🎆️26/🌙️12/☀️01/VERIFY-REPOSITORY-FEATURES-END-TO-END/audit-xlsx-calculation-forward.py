"""🧪 Exercise actual forward and reversible calculation-property plans."""

import json
import os
import re
from pathlib import Path
import subprocess
import sys
import xml.etree.ElementTree as ET


TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
SCHEMA = Path.cwd() / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema"
CALC = SCHEMA / "🧬️mutations/🔁️calculation-properties"
HEADER = r'''
#![allow(dead_code, unused_imports)]
extern crate self as semio_s_artifact_stdio_xml;

mod schema {
    pub mod snapshot {
        #[derive(Clone, Debug, PartialEq)]
        pub struct XmlAttr { pub name: String, pub value: String }
        #[derive(Clone, Debug, PartialEq)]
        pub enum XmlNode {
            Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> },
            Text { text: String },
            CData { text: String },
        }
        pub struct XmlDocument { pub root: Option<XmlNode> }
    }
}

use schema::snapshot::{XmlAttr, XmlNode, XmlDocument};
use vocabulary::*;

struct XlsxSnapshot { target: String, part: Part }
struct Part { path: String, document: XmlDocument }

impl XlsxSnapshot {
    fn workbook_part_path(&self) -> Option<String> { Some(self.target.clone()) }
    fn xml_part(&self, path: &str) -> Option<&Part> { (path.trim_start_matches('/') == self.part.path).then_some(&self.part) }
}

#[derive(Clone, Debug, PartialEq)]
enum XlsxMutation { SetCalculationProperties(calc::SetCalculationProperties) }

#[derive(Debug, Default, PartialEq)]
struct XlsxDiff(Vec<(String, XmlNodeDiff)>);

#[derive(Debug, PartialEq)]
enum XmlNodeDiff {
    Element(XmlElementDiff),
    Replace { node: Option<XmlNode> },
}

#[derive(Debug, Default, PartialEq)]
struct XmlElementDiff { children: Option<XmlChildrenDiff> }

#[derive(Debug, Default, PartialEq)]
struct XmlChildrenDiff { removed: Vec<usize>, modified: Vec<XmlChildModified>, added: Vec<XmlChildAdded> }

#[derive(Debug, PartialEq)]
struct XmlChildModified { index: usize, diff: XmlNodeDiff }

#[derive(Debug, PartialEq)]
struct XmlChildAdded { index: usize, item: XmlNode }

struct XlsxPlan { diff: XlsxDiff, inverse: Vec<XlsxMutation> }

fn root_edits_diff(edits: Vec<(String, XmlNodeDiff)>) -> XlsxDiff { XlsxDiff(edits) }

fn element(name: &str, attrs: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element { name: name.into(), attrs: attrs.iter().map(|(name, value)| XmlAttr { name: (*name).into(), value: (*value).into() }).collect(), children }
}

fn check(id: &str, namespace: &str, original: Option<&[(&str, &str)]>, strict: bool, array: bool, target: &str, stored: &str) {
    let mut children = vec![element("sheets", &[], vec![])];
    if let Some(attrs) = original { children.push(element("calcPr", attrs, vec![])); }
    children.push(element("extLst", &[], vec![]));
    let name = if strict { "s:workbook" } else { "workbook" };
    let snapshot = XlsxSnapshot { target: target.into(), part: Part { path: stored.into(), document: XmlDocument { root: Some(element(name, &[("xmlns", namespace), ("xmlns:s", namespace)], children)) } } };
    let mutation = if array { calc::plan_array_calculation_on_load(&snapshot) } else { calc::plan_full_calculation_on_load(&snapshot) }.unwrap();
    let result = if let Some(XlsxMutation::SetCalculationProperties(edit)) = mutation {
        let forward = edit.plan(&snapshot, false).unwrap();
        let reversible = edit.plan(&snapshot, true).unwrap();
        assert_eq!(forward.diff, reversible.diff, "{id}");
        assert!(forward.inverse.is_empty(), "{id}");
        let [XlsxMutation::SetCalculationProperties(undo)] = reversible.inverse.as_slice() else { panic!("{id} inverse"); };
        let expected = original.map(|attrs| element("calcPr", attrs, vec![]));
        assert_eq!(&undo.node, &expected, "{id}");
        assert_eq!(edit.part_path, target, "{id} request target");
        assert_eq!(undo.part_path, target, "{id} inverse target");
        if target != stored {
            let forged = calc::SetCalculationProperties { part_path: stored.into(), ..edit.clone() };
            assert_eq!(forged.plan(&snapshot, false).err().as_deref(), Some("calculation properties require the workbook part"));
        }
        assert_eq!(undo.index, expected.as_ref().map(|_| 1), "{id}");
        if array { assert_eq!(calc::plan_full_calculation(&snapshot, true).unwrap(), Some(edit.clone())); }
        let [(key, XmlNodeDiff::Element(diff))] = &forward.diff.0[..] else { panic!("{id} edits"); };
        assert_eq!(key, stored, "{id} exact stored key");
        let edits = diff.children.as_ref().unwrap();
        if let [XmlChildAdded { index: 1, item }] = &edits.added[..] { item.clone() }
        else if let [XmlChildModified { index: 1, diff: XmlNodeDiff::Replace { node: Some(item) } }] = &edits.modified[..] { item.clone() }
        else { panic!("{id} insertion"); }
    } else {
        element("calcPr", original.unwrap(), vec![])
    };
    let XmlNode::Element { name, attrs, .. } = result else { panic!("{id} result"); };
    if strict && original.is_none() { assert_eq!(name, "s:calcPr", "{id}"); }
    print!("{id}");
    for attr in attrs { print!(" {}={}", attr.name, attr.value); }
    println!();
}
'''


def quote(text):
    """🔤 Emit a literal for the neutral fixture strings."""
    return json.dumps(text, ensure_ascii=False)


def main():
    """🔬 Compile actual plan bodies and independently parse their resulting properties."""
    sys.path.insert(0, str(GENERATED / "openpyxl"))
    from openpyxl.workbook.properties import CalcProperties

    source = (CALC / "🦀️.rs").read_text(encoding="utf-8")
    start = source.index("pub struct SetCalculationProperties")
    end = source.index("\n}\n", start) + 2
    fields = source[start:end].replace('    #[value(default, skip_serializing_if = "Option::is_none")]\n', "")
    plans = source[source.index("struct CalculationProperties"):source.index("impl protocol::MutationKind")]
    vocabulary = (SCHEMA / "🗣️vocabulary/🦀️.rs").read_text(encoding="utf-8")
    helpers = vocabulary[vocabulary.index("pub fn namespace_scope"):vocabulary.index("/// 🧭️ Resolves an attribute")]
    constants = re.findall(r"^pub const SML_NS(?:_STRICT)?: &str = .*?;$", vocabulary, re.M)
    assert len(constants) == 2
    modules = "mod vocabulary {\n" + "\n".join([*constants, helpers]) + "\n}"
    cases = json.loads((CALC / "🧪️tests/🔣️.json").read_text(encoding="utf-8"))
    cases.append({"id": "manual-array", "original": {"calcMode": "manual", "fullCalcOnLoad": "0"}, "result": {"calcMode": "manual", "fullCalcOnLoad": "1"}, "array": True})
    steps = []
    for case in cases:
        attrs = case.get("original")
        call_attrs = "None" if attrs is None else "Some(&[" + ",".join(f"({quote(name)},{quote(value)})" for name, value in attrs.items()) + "])"
        namespace = quote(case["namespace"]) if case.get("namespace") else "SML_NS"
        strict = str(bool(case.get("namespace"))).lower()
        array = str(case.get("array", False)).lower()
        target = quote(case.get("resolvedTarget", "workbook.xml"))
        stored = quote(case.get("storedKey", "workbook.xml"))
        steps.append(f"check({quote(case['id'])}, {namespace}, {call_attrs}, {strict}, {array}, {target}, {stored});")
    rust = GENERATED / "xlsx-calculation-forward.rs"
    program = GENERATED / ("xlsx-calculation-forward.exe" if os.name == "nt" else "xlsx-calculation-forward")
    rust.write_text(f"{HEADER}\n{modules}\nmod calc {{ use super::*; #[derive(Clone,Debug,PartialEq)]\n{fields}\n{plans}\n}}\nfn main() {{ {''.join(steps)} }}\n", encoding="utf-8")
    subprocess.run(["rustc", "--edition=2021", str(rust), "-o", str(program)], check=True)
    lines = subprocess.check_output([str(program)], text=True).splitlines()
    for line, case in zip(lines, cases, strict=True):
        ident, *tokens = line.split()
        found = dict(token.split("=", 1) for token in tokens)
        assert ident == case["id"] and found == case["result"], (case, line)
        actual = CalcProperties.from_tree(ET.Element("calcPr", found))
        expected = CalcProperties.from_tree(ET.Element("calcPr", case["result"]))
        assert actual == expected, ident
    print(f"{len(cases)} neutral calculation-property cases with forward, undo and OpenPyXL parity")


if __name__ == "__main__":
    main()
