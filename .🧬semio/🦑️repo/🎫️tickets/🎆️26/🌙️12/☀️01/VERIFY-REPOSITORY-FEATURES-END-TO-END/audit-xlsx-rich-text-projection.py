"""🧪 Exercise actual XLSX rich-text read and mutation primitives in isolation."""

import json
import os
from pathlib import Path
import re
import subprocess


ROOT = Path(__file__).resolve().parent
SCHEMA = (Path.cwd() / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema")
GENERATED = ROOT / "🗑️generated"
VOCABULARY = SCHEMA / "🗣️vocabulary/🦀️.rs"
EDIT = SCHEMA / "🧬️mutations/🧭️canonical-edit/🦀️.rs"
MUTATORS = ("qualified_like", "text_element", "replace_text_contributions")

BODY = r'''
use schema::snapshot::{XmlAttr, XmlNode};
use vocabulary::{cell_text_attributes, encode_cell_text, expanded_element_name, namespace_scope, element_matches, preserve_cell_text_space, rich_string_text, SML_NS, SML_NS_STRICT};

fn node(name: &str, bindings: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element { name: name.into(), attrs: bindings.iter().map(|(name, value)| XmlAttr { name: (*name).into(), value: (*value).into() }).collect(), children }
}

fn t(name: &str, raw: &str) -> XmlNode {
    node(name, &[], vec![XmlNode::Text { text: raw.into() }])
}

fn main() {
    for ns in [SML_NS, SML_NS_STRICT] {
        let table_scope = vec![("s".to_string(), ns.to_string())];
        let foreign_direct = node("s:t", &[("xmlns:s", "urn:foreign")], vec![XmlNode::Text { text: "ignored".into() }]);
        let run = node("r", &[("xmlns", ns)], vec![node("t", &[("xmlns", "urn:foreign")], vec![XmlNode::Text { text: "ignored".into() }]), t("t", "_x0041")]);
        let last = node("s:r", &[], vec![t("s:t", "_")]);
        let first = node("s:t", &[], vec![XmlNode::Text { text: "_x00".into() }, XmlNode::CData { text: "42_".into() }]);
        let pronunciation = node("s:rPh", &[], vec![t("s:t", "annotation")]);
        let mut item = node("s:si", &[], vec![foreign_direct.clone(), first, run, last, pronunciation]);
        assert_eq!(rich_string_text(&item, &table_scope, ns).unwrap(), "B_x0041_");
        let item_scope = namespace_scope(&table_scope, &item);
        replace_text_contributions(&mut item, &item_scope, ns, "  New\r_x0041_  ").unwrap();
        assert_eq!(rich_string_text(&item, &table_scope, ns).unwrap(), "  New\r_x0041_  ");
        let XmlNode::Element { children, .. } = item else { unreachable!() };
        assert_eq!(children.first(), Some(&foreign_direct));
        assert_eq!(children.len(), 4);
        let XmlNode::Element { attrs, .. } = &children[1] else { panic!("text element"); };
        assert_eq!(attrs.iter().find(|attr| attr.name == "xml:space").map(|attr| attr.value.as_str()), Some("preserve"));
        for existing in [node("s:t", &[], vec![]), node("s:r", &[], vec![node("s:t", &[], vec![])])] {
            let mut item = node("s:si", &[], vec![existing]);
            let item_scope = namespace_scope(&table_scope, &item);
            assert_eq!(rich_string_text(&item, &table_scope, ns).unwrap(), "");
            replace_text_contributions(&mut item, &item_scope, ns, "filled").unwrap();
            assert_eq!(rich_string_text(&item, &table_scope, ns).unwrap(), "filled");
            let XmlNode::Element { children, .. } = item else { unreachable!() };
            assert_eq!(children.len(), 1);
        }
        let mut item = node("s:si", &[], vec![node("s:r", &[], vec![])]);
        let item_scope = namespace_scope(&table_scope, &item);
        replace_text_contributions(&mut item, &item_scope, ns, "new").unwrap();
        let XmlNode::Element { children, .. } = item else { unreachable!() };
        assert_eq!(children.first(), Some(&t("s:t", "new")));
        println!("{ns}: phonetics, namespaces, Xstring boundaries and empty text");
    }
}
'''


def main():
    """🔬 Compile and run the projection and edit functions from the live worktree."""
    source = EDIT.read_text(encoding="utf-8") + "\n" + (SCHEMA / "💡️inferences/📚️inventory/🦀️.rs").read_text(encoding="utf-8")
    functions = [re.search(rf"^(?:pub )?fn {name}\b.*?^\}}", source, re.MULTILINE | re.DOTALL).group() for name in MUTATORS]
    harness = GENERATED / "xlsx-rich-text-projection.rs"
    binary = GENERATED / ("xlsx-rich-text-projection.exe" if os.name == "nt" else "xlsx-rich-text-projection")
    harness.write_text(
        '#![allow(dead_code, unused_imports)]\n'
        'extern crate self as semio_s_artifact_stdio_xml;\n'
        'mod schema { pub mod snapshot {\n'
        '#[derive(Clone, Debug, PartialEq, Eq)] pub struct XmlAttr { pub name: String, pub value: String }\n'
        '#[derive(Clone, Debug, PartialEq, Eq)] pub enum XmlNode {\n'
        'Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> }, Text { text: String }, CData { text: String } }\n'
        '}}\n'
        f'#[path = {json.dumps(str(VOCABULARY), ensure_ascii=False)}] mod vocabulary;\n'
        + "\n\n".join(functions) + BODY,
        encoding="utf-8",
    )
    subprocess.run(["rustc", "--crate-name", "xlsx_rich_text_projection", "--edition=2021", str(harness), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)


if __name__ == "__main__":
    main()
