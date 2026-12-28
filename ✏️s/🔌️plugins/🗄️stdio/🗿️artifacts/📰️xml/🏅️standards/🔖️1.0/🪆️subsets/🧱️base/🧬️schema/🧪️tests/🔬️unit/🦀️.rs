use crate::XmlSnapshot;
use crate::standards::v1_0::subsets::base::schema::*;
use crate::schema::diff::{XmlChildAdded, XmlNodeDiff};
use semio_framework_test_fixtures::fixture_text;
use crate::schema::mutations::{
    InsertElementMutation, InsertElementPayload, RemoveElementMutation, RemoveElementPayload, SetAttributeMutation, SetAttributePayload, SetDeclarationMutation, SetDeclarationPayload, SetDoctypeMutation, SetDoctypePayload, SetTextMutation,
    SetTextPayload, XmlNodePath,
};
use crate::schema::snapshot::{XmlAttr, XmlDeclaration, XmlDoctype, XmlDocument, XmlNode, XmlQuote};
use crate::standards::v1_0::subsets::base::io::text::snapshot::{xml_document_from_text, xml_document_to_text, xml_document_to_text_checked};
use crate::{XmlDiff, XmlMutation, STDIO_XML_DOCUMENT_SCHEMA};
use protocol::command::DiffAlgebra;
use protocol::{ColdMutation, Mutation, MutationDiff};
use semio_plugin::ArtifactBuilder;

#[semio_framework_async_macros::async_test]
async fn schema_facets_reject_raw_doctype_and_source_shadow_state() {
    let facets = [
        include_str!("../../📸️snapshot/🦀️.rs"),
        include_str!("../../📸️snapshot/🟦️.ts"),
        include_str!("../../📸️snapshot/🔣️.json"),
        include_str!("../../../🚪️io/📝️text/📸️snapshot/🔗️.graphql"),
        include_str!("../../../🚪️io/📝️text/📸️snapshot/🛰️.proto"),
        include_str!("../../../🚪️io/📝️text/🔺️diff/📖️.grammar.semio"),
        include_str!("../../../🚪️io/💾️binary/🔺️diff/📡️.protocol.semio"),
        include_str!("../../../🚪️io/📝️text/🧬️mutations/📖️.grammar.semio"),
        include_str!("../../../🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio"),
    ];
    for facet in facets {
        for forbidden in [concat!("pub doctype: Option<", "String>"), concat!("raw ", "doctype"), concat!("source-", "field"), concat!("source-", "tok"), concat!("artifact-", "source"), concat!("semantic-", "blake3")] {
            assert!(!facet.to_ascii_lowercase().contains(&forbidden.to_ascii_lowercase()), "forbidden XML shadow-state facet: {forbidden}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn empty_snapshot_matches_schema() {
    let snapshot = empty_xml_snapshot();
    assert_eq!(snapshot.schema, STDIO_XML_DOCUMENT_SCHEMA);
}

#[semio_framework_async_macros::async_test]
async fn codec_round_trip() {
    let snap = empty_xml_snapshot();
    let text = pack::snapshot::ArtifactDsl::print_dsl(&snap);
    let parsed = <XmlSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).expect("parse");
    assert_eq!(parsed.schema, snap.schema);
    let bytes = pack::snapshot::ArtifactPack::encode_pack(&snap);
    let decoded = <XmlSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).expect("decode");
    assert_eq!(decoded, snap);
}

#[semio_framework_async_macros::async_test]
async fn snapshot_codecs_preserve_intermediate_boundaries_and_builder_refuses_invalid_wire() {
    let mut invalid = sample_snapshot();
    invalid.doc.doctype = Some(XmlDoctype { prolog_position: invalid.doc.prolog.len() as u64 + 1, name: "root".into(), external_id: None, declarations: Vec::new() });

    let text = crate::standards::v1_0::subsets::base::io::text::snapshot::encode_snapshot(&invalid);
    assert_eq!(crate::standards::v1_0::subsets::base::io::text::snapshot::decode_snapshot(&text).unwrap(), invalid);

    let mut binary = Vec::new();
    crate::standards::v1_0::subsets::base::io::binary::snapshot::encode_snapshot_binary(&invalid, &mut binary);
    assert_eq!(crate::standards::v1_0::subsets::base::io::binary::snapshot::decode_snapshot_binary(&mut store::ByteReader::new(&binary)).unwrap(), invalid);
    assert!(crate::standards::v1_0::subsets::base::io::XmlBuilderConstruction::from_snapshot(invalid).build().is_err(), "builder ingress must reject an out-of-range doctype position");

    let mut invalid_epilog = sample_snapshot();
    invalid_epilog.doc.epilog = vec![XmlNode::Element { name: "outside".into(), attrs: Vec::new(), children: Vec::new() }];
    let text = crate::standards::v1_0::subsets::base::io::text::snapshot::encode_snapshot(&invalid_epilog);
    assert_eq!(crate::standards::v1_0::subsets::base::io::text::snapshot::decode_snapshot(&text).unwrap(), invalid_epilog);
    assert!(crate::standards::v1_0::subsets::base::io::XmlBuilderConstruction::from_snapshot(invalid_epilog).build().is_err(), "builder ingress must reject a non-miscellaneous epilog node");
}

#[semio_framework_async_macros::async_test]
async fn snapshot_codecs_preserve_declarations_and_xml_wire_ingress_refuses_unpublishable_declarations() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🧭️document-boundaries/🔣️.json")).expect("neutral XML document-boundary fixture");
    for case in fixture["invalidAuthored"].as_array().expect("invalid authored cases").iter().skip(2) {
        let mut invalid = sample_snapshot();
        invalid.doc.root = Some(XmlNode::Element { name: "root".into(), attrs: Vec::new(), children: vec![XmlNode::Text { text: case["rootText"].as_str().expect("root text").into() }] });
        invalid.doc.declaration =
            Some(XmlDeclaration { version: "1.0".into(), encoding: Some(case["encoding"].as_str().expect("encoding").into()), standalone: None, quote: if case["quote"] == "single" { XmlQuote::Single } else { XmlQuote::Double } });
        let expected = case["error"].as_str().expect("error");

        let text = crate::standards::v1_0::subsets::base::io::text::snapshot::encode_snapshot(&invalid);
        assert_eq!(crate::standards::v1_0::subsets::base::io::text::snapshot::decode_snapshot(&text).unwrap(), invalid, "{}", case["id"]);
        let mut binary = Vec::new();
        crate::standards::v1_0::subsets::base::io::binary::snapshot::encode_snapshot_binary(&invalid, &mut binary);
        assert_eq!(crate::standards::v1_0::subsets::base::io::binary::snapshot::decode_snapshot_binary(&mut store::ByteReader::new(&binary)).unwrap(), invalid, "{}", case["id"]);
        assert!(crate::standards::v1_0::subsets::base::io::XmlBuilderConstruction::from_snapshot(invalid.clone()).build().is_err(), "{} builder ingress", case["id"]);
        assert_eq!(XmlArtifact::from_snapshot(invalid.clone()).expect_err("raw artifact conversion"), expected, "{}", case["id"]);
        let mut artifact = XmlArtifact::default();
        let before = artifact.clone();
        assert_eq!(artifact.set_snapshot(invalid.clone()).expect_err("raw artifact replacement"), expected, "{}", case["id"]);
        assert_eq!(artifact, before, "{} replacement must be atomic", case["id"]);
        let diff = XmlDiff { declaration: Some(invalid.doc.declaration.clone()), root: Some(XmlNodeDiff::Replace { node: invalid.doc.root.clone() }), ..Default::default() };
        assert!(protocol::apply_diff_cold(&diff, &sample_snapshot()).is_err(), "{} diff ingress", case["id"]);
        assert_eq!(xml_document_to_text_checked(&invalid.doc).expect_err("writer boundary"), expected, "{}", case["id"]);
    }

    let valid = XmlArtifact::from_snapshot(sample_snapshot()).expect("valid raw artifact conversion");
    assert!(xml_document_to_text_checked(&valid.to_snapshot().doc).expect("validated artifact renders").contains("hello"));
}

