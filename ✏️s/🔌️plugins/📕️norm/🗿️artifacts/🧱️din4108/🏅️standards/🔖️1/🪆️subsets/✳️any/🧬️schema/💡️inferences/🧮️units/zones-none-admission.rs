//! 🧾️ Owned original Post frame for DIN local recovery admission.
use super::zones_none_receiver::ZoneReceiver;
use semio_framework_value::{OriginalRetirementControl,OriginalRetirementFailure,OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkPoll,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::{retained_clone_grant_admits,RetainedCloneClose};
use semio_framework_value::native_decoding::{NativeDecodeControl,NativeReceivingEffect,NativeReceivingEffectState};
use semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl;
use semio_framework_value_native_owned::OriginalWorkBindingIdentity;
use semio_framework_value_native_owned::owned::{NativeLocalAuthority,NativeLocalProducer};
use std::mem::{ManuallyDrop,size_of};
type Authority=NativeLocalAuthority<OriginalRetirementFailure>;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"DIN local admission changed its original Work or retained Post")}
fn arm_follow_allowed(source:bool,exact:bool,pristine:bool)->bool{source&&(exact||pristine)}
fn post_birth_allowed(source:bool,post:bool)->bool{source&&post}
fn reset_close_ready(link:bool,ready:bool,pending:bool,retiring:bool)->bool{link&&(ready||!pending)||retiring}
fn binding_action(source:bool,exact:bool,pristine:bool,work:bool,copy:bool)->&'static str{if !source{"refuse"}else if exact{"same"}else if !pristine{"refuse"}else if !work||!copy{"wait"}else{"adopt"}}
fn fixed(bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()}}
fn progress(bytes:usize)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}}

