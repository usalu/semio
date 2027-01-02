use super::super::{intrinsic_pack_key, intrinsic_pack_view, FieldProjectionView as View};
use semio_framework_pack_json::{ArtifactCanonicalJsonNode as Node, ArtifactCanonicalJsonText as Text, ArtifactCanonicalJsonTree};
use semio_framework_value::{Number, ValueError, ValueRefusalKind};

struct Fixture(Node<'static>, Text<'static>);
impl ArtifactCanonicalJsonTree for Fixture {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(self.0) }
    fn canonical_tree_key(&self, _: usize) -> Result<Text<'_>, ValueError> { Ok(self.1) }
}
struct Bytes;
impl ArtifactCanonicalJsonTree for Bytes {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::Array(3)) }
    fn canonical_tree_octets(&self) -> Option<&[u8]> { Some(b"abc") }
}

#[test]
fn maps_borrowed_roles_and_refuses_unrepresentable_roles() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("canonical-pack.json")).unwrap();
    let key = Text::Contiguous("key");
    assert!(matches!(intrinsic_pack_view(&Fixture(Node::Null,key)),Ok(View::IntrinsicNull)));
    assert!(matches!(intrinsic_pack_view(&Fixture(Node::Bool(true),key)),Ok(View::IntrinsicBool(true))));
    assert!(matches!(intrinsic_pack_view(&Fixture(Node::I64(-17),key)),Ok(View::IntrinsicNumber(Number::Int(v))) if v == fixture["integer"].as_i64().unwrap()));
    assert!(matches!(intrinsic_pack_view(&Fixture(Node::U64(42),key)),Ok(View::IntrinsicNumber(Number::UInt(v))) if v == fixture["unsigned"].as_u64().unwrap()));
    assert!(matches!(intrinsic_pack_view(&Fixture(Node::F32(1.25),key)),Ok(View::IntrinsicNumber(Number::Float(v))) if v == fixture["float"].as_f64().unwrap()));
    assert!(matches!(intrinsic_pack_view(&Fixture(Node::F64(1.25),key)),Ok(View::IntrinsicNumber(Number::Float(v))) if v == fixture["float"].as_f64().unwrap()));
    assert!(matches!(intrinsic_pack_view(&Fixture(Node::String("Fachwerk Δ"),key)),Ok(View::IntrinsicText(v)) if v == fixture["text"].as_str().unwrap()));
    assert!(matches!(intrinsic_pack_view(&Fixture(Node::Array(3),key)),Ok(View::IntrinsicArray(v)) if v == fixture["arrayLength"].as_u64().unwrap() as usize));
    assert!(matches!(intrinsic_pack_view(&Fixture(Node::Object(2),key)),Ok(View::IntrinsicObject(v)) if v == fixture["objectLength"].as_u64().unwrap() as usize));
    assert!(matches!(intrinsic_pack_view(&Bytes),Ok(View::IntrinsicBytes(b"abc"))));
    assert_eq!(intrinsic_pack_key(&Fixture(Node::Null,key),0).unwrap(),"key");
    let octets = semio_framework_pack_json::ArtifactCanonicalOctetSource::Slice(b"abc");
    for key in [Text::Octets(octets),Text::PrefixedOctets{prefix:"data:",source:octets}] {
        assert!(matches!(intrinsic_pack_key(&Fixture(Node::Null,key),0),Err(error) if matches!(error.kind,ValueRefusalKind::UnsupportedOwner)));
    }
    let paged = semio_framework_value::paged::PagedUtf8::<8192>::try_from_str("Fachwerk Δ").unwrap();
    assert!(matches!(intrinsic_pack_view(&paged),Ok(View::IntrinsicTextSource(_))));
    for node in [Node::U64Text(1),Node::I64Text(-1),Node::F32HexWord(1.0),Node::I128(i128::MAX),Node::U128(u128::MAX),Node::Text(Text::Octets(semio_framework_pack_json::ArtifactCanonicalOctetSource::Slice(b"abc"))),Node::Text(Text::PrefixedOctets{prefix:"data:",source:semio_framework_pack_json::ArtifactCanonicalOctetSource::Slice(b"abc")})] {
        assert!(matches!(intrinsic_pack_view(&Fixture(node,key)),Err(error) if matches!(error.kind,ValueRefusalKind::UnsupportedOwner)));
    }
}
