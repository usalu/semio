//! 🌱️ A History decoder is placed at its final address through bounded original turns.
use semio_framework_value_native_decoding_loan::NativeDecodeCloseControl;
use super::*;
use std::mem::{MaybeUninit,size_of};
use semio_framework_value::{RetainedWorkOutcome,initialization::{absent_chunk_bytes,initialize_absent_field_at}};

type Control=(NativeAllocationIdentity,Option<u64>);
/// 🧱️ Owns an unpublished decoder allocation and its exact original Source and decoder binding.
pub struct RetainedHistorySourceBirth{source:OriginalWireSourceIdentity,control:Control,range:(usize,usize),limits:HistoryReadLimits,persisted:bool,storage:Option<Box<MaybeUninit<RetainedHistorySourceDecode>>>,field:usize,offset:usize,done:bool}
impl RetainedHistorySourceBirth{
 /// 🎟️ Validates the original source range before acquiring storage.
 pub fn new<S:RetainedWireByteSource+?Sized>(source:&S,range:(usize,usize),limits:HistoryReadLimits,persisted:bool,control:&dyn NativeDecodeCloseControl)->Result<Self,ValueError>{
  limits.validate()?;let identity=source.original_source_identity();if range.0>range.1||range.1>identity.extent||identity.extent>limits.file_bytes as usize{return Err(fault("original History frame source exceeds declared policy"))}
  Ok(Self{source:identity,control:(control.ledger_identity(),control.retirement_recipient_identity()),range,limits,persisted,storage:None,field:0,offset:0,done:false})
 }
 fn validate<S:RetainedWireByteSource+?Sized>(&self,source:&S,control:&dyn NativeDecodeCloseControl)->Result<(),ValueError>{if self.source!=source.original_source_identity()||self.control!=(control.ledger_identity(),control.retirement_recipient_identity()){return Err(fault("original History birth changed its source or receiving owner"))}Ok(())}
 /// 📏️ Quotes the next allocation, vacant field, or final verifier publication.
 pub fn demands<S:RetainedWireByteSource+?Sized>(&self,source:&S,control:&dyn NativeDecodeCloseControl,maximum:usize)->Result<RetirementDemand,ValueError>{
  self.validate(source,control)?;if self.done{return Ok(Default::default())}let cursor=size_of::<(usize,usize)>();
  if self.storage.is_none(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<Box<MaybeUninit<RetainedHistorySourceDecode>>>>()+2*size_of::<Option<usize>>()+cursor,capacity_bytes:size_of::<RetainedHistorySourceDecode>(),depth:1,..Default::default()})}
  let n=RetainedHistorySourceDecode::EMPTY_METADATA_FIELDS;
  let bytes=match self.field{
   0=>absent_chunk_bytes(size_of::<Option<Child>>(),self.offset,maximum.saturating_sub(cursor))?,
   1=>absent_chunk_bytes(size_of::<Option<RetainedHistoryTransitionPayloadValidation>>(),self.offset,maximum.saturating_sub(cursor))?,
   i if i<2+n=>RetainedHistorySourceDecode::empty_metadata_demand(i-2)?.copy_bytes,
   i if i==2+n=>2*size_of::<Option<RetainedHistorySourcePartial>>(),
   i if i==3+n=>2*size_of::<Option<RetainedSourceDictionary>>(),
   _=>2*size_of::<(OriginalWireSourceIdentity,Control,(usize,usize),HistoryReadLimits,bool,Option<RetainedHistorySourceFrames>)>()+2*size_of::<Option<Box<RetainedHistorySourceDecode>>>()+size_of::<bool>(),
  };
  Ok(RetirementDemand{copy_bytes:bytes.checked_add(cursor).ok_or_else(||fault("original History birth quote overflow"))?,depth:2,..Default::default()})
 }
 /// 🪜️ Advances one original allocation or typed field without moving partial storage.
 pub fn step<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,control:&NativeDecodeControl<'_>,maximum:usize,output:&mut Option<Box<RetainedHistorySourceDecode>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,RetainedHistoryOpMetaFault>{let result=self.step_inner(source,control,maximum,output,effect);RetainedWorkOutcome{result,work:effect.performed_work()}}
 fn step_inner<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,control:&NativeDecodeControl<'_>,maximum:usize,output:&mut Option<Box<RetainedHistorySourceDecode>>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,RetainedHistoryOpMetaFault>{
  self.validate(source,control)?;if self.done||output.is_some(){return Err(fault("original History birth destination is occupied").into())}let d=self.demands(source,control,maximum)?;let g=effect.grant();if !permits(g,d)||effect.maximum_work_units()==0{return Ok(Default::default())}
  if self.storage.is_none(){if effect.actual().is_some(){return Err(fault("original History allocation marker is occupied").into())}if !effect.performed(1)?{return Ok(Default::default())}*effect.actual()=Some(0);let storage=Box::<RetainedHistorySourceDecode>::new_uninit();*effect.actual()=Some(d.capacity_bytes);self.storage=Some(storage);return Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,..Default::default()})}
  let n=RetainedHistorySourceDecode::EMPTY_METADATA_FIELDS;let bytes=d.copy_bytes-size_of::<(usize,usize)>();if self.field<2&&bytes==0{return Ok(Default::default())}
  if self.field>3+n{
   let child=RetainedCloneGrant{maximum_depth:g.maximum_depth-1,..g};let Some(mut frames)=RetainedHistorySourceFrames::admit(source,self.range,self.limits,control,child)?else{return Ok(Default::default())};let(_,progress)=frames.take_receipt().expect("original History frame admission receipt");
   let paid=effect.performed(1);if !matches!(paid,Ok(true))||!progress.fits(g){frames.cancel();frames.close_step(source,control,child)?;frames.take_receipt();return Err(match paid{Err(error)=>error,Ok(false)=>ValueError::literal(ValueRefusalKind::WorkLimit,"original History admission exceeded its work ceiling"),Ok(true)=>fault("original History admission exceeded caller grant")}.into())}
   let mut storage=self.storage.take().expect("funded original History allocation");let target=storage.as_mut_ptr();unsafe{std::ptr::addr_of_mut!((*target).source).write(self.source);std::ptr::addr_of_mut!((*target).control_identity).write(self.control);std::ptr::addr_of_mut!((*target).range).write(self.range);std::ptr::addr_of_mut!((*target).limits).write(self.limits);std::ptr::addr_of_mut!((*target).persisted_document).write(self.persisted);std::ptr::addr_of_mut!((*target).frames).write(ManuallyDrop::new(Some(frames)));*output=Some(storage.assume_init())};self.done=true;return Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..progress})
  }
  if !effect.performed(1)?{return Ok(Default::default())}let target=self.storage.as_mut().expect("funded original History allocation").as_mut_ptr();
  let complete=unsafe{match self.field{
   0=>initialize_absent_field_at(std::ptr::addr_of_mut!((*target).child).cast::<Option<Child>>(),self.offset,bytes)?,
   1=>initialize_absent_field_at(std::ptr::addr_of_mut!((*target).validation).cast::<Option<RetainedHistoryTransitionPayloadValidation>>(),self.offset,bytes)?,
   i if i<2+n=>RetainedHistorySourceDecode::initialize_empty_metadata(target,i-2,self.offset,bytes)?,
   i if i==2+n=>{std::ptr::addr_of_mut!((*target).partial).write(ManuallyDrop::new(Some(RetainedHistorySourcePartial{doc_id:None,schema:None,edits:None,transitions:None,conflicts:None,composition:None,viewer_line:None,viewer_checkpoint:None,pending_edit:None,pending_transition:None,pending_conflict:None,pending_identity:None,old_identity:None,edit_partial:None,transition_partial:None,conflict_partial:None,identity_partial:None,child_fault:None})));true},
   _=>{std::ptr::addr_of_mut!((*target).dictionary).write(ManuallyDrop::new(Some(RetainedSourceDictionary::new(source))));true},
  }};
  if complete{self.field+=1;self.offset=0}else{self.offset+=bytes}Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})
 }
 /// ♻️ Quotes release of the unpublished vacant allocation under the same Source.
 pub fn close_demands<S:RetainedWireByteSource+?Sized>(&self,source:&S,control:&dyn NativeDecodeCloseControl)->Result<RetirementDemand,ValueError>{self.validate(source,control)?;Ok(if self.storage.is_some(){RetirementDemand{copy_bytes:size_of::<Option<Box<MaybeUninit<RetainedHistorySourceDecode>>>>()+size_of::<bool>(),release_bytes:size_of::<RetainedHistorySourceDecode>(),depth:1,..Default::default()}}else{Default::default()})}
 /// 🧹️ Retires only the unpublished allocation; its initialized prefix owns no backing.
 pub fn close_step<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,control:&dyn NativeDecodeCloseControl,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{let result=(||{let d=self.close_demands(source,control)?;if self.storage.is_none()||!permits(effect.grant(),d)||effect.maximum_work_units()==0{return Ok(Default::default())}if !effect.performed(1)?{return Ok(Default::default())}drop(self.storage.take());self.done=true;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()})})();RetainedWorkOutcome{result,work:effect.performed_work()}}
 /// 🕳️ No unpublished allocation remains.
 pub fn terminal_is_empty(&self)->bool{self.storage.is_none()}
 /// 📦️ The next funded action publishes the complete decoder.
 pub fn publishing_next(&self)->bool{self.storage.is_some()&&self.field>3+RetainedHistorySourceDecode::EMPTY_METADATA_FIELDS}
}
impl Drop for RetainedHistorySourceBirth{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original History birth requires paid cancellation")}}