/// 🗣️ XML 1.0 §2.8 admits `'` and `"` interchangeably in the declaration's pseudo-attributes, so
/// which one a document uses is its own state and has to survive a parse/write cycle byte for byte
/// — the divergence `🎨️svg`'s `exact_native_analyzer_text_and_pack_roundtrip` caught against a real
/// third-party file, whose declaration is single-quoted. Double stays the default spelling, so a
/// declaration nobody quoted explicitly still writes `"`.
#[semio_framework_async_macros::async_test]
async fn declaration_quote_style_survives_a_parse_write_cycle() {
    for (source, expected) in [("<?xml version='1.0' encoding='UTF-8'?>\n<root/>", XmlQuote::Single), ("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<root/>", XmlQuote::Double)] {
        let doc = xml_document_from_text(source).expect("declaration parses");
        assert_eq!(doc.declaration.as_ref().expect("declaration present").quote, expected, "the delimiter `version` used is the declaration's own");
        assert_eq!(xml_document_to_text(&doc), source, "the declaration is written back with the delimiter it came in with");
    }

    let double = XmlDeclaration { version: "1.0".into(), encoding: None, standalone: None, ..Default::default() };
    assert_eq!(double.quote, XmlQuote::Double);
    assert!(double.quote.is_double());
}

//#region 🔖️Fixtures
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn sample_snapshot() -> XmlSnapshot {
    XmlSnapshot {
        schema: STDIO_XML_DOCUMENT_SCHEMA.into(),
        doc: XmlDocument {
            declaration: Some(XmlDeclaration { version: "1.0".into(), encoding: None, standalone: None, ..Default::default() }),
            doctype: None,
            prolog: vec![XmlNode::Comment { text: "before".into() }],
            epilog: vec![XmlNode::ProcessingInstruction { target: "after".into(), data: "a".into() }],
            root: Some(XmlNode::Element {
                name: "root".into(),
                attrs: vec![XmlAttr { name: "a".into(), value: "1".into() }],
                children: vec![XmlNode::Text { text: "hello".into() }, XmlNode::Element { name: "child".into(), attrs: Vec::new(), children: Vec::new() }],
            }),
        },
    }
}

/// 🌱 `sweep_a`/`sweep_b`: differ in EVERY mutable field. `declaration`/`doctype` both go
/// `Some(x) -> None` (tri-state `Some(None)`). `root`'s attrs (name-keyed, so a single triple
/// can show all three flavors at once) exercise removed+modified+added simultaneously. The
/// naive positional `between_children` (recipe-specified: pairwise `0..min`, base-tail
/// removed, other-tail added) can only ever show ONE of {removed-tail, added-tail} per
/// instance -- so `removed` is exercised at the top-level children triple and `added` at the
/// nested triple inside the modified child, while that same modified child's OWN diff
/// (name+attributes+children all `Some`) is the "modified-in-every-field" collection entry.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn sweep_a() -> XmlSnapshot {
    XmlSnapshot {
        schema: STDIO_XML_DOCUMENT_SCHEMA.into(),
        doc: XmlDocument {
            declaration: Some(XmlDeclaration { version: "1.0".into(), encoding: Some("UTF-8".into()), standalone: Some(true), ..Default::default() }),
            doctype: Some("<!DOCTYPE html>".into()),
            prolog: vec![XmlNode::ProcessingInstruction { target: "before".into(), data: "b".into() }],
            epilog: vec![XmlNode::Comment { text: "after".into() }],
            root: Some(XmlNode::Element {
                name: "root".into(),
                attrs: vec![XmlAttr { name: "keep".into(), value: "k".into() }, XmlAttr { name: "toRemove".into(), value: "r".into() }, XmlAttr { name: "toModify".into(), value: "old".into() }],
                children: vec![
                    XmlNode::Element { name: "modifyMe".into(), attrs: vec![XmlAttr { name: "x".into(), value: "1".into() }], children: vec![XmlNode::Element { name: "inner".into(), attrs: Vec::new(), children: Vec::new() }] },
                    XmlNode::Text { text: "stay".into() },
                    XmlNode::Element { name: "toDrop".into(), attrs: Vec::new(), children: Vec::new() },
                ],
            }),
        },
    }
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn sweep_b() -> XmlSnapshot {
    XmlSnapshot {
        schema: STDIO_XML_DOCUMENT_SCHEMA.into(),
        doc: XmlDocument {
            declaration: None,
            doctype: None,
            prolog: Vec::new(),
            epilog: Vec::new(),
            root: Some(XmlNode::Element {
                name: "rootRenamed".into(),
                attrs: vec![XmlAttr { name: "keep".into(), value: "k".into() }, XmlAttr { name: "toModify".into(), value: "new".into() }, XmlAttr { name: "added".into(), value: "a".into() }],
                children: vec![
                    XmlNode::Element {
                        name: "modifiedNow".into(),
                        attrs: vec![XmlAttr { name: "x".into(), value: "2".into() }, XmlAttr { name: "y".into(), value: "3".into() }],
                        children: vec![XmlNode::Element { name: "inner".into(), attrs: Vec::new(), children: Vec::new() }, XmlNode::Element { name: "innerNew".into(), attrs: Vec::new(), children: Vec::new() }],
                    },
                    XmlNode::Text { text: "stay".into() },
                ],
            }),
        },
    }
}
//#endregion 🔖️Fixtures

