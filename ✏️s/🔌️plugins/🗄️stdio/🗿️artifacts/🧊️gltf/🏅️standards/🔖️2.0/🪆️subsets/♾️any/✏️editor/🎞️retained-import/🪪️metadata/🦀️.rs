//! 🪪️ Funded bounded copies of command metadata and ownership assembly for one file.
use super::pending::{PickIdentity,PickKey,PickStart};
use semio_framework_job::{admit_original_construction_settled,OriginalConstructionAdmission,OriginalConstructionDemand,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetainedWorkOutcome,ValueError,ValueRefusalKind};
use std::mem::size_of;

const MAXIMUM_METADATA_BYTES:usize=4096;
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}

/// 🧺️ Operation-owned metadata, with candidates hidden until each admission settles.
#[derive(Default,semio_framework_value::RetireOwned)]
pub struct Metadata{admission:OriginalConstructionAdmission,fields:[Option<String>;5],index:usize,captured:bool,first:Option<bool>,binding:Option<[(usize,usize);5]>,operation:Option<(u64,u64)>,start:Option<PickStart>,start_ready:bool,start_spec:Option<(usize,usize,usize)>,file:Option<(String,Vec<u8>)>,file_ready:bool}
impl Metadata{
 pub fn captured(&self)->bool{self.captured}
 pub fn start_ready(&self)->bool{self.start_ready}
 pub fn file_ready(&self)->bool{self.file_ready}
 pub fn start_mut(&mut self)->Option<&mut Option<PickStart>>{if self.start_ready{Some(&mut self.start)}else{None}}
 pub fn file_mut(&mut self)->Option<&mut Option<(String,Vec<u8>)>>{if self.file_ready{Some(&mut self.file)}else{None}}
 /// 📦️ Lends the settled start and file slots together to their mounted receiver.
 pub fn sources_mut(&mut self,first:bool)->Option<(&mut Option<PickStart>,&mut Option<(String,Vec<u8>)>)>{if self.file_ready&&(!first||self.start_ready){Some((&mut self.start,&mut self.file))}else{None}}
 /// 📋️ Copies at most one bounded text field per settled turn.
 pub fn capture(&mut self,index:usize,name:&str,key:PickKey<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let fields=[Some(name),key.sequence,key.mode,key.id,key.slot];let binding=fields.map(|value|value.map_or((0,0),|text|(text.as_ptr() as usize,text.len())));let first=index==0;let operation=(cx.operation().0,cx.generation().0);
  if self.first.is_some_and(|value|value!=first)||self.binding.is_some_and(|value|value!=binding)||self.operation.is_some_and(|value|value!=operation){return Err(ValueError::invariant("file metadata source changed").into())}if self.captured{return Ok(true)}if cx.fuel_remaining()==0{return Ok(false)}self.first=Some(first);self.binding=Some(binding);self.operation=Some(operation);
  if self.index==5||(!first&&self.index>0){self.captured=true;return Ok(true)}
  let Some(value)=fields[self.index] else{self.index+=1;cx.consume_fuel(1);return Ok(false)};if value.len()>MAXIMUM_METADATA_BYTES{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"file metadata is too large").into())}
  let len=value.len();let copy=size_of::<String>()+len;let work=1+len as u64;let output=&mut self.fields[self.index];
  let ready=admit_original_construction_settled(cx,&mut self.admission,output,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:len,release_bytes:0,depth:1},work,|_,actual|{
   let result=if len==0{Ok(String::new())}else{let layout=std::alloc::Layout::array::<u8>(len).expect("bounded metadata layout");let pointer=unsafe{std::alloc::alloc(layout)};if pointer.is_null(){Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"file metadata allocation refused"))}else{unsafe{std::ptr::copy_nonoverlapping(value.as_ptr(),pointer,len)};*actual=Some(len);Ok(unsafe{String::from_utf8_unchecked(Vec::from_raw_parts(pointer,len,len))})}};
   RetainedWorkOutcome{result:result.map(|text|(text,RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:len,..Default::default()})),work:work as u128}
  })?;if ready{self.index+=1}Ok(false)
 }
 /// 🟢️ Moves the captured identity into the first pick's admitted source.
 pub fn build_start(&mut self,total:usize,file_limit:usize,pick_limit:usize,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.start_ready{return Ok(true)}if !self.captured||self.first!=Some(true){return Err(invalid("first file metadata is not ready").into())}let spec=(total,file_limit,pick_limit);if self.start_spec.is_some_and(|value|value!=spec){return Err(ValueError::invariant("pick start bounds changed").into())}self.start_spec=Some(spec);let copy=size_of::<PickStart>()+size_of::<PickIdentity>();let fields=&mut self.fields;
  let ready=admit_original_construction_settled(cx,&mut self.admission,&mut self.start,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{let identity=PickIdentity{sequence:fields[1].take(),mode:fields[2].take(),id:fields[3].take(),slot:fields[4].take()};RetainedWorkOutcome{result:Ok((PickStart{identity,total,file_limit,pick_limit},RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}})?;self.start_ready=ready;Ok(ready)
 }
 /// 📦️ Pairs the settled name and decoded bytes inside this original work owner.
 pub fn build_file(&mut self,bytes:&mut Option<Vec<u8>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.file_ready{return Ok(true)}if !self.captured{return Err(invalid("file metadata is not ready").into())}if self.file.is_none()&&(self.fields[0].is_none()||bytes.is_none()){return Err(invalid("decoded file is not ready").into())}let copy=size_of::<(String,Vec<u8>)>()+size_of::<Option<Vec<u8>>>();let name=&mut self.fields[0];
  let ready=admit_original_construction_settled(cx,&mut self.admission,&mut self.file,OriginalConstructionDemand{items:1,copy_bytes:copy,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|{let file=(name.take().expect("captured name remains owned"),bytes.take().expect("decoded bytes remain owned"));RetainedWorkOutcome{result:Ok((file,RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})),work:1}})?;self.file_ready=ready;Ok(ready)
 }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
