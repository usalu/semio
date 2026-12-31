//! 🔗️ An exact borrowed original compressed-frame range, without copying its source.
use protocol::codec::{OriginalWireSourceIdentity,RetainedWireByteSource};

/// 🪟️ Keeps the original source authority while exposing only the admitted absolute byte range.
pub(super) struct OriginalDeflateRange<'a,S:RetainedWireByteSource+?Sized> {
 source:&'a S, identity:OriginalWireSourceIdentity, start:usize, end:usize,
}
impl<'a,S:RetainedWireByteSource+?Sized> OriginalDeflateRange<'a,S> {
 /// 📏️ Rejects an inverted or out-of-extent range before any byte is observed.
 pub(super) fn new(source:&'a S,range:(usize,usize))->Option<Self>{
  let identity=source.original_source_identity();
  if range.0>range.1||range.1>identity.extent{return None}
  Some(Self{source,identity,start:range.0,end:range.1})
 }
 fn unchanged(&self)->bool { self.source.original_source_identity()==self.identity }
}
impl<S:RetainedWireByteSource+?Sized> RetainedWireByteSource for OriginalDeflateRange<'_,S> {
 fn original_source_identity(&self)->OriginalWireSourceIdentity { self.source.original_source_identity() }
 fn byte_at(&self,index:usize)->Option<u8>{
  if !self.unchanged()||index<self.start||index>=self.end{return None}
  self.source.byte_at(index)
 }
 fn contiguous(&self,start:usize,length:usize)->Option<&[u8]>{
  if !self.unchanged()||start<self.start||start.checked_add(length)?>self.end{return None}
  self.source.contiguous(start,length)
 }
 fn contiguous_prefix(&self,start:usize,maximum:usize)->Option<&[u8]>{
  if !self.unchanged()||start<self.start||start>=self.end{return None}
  let bytes=self.source.contiguous_prefix(start,maximum.min(self.end-start))?;
  if bytes.len()>maximum.min(self.end-start){return None} Some(bytes)
 }
}
