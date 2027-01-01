//! 🔤️ Borrowed exact graph scalar text for the canonical JSON tree.
use crate::PropertyValue;
use semio_framework_pack_json::{ArtifactCanonicalJsonNode as Node,ArtifactCanonicalJsonText as Text,ArtifactCanonicalOctetSource};
use semio_framework_value::paged::Utf8Text;
const PREFIX:&str="~semio.property/v1~";
const INTEGER:&str="~semio.property/v1~i:";
const REFERENCE:&str="~semio.property/v1~r:";
const ESCAPE:&str="~semio.property/v1~s:";
const BYTES:&str="~semio.property/v1~b:";

fn text(value:&PropertyValue)->Option<(&'static str,&str)>{match value{PropertyValue::Integer(value)=>Some((INTEGER,value)),PropertyValue::Ref(value)=>Some((REFERENCE,value)),PropertyValue::String(value)if value.starts_with(PREFIX)=>Some((ESCAPE,value)),_=>None}}
impl Utf8Text for PropertyValue{
 fn text_bytes(&self)->usize{text(self).map_or(0,|(prefix,value)|prefix.len()+value.len())}
 fn text_chunk_count(&self)->usize{text(self).map_or(0,|(_,value)|1+usize::from(!value.is_empty()))}
 fn text_chunk(&self,index:usize)->Option<&str>{let(prefix,value)=text(self)?;match index{0=>Some(prefix),1 if !value.is_empty()=>Some(value),_=>None}}
}
/// 🌲️ Borrows a typed or escaped scalar as a canonical streaming text node.
pub(super) fn scalar_node(source:&PropertyValue)->Option<Node<'_>>{
 match source{
  PropertyValue::Integer(_)|PropertyValue::Ref(_)=>Some(Node::Text(Text::Native(source))),
  PropertyValue::String(value)if value.starts_with(PREFIX)=>Some(Node::Text(Text::Native(source))),
  PropertyValue::Bytes(bytes)=>Some(Node::Text(Text::PrefixedOctets{prefix:BYTES,source:ArtifactCanonicalOctetSource::Slice(bytes)})),
  _=>None,
 }
}
