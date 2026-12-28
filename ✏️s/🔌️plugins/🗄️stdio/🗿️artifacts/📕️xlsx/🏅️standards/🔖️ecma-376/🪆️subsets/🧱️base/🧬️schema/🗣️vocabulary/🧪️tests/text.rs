//! 🧪 SpreadsheetML text literal and shared reference laws.
use semio_s_artifact_stdio_xlsx_base_vocabulary::{CellTextDecoder, SML_NS, decode_cell_text, encode_cell_text, shift_shared_string_references};
use semio_s_artifact_stdio_xlsx_base_vocabulary::formula::content::FormulaContentCursor;
use semio_s_artifact_stdio_xml::schema::{diff::{XmlChildModified, XmlChildrenDiff, XmlElementDiff, XmlNodeDiff}, snapshot::{XmlAttr, XmlNode}};

#[test]
fn streaming_cell_text_matches_neutral_fixture_at_every_fragment_boundary() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("escaped-text.json")).unwrap();
    for row in rows {
        let input = row["input"].as_str().unwrap();
        let expected = row["output"].as_str().unwrap();
        assert_eq!(decode_cell_text(input), expected, "{input:?}");
        let chars: Vec<char> = input.chars().collect();
        for split in 0..=chars.len() {
            let mut decoder = CellTextDecoder::default();
            let mut output = String::new();
            for part in [&chars[..split], &chars[split..]] {
                for &ch in part {
                    while let Some(out) = decoder.pop(false) { output.push(out); }
                    decoder.push(ch);
                }
            }
            while let Some(out) = decoder.pop(true) { output.push(out); }
            assert_eq!(output, expected, "{input:?} at {split}");
        }
    }
}

#[test]
fn a_generated_escape_does_not_complete_an_unterminated_literal_token() {
    assert_eq!(encode_cell_text("_x0041\r"), "_x005F_x0041_x000D_");
    assert_eq!(decode_cell_text("_x005F_x0041_x000D_"), "_x0041\r");
    assert_eq!(encode_cell_text("_x0041\n"), "_x0041\n");
}

#[test]
fn a_malformed_unicode_token_owns_its_closing_underscore() {
    assert_eq!(decode_cell_text("_xD83D_x0041_"), "_xD83D_x0041_");
}

#[test]
fn preserves_literal_escape_spellings_and_xml_control_characters() {
    for (value, xml) in [
        ("_x0041_", "_x005F_x0041_"),
        ("First\rSecond", "First_x000D_Second"),
        ("\t\n\u{0}\u{ffff}", "\t\n_x0000__xFFFF_"),
        ("_x0041_x0042_", "_x005F_x0041_x005F_x0042_"),
        ("  中文🙂  ", "  中文🙂  "),
    ] {
        assert_eq!(encode_cell_text(value), xml);
        assert_eq!(decode_cell_text(xml), value);
    }
    assert_eq!(decode_cell_text("_xD83D__xDE42_"), "🙂");
    assert_eq!(decode_cell_text("_xD83D__x0041_"), "_xD83D_A");
    assert_eq!(decode_cell_text("_x界11_"), "_x界11_");
}

fn text(value: &str) -> XmlNode { XmlNode::Text { text: value.into() } }
fn element(name: &str, attrs: Vec<XmlAttr>, children: Vec<XmlNode>) -> XmlNode { XmlNode::Element { name: name.into(), attrs, children } }
fn attr(name: &str, value: &str) -> XmlAttr { XmlAttr { name: name.into(), value: value.into() } }
fn leaf(changes: Vec<XmlChildModified>) -> XmlNodeDiff { XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(XmlChildrenDiff { removed: vec![], modified: changes, added: vec![] }) }) }
#[test]
fn renumbers_each_text_without_crossing_foreign_namespace_or_other_cells() {
    let root = element("worksheet", vec![attr("xmlns", SML_NS)], vec![
        element("c", vec![attr("t", "s")], vec![element("v", vec![], vec![text(" 3 "), text("4")]), element("v", vec![attr("xmlns", "urn:foreign")], vec![text("not-number")])]),
        element("c", vec![], vec![element("v", vec![], vec![text("not-number")])]),
    ]);
    let actual = shift_shared_string_references(&root, &[], SML_NS, &|n| n + 1).unwrap();
    let expected = leaf(vec![XmlChildModified { index: 0, diff: leaf(vec![XmlChildModified { index: 0, diff: leaf(vec![XmlChildModified { index: 0, diff: XmlNodeDiff::Text { text: Some("4".into()) } }, XmlChildModified { index: 1, diff: XmlNodeDiff::Text { text: Some("5".into()) } }]) }]) }]);
    assert_eq!(actual, Some(expected));
    assert_eq!(shift_shared_string_references(&root, &[], SML_NS, &|n| n).unwrap(), None);
}
#[test]
fn preserves_invalid_reference_and_unbound_prefix_errors() {
    let invalid = element("c", vec![attr("xmlns", SML_NS), attr("t", "s")], vec![element("v", vec![], vec![text("bad")])]);
    assert_eq!(shift_shared_string_references(&invalid, &[], SML_NS, &|n| n).unwrap_err(), "shared-string cell value \"bad\" is not an integer");
    let unbound = element("missing:c", vec![], vec![]);
    assert_eq!(shift_shared_string_references(&unbound, &[], SML_NS, &|n| n).unwrap_err(), "unbound XML namespace prefix in element missing:c");
}

#[test]
fn preserves_trim_semantics_at_every_budget_boundary() {
    for formula in ["", " ", "\u{2003}\u{a0}", "\u{2003}x  ", "\t=1", "\u{200b}"] {
        for budget in 1..=4 {
            let mut cursor = FormulaContentCursor::default();
            assert_eq!(cursor.advance(formula, 0), (0, if formula.is_empty() { Some(false) } else { None }));
            let mut total = 0;
            let result = loop { let (work, result) = cursor.advance(formula, budget); assert!(work <= budget); total += work; if let Some(result) = result { break result; } };
            assert_eq!(result, !formula.trim().is_empty());
            assert!(total <= formula.chars().count());
            assert_eq!(cursor.advance(formula, budget), (0, Some(result)));
        }
    }
}
#[test]
fn long_whitespace_makes_bounded_progress() {
    let formula = "\u{2003}".repeat(10_000) + "x";
    let mut cursor = FormulaContentCursor::default();
    for _ in 0..10_000 { assert_eq!(cursor.advance(&formula, 1), (1, None)); }
    assert_eq!(cursor.advance(&formula, 1), (1, Some(true)));
}