//#region 🔖️MutationDiffLaw
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn sample_mutations() -> Vec<XmlMutation> {
    vec![
        XmlMutation::SetDeclaration(SetDeclarationPayload { declaration: Some(XmlDeclaration { version: "1.1".into(), encoding: Some("UTF-8".into()), standalone: Some(false), ..Default::default() }) }),
        XmlMutation::SetDeclaration(SetDeclarationPayload { declaration: None }),
        XmlMutation::SetDoctype(SetDoctypePayload { doctype: Some("<!DOCTYPE foo>".into()) }),
        XmlMutation::InsertElement(InsertElementPayload { path: XmlNodePath::root(), index: 2, node: XmlNode::Text { text: "new".into() } }),
        XmlMutation::RemoveElement(RemoveElementPayload { path: XmlNodePath::root(), index: 1 }),
        XmlMutation::SetAttribute(SetAttributePayload { path: XmlNodePath::root(), name: "a".into(), value: Some("2".into()), index: None }),
        XmlMutation::SetAttribute(SetAttributePayload { path: XmlNodePath::root(), name: "b".into(), value: Some("new".into()), index: None }),
        XmlMutation::SetAttribute(SetAttributePayload { path: XmlNodePath::root(), name: "a".into(), value: None, index: None }),
        XmlMutation::SetText(SetTextPayload { path: XmlNodePath(vec![0]), text: "world".into() }),
    ]
}

#[semio_framework_async_macros::async_test]
async fn mutation_diff_law() {
    for mutation in sample_mutations() {
        let base = sample_snapshot();
        let diff_direct = ::semio_os_kernel::ColdMutation::diff(&mutation, &base);
        let applied_via_diff = protocol::apply_diff_cold(diff_direct.diff(), &base).unwrap();

        let mut via_apply = base.clone();
        let diff_from_apply = crate::apply_mutation(&mut via_apply, &mutation);

        assert_eq!(applied_via_diff, via_apply, "mutation_diff_law: apply mismatch for {mutation:?}");
        assert_eq!(diff_direct, diff_from_apply, "mutation_diff_law: diff mismatch for {mutation:?}");
    }
}
//#endregion 🔖️MutationDiffLaw

//#region 🔖️InverseLaw
#[semio_framework_async_macros::async_test]
async fn inverse_law() {
    for mutation in sample_mutations() {
        let base = sample_snapshot();

        let mut round_tripped = base.clone();
        crate::apply_mutation(&mut round_tripped, &mutation);
        for inverse_mutation in <XmlMutation as ColdMutation<XmlSnapshot>>::inverse(&mutation, &base).expect("valid retained mutation inverse fixture") {
            crate::apply_mutation(&mut round_tripped, &inverse_mutation);
        }
        assert_eq!(round_tripped, base, "inverse_law (mutation-level).await failed for {mutation:?}");

        let diff = ::semio_os_kernel::ColdMutation::diff(&mutation, &base);
        let next = protocol::apply_diff_cold(diff.diff(), &base).unwrap();
        let inverse_diff = DiffAlgebra::inverse(diff.diff(), &base);
        let restored = protocol::apply_diff_cold(&inverse_diff, &next).unwrap();
        assert_eq!(restored, base, "inverse_law (diff-level).await failed for {mutation:?}");
    }
}
//#endregion 🔖️InverseLaw

