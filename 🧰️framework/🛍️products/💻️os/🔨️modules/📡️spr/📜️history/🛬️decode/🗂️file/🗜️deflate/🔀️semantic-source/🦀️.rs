//! 🔀️ Keeps original dictionary bytes and inflated semantic bytes in distinct source domains.
use super::RetainedHistoryDeflatePayload;
use protocol::codec::{OriginalWireSourceIdentity,RetainedWireByteSource};

/// 🔗️ Authenticates a complete paid payload against its original source and verified frame range.
pub(super) struct HistorySemanticSources<'a,S:RetainedWireByteSource+?Sized>{
 original:&'a S, payload:&'a RetainedHistoryDeflatePayload, identity:OriginalWireSourceIdentity,
 range:(usize,usize), decoded_len:usize,
}
impl<'a,S:RetainedWireByteSource+?Sized> HistorySemanticSources<'a,S>{
 /// 🏁️ Rejects mismatched original custody, frame range or incomplete decoded output.
 pub(super) fn new(original:&'a S,payload:&'a RetainedHistoryDeflatePayload,range:(usize,usize),decoded_len:usize)->Option<Self>{
  let identity=original.original_source_identity();
  if range.0>range.1||range.1>identity.extent||payload.compressed_source_identity()!=identity
   ||!payload.verified_complete()||payload.original_range()!=range||payload.original_source_identity().extent!=decoded_len{return None}
  Some(Self{original,payload,identity,range,decoded_len})
 }
 /// 🪟️ Returns distinct original and decoded domains only while their provenance is unchanged.
 pub(super) fn sources(&self)->Option<(&'a S,&'a RetainedHistoryDeflatePayload)>{
  if self.original.original_source_identity()!=self.identity||self.payload.compressed_source_identity()!=self.identity
   ||!self.payload.verified_complete()||self.payload.original_range()!=self.range||self.payload.original_source_identity().extent!=self.decoded_len{return None}
  Some((self.original,self.payload))
 }
}
