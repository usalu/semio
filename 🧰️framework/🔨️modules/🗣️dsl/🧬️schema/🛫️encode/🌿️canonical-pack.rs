//! 🌿️ Borrowed canonical tree nodes projected into intrinsic Pack roles.
use super::{FieldProjectionView, ValueError};
use semio_framework_pack_json::{ArtifactCanonicalJsonNode as Node, ArtifactCanonicalJsonText as Text, ArtifactCanonicalJsonTree};
use semio_framework_value::{Number,ValueRefusalKind};

fn unsupported()->ValueError{ValueError::literal(ValueRefusalKind::UnsupportedOwner,"canonical text requires an owned conversion before Pack projection")}

/// 🧭️ Lends the canonical node without allocating a replacement owner.
pub fn intrinsic_pack_view(tree:&dyn ArtifactCanonicalJsonTree)->Result<FieldProjectionView<'_>,ValueError>{
 if let Some(bytes)=tree.canonical_tree_octets(){return Ok(FieldProjectionView::IntrinsicBytes(bytes))}
 if let Some(bytes)=tree.canonical_tree_octet_source(){return Ok(FieldProjectionView::IntrinsicBytesSource(bytes))}
 Ok(match tree.canonical_tree_node()?{
  Node::Null=>FieldProjectionView::IntrinsicNull,
  Node::Bool(value)=>FieldProjectionView::IntrinsicBool(value),
  Node::I64(value)=>FieldProjectionView::IntrinsicNumber(Number::Int(value)),
  Node::U64(value)=>FieldProjectionView::IntrinsicNumber(Number::UInt(value)),
  Node::I128(value)=>FieldProjectionView::IntrinsicNumber(Number::Int(i64::try_from(value).map_err(|_|unsupported())?)),
  Node::U128(value)=>FieldProjectionView::IntrinsicNumber(Number::UInt(u64::try_from(value).map_err(|_|unsupported())?)),
  Node::F32(value)=>FieldProjectionView::IntrinsicNumber(Number::Float(value as f64)),
  Node::F64(value)=>FieldProjectionView::IntrinsicNumber(Number::Float(value)),
  Node::String(value)|Node::Text(Text::Contiguous(value))=>FieldProjectionView::IntrinsicText(value),
  Node::Text(Text::Native(value))=>FieldProjectionView::intrinsic_native_text(value),
  Node::Array(length)=>FieldProjectionView::IntrinsicArray(length),
  Node::Object(length)=>FieldProjectionView::IntrinsicObject(length),
  Node::U64Text(_)|Node::I64Text(_)|Node::F32HexWord(_)|Node::Text(Text::Octets(_)|Text::PrefixedOctets{..})=>return Err(unsupported()),
 })
}

/// 🔑️ Lends a contiguous key; derived or paged keys cannot satisfy this interface.
pub fn intrinsic_pack_key(tree:&dyn ArtifactCanonicalJsonTree,ordinal:usize)->Result<&str,ValueError>{
 match tree.canonical_tree_key(ordinal)?{Text::Contiguous(value)=>Ok(value),_=>Err(unsupported())}
}

#[cfg(test)]
mod tests{
 use super::*;
 use semio_framework_value::DslValue;
 #[test]
 fn canonical_values_project_without_losing_their_original_bytes(){
  let value=DslValue::Object(vec![("text".into(),DslValue::String("Grüezi".into())),("data".into(),DslValue::Bytes(vec![0,255,42]))]);
  assert!(matches!(intrinsic_pack_view(&value).unwrap(),FieldProjectionView::IntrinsicObject(2)));
  assert_eq!(intrinsic_pack_key(&value,0).unwrap(),"text");
  let text=value.canonical_tree_child(0).unwrap();
  assert!(matches!(intrinsic_pack_view(text).unwrap(),FieldProjectionView::IntrinsicText("Grüezi")));
  let data=value.canonical_tree_child(1).unwrap();
  assert!(matches!(intrinsic_pack_view(data).unwrap(),FieldProjectionView::IntrinsicBytes([0,255,42])));
  assert!(intrinsic_pack_key(&value,2).is_err());
 }
 #[test]
 fn derived_text_is_refused_instead_of_misrepresented(){
  struct Decimal;
  impl ArtifactCanonicalJsonTree for Decimal{fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::U64Text(12))}}
  assert!(intrinsic_pack_view(&Decimal).is_err());
 }
}