//#region 🔖️AbsorbLaw
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn two_child_root(a_name: &str, b_name: &str) -> XmlSnapshot {
    XmlSnapshot {
        schema: STDIO_XML_DOCUMENT_SCHEMA.into(),
        doc: XmlDocument {
            declaration: None,
            doctype: None,
            prolog: Vec::new(),
            epilog: Vec::new(),
            root: Some(XmlNode::Element {
                name: "root".into(),
                attrs: Vec::new(),
                children: vec![XmlNode::Element { name: a_name.into(), attrs: Vec::new(), children: Vec::new() }, XmlNode::Element { name: b_name.into(), attrs: Vec::new(), children: Vec::new() }],
            }),
        },
    }
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn assert_absorb_matches_sequential(base: &XmlSnapshot, d1: &XmlDiff, d2: &XmlDiff) -> XmlDiff {
    let sequential = protocol::apply_diff_cold(d2, &protocol::apply_diff_cold(d1, base).unwrap()).unwrap();
    let mut absorbed = d1.clone();
    MutationDiff::absorb(&mut absorbed, d2.clone());
    assert_eq!(protocol::apply_diff_cold(&absorbed, base).unwrap(), sequential, "absorb_law: apply(absorb(d1,d2), base) != sequential");
    absorbed
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn root_children_diff(diff: &XmlDiff) -> &crate::schema::diff::XmlChildrenDiff {
    match diff.root.as_ref().expect("root diff present") {
        XmlNodeDiff::Element(e) => e.children.as_ref().expect("children diff present"),
        other => panic!("expected element diff, got {other:?}"),
    }
}

#[semio_framework_async_macros::async_test]
async fn absorb_law() {
    {
        let base = two_child_root("a", "b");
        let d1 = ::semio_os_kernel::ColdMutation::diff(&XmlMutation::InsertElement(InsertElementPayload { path: XmlNodePath::root(), index: 2, node: XmlNode::Element { name: "f".into(), attrs: Vec::new(), children: Vec::new() } }), &base);
        let mid = protocol::apply_diff_cold(d1.diff(), &base).unwrap();
        let d2 = ::semio_os_kernel::ColdMutation::diff(&XmlMutation::RemoveElement(RemoveElementPayload { path: XmlNodePath::root(), index: 0 }), &mid);
        let absorbed = assert_absorb_matches_sequential(&base, d1.diff(), d2.diff());
        let triple = root_children_diff(&absorbed);
        assert_eq!(triple.removed, vec![0]);
        assert_eq!(triple.added.len(), 1);
        assert_eq!(triple.added[0].index, 1);
        let XmlNode::Element { name, .. } = &triple.added[0].item else { panic!("expected element") };
        assert_eq!(name, "f");
    }

    {
        let base = two_child_root("a", "b");
        let d1 = ::semio_os_kernel::ColdMutation::diff(&XmlMutation::InsertElement(InsertElementPayload { path: XmlNodePath::root(), index: 2, node: XmlNode::Element { name: "f".into(), attrs: Vec::new(), children: Vec::new() } }), &base);
        let mid = protocol::apply_diff_cold(d1.diff(), &base).unwrap();
        let d2 = ::semio_os_kernel::ColdMutation::diff(&XmlMutation::InsertElement(InsertElementPayload { path: XmlNodePath::root(), index: 2, node: XmlNode::Element { name: "g".into(), attrs: Vec::new(), children: Vec::new() } }), &mid);
        let absorbed = assert_absorb_matches_sequential(&base, d1.diff(), d2.diff());
        let triple = root_children_diff(&absorbed);
        assert_eq!(triple.added.len(), 2, "both inserts must survive absorb, not LWW-clobber");
        let names: Vec<&str> = triple
            .added
            .iter()
            .map(|a| match &a.item {
                XmlNode::Element { name, .. } => name.as_str(),
                _ => "",
            })
            .collect();
        assert!(names.contains(&"f"));
        assert!(names.contains(&"g"));
    }

    {
        let base = two_child_root("a", "b");
        let d1 = ::semio_os_kernel::ColdMutation::diff(&XmlMutation::InsertElement(InsertElementPayload { path: XmlNodePath::root(), index: 1, node: XmlNode::Element { name: "f".into(), attrs: Vec::new(), children: Vec::new() } }), &base);
        let mid = protocol::apply_diff_cold(d1.diff(), &base).unwrap();
        let d2 = ::semio_os_kernel::ColdMutation::diff(&XmlMutation::SetAttribute(SetAttributePayload { path: XmlNodePath(vec![1]), name: "k".into(), value: Some("v".into()), index: None }), &mid);
        let absorbed = assert_absorb_matches_sequential(&base, d1.diff(), d2.diff());
        let triple = root_children_diff(&absorbed);
        assert!(triple.modified.is_empty(), "patch-into-added must not surface as a separate modified entry");
        assert_eq!(triple.added.len(), 1);
        let XmlNode::Element { attrs, .. } = &triple.added[0].item else { panic!("expected element") };
        assert!(attrs.iter().any(|a| a.name == "k" && a.value == "v"));
    }

    {
        let base = two_child_root("a", "b");
        let d1 = ::semio_os_kernel::ColdMutation::diff(&XmlMutation::SetAttribute(SetAttributePayload { path: XmlNodePath(vec![1]), name: "k".into(), value: Some("v".into()), index: None }), &base);
        let mid = protocol::apply_diff_cold(d1.diff(), &base).unwrap();
        let d2 = ::semio_os_kernel::ColdMutation::diff(&XmlMutation::RemoveElement(RemoveElementPayload { path: XmlNodePath::root(), index: 1 }), &mid);
        let absorbed = assert_absorb_matches_sequential(&base, d1.diff(), d2.diff());
        let triple = root_children_diff(&absorbed);
        assert!(triple.modified.is_empty(), "modify of a since-removed item must not survive absorb");
        assert_eq!(triple.removed, vec![1]);
    }

    {
        let base = two_child_root("a", "b");
        let d1 = ::semio_os_kernel::ColdMutation::diff(&XmlMutation::InsertElement(InsertElementPayload { path: XmlNodePath::root(), index: 2, node: XmlNode::Element { name: "f".into(), attrs: Vec::new(), children: Vec::new() } }), &base);
        let mid1 = protocol::apply_diff_cold(d1.diff(), &base).unwrap();
        let d2 = ::semio_os_kernel::ColdMutation::diff(&XmlMutation::InsertElement(InsertElementPayload { path: XmlNodePath::root(), index: 2, node: XmlNode::Element { name: "g".into(), attrs: Vec::new(), children: Vec::new() } }), &mid1);
        let mid2 = protocol::apply_diff_cold(d2.diff(), &mid1).unwrap();
        let d3 = ::semio_os_kernel::ColdMutation::diff(&XmlMutation::RemoveElement(RemoveElementPayload { path: XmlNodePath::root(), index: 0 }), &mid2);
        let sequential = protocol::apply_diff_cold(d3.diff(), &mid2).unwrap();

        let mut left = d1.diff().clone();
        MutationDiff::absorb(&mut left, d2.diff().clone());
        MutationDiff::absorb(&mut left, d3.diff().clone());

        let mut d2_then_d3 = d2.diff().clone();
        MutationDiff::absorb(&mut d2_then_d3, d3.diff().clone());
        let mut right = d1.diff().clone();
        MutationDiff::absorb(&mut right, d2_then_d3);

        assert_eq!(protocol::apply_diff_cold(&left, &base).unwrap(), sequential, "absorb associativity (left) failed");
        assert_eq!(protocol::apply_diff_cold(&right, &base).unwrap(), sequential, "absorb associativity (right) failed");
    }
}
//#endregion 🔖️BetweenRoundtripLaw

//#region 🔖️CodecRetentionLaw
#[semio_framework_async_macros::async_test]
async fn codec_retention_law() {
    let fixture_text = include_str!("../../../📚️examples/🎬️demo/🖼️assets/🏷️.xml");
    let doc = crate::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text(fixture_text).expect("fixture parses");
    let re_encoded = crate::standards::v1_0::subsets::base::io::text::snapshot::xml_document_to_text(&doc);
    assert_eq!(re_encoded, fixture_text.trim());

    let snap = XmlSnapshot { schema: STDIO_XML_DOCUMENT_SCHEMA.into(), doc };
    let bytes = pack::snapshot::ArtifactPack::encode_pack(&snap);
    let decoded = <XmlSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).expect("decode");
    assert_eq!(decoded, snap);
}
//#endregion 🔖️FieldSweep

//#region 🔖️ConformanceLaws
/// 🧪️ P2-FG1: per-artifact conformance laws (`📖️grammar-recipe.md` §4's checklist item) --
/// grammar/protocol parseability, `Recognizer` against real fixtures AND real `print_op`/
/// `print_diff` output, `walk_protocol` against real `encode_pack`/`encode_op`/`encode_diff`
/// bytes, and the fixture-honesty round-trip. Lives beside the rest of this artifact's schema
/// tests (moved out of `⚙️engine`, ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES) --
/// these tests are this artifact's OWN early-warning, plus direct coverage of the
/// mutations/diff facets that harness does not auto-discover at all.
mod conformance_laws {
    use super::*;
    use crate::schema::{diff, mutations, snapshot};
    use protocol::{DiffBinary,DiffCodec,DiffText, OpBinary, OpText};

    /// ✅️ "committed files parse": all 6 handcrafted `.grammar.semio`/`.protocol.semio` files
    /// parse under the real dialect -- independent of, and cheaper than, the two `recognize`/
    /// `walk_protocol` laws below (a parse failure here fails fast with a clearer message).
    #[semio_framework_async_macros::async_test]
    async fn committed_facet_files_parse() {
        for (label, text) in [("snapshot grammar", crate::standards::v1_0::subsets::base::io::text::snapshot::COMPONENT_GRAMMAR_SEMIO), ("mutations grammar", crate::standards::v1_0::subsets::base::io::text::mutations::COMPONENT_GRAMMAR_SEMIO), ("diff grammar", crate::standards::v1_0::subsets::base::io::text::diff::COMPONENT_GRAMMAR_SEMIO)] {
            let grammar = semio_framework_dsl::parse_grammar(text).unwrap_or_else(|e| panic!("{label}: parse_grammar failed: {e:?}"));
            assert_eq!(grammar.dialect, semio_framework_dsl::SemioDialect::Grammar, "{label}: expected grammar dialect");
        }
        for (label, text) in [("snapshot protocol", crate::standards::v1_0::subsets::base::io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO), ("mutations protocol", crate::standards::v1_0::subsets::base::io::binary::mutations::COMPONENT_PROTOCOL_SEMIO), ("diff protocol", crate::standards::v1_0::subsets::base::io::binary::diff::COMPONENT_PROTOCOL_SEMIO)] {
            semio_framework_dsl::parse_protocol(text).unwrap_or_else(|e| panic!("{label}: parse_protocol failed: {e:?}"));
        }
    }

    /// ✅️ `grammar_conformance_law`: the snapshot grammar recognizes real `print_dsl` output for
    /// the demo document -- same preamble-stripped body reconstruction
    /// `m5_handcrafted_grammar_conformance`'s own `dsl_body_from_host_snapshot` uses, so this is a
    /// direct proof this artifact will pass that harness once graduated, not merely an analogue.
    #[semio_framework_async_macros::async_test]
    async fn grammar_conformance_law() {
        let grammar = semio_framework_dsl::parse_grammar(crate::standards::v1_0::subsets::base::io::text::snapshot::COMPONENT_GRAMMAR_SEMIO).expect("parse snapshot grammar");
        let recognizer = semio_framework_dsl::Recognizer::compile(&grammar, &semio_os_kernel::os_dsl::grammar::family_fragments().expect("OS family grammar"), semio_os_kernel::os_dsl::grammar::product_macros()).expect("selected grammar fragments");
        let text = pack::snapshot::ArtifactDsl::print_dsl(&demo_xml_snapshot());
        let (envelope, body) = store::semio_format::split_text_preamble(&text).expect("split preamble");
        let reconstructed = format!("{}\n{body}", envelope.envelope_id());
        assert!(recognizer.recognize(&reconstructed).expect("recognize"), "grammar did not recognize demo dsl body:\n{reconstructed}");
    }

    /// ✅️ `ops_grammar_conformance_law`: the mutations grammar recognizes real `print_op` output
    /// for every `XmlMutation` variant (`mutations::demo_mutation_cases()`).
    #[semio_framework_async_macros::async_test]
    async fn ops_grammar_conformance_law() {
        let grammar = semio_framework_dsl::parse_grammar(crate::standards::v1_0::subsets::base::io::text::mutations::COMPONENT_GRAMMAR_SEMIO).expect("parse mutations grammar");
        let recognizer = semio_framework_dsl::Recognizer::compile(&grammar, &semio_os_kernel::os_dsl::grammar::family_fragments().expect("OS family grammar"), semio_os_kernel::os_dsl::grammar::product_macros()).expect("selected grammar fragments");
        for mutation in mutations::demo_mutation_cases() {
            let printed = mutation.print_op();
            assert!(recognizer.recognize(&printed).unwrap_or(false), "mutations grammar did not recognize {printed:?} (from {mutation:?})");
        }
    }

    /// ✅️ `diff_grammar_conformance_law`: the diff grammar recognizes real `print_diff` output
    /// for every representative `XmlDiff` (`diff::demo_diff_cases()`), incl. the empty-line
    /// (all-`None`) diff and the `Replace` kind-change fallback.
    #[semio_framework_async_macros::async_test]
    async fn diff_grammar_conformance_law() {
        let grammar = semio_framework_dsl::parse_grammar(crate::standards::v1_0::subsets::base::io::text::diff::COMPONENT_GRAMMAR_SEMIO).expect("parse diff grammar");
        let recognizer = semio_framework_dsl::Recognizer::compile(&grammar, &semio_os_kernel::os_dsl::grammar::family_fragments().expect("OS family grammar"), semio_os_kernel::os_dsl::grammar::product_macros()).expect("selected grammar fragments");
        for d in diff::demo_diff_cases() {
            let printed = d.print_diff();
            assert!(recognizer.recognize(&printed).unwrap_or(false), "diff grammar did not recognize {printed:?} (from {d:?})");
        }
    }

    /// ✅️ `protocol_walk_law`: `walk_protocol` against REAL bytes for all three facets --
    /// snapshot pack (`encode_pack`, envelope-unwrapped first, matching how
    /// `m5_handcrafted_protocol_conformance` itself feeds `walk_protocol`), every demo
    /// mutation's `encode_op`, and every demo diff's `encode_diff` -- asserting `consumed ==
    /// bytes.len()`.
    #[semio_framework_async_macros::async_test]
    async fn protocol_walk_law() {
        let pack_spec = semio_framework_dsl::parse_protocol(crate::standards::v1_0::subsets::base::io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO).expect("parse snapshot protocol");
        let packed = pack::snapshot::ArtifactPack::encode_pack(&demo_xml_snapshot());
        let (_, inner) = store::semio_format::unwrap_binary(&packed).expect("unwrap semio envelope");
        let trace = semio_framework_dsl::walk_protocol(&pack_spec, &inner).unwrap_or_else(|e| panic!("walk_protocol(pack) failed @{}: {}", e.offset, e.message));
        assert_eq!(trace.consumed, inner.len(), "pack walk did not consume every byte");

        let op_spec = semio_framework_dsl::parse_protocol(crate::standards::v1_0::subsets::base::io::binary::mutations::COMPONENT_PROTOCOL_SEMIO).expect("parse mutations protocol");
        for mutation in mutations::demo_mutation_cases() {
            let bytes = mutation.encode_op().unwrap_or_else(|e| panic!("encode_op failed for {mutation:?}: {e:?}"));
            let trace = semio_framework_dsl::walk_protocol(&op_spec, &bytes).unwrap_or_else(|e| panic!("walk_protocol(op) failed for {mutation:?} @{}: {}", e.offset, e.message));
            assert_eq!(trace.consumed, bytes.len(), "op walk did not consume every byte for {mutation:?}");
        }

        let diff_spec = semio_framework_dsl::parse_protocol(crate::standards::v1_0::subsets::base::io::binary::diff::COMPONENT_PROTOCOL_SEMIO).expect("parse diff protocol");
        for d in diff::demo_diff_cases() {
            let bytes = d.encode_diff().unwrap_or_else(|e| panic!("encode_diff failed for {d:?}: {e:?}"));
            let trace = semio_framework_dsl::walk_protocol(&diff_spec, &bytes).unwrap_or_else(|e| panic!("walk_protocol(diff) failed for {d:?} @{}: {}", e.offset, e.message));
            assert_eq!(trace.consumed, bytes.len(), "diff walk did not consume every byte for {d:?}");
        }
    }

    /// ✅️ `fixture_honesty_law`: the shipped `.dsl.semio`/`.pack.semio` fixtures are GENUINE
    /// `print_dsl`/`encode_pack` output of `demo_xml_snapshot()` -- `parse_dsl(fixture) ==
    /// demo()`, `print_dsl(demo()) == fixture` (byte-for-byte), and the pack twin -- so the
    /// fixtures can never silently drift back to a fake again.
    #[semio_framework_async_macros::async_test]
    async fn fixture_honesty_law() {
        const FIXTURE_DSL: &str = include_str!("../../../📚️examples/🎬️demo/🖼️assets/🗣️.dsl.semio");
        const FIXTURE_PACK: &[u8] = include_bytes!("../../../📚️examples/🎬️demo/🖼️assets/🎒️.pack.semio");

        let demo = demo_xml_snapshot();

        let parsed = <XmlSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(FIXTURE_DSL).expect("parse shipped .dsl.semio fixture");
        assert_eq!(parsed, demo, "shipped .dsl.semio fixture does not parse back to demo_xml_snapshot()");
        assert_eq!(pack::snapshot::ArtifactDsl::print_dsl(&demo), FIXTURE_DSL, "print_dsl(demo_xml_snapshot()) drifted from the shipped .dsl.semio fixture");

        let decoded = <XmlSnapshot as pack::snapshot::ArtifactPack>::decode_pack(FIXTURE_PACK).expect("decode shipped .pack.semio fixture");
        assert_eq!(decoded, demo, "shipped .pack.semio fixture does not decode back to demo_xml_snapshot()");
        assert_eq!(pack::snapshot::ArtifactPack::encode_pack(&demo), FIXTURE_PACK, "encode_pack(demo_xml_snapshot()) drifted from the shipped .pack.semio fixture");
    }


}
//#endregion 🔖️ConformanceLaws

/// ⚖️ `mutation_inverse_sum_law`: for every leaf the inverse diffs sum to the negative forward diff.
#[semio_framework_async_macros::async_test]
async fn mutation_inverse_sum_law_holds_for_every_leaf() {
    let base = sample_snapshot();
    for mutation in sample_mutations() {
        protocol::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &base).await;
    }
}