/// 🧳️ Holds the admission producer and its exact original Post until accepted transfer.
fn post_retirement_selected(pristine:bool,result:bool,retirement:bool)->bool{pristine&&!result&&retirement}
fn post_retirement_quote(demand:RetirementDemand,birth:RetirementDemand,selected:bool)->RetirementDemand{if !selected{return demand}RetirementDemand{copy_bytes:demand.copy_bytes.max(birth.copy_bytes),capacity_bytes:demand.capacity_bytes.max(birth.capacity_bytes),release_bytes:demand.release_bytes.max(birth.release_bytes),depth:demand.depth.max(birth.depth)}}
pub struct ZoneRecoveryPostOwner{
 frame:NativeReceivingEffect<OriginalRetirementFailure>,
 authority:ManuallyDrop<Option<Authority>>,
 retirement:RetainedCloneClose,
 result:Option<RetainedCloneStep>,
 reset_link:Option<super::zones_none::ZoneResetLink>,
 arm_link:Option<super::zones_none::ZoneResetLink>,
 binding:Option<OriginalWorkBindingIdentity>,
}
impl ZoneRecoveryPostOwner{
 /// 🌱️ A vacant owner, placed only under its caller's measured Work birth.
 pub fn vacant()->Self{Self{frame:Default::default(),authority:ManuallyDrop::new(None),retirement:Default::default(),result:None,reset_link:None,arm_link:None,binding:None}}
 /// 📐️ Quotes the retained owner and its vacant frame.
 pub fn constructor_demand()->RetirementDemand{fixed(size_of::<Option<Self>>())}
 /// 📐️ Quotes the exact original authority and Work-binding birth.
 pub fn birth_demand()->RetirementDemand{fixed(size_of::<Option<Authority>>()+size_of::<Option<OriginalWorkBindingIdentity>>())}
 /// 🎟️ Births the actual local producer under the original Source Work.
 pub fn birth(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{let binding=OriginalWorkBindingIdentity::from_effect(effect);self.birth_bound(effect,binding)}
 fn birth_bound(&mut self,effect:&mut RetainedAllocationEffect<'_>,binding:OriginalWorkBindingIdentity)->Result<Option<RetainedCloneProgress>,ValueError>{
  let demand=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.maximum_work_units()==0{return Ok(None)}
  if !self.terminal_is_empty()||binding.source_turn().is_none()||binding.source_turn()!=effect.work_source_turn(){return Err(invalid())}
  if !effect.performed(1)?{return Ok(None)}*self.authority=Some(NativeLocalAuthority::new(NativeLocalProducer::new()));self.binding=Some(binding);Ok(Some(progress(demand.copy_bytes)))
 }
 fn binding_demand()->RetirementDemand{fixed(size_of::<Option<OriginalWorkBindingIdentity>>())}
 fn binding_decision(&self,current:OriginalWorkBindingIdentity,work:bool,copy:bool)->Result<&'static str,ValueError>{let binding=self.binding.ok_or_else(invalid)?;let source=binding.source_turn().is_some()&&binding.source_turn()==current.source_turn();let result=binding_action(source,binding==current,self.frame.is_pristine(),work,copy);if result=="refuse"{Err(invalid())}else{Ok(result)}}
 fn binding_effect(&mut self,current:OriginalWorkBindingIdentity,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if !current.matches_effect(effect){return Err(invalid())}let demand=Self::binding_demand();match self.binding_decision(current,effect.maximum_work_units()!=0,retained_clone_grant_admits(effect.grant(),demand))?{"same"=>Ok(None),"wait"=>Ok(None),"adopt"=>{if !effect.performed(1)?{return Ok(None)}self.binding=Some(current);Ok(Some(progress(demand.copy_bytes)))},_=>Err(invalid())}
 }
 fn follow_native(&mut self,control:&mut NativeDecodeControl<'_>)->Result<Option<(NativeReceivingEffectState,RetainedCloneProgress)>,ValueError>{
  let current=control.original_work_borrow().binding_identity()?;if self.binding_decision(current,true,true)?=="same"{return Ok(None)}
  let demand=Self::binding_demand();let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_depth:demand.depth,..Default::default()};
  let Some((result,spent))=control.with_effect_reported(grant,1,|_,effect|self.binding_effect(current,effect))? else{return Ok(Some((NativeReceivingEffectState::Pending{work:0},Default::default())))};
  let work=spent;let progress=result?;Ok(Some(match progress{Some(progress)=>(NativeReceivingEffectState::Ready{work},progress),None=>(NativeReceivingEffectState::Pending{work},Default::default())}))
 }
 fn follow_retirement(&mut self,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<Option<(NativeReceivingEffectState,RetainedCloneProgress)>,ValueError>{
  let current=control.with_original_work_and_construction(|work,_|work.binding_identity())?;if self.binding_decision(current,true,true)?=="same"{return Ok(None)}
  let Some((result,spent))=control.with_original_effect_reported(Self::binding_demand(),1,|effect|self.binding_effect(current,effect))? else{return Ok(Some((NativeReceivingEffectState::Pending{work:0},Default::default())))};
  let work=spent;let progress=result?;Ok(Some(match progress{Some(progress)=>(NativeReceivingEffectState::Ready{work},progress),None=>(NativeReceivingEffectState::Pending{work},Default::default())}))
 }
 fn covering_binding_demand(&self,mut demand:RetirementDemand)->RetirementDemand{if self.frame.is_pristine()&&self.binding.is_some(){demand.copy_bytes=demand.copy_bytes.max(Self::binding_demand().copy_bytes);demand.depth=demand.depth.max(1)}demand}
 /// 📐️ Quotes local admission or the preceding paid binding transition.
 pub fn admission_demand(&self,_receiver:&ZoneReceiver)->Result<RetirementDemand,ValueError>{Ok(self.covering_binding_demand(ZoneReceiver::local_recovery_admission_demand()))}
 /// 👀️ Whether the paid producer is resident.
 pub fn is_born(&self)->bool{self.authority.is_some()&&self.binding.is_some()}
 /// ⏳️ Whether an original frame retains unresolved custody.
 pub fn has_pending_frame(&self)->bool{self.frame.has_pending_recovery()}
 /// ♻️ Whether the accepted frame has been reconciled for controlled success retirement.
 pub fn frame_ready_to_close(&self)->bool{self.frame.transfer_ready()}
 /// 🙅️ Whether the settled construction was refused, so no Post can follow and only its release remains.
 pub fn is_refused(&self)->bool{self.frame.refused_construction().is_some()}
 /// 🫳️ Takes the refused outcome its drive has already reported and leaves the frame free of custody; a release that keeps custody returns its own failure.
 pub fn release_refused(&mut self,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<(),semio_framework_value::native_decoding::OriginalReceivingPrimary>{
  if !self.is_refused(){return Err(invalid().into())}
  match control.finish_retirement_receiving(&mut self.frame).result{Err(failure) if self.frame.has_pending_recovery()=>Err(failure),_=>Ok(())}
 }
 /// 🧾️ Drives the actual admission and leaves its authenticated Post resident.
 pub fn drive_admission(&mut self,receiver:&mut ZoneReceiver,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<(NativeReceivingEffectState,RetainedCloneProgress),ValueError>{
  if let Some(transition)=self.follow_retirement(control)?{return Ok(transition)}
  Ok((receiver.drive_local_recovery_admission(control,&mut self.frame,self.authority.as_mut().ok_or_else(invalid)?)?,Default::default()))
 }
 /// 📐️ Quotes the original local arm, preserving any frozen pending quote.
 pub fn arm_demand(&self)->Result<RetirementDemand,ValueError>{if self.frame.has_pending_recovery(){return self.frame.pending_request().map(|request|request.0).ok_or_else(invalid)}Ok(self.covering_binding_demand(ZoneReceiver::local_request_demand()))}
 /// 🎟️ Drives the actual paid live arm under the frozen decoder slice.
 pub fn drive_arm_live(&mut self,receiver:&mut ZoneReceiver,source:&super::zones_none::SnapshotSource,generation:u64,revision:[u8;32],control:&mut NativeDecodeControl<'_>)->Result<(NativeReceivingEffectState,RetainedCloneProgress),ValueError>{
  use semio_framework_value_native_owned::owned::NativeLocalOperation;
  if let Some(transition)=self.follow_native(control)?{return Ok(transition)}let (body,work,grant)=receiver.decoder_recovery_request().ok_or_else(invalid)?;let demand=self.arm_demand()?;
  Ok((control.receive_original_effect_preserving_receipt_with(demand,1,&mut self.frame,self.authority.as_mut().ok_or_else(invalid)?,|control,effect,authority,action,_|authority.drive(&mut NativeLocalOperation::Reply(&mut |effect,reply|receiver.arm_local_request(source,generation,revision,control,body,work,grant,effect,reply)),effect,action))?,Default::default()))
 }
 /// ⏯️ Borrows this exact accepted arm Post to advance the original local child.
 pub fn advance_armed_live(&self,receiver:&mut ZoneReceiver,source:&super::zones_none::SnapshotSource,generation:u64,revision:[u8;32],control:&mut NativeDecodeControl<'_>)->Result<RetainedWorkPoll<RetainedCloneStep,semio_framework_value::native_decoding::NativeReceivingFailure>,ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;if control.original_work_borrow().binding_identity()?!=binding{return Err(invalid())}let post=self.frame.settled_receipt_binding().ok_or_else(invalid)?;let proof=control.with_original_work_and_construction(|work,recipient|self.frame.settled_receipt_proof(recipient,work,post))?.ok_or_else(invalid)?;let(body,work,grant)=receiver.decoder_recovery_request().ok_or_else(invalid)?;
  Ok(receiver.advance_local_armed(source,generation,revision,&proof,control,body,work,grant))
 }
 /// 🧾️ Advances under the accepted arm Post and returns the original observed carrier.
 pub fn advance_armed_observed(&self,receiver:&mut ZoneReceiver,source:&super::zones_none::SnapshotSource,generation:u64,revision:[u8;32],permit:semio_framework_value_native_owned::owned::NativeReceivingInvocation,control:&mut NativeDecodeControl<'_>)->Result<semio_framework_value_native_owned::owned::NativeReceivingObservedPoll,ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;if control.original_work_borrow().binding_identity()?!=binding{return Err(invalid())}let post=self.frame.settled_receipt_binding().ok_or_else(invalid)?;let proof=control.with_original_work_and_construction(|work,recipient|self.frame.settled_receipt_proof(recipient,work,post))?.ok_or_else(invalid)?;let(body,work,grant)=receiver.decoder_recovery_request().ok_or_else(invalid)?;receiver.advance_local_armed_observed(source,generation,revision,permit,&proof,control,body,work,grant)
 }
 /// 🎟️ Admits the completed live local outcome under its original decoder.
 pub fn drive_admission_live(&mut self,receiver:&mut ZoneReceiver,source:&super::zones_none::SnapshotSource,generation:u64,revision:[u8;32],control:&mut NativeDecodeControl<'_>)->Result<(NativeReceivingEffectState,RetainedCloneProgress),ValueError>{
  if let Some(transition)=self.follow_native(control)?{return Ok(transition)}Ok((receiver.drive_local_admission_live(source,generation,revision,control,&mut self.frame,self.authority.as_mut().ok_or_else(invalid)?)?,Default::default()))
 }
 /// 📥️ Transfers a live outcome only under its exact accepted admission Post.
 pub fn drive_transfer_live(&mut self,receiver:&mut ZoneReceiver,source:&super::zones_none::SnapshotSource,generation:u64,revision:[u8;32],preceding:&Self,control:&mut NativeDecodeControl<'_>)->Result<NativeReceivingEffectState,ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;if preceding.binding!=Some(binding)||control.original_work_borrow().binding_identity()?!=binding{return Err(invalid())}receiver.drive_local_transfer_live(source,generation,revision,control,preceding.post().ok_or_else(invalid)?,&mut self.frame,self.authority.as_mut().ok_or_else(invalid)?)
 }
 /// 📐️ Quotes taking the complete live local result or its frozen request.
 pub fn owned_take_demand(&self)->Result<RetirementDemand,ValueError>{if self.frame.has_pending_recovery(){return self.frame.pending_request().map(|request|request.0).ok_or_else(invalid)}ZoneReceiver::local_owned_take_demand()}
 /// 📦️ Takes the complete live result under its accepted transfer Post.
 pub fn drive_owned_take_live(&mut self,receiver:&mut ZoneReceiver,source:&super::zones_none::SnapshotSource,generation:u64,revision:[u8;32],preceding:&Self,output:&mut Option<semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>>,control:&mut NativeDecodeControl<'_>)->Result<NativeReceivingEffectState,ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;if preceding.binding!=Some(binding)||control.original_work_borrow().binding_identity()?!=binding{return Err(invalid())}receiver.drive_local_owned_take_live(source,generation,revision,control,preceding.post().ok_or_else(invalid)?,&mut self.frame,self.authority.as_mut().ok_or_else(invalid)?,output)
 }
 /// 📬️ Takes the original owned result under the exact transfer Post during retirement.
 pub fn drive_owned_take_retirement(&mut self,receiver:&mut ZoneReceiver,preceding:&Self,output:&mut Option<super::zones_none::ZoneLocalHandoff>,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<NativeReceivingEffectState,ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;
  if preceding.binding!=Some(binding)||!control.with_original_work_and_construction(|work,_|Ok(work.binding_identity()?==binding))?{return Err(invalid())}
  receiver.drive_local_owned_take_retirement(control,preceding.post().ok_or_else(invalid)?,&mut self.frame,self.authority.as_mut().ok_or_else(invalid)?,output)
 }
 /// 🧾️ Runs one funded live consumer under the exact accepted predecessor Post.
 pub fn drive_after_live<F>(&mut self,preceding:&Self,demand:RetirementDemand,control:&mut NativeDecodeControl<'_>,mut consume:F)->Result<NativeReceivingEffectState,ValueError>
 where F:for<'reply> FnMut(&semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>,&mut RetainedAllocationEffect<'_>,semio_framework_value::native_decoding::OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->Result<semio_framework_value::native_decoding::OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  use semio_framework_value_native_owned::owned::NativeLocalOperation;
  let binding=self.binding.ok_or_else(invalid)?;if preceding.binding!=Some(binding)||control.original_work_borrow().binding_identity()?!=binding{return Err(invalid())}let preceding_frame=preceding.post().ok_or_else(invalid)?;let post=preceding_frame.settled_receipt_binding().ok_or_else(invalid)?;let demand=if self.frame.has_pending_recovery(){self.frame.pending_request().ok_or_else(invalid)?.0}else{demand};
  control.receive_settled_receipt_effect_preserving(preceding_frame,post,demand,1,&mut self.frame,self.authority.as_mut().ok_or_else(invalid)?,|_,effect,authority,action,proof,_|authority.drive(&mut NativeLocalOperation::Reply(&mut |effect,reply|consume(proof,effect,reply)),effect,action))
 }
 /// 🪢️ Drives a retirement consumer under the exact accepted predecessor Post.
 pub fn drive_after_retirement<F>(&mut self,preceding:&Self,demand:RetirementDemand,control:&mut NativeRetirementDecodeControl<'_, '_>,mut consume:F)->Result<NativeReceivingEffectState,ValueError>
 where F:for<'reply> FnMut(&semio_framework_value::native_decoding::OriginalConstructionPostProof<'_>,&mut RetainedAllocationEffect<'_>,semio_framework_value::native_decoding::OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->Result<semio_framework_value::native_decoding::OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  use semio_framework_value_native_owned::owned::NativeLocalOperation;
  let binding=self.binding.ok_or_else(invalid)?;
  if preceding.binding!=Some(binding)||!control.with_original_work_and_construction(|work,_|Ok(work.binding_identity()?==binding))?{return Err(invalid())}
  let preceding_frame=preceding.post().ok_or_else(invalid)?;
  let post=preceding_frame.settled_receipt_binding().ok_or_else(invalid)?;
  let demand=if self.frame.has_pending_recovery(){self.frame.pending_request().ok_or_else(invalid)?.0}else{demand};
  control.receive_settled_receipt_effect_preserving(preceding_frame,post,demand,1,&mut self.frame,self.authority.as_mut().ok_or_else(invalid)?,|_,effect,authority,action,proof,_|authority.drive(&mut NativeLocalOperation::Reply(&mut |effect,reply|consume(proof,effect,reply)),effect,action))
 }
 /// 🎟️ Births this owner only under the predecessor's exact original Work.
 pub fn birth_after(&mut self,preceding:&Self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  let original=preceding.binding.ok_or_else(invalid)?;if !post_birth_allowed(original.source_turn().is_some()&&original.matches_source(effect),preceding.post().is_some()){return Err(invalid())}self.birth_bound(effect,original)
 }
 /// 📐️ Quotes either the frozen transfer action or the next original transfer frontier.
 pub fn transfer_demand(&self,receiver:&ZoneReceiver)->Result<RetirementDemand,ValueError>{
  if self.frame.has_pending_recovery(){return self.frame.pending_request().map(|request|request.0).ok_or_else(invalid)}
  receiver.local_recovery_transfer_demand()
 }
 /// 🧾️ Moves the original local outcome under the predecessor's exact Post.
 pub fn drive_transfer(&mut self,receiver:&mut ZoneReceiver,preceding:&Self,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<NativeReceivingEffectState,ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;if preceding.binding!=Some(binding)||!control.with_original_work_and_construction(|work,_|Ok(work.binding_identity()?==binding))?{return Err(invalid())}
  let post=preceding.post().ok_or_else(invalid)?;receiver.drive_local_recovery_post(control,super::zones_none::ZoneLocalPostStage::Transfer,post,&mut self.frame,self.authority.as_mut().ok_or_else(invalid)?)
 }
 /// 📐️ Quotes the exact original take action or its frozen pending quote.
 pub fn take_demand(&self)->Result<RetirementDemand,ValueError>{
  if self.frame.has_pending_recovery(){return self.frame.pending_request().map(|request|request.0).ok_or_else(invalid)}
  ZoneReceiver::local_recovery_take_demand()
 }
 /// 📤️ Takes the original local outcome under the predecessor's accepted transfer Post.
 pub fn drive_take(&mut self,receiver:&mut ZoneReceiver,preceding:&Self,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<NativeReceivingEffectState,ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;if preceding.binding!=Some(binding)||!control.with_original_work_and_construction(|work,_|Ok(work.binding_identity()?==binding))?{return Err(invalid())}
  let post=preceding.post().ok_or_else(invalid)?;receiver.drive_local_recovery_post(control,super::zones_none::ZoneLocalPostStage::Take,post,&mut self.frame,self.authority.as_mut().ok_or_else(invalid)?)
 }
 /// 🧾️ Reconciles only the transfer actually consumed by the accepted take Post.
 pub fn reconcile_transfer(&mut self,receiver:&ZoneReceiver,take:&NativeReceivingEffect<OriginalRetirementFailure>,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<(),ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;if !control.with_original_work_and_construction(|work,_|Ok(work.binding_identity()?==binding))?{return Err(invalid())}
  let original=self.frame.settled_receipt_binding().ok_or_else(invalid)?;
  let transfer=control.with_original_work_and_construction(|work,recipient|self.frame.settled_receipt_proof(recipient,work,original))?.ok_or_else(invalid)?;
  if !receiver.local_transfer_accepted(&transfer){return Err(invalid())}drop(transfer);
  let next=take.settled_receipt_binding().ok_or_else(invalid)?;let proof=control.with_original_work_and_construction(|work,recipient|take.settled_receipt_proof(recipient,work,next))?.ok_or_else(invalid)?;
  if !receiver.local_take_accepted(&proof){return Err(invalid())}
  control.prepare_settled_receipt_transfer(&mut self.frame,original)
 }
 /// 📐️ Quotes cancelling an accepted but unstarted fresh arm.
 pub fn cancel_fresh_demand(&self)->Result<RetirementDemand,ValueError>{if self.frame.has_pending_recovery(){return self.frame.pending_request().map(|request|request.0).ok_or_else(invalid)}ZoneReceiver::cancel_fresh_request_demand()}
 /// 🛑️ Cancels only the exact original unstarted arm and retains its linked Post.
 pub fn drive_cancel_fresh(&mut self,receiver:&mut ZoneReceiver,arm:&Self,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<NativeReceivingEffectState,ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;if arm.binding!=Some(binding)||!control.with_original_work_and_construction(|work,_|Ok(work.binding_identity()?==binding))?{return Err(invalid())}receiver.drive_cancel_fresh_request(control,arm.post().ok_or_else(invalid)?,&mut self.frame,self.authority.as_mut().ok_or_else(invalid)?,&mut self.reset_link)
 }
 /// 📐️ Quotes reset and the exact take/Post link, or its frozen pending quote.
 pub fn reset_demand(&self)->Result<RetirementDemand,ValueError>{
  if self.frame.has_pending_recovery(){return self.frame.pending_request().map(|request|request.0).ok_or_else(invalid)}
  super::zones_none::ZoneVerdict::local_reset_link_demand()
 }
 /// 🧾️ Resets the cursor under the original take Post and retains the linked reset Post.
 pub fn drive_reset(&mut self,receiver:&mut ZoneReceiver,preceding:&Self,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<NativeReceivingEffectState,ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;if preceding.binding!=Some(binding)||!control.with_original_work_and_construction(|work,_|Ok(work.binding_identity()?==binding))?{return Err(invalid())}
  let post=preceding.post().ok_or_else(invalid)?;receiver.drive_local_reset(control,post,&mut self.frame,self.authority.as_mut().ok_or_else(invalid)?,&mut self.reset_link)
 }
 /// 📐️ Quotes moving the complete owned semantic outcome or its frozen request.
 pub fn owned_consumer_demand(&self)->Result<RetirementDemand,ValueError>{if self.frame.has_pending_recovery(){return self.frame.pending_request().map(|request|request.0).ok_or_else(invalid)}ZoneReceiver::local_owned_consumer_demand()}
 /// 📤️ Transfers a live owned semantic result under the exact take Post.
 pub fn drive_owned_consumer_live(&mut self,receiver:&mut ZoneReceiver,source:&super::zones_none::SnapshotSource,generation:u64,revision:[u8;32],take:&Self,owner:&mut super::zones_none::ZoneLocalHandoff,output:&mut Option<super::zones_none::ZoneLocalOutcome>,control:&mut NativeDecodeControl<'_>)->Result<NativeReceivingEffectState,ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;if take.binding!=Some(binding)||control.original_work_borrow().binding_identity()?!=binding{return Err(invalid())}receiver.drive_local_owned_consumer_live(source,generation,revision,control,take.post().ok_or_else(invalid)?,&mut self.frame,self.authority.as_mut().ok_or_else(invalid)?,owner,output,&mut self.reset_link)
 }
 /// 📤️ Transfers an owned semantic result during original decoder retirement.
 pub fn drive_owned_consumer_retirement(&mut self,receiver:&mut ZoneReceiver,take:&Self,owner:&mut super::zones_none::ZoneLocalHandoff,output:&mut Option<super::zones_none::ZoneLocalOutcome>,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<NativeReceivingEffectState,ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;if take.binding!=Some(binding)||!control.with_original_work_and_construction(|work,_|Ok(work.binding_identity()?==binding))?{return Err(invalid())}receiver.drive_local_owned_consumer_retirement(control,take.post().ok_or_else(invalid)?,&mut self.frame,self.authority.as_mut().ok_or_else(invalid)?,owner,output,&mut self.reset_link)
 }
 /// 🪪️ Borrows the exact consumer Post link only while its frame remains resident.
 pub fn consumer_link(&self)->Option<&super::zones_none::ZoneResetLink>{self.post()?;self.reset_link.as_ref()}
 /// 🧾️ Reconciles the consumed semantic result only after the actual owned reset Post.
 pub fn reconcile_owned_consumer(&mut self,reset:&Self,take:&Self,owner:&super::zones_none::ZoneLocalHandoff,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<(),ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;if reset.binding!=Some(binding)||take.binding!=Some(binding)||!control.with_original_work_and_construction(|work,_|Ok(work.binding_identity()?==binding))?{return Err(invalid())}
  let take_binding=take.frame.settled_receipt_binding().ok_or_else(invalid)?;let take_proof=control.with_original_work_and_construction(|work,recipient|take.frame.settled_receipt_proof(recipient,work,take_binding))?.ok_or_else(invalid)?;if !owner.matches_take(&take_proof){return Err(invalid())}drop(take_proof);
  let reset_binding=reset.frame.settled_receipt_binding().ok_or_else(invalid)?;let reset_proof=control.with_original_work_and_construction(|work,recipient|reset.frame.settled_receipt_proof(recipient,work,reset_binding))?.ok_or_else(invalid)?;if !owner.matches_reset(&reset_proof){return Err(invalid())}drop(reset_proof);
  let consumer_binding=self.frame.settled_receipt_binding().ok_or_else(invalid)?;let proof=control.with_original_work_and_construction(|work,recipient|self.frame.settled_receipt_proof(recipient,work,consumer_binding))?.ok_or_else(invalid)?;if !self.reset_link.is_some_and(|link|link.accepts(take_binding,&proof)){return Err(invalid())}drop(proof);control.prepare_settled_receipt_transfer(&mut self.frame,consumer_binding)
 }
 /// 📐️ Quotes an armed owned reset or its original frozen request.
 pub fn owned_reset_armed_demand(&self)->Result<RetirementDemand,ValueError>{if self.frame.has_pending_recovery(){return self.frame.pending_request().map(|request|request.0).ok_or_else(invalid)}ZoneReceiver::local_owned_reset_armed_demand()}
 /// 🪢️ Drives the live owned reset while retaining both take and arm links.
 pub fn drive_owned_reset_armed_live(&mut self,receiver:&mut ZoneReceiver,source:&super::zones_none::SnapshotSource,generation:u64,revision:[u8;32],take:&Self,consumer:&Self,arm:&Self,owner:&mut semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>,consumer_ack:&super::zones_none::ZoneResetLink,control:&mut NativeDecodeControl<'_>)->Result<NativeReceivingEffectState,ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;if take.binding!=Some(binding)||consumer.binding!=Some(binding)||arm.binding!=Some(binding)||control.original_work_borrow().binding_identity()?!=binding{return Err(invalid())}
  receiver.drive_local_owned_reset_armed_live(source,generation,revision,control,take.post().ok_or_else(invalid)?,consumer.post().ok_or_else(invalid)?,arm.post().ok_or_else(invalid)?,&mut self.frame,self.authority.as_mut().ok_or_else(invalid)?,owner,consumer_ack,&mut self.reset_link,&mut self.arm_link)
 }
 /// 🛑️ Drives the same armed owned reset while cancelling.
 pub fn drive_owned_reset_armed_retirement(&mut self,receiver:&mut ZoneReceiver,take:&Self,consumer:&Self,arm:&Self,owner:&mut semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>,consumer_ack:&super::zones_none::ZoneResetLink,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<NativeReceivingEffectState,ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;if take.binding!=Some(binding)||consumer.binding!=Some(binding)||arm.binding!=Some(binding)||!control.with_original_work_and_construction(|work,_|Ok(work.binding_identity()?==binding))?{return Err(invalid())}
  receiver.drive_local_owned_reset_armed_retirement(control,take.post().ok_or_else(invalid)?,consumer.post().ok_or_else(invalid)?,arm.post().ok_or_else(invalid)?,&mut self.frame,self.authority.as_mut().ok_or_else(invalid)?,owner,consumer_ack,&mut self.reset_link,&mut self.arm_link)
 }
 /// 🧾️ Reconciles the original arm only after its exact linked reset Post is accepted.
 pub fn reconcile_arm(&mut self,reset:&Self,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<(),ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;if reset.binding!=Some(binding)||!control.with_original_work_and_construction(|work,_|Ok(work.binding_identity()?==binding))?{return Err(invalid())}let prior=self.frame.settled_receipt_binding().ok_or_else(invalid)?;let next=reset.frame.settled_receipt_binding().ok_or_else(invalid)?;let link=reset.arm_link.ok_or_else(invalid)?;let proof=control.with_original_work_and_construction(|work,recipient|reset.frame.settled_receipt_proof(recipient,work,next))?.ok_or_else(invalid)?;if !link.accepts(prior,&proof){return Err(invalid())}control.prepare_settled_receipt_transfer(&mut self.frame,prior)
 }
 /// 📐️ Quotes releasing an empty owned handoff or its frozen request.
 pub fn owned_clear_demand(&self)->Result<RetirementDemand,ValueError>{if self.frame.has_pending_recovery(){return self.frame.pending_request().map(|request|request.0).ok_or_else(invalid)}Ok(super::zones_none::ZoneLocalHandoff::clear_demand())}
 /// 🧹️ Clears an empty owned handoff only under the accepted take and reset Posts.
 pub fn drive_owned_clear_live(&mut self,take:&Self,reset:&Self,owner:&mut Option<super::zones_none::ZoneLocalHandoff>,control:&mut NativeDecodeControl<'_>)->Result<NativeReceivingEffectState,ValueError>{
  use semio_framework_value_native_owned::owned::NativeLocalOperation;
  let binding=self.binding.ok_or_else(invalid)?;if take.binding!=Some(binding)||reset.binding!=Some(binding)||control.original_work_borrow().binding_identity()?!=binding{return Err(invalid())}let take_frame=take.post().ok_or_else(invalid)?;let take_binding=take_frame.settled_receipt_binding().ok_or_else(invalid)?;let take_proof=control.with_original_work_and_construction(|work,recipient|take_frame.settled_receipt_proof(recipient,work,take_binding))?.ok_or_else(invalid)?;let reset_frame=reset.post().ok_or_else(invalid)?;let reset_binding=reset_frame.settled_receipt_binding().ok_or_else(invalid)?;let demand=self.owned_clear_demand()?;
  control.receive_settled_receipt_effect_preserving(reset_frame,reset_binding,demand,1,&mut self.frame,self.authority.as_mut().ok_or_else(invalid)?,|_,effect,authority,action,reset_proof,_|authority.drive(&mut NativeLocalOperation::Reply(&mut |effect,reply|super::zones_none::ZoneLocalHandoff::clear(owner,take_binding,&take_proof,reset_proof,effect,reply)),effect,action))
 }
 /// 🧺️ Clears the retained handoff during cancellation under its original take and reset Posts.
 pub fn drive_owned_clear_retirement(&mut self,take:&Self,reset:&Self,owner:&mut Option<super::zones_none::ZoneLocalHandoff>,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<NativeReceivingEffectState,ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;
  if take.binding!=Some(binding){return Err(invalid())}
  let take_frame=take.post().ok_or_else(invalid)?;
  let take_binding=take_frame.settled_receipt_binding().ok_or_else(invalid)?;
  let take_proof=control.with_original_work_and_construction(|work,recipient|take_frame.settled_receipt_proof(recipient,work,take_binding))?.ok_or_else(invalid)?;
  self.drive_after_retirement(reset,self.owned_clear_demand()?,control,|reset_proof,effect,reply|
   super::zones_none::ZoneLocalHandoff::clear(owner,take_binding,&take_proof,reset_proof,effect,reply))
 }
 /// 🧾️ Reconciles an accepted same-Work frame before controlled success retirement.
 pub fn reconcile_own_success(&mut self,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<(),ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;if !control.with_original_work_and_construction(|work,_|Ok(work.binding_identity()?==binding))?{return Err(invalid())}let post=self.frame.settled_receipt_binding().ok_or_else(invalid)?;let proof=control.with_original_work_and_construction(|work,recipient|self.frame.settled_receipt_proof(recipient,work,post))?.ok_or_else(invalid)?;drop(proof);control.prepare_settled_receipt_transfer(&mut self.frame,post)
 }
 /// 🧾️ Reconciles the reset only after every dependent owner has closed.
 pub fn reconcile_owned_reset(&mut self,take:&Self,arm:&Self,consumer:&Self,clear:&Self,reconcile:&Self,result:&semio_framework_value::retirement::controlled::ControlledRetirement<super::zones_none::ZoneLocalOutcome>,owner:&Option<super::zones_none::ZoneLocalHandoff>,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<(),ValueError>{
  if !arm.terminal_is_empty()||!consumer.terminal_is_empty()||!clear.terminal_is_empty()||!reconcile.terminal_is_empty()||!result.terminal_is_empty()||owner.is_some(){return Err(invalid())}self.reconcile_reset(take,control)
 }
 /// 🧾️ Reconciles the exact take Post only after its linked reset Post is accepted.
 pub fn reconcile_take(&mut self,reset:&Self,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<(),ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;if reset.binding!=Some(binding)||!control.with_original_work_and_construction(|work,_|Ok(work.binding_identity()?==binding))?{return Err(invalid())}
  let prior=self.frame.settled_receipt_binding().ok_or_else(invalid)?;let next=reset.frame.settled_receipt_binding().ok_or_else(invalid)?;let link=reset.reset_link.ok_or_else(invalid)?;
  let proof=control.with_original_work_and_construction(|work,recipient|reset.frame.settled_receipt_proof(recipient,work,next))?.ok_or_else(invalid)?;
  if !link.accepts(prior,&proof){return Err(invalid())}control.prepare_settled_receipt_transfer(&mut self.frame,prior)
 }
 /// 🧾️ Reconciles this reset Post only after its own tracked link was accepted.
 pub fn reconcile_reset(&mut self,take:&Self,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<(),ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;if !take.terminal_is_empty()||!control.with_original_work_and_construction(|work,_|Ok(work.binding_identity()?==binding))?{return Err(invalid())}
  let reset=self.frame.settled_receipt_binding().ok_or_else(invalid)?;let link=self.reset_link.ok_or_else(invalid)?;
  let proof=control.with_original_work_and_construction(|work,recipient|self.frame.settled_receipt_proof(recipient,work,reset))?.ok_or_else(invalid)?;
  if !link.accepted_reset(&proof){return Err(invalid())}drop(proof);control.prepare_settled_receipt_transfer(&mut self.frame,reset)
 }
 /// ♻️ Whether the linked reset Post is ready for controlled teardown.
 pub fn reset_ready_to_close(&self)->bool{let retiring=!self.is_born()&&!self.terminal_is_empty();reset_close_ready(self.reset_link.is_some(),self.frame.transfer_ready(),self.frame.has_pending_recovery(),retiring)}
 /// 🪪️ Borrows the genuine retained admission Post for its next funded consumer.
 pub fn post(&self)->Option<&NativeReceivingEffect<OriginalRetirementFailure>>{self.frame.settled_receipt_binding().map(|_|&self.frame)}
 /// 🧾️ Reconciles only after the actual transfer's accepted Post proves it consumed this admission.
 pub fn reconcile_admission(&mut self,receiver:&ZoneReceiver,transfer:&NativeReceivingEffect<OriginalRetirementFailure>,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<(),ValueError>{
  let binding=self.binding.ok_or_else(invalid)?;if !control.with_original_work_and_construction(|work,_|Ok(work.binding_identity()?==binding))?{return Err(invalid())}
  let original=self.frame.settled_receipt_binding().ok_or_else(invalid)?;
  let admission=control.with_original_work_and_construction(|work,recipient|self.frame.settled_receipt_proof(recipient,work,original))?.ok_or_else(invalid)?;
  if !receiver.local_admission_accepted(&admission){return Err(invalid())}drop(admission);
  let next=transfer.settled_receipt_binding().ok_or_else(invalid)?;let proof=control.with_original_work_and_construction(|work,recipient|transfer.settled_receipt_proof(recipient,work,next))?.ok_or_else(invalid)?;
  if !receiver.local_transfer_accepted(&proof){return Err(invalid())}
  control.prepare_settled_receipt_transfer(&mut self.frame,original)
 }
 /// 📐️ Quotes a same-Work teardown step after accepted transfer.
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{let demand=self.covering_binding_demand(self.close_demand_inner(body)?);Ok(post_retirement_quote(demand,semio_framework_value::original_failure_storage_birth_demand(),self.may_select_original_birth()))}
 fn close_demand_inner(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if self.frame.transfer_ready(){return self.frame.resident_success_ack_demand()}
  if self.frame.has_pending_recovery(){return Err(invalid())}
  if !self.frame.is_pristine(){return Ok(NativeReceivingEffect::<OriginalRetirementFailure>::empty_binding_release_demand())}
  if self.result.is_some(){return Ok(fixed(size_of::<Option<RetainedCloneStep>>()))}
  if !self.retirement.is_empty()||self.authority.is_some(){return self.retirement.next_owner_demands::<Authority>(self.authority.is_some(),&None,body)}
  if self.reset_link.is_some()||self.arm_link.is_some(){return Ok(fixed(size_of::<Option<super::zones_none::ZoneResetLink>>()))}
  if self.binding.is_some(){return Ok(fixed(size_of::<Option<OriginalWorkBindingIdentity>>()))}Ok(Default::default())
 }
 /// ⛽️ Quotes the next funded teardown action.
 pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{
  if !self.retirement.is_empty()||self.authority.is_some()&&self.frame.is_pristine()&&self.result.is_none(){return self.retirement.next_owner_work::<Authority>(self.authority.is_some(),&None,body)}
  if self.terminal_is_empty(){Ok(0)}else{Ok(1)}
 }
 /// 👶️ Whether retirement is the next selected owner after frame and result cleanup.
 pub fn may_select_original_birth(&self)->bool{post_retirement_selected(self.frame.is_pristine(),self.result.is_some(),!self.retirement.is_empty())}
 /// 🪢️ Resolves the selected child or failure-storage Birth under the same original Work.
 pub fn selected_original_birth(&mut self,original:&mut semio_framework_value_native_owned::OriginalRetirementCloseLoan<'_>,body:usize,grant:semio_framework_value::RetainedCloneGrant)->Result<Option<OriginalRetirementPoll>,ValueError>{
  if !self.may_select_original_birth()||self.binding!=Some(original.original_work().binding_identity()?){return Ok(None)}
  let selected=self.retirement.select(body)?;
  if selected.birth(original)?.is_some(){Ok(Some(selected.step_original_birth(original,grant)))}else{Ok(None)}
 }
 /// ♻️ Releases only an already-reconciled successful frame and its original authority.
 pub fn close_step(&mut self,control:&mut dyn OriginalRetirementControl,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  use RetirementPollExit as Exit;let body=effect.grant().maximum_copy_bytes;let result=(||->Result<RetainedCloneStep,Exit>{
   if !self.terminal_is_empty(){let current=OriginalWorkBindingIdentity::from_effect(effect);if self.binding_decision(current,true,true)?!="same"{let Some(receipt)=self.binding_effect(current,effect)? else{return Ok(RetainedCloneStep::Progress(Default::default()))};return Ok(RetainedCloneStep::Progress(receipt))}}
   let demand=self.close_demand_inner(body)?;if !retained_clone_grant_admits(effect.grant(),demand){return Ok(RetainedCloneStep::Progress(Default::default()))}
   if self.frame.transfer_ready(){let Some(receipt)=self.frame.retire_resident_success_into(&mut self.result,effect)? else{return Ok(RetainedCloneStep::Progress(Default::default()))};return Ok(RetainedCloneStep::Progress(receipt))}
   if !self.frame.is_pristine(){if !self.frame.release_empty_binding(effect)?{return Ok(RetainedCloneStep::Progress(Default::default()))}return Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes)))}
   if self.result.is_some(){Exit::pay(effect,1)?;self.result=None;return Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes)))}
   if !self.retirement.is_empty(){return Exit::resume(self.retirement.step_controlled(body,effect,control))}
   if self.authority.is_some(){let turn=self.retirement.begin_granted(&mut self.authority,effect);return Ok(turn.result?.unwrap_or(RetainedCloneStep::Progress(Default::default())))}
   if self.reset_link.is_some(){Exit::pay(effect,1)?;self.reset_link=None;return Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes)))}
   if self.arm_link.is_some(){Exit::pay(effect,1)?;self.arm_link=None;return Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes)))}
   if self.binding.is_some(){Exit::pay(effect,1)?;self.binding=None;return Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes)))}
   Ok(RetainedCloneStep::Complete(Default::default()))
  })();Exit::settle(effect,result)
 }
 /// 🏁️ Confirms no frame, producer or original Work binding remains.
 pub fn terminal_is_empty(&self)->bool{self.frame.is_pristine()&&self.authority.is_none()&&self.retirement.is_empty()&&self.result.is_none()&&self.reset_link.is_none()&&self.arm_link.is_none()&&self.binding.is_none()}
}
impl Drop for ZoneRecoveryPostOwner{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"DIN local admission requires controlled closure");unsafe{ManuallyDrop::drop(&mut self.authority)}}}

