import json
import sys
from pathlib import Path

vocabulary, output = map(Path, sys.argv[1:])
modules = "\n".join(
    f"#[path = {json.dumps(str((vocabulary / leaf / '🦀️.rs').resolve()), ensure_ascii=False)}] mod {name};"
    for leaf, name in [("🏷️qualified-names", "names"), ("🔤️escaped-text", "escaped"), ("🔤️cell-text", "cells")]
)
output.write_text(modules + "\n" + r'''
extern crate self as semio_s_artifact_stdio_xml;

pub mod schema {
    pub mod snapshot {
        pub struct XmlAttr { pub name: String, pub value: String }
        pub enum XmlNode {
            Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> },
            Text { text: String },
            CData { text: String },
        }
    }
}

use schema::snapshot::{XmlAttr, XmlNode};
use escaped::CellTextDecoder;
use names::{WorksheetNamespaceCursor, WorksheetQualifiedNameCursor};
use cells::{Element, ElementCursor, FragmentCursor, FragmentStatus, RichTextCursor};

const SML_NS: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const SML_NS_STRICT: &str = "http://purl.oclc.org/ooxml/spreadsheetml/main";

fn element(name: &str, attrs: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
    let attrs = attrs.iter().map(|(name, value)| XmlAttr { name: (*name).into(), value: (*value).into() }).collect();
    XmlNode::Element { name: name.into(), attrs, children }
}

fn text(text: &str) -> XmlNode { XmlNode::Text { text: text.into() } }

#[test]
fn split_escapes_rich_runs_namespace_and_work_grants() {
    let root = element("si", &[("xmlns", SML_NS), ("xmlns:x", "urn:foreign")], vec![
        element("t", &[], vec![text("_xD83D_"), XmlNode::CData { text: "_xDE80_".into() }]),
        element("r", &[], vec![element("t", &[], vec![text("Grüße & ")])]),
        element("rPh", &[], vec![element("t", &[], vec![text("hidden")])]),
        element("x:t", &[], vec![text("foreign")]),
        element("t", &[], vec![text("_x005F_x0041_")]),
    ]);
    for grant in [1, 2, 7] {
        let mut cursor = RichTextCursor::default();
        let mut ancestors = [&root; 3];
        let mut actual = String::new();
        for _ in 0..1024 {
            let (work, status) = cursor.advance(&mut ancestors, 1, grant).unwrap();
            assert!(work <= grant);
            match status {
                FragmentStatus::Character(ch) => { assert!(work > 0); actual.push(ch); }
                FragmentStatus::Complete => break,
                FragmentStatus::Progress => (),
            }
        }
        assert_eq!(actual, "🚀Grüße & _x0041_");
        assert_eq!(cursor.advance(&mut ancestors, 1, grant), Ok((0, FragmentStatus::Complete)));
    }
}

#[test]
fn strict_scalar_preserves_raw_escape_spelling() {
    let value = element("z:v", &[("xmlns:z", SML_NS_STRICT)], vec![text("_x0041_")]);
    let mut tag = ElementCursor::default();
    assert_eq!(tag.advance(&[&value], 0), Ok((0, None)));
    let kind = (0..256).find_map(|_| {
        let (work, kind) = tag.advance(&[&value], 1).unwrap();
        assert!(work <= 1);
        kind
    });
    assert_eq!(kind, Some(Element::Value));
    let mut reader = FragmentCursor::default();
    let raw = (0..8).filter_map(|_| match reader.advance(&value, false, 1).1 {
        FragmentStatus::Character(value) => Some(value),
        _ => None,
    }).collect::<String>();
    assert_eq!(raw, "_x0041_");
}
''', encoding="utf-8")