#[test]
fn utf16_decoder_resumes_one_byte_at_a_time_and_rejects_malformed_input() {
    use crate::standards::v1_0::subsets::base::io::text::snapshot::utf16::{Utf16Decoder, Utf16Error, Utf16Order};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🚪️io/📝️text/📸️snapshot/🧪️tests/🧫️fixtures/utf16.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let order = match case["order"].as_str().unwrap() { "little" => Utf16Order::Little, "big" => Utf16Order::Big, _ => panic!("unknown order") };
        let hex = case["hex"].as_str().unwrap();
        let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2], 16).unwrap()).collect();
        let mut decoder = Utf16Decoder::new(order);
        let mut text = String::new();
        let mut error = None;
        for byte in bytes {
            if let Err(failure) = decoder.push(byte) { error = Some(failure); break; }
            if let Some(character) = decoder.pop() { text.push(character); }
        }
        if error.is_none() { error = decoder.finish().err(); }
        let expected = match case["error"].as_str() { Some("odd-length") => Some(Utf16Error::OddLength), Some("unpaired-surrogate") => Some(Utf16Error::UnpairedSurrogate), None => None, other => panic!("unknown refusal {other:?}") };
        assert_eq!(error, expected, "{case}");
        if let Some(expected) = case["text"].as_str() { assert_eq!(text, expected); }
    }
}

