//! 🧾️ Projects caller-ordered borrowed text pairs as a JSON tuple array.
use super::{JsonWriteNode,JsonWriteSource};
use semio_framework_value::{ValueError,paged::Utf8Text};

/// 🗂️ Lends each identifier and its native paged text without moving either owner.
pub trait JsonTextPairSource{
 fn pair_count(&self)->usize;
 fn pair_at(&self,index:usize)->Option<(&str,&dyn Utf8Text)>;
}
/// 🧵️ Serializes source order as [[identifier, text], ...]; the caller supplies sorted unique identifiers.
pub struct JsonBorrowedTextPairs<'a,S:JsonTextPairSource+?Sized>{source:&'a S}
impl<'a,S:JsonTextPairSource+?Sized> JsonBorrowedTextPairs<'a,S>{
 pub fn new(source:&'a S)->Self{Self{source}}
}
impl<S:JsonTextPairSource+?Sized> JsonWriteSource for JsonBorrowedTextPairs<'_,S>{
 fn node_at_path(&self,path:&[usize])->Result<JsonWriteNode<'_>,ValueError>{
  match path{
   []=>Ok(JsonWriteNode::Array(self.source.pair_count())),
   [index]=>{self.source.pair_at(*index).ok_or_else(||ValueError::invariant("JSON text pair disappeared"))?;Ok(JsonWriteNode::Array(2))},
   [index,0]=>self.source.pair_at(*index).map(|pair|JsonWriteNode::String(pair.0)).ok_or_else(||ValueError::invariant("JSON text pair identifier disappeared")),
   [index,1]=>self.source.pair_at(*index).map(|pair|JsonWriteNode::NativeString(pair.1)).ok_or_else(||ValueError::invariant("JSON text pair value disappeared")),
   _=>Err(ValueError::invariant("JSON text pair path is invalid")),
  }
 }
 fn object_key_at_path(&self,_:&[usize],_:usize)->Result<&str,ValueError>{Err(ValueError::invariant("JSON text pairs have no object keys"))}
}
