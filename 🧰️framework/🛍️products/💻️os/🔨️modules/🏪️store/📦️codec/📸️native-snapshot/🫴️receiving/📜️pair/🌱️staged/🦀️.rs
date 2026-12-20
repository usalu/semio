//! 🌱️ A pair is placed in its final allocation one vacant field at a time.
use semio_framework_value_native_decoding_loan::NativeDecodeCloseControl;
use super::*;
use std::mem::{MaybeUninit,size_of};
use semio_framework_value::initialization::{absent_chunk_bytes,initialize_absent_field_at};

type Source=[(usize,usize);2];
type Control=(NativeAllocationIdentity,Option<u64>);
type Effect=semio_framework_value_native_owned::native_decoding::NativeReceivingEffect<ValueError>;

/// 🧱️ The private cursor owns the uninitialized allocation and the exact original input identities.
pub struct OriginalArtifactPairBirth<P:OriginalArtifactPackReceiving>{source:Source,control:Control,pack_limits:Option<PackLimits>,history_limits:HistoryReadLimits,storage:Option<Box<MaybeUninit<OriginalArtifactPairReceiving<P>>>>,field:usize,offset:usize,published:bool}
impl<P:OriginalArtifactPackReceiving> OriginalArtifactPairBirth<P>{
 /// 🎟️ Validates the original sources before any allocation or field placement.
 pub fn new(pack:&[u8],spr:&[u8],pack_limits:PackLimits,history_limits:HistoryReadLimits,native:&dyn NativeDecodeCloseControl)->Result<Self,OriginalArtifactPairFailure>{
  history_limits.validate()?;if pack.len()as u64>pack_limits.max_file_len||spr.len()>history_limits.file_bytes as usize{return Err(invalid("original artifact pair exceeds declared source policies").into())}
  Ok(Self{source:[(pack.as_ptr()as usize,pack.len()),(spr.as_ptr()as usize,spr.len())],control:(native.ledger_identity(),native.retirement_recipient_identity()),pack_limits:Some(pack_limits),history_limits,storage:None,field:0,offset:0,published:false})
 }
 fn validate(&self,pack:&[u8],spr:&[u8],native:&dyn NativeDecodeCloseControl)->Result<(),ValueError>{if self.source!=[(pack.as_ptr()as usize,pack.len()),(spr.as_ptr()as usize,spr.len())]||self.control!=(native.ledger_identity(),native.retirement_recipient_identity()){return Err(invalid("original artifact pair birth changed its source or receiving owner"))}Ok(())}
 /// 📏️ Quotes the next allocation, vacant field, or final pointer transfer.
 pub fn demands(&self,pack:&[u8],spr:&[u8],native:&dyn NativeDecodeCloseControl,maximum:usize)->Result<RetirementDemand,ValueError>{
  self.validate(pack,spr,native)?;
  if self.published{return Ok(Default::default())}
  let cursor=size_of::<(usize,usize)>();
  if self.storage.is_none(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<Box<MaybeUninit<OriginalArtifactPairReceiving<P>>>>>()+2*size_of::<Option<usize>>()+cursor,capacity_bytes:size_of::<OriginalArtifactPairReceiving<P>>(),depth:1,..Default::default()})}
  let n=Effect::EMPTY_FIELD_COUNT;let fields=OriginalArtifactPairReceiving::<P>::EMPTY_METADATA_FIELDS;
  let bytes=if self.field==0{absent_chunk_bytes(size_of::<Option<Box<RetainedHistorySourceDecode>>>(),self.offset,maximum.saturating_sub(cursor))?}else if self.field<=n{Effect::empty_field_demand(self.field-1)?.copy_bytes}else if self.field<=n+fields{OriginalArtifactPairReceiving::<P>::empty_metadata_demand(self.field-1-n)?.copy_bytes}else{2*size_of::<(Source,Control,PackLimits,HistoryReadLimits)>()+size_of::<Option<PackLimits>>()+2*size_of::<Option<Box<OriginalArtifactPairReceiving<P>>>>()+size_of::<bool>()};
  Ok(RetirementDemand{copy_bytes:bytes.checked_add(cursor).ok_or_else(||invalid("original pair birth quote overflow"))?,depth:1,..Default::default()})
 }
 /// 🪜️ Advances one paid field without moving a partially initialized owner.
 pub fn step(&mut self,pack:&[u8],spr:&[u8],native:&dyn NativeDecodeCloseControl,maximum:usize,output:&mut Option<Box<OriginalArtifactPairReceiving<P>>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,OriginalArtifactPairFailure>{
  let result=self.step_inner(pack,spr,native,maximum,output,effect);RetainedWorkOutcome{result,work:effect.performed_work()}
 }
 fn step_inner(&mut self,pack:&[u8],spr:&[u8],native:&dyn NativeDecodeCloseControl,maximum:usize,output:&mut Option<Box<OriginalArtifactPairReceiving<P>>>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,OriginalArtifactPairFailure>{
  self.validate(pack,spr,native)?;if self.published||output.is_some(){return Err(invalid("original pair birth destination is occupied").into())}
  let d=self.demands(pack,spr,native,maximum)?;if !funds(effect.grant(),d)||effect.maximum_work_units()==0{return Ok(Default::default())}
  if self.storage.is_none(){if effect.actual().is_some(){return Err(invalid("original pair birth allocation marker is occupied").into())}perform(effect)?;*effect.actual()=Some(0);let storage=Box::<OriginalArtifactPairReceiving<P>>::new_uninit();*effect.actual()=Some(d.capacity_bytes);self.storage=Some(storage);return Ok(RetainedCloneProgress{retained_capacity_bytes:d.capacity_bytes,..receipt(d)})}
  let n=Effect::EMPTY_FIELD_COUNT;let fields=OriginalArtifactPairReceiving::<P>::EMPTY_METADATA_FIELDS;let cursor=size_of::<(usize,usize)>();let bytes=d.copy_bytes-cursor;
  if self.field==0&&bytes==0{return Ok(Default::default())}
  perform(effect)?;
  if self.field>n+fields{
   let mut storage=self.storage.take().expect("funded original pair allocation");let target=storage.as_mut_ptr();
   unsafe{std::ptr::addr_of_mut!((*target).source).write(self.source);std::ptr::addr_of_mut!((*target).control).write(self.control);std::ptr::addr_of_mut!((*target).pack_limits).write(self.pack_limits.take().expect("original pair limits retained"));std::ptr::addr_of_mut!((*target).history_limits).write(self.history_limits);*output=Some(storage.assume_init())};self.published=true;return Ok(receipt(d))
  }
  let target=self.storage.as_mut().expect("funded original pair allocation").as_mut_ptr();
  let complete=unsafe{if self.field==0{initialize_absent_field_at(std::ptr::addr_of_mut!((*target).history).cast::<Option<Box<RetainedHistorySourceDecode>>>(),self.offset,bytes)?}else if self.field<=n{if self.offset!=0{return Err(invalid("original pair effect field offset is invalid").into())}Effect::initialize_empty_field(std::ptr::addr_of_mut!((*target).history_source_birth).cast::<Effect>(),self.field-1,bytes)?;true}else{OriginalArtifactPairReceiving::<P>::initialize_empty_metadata(target,self.field-1-n,self.offset,bytes)?}};
  if complete{self.field+=1;self.offset=0}else{self.offset+=bytes}Ok(receipt(d))
 }
 /// ♻️ Quotes release of the still-unpublished allocation.
 pub fn close_demands(&self,pack:&[u8],spr:&[u8],native:&dyn NativeDecodeCloseControl)->Result<RetirementDemand,ValueError>{self.validate(pack,spr,native)?;Ok(if self.storage.is_some(){RetirementDemand{copy_bytes:size_of::<Option<Box<MaybeUninit<OriginalArtifactPairReceiving<P>>>>>()+size_of::<bool>(),release_bytes:size_of::<OriginalArtifactPairReceiving<P>>(),depth:1,..Default::default()}}else{Default::default()})}
 /// 🧹️ Drops only vacant initialized fields and the original uninitialized allocation.
 pub fn close_step(&mut self,pack:&[u8],spr:&[u8],native:&dyn NativeDecodeCloseControl,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{let result=(||{let d=self.close_demands(pack,spr,native)?;if self.storage.is_none()||!funds(effect.grant(),d)||effect.maximum_work_units()==0{return Ok(Default::default())}perform(effect)?;drop(self.storage.take());self.published=true;Ok(RetainedCloneProgress{released_bytes:d.release_bytes,..receipt(d)})})();RetainedWorkOutcome{result,work:effect.performed_work()}}
 /// 🕳️ No unpublished allocation remains.
 pub fn terminal_is_empty(&self)->bool{self.storage.is_none()}
}
impl<P:OriginalArtifactPackReceiving> Drop for OriginalArtifactPairBirth<P>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"original pair birth requires paid cancellation")}}