#[test]
fn utf16_decoder_keeps_ready_output_until_drained() {
    use crate::standards::v1_0::subsets::base::io::text::snapshot::utf16::{Utf16Decoder, Utf16Error, Utf16Order};
    let mut decoder = Utf16Decoder::new(Utf16Order::Little);
    decoder.push(b'A').unwrap(); decoder.push(0).unwrap();
    assert_eq!(decoder.peek(), Some('A'));
    assert_eq!(decoder.push(b'B'), Err(Utf16Error::OutputPending));
    assert_eq!(decoder.finish(), Err(Utf16Error::OutputPending));
    assert_eq!(decoder.peek(), Some('A'));
    assert_eq!(decoder.pop(), Some('A'));
    decoder.push(b'B').unwrap(); decoder.push(0).unwrap();
    assert_eq!(decoder.pop(), Some('B'));
    assert_eq!(decoder.finish(), Ok(()));
    assert_eq!(decoder.push(0), Err(Utf16Error::Finished));
}

#[test]
fn utf16_signature_waits_for_ambiguous_prefix_and_rejects_utf32() {
    use crate::standards::v1_0::subsets::base::io::text::snapshot::utf16::{utf16_signature, Utf16Order, Utf16Signature};
    assert_eq!(utf16_signature(&[0xff, 0xfe], false), Utf16Signature::NeedMore);
    assert_eq!(utf16_signature(&[0xff, 0xfe, b'<', 0], false), Utf16Signature::Utf16 { order: Utf16Order::Little, bom_bytes: 2 });
    assert_eq!(utf16_signature(&[0xfe, 0xff], false), Utf16Signature::Utf16 { order: Utf16Order::Big, bom_bytes: 2 });
    assert_eq!(utf16_signature(&[0, b'<'], false), Utf16Signature::Utf16 { order: Utf16Order::Big, bom_bytes: 0 });
    assert_eq!(utf16_signature(&[b'<', 0, b'x', 0], false), Utf16Signature::Utf16 { order: Utf16Order::Little, bom_bytes: 0 });
    assert_eq!(utf16_signature(&[0xff, 0xfe, 0, 0], false), Utf16Signature::Other);
    assert_eq!(utf16_signature(&[b'<', 0, 0, 0], false), Utf16Signature::Other);
    assert_eq!(utf16_signature(b"<x", false), Utf16Signature::Other);
}

