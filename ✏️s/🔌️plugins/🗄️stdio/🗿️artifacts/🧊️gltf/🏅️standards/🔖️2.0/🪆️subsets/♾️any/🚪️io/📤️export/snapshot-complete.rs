//! ✅️ Bounded original-snapshot completeness before publication or mutation planning.
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError};
use crate::standards::v2_0::subsets::any::schema::{snapshot::GltfJson,snapshot_root::GltfSnapshot};
use std::mem::size_of;
use super::{MESHOPT,meshopt_required,meshopt_candidate,meshopt_extension,meshopt_field};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct MissingBuffer{pub ordinal:usize,pub external:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CompleteStep{Pending,Ready,Missing(MissingBuffer)}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase{Fresh,Required,Buffers,Extensions,Fields,Ready,Missing,Released,Closed}
/// 🧮️ Keeps only scalar traversal state while the original immutable snapshot remains owned.
pub struct SnapshotComplete{
 binding:Option<OriginalSourceBinding>,source:usize,required_ptr:usize,required_len:usize,buffer_ptr:usize,buffer_len:usize,rows_ptr:usize,rows_len:usize,
 phase:Phase,at:usize,required:bool,ordinal:usize,extension:usize,field:usize,missing:Option<MissingBuffer>,
}
impl Default for SnapshotComplete{fn default()->Self{Self{binding:None,source:0,required_ptr:0,required_len:0,buffer_ptr:0,buffer_len:0,rows_ptr:0,rows_len:0,phase:Phase::Fresh,at:0,required:false,ordinal:0,extension:0,field:0,missing:None}}}
impl SnapshotComplete{
 fn bound(&self,snapshot:&GltfSnapshot,cx:&StepContext<'_>)->Result<(),ValueError>{
  if self.binding.is_some_and(|b|!b.matches(cx))||self.binding.is_some()&&(self.source!=snapshot as *const _ as usize||self.required_ptr!=snapshot.document.extensions_required.as_ptr() as usize||self.required_len!=snapshot.document.extensions_required.len()||self.buffer_ptr!=snapshot.document.buffers.as_ptr() as usize||self.buffer_len!=snapshot.document.buffers.len()||self.rows_ptr!=snapshot.buffers.as_ptr() as usize||self.rows_len!=snapshot.buffers.len()){return Err(ValueError::invariant("glTF completeness original snapshot changed"))}Ok(())
 }
 fn pay(&self,cx:&mut StepContext<'_>,work:u64)->Result<bool,OriginalTurnFailure>{let p=RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Self>(),..Default::default()};if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()<work||cx.retained_grant().maximum_depth==0||!p.fits(cx.retained_grant()){return Ok(false)}cx.consume_fuel(work);cx.consume_retained(p)?;Ok(true)}
 pub fn accepted(&self,snapshot:&GltfSnapshot,cx:&StepContext<'_>)->bool{self.phase==Phase::Released&&self.bound(snapshot,cx).is_ok()&&!cx.is_cancelled()}
 pub fn empty(&self)->bool{matches!(self.phase,Phase::Fresh|Phase::Released|Phase::Closed)}
 /// ⏭️ Checks at most one required extension, buffer or extension-object entry.
 pub fn advance(&mut self,snapshot:&GltfSnapshot,cx:&mut StepContext<'_>)->Result<CompleteStep,OriginalTurnFailure>{
  cx.original_source_parent()?;self.bound(snapshot,cx)?;if cx.is_cancelled(){return Ok(CompleteStep::Pending)}if self.phase==Phase::Closed{return Err(ValueError::invariant("glTF completeness is closed").into())}if self.phase==Phase::Released||self.phase==Phase::Ready{return Ok(CompleteStep::Ready)}if self.phase==Phase::Missing{return Ok(CompleteStep::Missing(self.missing.expect("missing buffer recorded")))}
  let work=if matches!(self.phase,Phase::Required|Phase::Extensions|Phase::Fields){1+MESHOPT.len() as u64}else{1};if !self.pay(cx,work)?{return Ok(CompleteStep::Pending)}
  match self.phase{
   Phase::Fresh=>{self.binding=Some(OriginalSourceBinding::borrow(cx));self.source=snapshot as *const _ as usize;self.required_ptr=snapshot.document.extensions_required.as_ptr() as usize;self.required_len=snapshot.document.extensions_required.len();self.buffer_ptr=snapshot.document.buffers.as_ptr() as usize;self.buffer_len=snapshot.document.buffers.len();self.rows_ptr=snapshot.buffers.as_ptr() as usize;self.rows_len=snapshot.buffers.len();self.phase=Phase::Required;}
   Phase::Required=>{if let Some(name)=snapshot.document.extensions_required.get(self.at){self.at+=1;if meshopt_required(name){self.required=true;self.phase=Phase::Buffers}}else{self.phase=Phase::Buffers}}
   Phase::Buffers=>{if self.ordinal==snapshot.document.buffers.len(){self.phase=Phase::Ready}else{let buffer=&snapshot.document.buffers[self.ordinal];match snapshot.buffers.get(self.ordinal){Some(bytes) if bytes.len()>=buffer.byte_length=>self.ordinal+=1,Some(bytes) if meshopt_candidate(buffer,bytes,self.required)&&matches!(&buffer.extensions,Some(GltfJson::Object(_)))=>{self.extension=0;self.phase=Phase::Extensions},_=>self.reject(buffer.uri.is_some())}}}
   Phase::Extensions=>{let Some(GltfJson::Object(extensions))=&snapshot.document.buffers[self.ordinal].extensions else{return Err(ValueError::invariant("glTF buffer extensions changed").into())};if let Some((name,value))=extensions.get(self.extension){if meshopt_extension(name,value){self.field=0;self.phase=Phase::Fields}else{self.extension+=1}}else{self.reject(false)}}
   Phase::Fields=>{let Some(GltfJson::Object(extensions))=&snapshot.document.buffers[self.ordinal].extensions else{return Err(ValueError::invariant("glTF buffer extensions changed").into())};let Some((_,GltfJson::Object(fields)))=extensions.get(self.extension)else{return Err(ValueError::invariant("glTF fallback extension changed").into())};if let Some((name,value))=fields.get(self.field){if meshopt_field(name,value){self.ordinal+=1;self.phase=Phase::Buffers}else{self.field+=1}}else{self.extension+=1;self.phase=Phase::Extensions}}
   _=>return Err(ValueError::invariant("glTF completeness phase is invalid").into()),
  }
  Ok(match self.phase{Phase::Ready=>CompleteStep::Ready,Phase::Missing=>CompleteStep::Missing(self.missing.expect("missing buffer recorded")),_=>CompleteStep::Pending})
 }
 fn reject(&mut self,external:bool){self.missing=Some(MissingBuffer{ordinal:self.ordinal,external});self.phase=Phase::Missing}
 pub fn close_demands(&self)->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Self>(),depth:1,..Default::default()}}
 /// ♻️ Returns the traversal frame before the immutable snapshot is moved or retired.
 pub fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(ValueError::invariant("glTF completeness retirement source changed").into())}if self.empty(){return Ok(true)}let demand=self.close_demands();let p=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()==0||cx.retained_grant().maximum_depth<demand.depth||!p.fits(cx.retained_grant()){return Ok(false)}cx.consume_fuel(1);cx.consume_retained(p)?;self.phase=if self.phase==Phase::Ready{Phase::Released}else{Phase::Closed};Ok(true)
 }
}
