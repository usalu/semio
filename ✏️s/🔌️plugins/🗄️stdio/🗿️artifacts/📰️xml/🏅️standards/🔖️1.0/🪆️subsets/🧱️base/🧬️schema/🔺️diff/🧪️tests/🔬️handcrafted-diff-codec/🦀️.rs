use crate::{schema::snapshot::XmlDeclaration, schema::snapshot::XmlDoctype, schema::snapshot::XmlNode};
use crate::XmlSnapshot;
use crate::standards::v1_0::subsets::base::schema::diff::*;
use protocol::{DiffBinary,DiffCodec,DiffText};
use semio_framework_test_fixtures::fixture_text;

/// 🧪️ `DiffCodec` round-trip laws over the hand-rolled `XmlDiff` grammar — exercises the
/// recursive enum tree (`Element`/`Text`/`Replace` `XmlNodeDiff` variants), both top-level
/// tri-states, attribute add/remove/modify, and nested child add/remove/modify. Reuses
/// `demo_diff_cases()` (the single prolog of truth also consumed by
/// `⚙️engine/🦀️.rs`'s `diff_grammar_conformance_law`/`protocol_walk_law`).
#[test]
fn diff_codec_text_binary_roundtrip_law() {
    for d in demo_diff_cases() {
        let printed = d.print_diff();
        assert!(!printed.contains('\n'), "print_diff must be one line, got {printed:?}");
        let parsed = XmlDiff::parse_diff(&printed).unwrap_or_else(|e| panic!("parse_diff({printed:?}) failed: {e}"));
        assert_eq!(parsed, d, "print_diff/parse_diff round-trip mismatch (printed {printed:?})");

        let encoded = d.encode_diff().unwrap_or_else(|e| panic!("encode_diff failed: {e}"));
        let decoded = XmlDiff::decode_diff(&encoded).unwrap_or_else(|e| panic!("decode_diff failed: {e}"));
        assert_eq!(decoded, d, "encode_diff/decode_diff round-trip mismatch");
    }
}

#[test]
fn explicit_null_removes_declaration_and_doctype_without_erasing_unchanged_fields() {
    use semio_framework_value::ToValue;
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🔺️diff/🏳️optional-clear/🔣️.json")).unwrap();
    let mut before = XmlSnapshot::default();
    before.doc.declaration = Some(XmlDeclaration { version: "1.0".into(), ..Default::default() });
    before.doc.doctype = Some(XmlDoctype { name: "root".into(), ..Default::default() });
    before.doc.root = Some(XmlNode::Element { name: "root".into(), attrs: Vec::new(), children: Vec::new() });
    for case in fixture["cases"].as_array().unwrap() {
        let diff: XmlDiff = semio_framework_pack_json::from_json_str(&case["diff"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let oracle: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&diff.to_value())).unwrap();
        assert_eq!(oracle, case["diff"]);
        let mut after = before.clone();
        if case["diff"].get("declaration").is_some() {
            after.doc.declaration = None;
        }
        if case["diff"].get("doctype").is_some() {
            after.doc.doctype = None;
        }
        for replay in [diff.clone(), XmlDiff::parse_diff(&diff.print_diff()).unwrap(), XmlDiff::decode_diff(&diff.encode_diff().unwrap()).unwrap()] {
            assert_eq!(protocol::apply_diff_cold(&replay, &before).unwrap(), after, "case={}", case["name"]);
            assert_eq!(protocol::apply_diff_cold(&replay.inverse(&before), &after).unwrap(), before);
        }
    }
}

#[test]
fn mixed_child_edits_keep_original_and_destination_positions() {
    let text = |value: &str| XmlNode::Text { text: value.into() };
    let base = ["0", "1", "2", "3"].map(text);
    let diff = XmlChildrenDiff {
        removed: vec![2],
        modified: vec![XmlChildModified { index: 1, diff: XmlNodeDiff::Text { text: Some("15".into()) } }],
        added: vec![XmlChildAdded { index: 2, item: text("42") }, XmlChildAdded { index: 0, item: text("50") }],
    };
    assert_eq!(diff.apply_children(&base).unwrap(), ["50", "0", "42", "15", "3"].map(text));
    assert_eq!(base, ["0", "1", "2", "3"].map(text));
}

#[test]
fn document_boundary_edits_keep_untouched_root_and_roll_back_on_refusal() {
    fn root_name(snapshot: &XmlSnapshot) -> &String {
        let Some(XmlNode::Element { name, .. }) = &snapshot.doc.root else { panic!("root element") };
        name
    }

    let mut snapshot = XmlSnapshot::default();
    snapshot.doc.root = Some(XmlNode::Element { name: "workbook".into(), attrs: Vec::new(), children: Vec::new() });
    let original_name = root_name(&snapshot).as_ptr();
    let comment = XmlNode::Comment { text: "unchanged worksheet data".into() };
    let valid = XmlDiff { prolog: Some(vec![comment.clone()]), ..Default::default() };
    protocol::apply_diff_cold_into(&valid, &mut snapshot).unwrap();
    assert_eq!(snapshot.doc.prolog, [comment]);
    assert_eq!(root_name(&snapshot).as_ptr(), original_name);
    let invalid = XmlDiff {
        prolog: Some(vec![XmlNode::Text { text: "unexpected boundary".into() }]),
        root: Some(XmlNodeDiff::Replace { node: None }),
        ..Default::default()
    };
    let before = snapshot.clone();
    assert_eq!(protocol::apply_diff_cold_into(&invalid, &mut snapshot).unwrap_err().code, "mutation.apply.invalid-document-boundary");
    assert_eq!(snapshot, before);
    assert_eq!(root_name(&snapshot).as_ptr(), original_name);
}

