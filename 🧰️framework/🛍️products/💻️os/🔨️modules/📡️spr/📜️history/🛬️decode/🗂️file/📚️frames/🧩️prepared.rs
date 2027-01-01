//! 🧩️ Paid, source-bound prepared edit prefix and causal batch view.
use super::*;
use semio_framework_value::RetainedAllocationEffect;
use std::mem::size_of;

/// 🪪️ Retains only a bounded edit identity; rows remain owned by the causal receiver.
pub struct RetainedAtomicHistoryPrepared{source:OriginalWireSourceIdentity,control:(semio_framework_value::retained_clone::NativeAllocationIdentity,Option<u64>),position:usize,length:usize,phase:u8,edit:[u8;256],cancelled:bool}
impl RetainedAtomicHistoryPrepared{
 /// 🎟️ Binds the prepared bytes to the authenticated frame body and receiving owner.
 pub fn admit<S:RetainedWireByteSource+?Sized>(body:&AtomicHistoryBody<'_,S>,control:&dyn NativeDecodeCloseControl,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
  if body.reader.control_identity!=(control.ledger_identity(),control.retirement_recipient_identity())||body.reader.cancelled{return Err(fault("atomic prepared receiving owner changed"))}let copy=size_of::<Self>();let grant=effect.grant();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copy||!effect.performed(1)?{return Ok(None)}
  Ok(Some((Self{source:body.identity,control:body.reader.control_identity,position:0,length:0,phase:0,edit:[0;256],cancelled:false},RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})))
 }
 fn validate<S:RetainedWireByteSource+?Sized>(&self,body:&AtomicHistoryBody<'_,S>,control:&dyn NativeDecodeCloseControl)->Result<(),ValueError>{if self.source!=body.original_source_identity()||self.control!=(control.ledger_identity(),control.retirement_recipient_identity())||body.reader.cancelled{return Err(fault("atomic prepared source or owner changed"))}Ok(())}
 /// ⏭️ Reads one byte per turn, then checks the bounded UTF-8 identity in one paid turn.
 pub fn step<S:RetainedWireByteSource+?Sized>(&mut self,body:&AtomicHistoryBody<'_,S>,control:&mut NativeDecodeControl<'_>,effect:&mut RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),ValueError>{
  self.validate(body,control)?;if self.cancelled{return Err(fault("atomic prepared reader cancelled"))}if self.phase==4{return Ok((true,Default::default()))}let copy=1+3*size_of::<usize>()+2*size_of::<u8>();let grant=effect.grant();let work=if self.phase==3{1+self.length as u64}else{1};if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copy||effect.remaining_work_units()?<work{return Ok((false,Default::default()))}control.checkpoint()?;if !effect.performed(work)?{return Ok((false,Default::default()))}let receipt=RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()};
  let result=(||{if self.phase==3{if std::str::from_utf8(&self.edit[..self.length]).is_err()||self.position>=self.source.extent{return Err(fault("atomic prepared identity or batch"))}self.phase=4;return Ok(())}let byte=body.byte_at(self.position).ok_or_else(||fault("atomic prepared prefix truncated"))?;match self.phase{0=>{if byte!=[0x80,0,0x47,0][self.position]{return Err(fault("atomic prepared tag"))}self.position+=1;if self.position==4{self.phase=1}},1=>{self.position+=1;self.length=usize::from(byte&127);if byte&128==0{if self.length==0{return Err(fault("atomic prepared empty identity"))}self.phase=2}else{self.phase=5}},5=>{self.position+=1;if byte==0||byte&128!=0{return Err(fault("atomic prepared noncanonical length"))}self.length+=usize::from(byte)*128;if self.length>256{return Err(fault("atomic prepared identity extent"))}self.phase=2},2=>{let prefix=if self.length<128{5}else{6};let index=self.position-prefix;if index>=self.length{return Err(fault("atomic prepared identity cursor"))}self.edit[index]=byte;self.position+=1;if index+1==self.length{self.phase=3}},_=>return Err(fault("atomic prepared phase"))}Ok(())})();
  if let Err(error)=result{self.cancelled=true;return Err(error.with_retained_progress(receipt))}Ok((self.phase==4,receipt))
 }
 /// 🏷️ Borrows the validated edit identity; this does not certify its rows.
 pub fn edit_id(&self)->Option<&str>{if self.phase==4&&!self.cancelled{std::str::from_utf8(&self.edit[..self.length]).ok()}else{None}}
 /// 📬️ Reborrows precisely the causal batch accepted by `RetainedCausalBatchReceiver`.
 pub fn batch<'a,S:RetainedWireByteSource+?Sized>(&'a self,body:&'a AtomicHistoryBody<'a,S>,control:&dyn NativeDecodeCloseControl)->Result<Option<AtomicHistoryBatch<'a,S>>,ValueError>{self.validate(body,control)?;if self.phase!=4||self.cancelled{return Ok(None)}let start=self.position;let identity=OriginalWireSourceIdentity{range_start:self.source.range_start.checked_add(start).ok_or_else(||fault("atomic batch range overflow"))?,extent:self.source.extent-start,..self.source};Ok(Some(AtomicHistoryBatch{body,start,identity,prepared:self}))}
 /// 🧺️ Funds a source-bound causal receiver; the caller owns its controlled retirement.
 pub fn admit_receiver<S:RetainedWireByteSource+?Sized>(&self,body:&AtomicHistoryBody<'_,S>,control:&dyn NativeDecodeCloseControl,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(protocol::causal::RetainedCausalBatchReceiver,RetainedCloneProgress)>,ValueError>{
  let Some(batch)=self.batch(body,control)? else{return Ok(None)};let copy=size_of::<protocol::causal::RetainedCausalBatchReceiver>();let grant=effect.grant();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copy||!effect.performed(1)?{return Ok(None)}let receipt=RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()};let receiver=protocol::causal::RetainedCausalBatchReceiver::new(&batch).map_err(|error|error.with_retained_progress(receipt))?;Ok(Some((receiver,receipt)))
 }
 /// ⏭️ Funds one existing causal field or transfers one completed staged row.
 pub fn step_receiver<S:RetainedWireByteSource+?Sized>(&self,body:&AtomicHistoryBody<'_,S>,control:&mut NativeDecodeControl<'_>,receiver:&mut protocol::causal::RetainedCausalBatchReceiver,row:&mut Option<protocol::MutationEnvelope>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  let Some(batch)=self.batch(body,control)? else{return Ok(None)};let grant=effect.grant();let overhead=size_of::<OriginalWireSourceIdentity>();if grant.maximum_items<2||grant.maximum_depth<2||grant.maximum_copy_bytes<overhead{return Ok(None)}let remaining=effect.remaining_work_units()?;let body_limit=grant.maximum_copy_bytes.saturating_sub(overhead).min(usize::try_from(remaining.saturating_sub(16)).unwrap_or(usize::MAX));let demand=receiver.next_turn_demand(&batch,body_limit)?;let child=RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:body_limit,maximum_depth:grant.maximum_depth-1,..grant};let work=receiver.next_turn_work().saturating_add(12).saturating_add(demand.copy_bytes as u64);if !semio_framework_value::retained_clone::retained_clone_grant_admits(child,demand)||remaining<work{return Ok(None)}control.checkpoint()?;if !effect.performed(work)?{return Ok(None)}let fixed=RetainedCloneProgress{copied_items:1,copied_bytes:overhead,..Default::default()};let result=if receiver.row_ready(){receiver.take_row(&batch,row,child,work)}else{receiver.step(&batch,child,work)};let progress=result.map_err(|error|{let progress=fixed.saturating_add(error.retained_progress());error.with_retained_progress(progress)})?.unwrap_or_default();Ok(Some(fixed.checked_add(progress)?))
 }
 /// 🛑️ Cancels this fixed-size prefix reader.
 pub fn cancel(&mut self){self.cancelled=true}
}
/// 🪟️ A borrowed causal batch, still requiring complete row and group validation.
pub struct AtomicHistoryBatch<'a,S:RetainedWireByteSource+?Sized>{body:&'a AtomicHistoryBody<'a,S>,start:usize,identity:OriginalWireSourceIdentity,prepared:&'a RetainedAtomicHistoryPrepared}
impl<S:RetainedWireByteSource+?Sized> RetainedWireByteSource for AtomicHistoryBatch<'_,S>{
 fn original_source_identity(&self)->OriginalWireSourceIdentity{self.identity}
 fn byte_at(&self,index:usize)->Option<u8>{if self.prepared.cancelled||index>=self.identity.extent{return None}self.body.byte_at(self.start+index)}
 fn contiguous(&self,start:usize,length:usize)->Option<&[u8]>{if self.prepared.cancelled||start.checked_add(length)?>self.identity.extent{return None}self.body.contiguous(self.start+start,length)}
}