#[cfg(test)]
#[test]
fn post_retirement_frontier_matches_neutral_vectors(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("zone-post-retirement.json")).unwrap();
 for row in cases.as_array().unwrap(){let flag=|key:&str|row[key].as_bool().unwrap();let demand=|key:&str|{let v=row[key].as_array().unwrap();RetirementDemand{copy_bytes:v[0].as_u64().unwrap() as usize,capacity_bytes:v[1].as_u64().unwrap() as usize,release_bytes:v[2].as_u64().unwrap() as usize,depth:v[3].as_u64().unwrap() as usize}};let selected=post_retirement_selected(flag("pristine"),flag("result"),flag("retirement"));assert_eq!(selected,flag("selected"));assert_eq!(post_retirement_quote(demand("demand"),demand("birth"),selected),demand("quote"));}
}

#[cfg(test)]
#[test]
fn arm_follow_matches_neutral_vectors(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("zone-arm-follow.json")).unwrap();
 for row in cases.as_array().unwrap(){
  let get=|key:&str|row[key].as_bool().unwrap();
  assert_eq!(arm_follow_allowed(get("source"),get("exact"),get("pristine")),get("allowed"));
 }
}

#[cfg(test)]
#[test]
fn post_birth_matches_neutral_vectors(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("zone-post-birth.json")).unwrap();
 for row in cases.as_array().unwrap(){
  let get=|key:&str|row[key].as_bool().unwrap();
  assert_eq!(post_birth_allowed(get("source"),get("post")),get("allowed"));
 }
}

#[cfg(test)]
#[test]
fn binding_action_matches_neutral_vectors(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("zone-bind-action.json")).unwrap();
 for row in cases.as_array().unwrap(){
  let get=|key:&str|row[key].as_bool().unwrap();
  assert_eq!(binding_action(get("source"),get("exact"),get("pristine"),get("work"),get("copy")),row["result"].as_str().unwrap());
 }
}

#[cfg(test)]
#[test]
fn reset_close_frontier_matches_neutral_vectors(){let cases:serde_json::Value=serde_json::from_str(include_str!("zone-reset-close.json")).unwrap();for row in cases.as_array().unwrap(){let get=|key:&str|row[key].as_bool().unwrap();assert_eq!(reset_close_ready(get("link"),get("ready"),get("pending"),get("retiring")),get("expected"));}}