#[test]
fn utf16_measures_exact_utf8_extent_and_respects_output_ceiling() {
    use crate::standards::v1_0::subsets::base::io::text::snapshot::utf16::{Utf16Error, Utf16Measure, Utf16Order};
    let source = [0xea, 0x96, 0x3d, 0xd8, 0x00, 0xde];
    let mut exact = Utf16Measure::new(Utf16Order::Little, 7);
    for byte in source { exact.push(byte).unwrap(); }
    assert_eq!(exact.finish(), Ok(7));
    let mut short = Utf16Measure::new(Utf16Order::Little, 6);
    for byte in &source[..5] { short.push(*byte).unwrap(); }
    assert_eq!(short.push(source[5]), Err(Utf16Error::OutputLimit));
}

#[test]
fn transcoded_utf16_declaration_matches_transport_and_publishes_utf8() {
    use crate::standards::v1_0::subsets::base::io::text::snapshot::{XmlCursorStep, XmlDocumentCursor, utf16::Utf16Order};
    for (encoding, order, valid) in [("UTF-16", Utf16Order::Little, true), ("UTF-16BE", Utf16Order::Big, true), ("UTF-16BE", Utf16Order::Little, false), ("UTF-8", Utf16Order::Little, false)] {
        let text = format!("<?xml version=\"1.0\" encoding=\"{encoding}\"?><root>雪</root>");
        let mut cursor = XmlDocumentCursor::new_transcoded_utf16(text, order);
        let result = loop { match cursor.advance(1) { Ok(XmlCursorStep::More) => {}, result => break result } };
        match result {
            Ok(XmlCursorStep::Complete(document)) if valid => assert_eq!(document.declaration.unwrap().encoding.as_deref(), Some("UTF-8")),
            Err(_) if !valid => {},
            _ => panic!("declaration acceptance mismatch"),
        }
    }
}