#[test]
fn child_coordinate_cursor_preserves_preflight_and_authored_errors() {
    let diff = XmlChildrenDiff {
        removed: vec![0],
        modified: vec![XmlChildModified { index: 2, diff: XmlNodeDiff::Text { text: Some("new".into()) } }],
        added: vec![XmlChildAdded { index: 2, item: XmlNode::Text { text: "added".into() } }],
    };
    let mut cursor = XmlChildCoordinateCursor::new(3, &diff);
    assert_eq!(cursor.step(0).unwrap(), XmlChildCoordinateStep::Pending);
    assert_eq!(cursor.step(1).unwrap(), XmlChildCoordinateStep::Progress);
    assert_eq!(cursor.step(1).unwrap(), XmlChildCoordinateStep::Preflight(0));
    assert_eq!(cursor.step(1).unwrap(), XmlChildCoordinateStep::Preflight(0));
    cursor.accept_preflight();
    assert_eq!(cursor.step(1).unwrap(), XmlChildCoordinateStep::Progress);
    assert_eq!(cursor.step(1).unwrap(), XmlChildCoordinateStep::Complete);
    let invalid = XmlChildrenDiff { removed: vec![99, 0, 0], ..Default::default() };
    let mut cursor = XmlChildCoordinateCursor::new(3, &invalid);
    assert_eq!(cursor.step(1).unwrap_err().code, "mutation.apply.missing-target");
    let base = ["a", "b", "c"].map(|text| XmlNode::Text { text: text.into() });
    assert_eq!(invalid.apply_children(&base).unwrap_err().code, "mutation.apply.missing-target");
}

#[test]
fn child_coordinate_fixture_keeps_concrete_diagnostics() {
    let cases: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🔺️diff/🧭️child-coordinates/🔣️.json")).unwrap();
    for (number, case) in cases.as_array().unwrap().iter().enumerate() {
        let base: Vec<_> = (0..case["base"].as_u64().unwrap()).map(|_| XmlNode::Text { text: "original".into() }).collect();
        let diff = XmlChildrenDiff {
            removed: case["removed"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as usize).collect(),
            modified: case["modified"].as_array().unwrap().iter().map(|entry| XmlChildModified {
                index: entry[0].as_u64().unwrap() as usize,
                diff: match entry[1].as_str().unwrap() {
                    "ok" => XmlNodeDiff::Text { text: None },
                    "nested" => XmlNodeDiff::Element(XmlElementDiff::default()),
                    "none" => XmlNodeDiff::Replace { node: None },
                    _ => panic!("unknown fixture modification"),
                },
            }).collect(),
            added: case["added"].as_array().unwrap().iter().map(|value| XmlChildAdded { index: value.as_u64().unwrap() as usize, item: XmlNode::Text { text: "added".into() } }).collect(),
        };
        let mut cursor = XmlChildCoordinateCursor::new(base.len(), &diff);
        let staged = loop {
            assert_eq!(cursor.step(0).unwrap(), XmlChildCoordinateStep::Pending);
            match cursor.step(1) {
                Ok(XmlChildCoordinateStep::Pending) => panic!("one coordinate unit stalled"),
                Ok(XmlChildCoordinateStep::Progress) => {},
                Ok(XmlChildCoordinateStep::Complete) => break Ok(()),
                Ok(XmlChildCoordinateStep::Preflight(ordinal)) => {
                    assert_eq!(cursor.step(1).unwrap(), XmlChildCoordinateStep::Preflight(ordinal));
                    let probe = XmlChildrenDiff { modified: vec![diff.modified[ordinal].clone()], ..Default::default() };
                    if let Err(error) = probe.apply_children(&base) { break Err(error); }
                    cursor.accept_preflight();
                },
                Err(error) => break Err(error),
            }
        };
        let cold = diff.apply_children(&base).map(|_| ());
        for result in [staged, cold] {
            match (case["error"].as_str(), result) {
                (None, Ok(())) => {},
                (Some(code), Err(error)) => {
                    assert_eq!(error.code, format!("mutation.apply.{code}"), "case {number}");
                    assert_eq!(error.message, case["message"].as_str().unwrap(), "case {number}");
                    let target = case["path"].as_u64().map(|index| vec!["modified".to_string(), index.to_string()]).unwrap_or_default();
                    assert_eq!(error.target, target, "case {number}");
                },
                (expected, actual) => panic!("case {number}: expected {expected:?}, got {actual:?}"),
            }
        }
    }
}

#[test]
fn child_diff_composition_does_not_materialize_untouched_positions() {
    let far = usize::MAX / 4;
    let mut before = XmlChildrenDiff {
        removed: vec![far],
        added: vec![
            XmlChildAdded { index: far + 1, item: XmlNode::Text { text: "late".into() } },
            XmlChildAdded { index: 0, item: XmlNode::Text { text: "early".into() } },
        ],
        ..Default::default()
    };
    before.absorb(XmlChildrenDiff {
        removed: vec![0],
        modified: vec![XmlChildModified { index: far + 1, diff: XmlNodeDiff::Text { text: Some("changed".into()) } }],
        ..Default::default()
    });
    assert_eq!(before, XmlChildrenDiff {
        removed: vec![far],
        added: vec![XmlChildAdded { index: far, item: XmlNode::Text { text: "changed".into() } }],
        ..Default::default()
    });
}
