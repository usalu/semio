//! 📚 Ticket-only funded assembly of complete Viewer record and binding arrays.
use super::candidate::ImageBinding;
use semio_framework_value::{DslValue,RetainedCloneGrant,RetainedCloneProgress,retirement::RetireOwned};

/// 🧺 Owns previously funded empty vector capacities and every accepted record.
pub struct ViewerRecords{records:Vec<DslValue>,bindings:Vec<Option<ImageBinding>>,expected:usize}
impl ViewerRecords{
 /// 🎟️ Admits pre-funded, empty vectors without allocating.
 pub fn admit(records:Vec<DslValue>,bindings:Vec<Option<ImageBinding>>,expected:usize,grant:RetainedCloneGrant)->Result<(Self,RetainedCloneProgress),(Vec<DslValue>,Vec<Option<ImageBinding>>)>{
  if !records.is_empty()||!bindings.is_empty()||records.capacity()<expected||bindings.capacity()<expected||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<std::mem::size_of::<Self>(){return Err((records,bindings))}
  Ok((Self{records,bindings,expected},RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Self>(),..Default::default()}))
 }
 /// ➕ Moves one already funded record and its binding only when fully paid.
 pub fn push(&mut self,record:DslValue,binding:Option<ImageBinding>,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,(DslValue,Option<ImageBinding>)>{
  let bytes=std::mem::size_of::<DslValue>()+std::mem::size_of::<Option<ImageBinding>>();
  if self.records.len()>=self.expected||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Err((record,binding))}
  self.records.push(record);self.bindings.push(binding);
  Ok(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})
 }
 /// 📦 Returns both complete arrays together; incomplete or unpaid attempts retain the owner.
 pub fn finish(self,grant:RetainedCloneGrant)->Result<((DslValue,Vec<Option<ImageBinding>>),RetainedCloneProgress),Self>{
  let bytes=std::mem::size_of::<DslValue>()+std::mem::size_of::<Vec<Option<ImageBinding>>>();
  if self.records.len()!=self.expected||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Err(self)}
  Ok(((DslValue::Array(self.records),self.bindings),RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
 }
}
impl RetireOwned for ViewerRecords{
 type RetirementCursor=<(Vec<DslValue>,Vec<Option<ImageBinding>>) as RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{(self.records,self.bindings).retirement_seed()}
 fn controlled_retirement_supported()->bool{true}
}