#[test]
fn utf16_paid_append_and_cancellation_close_both_owners() {
    use crate::standards::v1_0::subsets::base::io::text::snapshot::utf16::{Utf16Order, Utf16Write};
    use semio_framework_value::{effect_fixture::{settled, with_effect}, RetainedCloneGrant, RetainedUtf8Buffer};
    use semio_framework_value::retained_clone::RetainedCloneClose;
    fn grant(demand: semio_framework_value::RetirementDemand) -> RetainedCloneGrant {
        RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes.max(256), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth }
    }
    for complete in [false, true] {
        let mut source = Some(vec![0xea, 0x96, 0x3d, 0xd8, 0x00, 0xde]);
        let mut sink = RetainedUtf8Buffer::new(7);
        let demand = sink.reserve_demand();
        let paid = with_effect(grant(demand), 1, &mut None, |effect| {
            assert!(effect.performed(1).unwrap());
            let progress = sink.reserve(effect.grant()).unwrap();
            *effect.actual() = Some(progress.retained_capacity_bytes);
            progress
        });
        assert_eq!(paid.retained_capacity_bytes, 7);
        let mut born = source.as_ref().unwrap().capacity() + paid.retained_capacity_bytes;
        let mut released = 0usize;
        let mut writer = Utf16Write::new(source.as_deref().unwrap(), Utf16Order::Little, 0).unwrap();
        let mut turns = 0;
        while !writer.complete() && (complete || turns < 3) {
            let demand = writer.demand(&sink).unwrap();
            let denied = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant(demand) };
            assert_eq!(with_effect(denied, 1, &mut None, |effect| writer.step(source.as_deref().unwrap(), &mut sink, effect).unwrap()).copied_items, 0);
            let progress = with_effect(grant(demand), 1, &mut None, |effect| writer.step(source.as_deref().unwrap(), &mut sink, effect).unwrap());
            assert_eq!(progress.copied_items, 1);
            assert!(progress.fits(grant(demand)));
            turns += 1;
        }
        let mut output = None;
        if complete {
            assert_eq!(sink.original(), Some("雪😀"));
            let demand = sink.take_demand().unwrap();
            let (taken, progress) = with_effect(grant(demand), 1, &mut None, |effect| {
                assert!(effect.performed(1).unwrap());
                sink.take(effect.grant()).unwrap().unwrap()
            });
            assert!(progress.fits(grant(demand)));
            assert_eq!(taken, "雪😀");
            output = Some(taken);
        }
        sink.begin_close();
        while !sink.terminal_is_empty() {
            let demand = sink.close_demand(256).unwrap();
            let step = settled(with_effect(grant(demand), 1 << 20, &mut None, |effect| sink.close_step(effect))).result.unwrap();
            let progress = step.progress();
            assert!(progress.fits(grant(demand)));
            born += progress.retained_capacity_bytes; released += progress.released_bytes;
        }
        let mut close = RetainedCloneClose::default();
        while source.is_some() || !close.is_empty() {
            let demand = close.next_owner_demands::<Vec<u8>>(source.is_some(), &None, 256).unwrap();
            let step = with_effect(grant(demand), 1 << 20, &mut None, |effect| {
                if close.is_empty() { close.begin_granted(&mut source, effect).result.unwrap().unwrap() }
                else { settled(close.step_granted(256, effect)).result.unwrap() }
            });
            let progress = step.progress();
            assert!(progress.fits(grant(demand)));
            born += progress.retained_capacity_bytes; released += progress.released_bytes;
        }
        assert!(source.is_none());
        let mut close_output = RetainedCloneClose::default();
        while output.is_some() || !close_output.is_empty() {
            let demand = close_output.next_owner_demands::<String>(output.is_some(), &None, 256).unwrap();
            let step = with_effect(grant(demand), 1 << 20, &mut None, |effect| {
                if close_output.is_empty() { close_output.begin_granted(&mut output, effect).result.unwrap().unwrap() }
                else { settled(close_output.step_granted(256, effect)).result.unwrap() }
            });
            let progress = step.progress();
            assert!(progress.fits(grant(demand)));
            born += progress.retained_capacity_bytes; released += progress.released_bytes;
        }
        assert!(output.is_none());
        assert_eq!(released, born);
    }
}

#[test]
fn utf16_owned_work_funds_transfer_and_cancellation() {
    use crate::standards::v1_0::subsets::base::io::text::snapshot::utf16::{Utf16Order, Utf16OwnedWork};
    use semio_framework_value::{effect_fixture::{settled, with_effect}, RetainedCloneGrant};
    use semio_framework_value::retained_clone::RetainedCloneClose;
    fn grant(d: semio_framework_value::RetirementDemand) -> RetainedCloneGrant {
        RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes.max(256), maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth }
    }
    for complete in [false, true] {
        let source = vec![0xea, 0x96, 0x3d, 0xd8, 0, 0xde];
        let mut born = source.capacity();
        let mut released = 0;
        let mut work = Utf16OwnedWork::new(source, Utf16Order::Little, 0, 7).unwrap();
        let mut turns = 0;
        while !work.ready() && (complete || turns < 4) {
            let demand = work.demand().unwrap();
            let denied = RetainedCloneGrant { maximum_items: 0, ..grant(demand) };
            assert_eq!(with_effect(denied, 1, &mut None, |effect| work.step(effect).unwrap()).copied_items, 0);
            let progress = with_effect(grant(demand), 1, &mut None, |effect| work.step(effect).unwrap());
            assert!(progress.fits(grant(demand)));
            born += progress.retained_capacity_bytes;
            turns += 1;
        }
        let mut output = None;
        if complete {
            let demand = work.demand().unwrap();
            let (text, progress) = with_effect(grant(demand), 1, &mut None, |effect| work.take(effect).unwrap().unwrap());
            assert!(progress.fits(grant(demand)));
            assert_eq!(text, "雪😀");
            output = Some(text);
        }
        work.begin_close();
        while !work.terminal_is_empty() {
            let demand = work.close_demand(256).unwrap();
            let step = settled(with_effect(grant(demand), 1 << 20, &mut None, |effect| work.close_step(256, effect))).result.unwrap();
            let progress = step.progress();
            assert!(progress.fits(grant(demand)));
            born += progress.retained_capacity_bytes;
            released += progress.released_bytes;
        }
        let mut close = RetainedCloneClose::default();
        while output.is_some() || !close.is_empty() {
            let demand = close.next_owner_demands::<String>(output.is_some(), &None, 256).unwrap();
            let step = with_effect(grant(demand), 1 << 20, &mut None, |effect| {
                if close.is_empty() { close.begin_granted(&mut output, effect).result.unwrap().unwrap() }
                else { settled(close.step_granted(256, effect)).result.unwrap() }
            });
            let progress = step.progress();
            born += progress.retained_capacity_bytes;
            released += progress.released_bytes;
        }
        assert_eq!(born, released);
    }
}
