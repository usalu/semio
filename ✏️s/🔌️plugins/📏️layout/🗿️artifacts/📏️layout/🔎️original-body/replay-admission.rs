//! 🌱️ Paid, Source-bound Layout replay and hydration owner staging.
use super::*;
use semio_framework_job::{OriginalConstructionAdmission,OriginalConstructionDemand,OriginalConstructionFailure,OriginalConstructionStatus,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneStep,retained_clone::retained_clone_grant_admits};
use store::os_store::document_store_owners::{BoundedDocumentStoreOwnerProducer,DocumentStoreOwnerProducer};
use store::os_store::ArtifactStoreInitializationAuthority;
use std::mem::{size_of,size_of_val};

fn paid(cx:&mut StepContext<'_>,copy:usize,capacity:usize,release:usize,retiring:bool)->Result<bool,OriginalTurnFailure>{
 let grant=cx.retained_grant();if (if retiring{cx.retirement_should_yield()}else{cx.should_yield()})||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copy||grant.maximum_capacity_bytes<capacity||grant.maximum_release_bytes<release||cx.fuel_remaining()==0{return Ok(false)}
 cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:capacity,released_bytes:release})?;cx.consume_fuel(1);Ok(true)
}
fn post(cx:&mut StepContext<'_>,result:Result<RetainedCloneProgress,ValueError>,work:u128)->Result<(),OriginalTurnFailure>{
 semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result:result.map(RetainedCloneStep::Progress),work}).map(|_|())
}
/// 🌱️ Owns every partial replay construction and its failure until handoff or paid close.
pub struct LayoutReplayAdmission{
 source:OriginalSourceBinding,expires_at_us:u64,alias:OwnedSlot<ActorId>,envelope_actor:OwnedSlot<ActorId>,
 birth:OriginalConstructionAdmission,birth_failure:OwnedSlot<OriginalConstructionFailure>,birth_ready:bool,
 initializer:Option<Box<LayoutReplayInitializer>>,owners:Option<DocumentStoreOwners<LayoutSnapshot,LayoutMutation>>,
 envelope:Option<LayoutOriginalEnvelopeAdmission>,replay:Option<Box<dyn LayoutOriginalReplayRecipient>>,
 handed:bool,closing:bool,
}
impl LayoutReplayAdmission{
 pub fn new(source:OriginalSourceBinding,expires_at_us:u64)->Self{
  Self{source,expires_at_us,alias:Default::default(),envelope_actor:Default::default(),birth:Default::default(),birth_failure:Default::default(),birth_ready:false,initializer:None,owners:None,envelope:None,replay:None,handed:false,closing:false}
 }
 fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{
  cx.original_source_parent()?.validate_borrowed_context(cx)?;
  if !self.source.matches(cx){return Err(invalid("Layout replay admission changed its Source").into())}Ok(())
 }
 /// 🎟️ Stages a distinct actor lease, the real initializer and hydration catalog before atomic output handoff.
 pub fn advance(&mut self,expected:&mut Option<PersistedDocumentHydrationIdentity>,schema:&mut Option<String>,actor:&ActorId,envelope:&mut Option<LayoutOriginalEnvelopeAdmission>,replay:&mut Option<Box<dyn LayoutOriginalReplayRecipient>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if self.closing||self.handed{return Err(invalid("Layout replay admission is closing or transferred").into())}
  if cx.is_cancelled()||cx.should_yield(){return Ok(false)}
  if envelope.is_some()||replay.is_some(){return Err(invalid("Layout replay output destination is occupied").into())}
  if self.replay.is_none()&&self.initializer.is_none()&&self.alias.value.is_none(){
   let original=actor;
   if !paid(cx,size_of::<Option<ActorId>>(),0,0,false)?{return Ok(false)}
   let grant=cx.retained_grant();let Some((turn,_))=cx.with_original_effect(grant,|_,effect|original.0.admit_clone(effect))?else{return Ok(false)};
   let work=turn.work;match turn.result{
    Ok((alias,progress))=>{*self.alias.value=Some(ActorId(alias));post(cx,Ok(progress),work)?;}
    Err(error)=>post(cx,Err(error),work)?,
   }return Ok(false)
  }
  if self.replay.is_none(){
   if !self.birth_ready{
    if !paid(cx,size_of::<bool>(),0,0,false)?{return Ok(false)}
    if self.initializer.is_none(){
     if LayoutReplayInitializer::admit_awaiting_envelope(&mut *self.alias.value,"layout.layout",cx,&mut self.birth,&mut *self.birth_failure.value,&mut self.initializer)?{self.birth_ready=true}
     return Ok(false)
    }
    let demand=LayoutReplayInitializer::awaiting_envelope_birth_demands();
    let demand=OriginalConstructionDemand{items:1,copy_bytes:demand.copy_bytes,capacity_bytes:demand.capacity_bytes,release_bytes:demand.release_bytes,depth:demand.depth};
    match semio_framework_job::admit_original_construction(cx,&mut self.initializer,&mut self.birth,demand,1,|_,_|unreachable!("born Layout replay initializer must only settle"))?{
     OriginalConstructionStatus::Pending=>{},
     OriginalConstructionStatus::Ready=>{if self.birth.reset_step(cx)?{self.birth_ready=true}},
     OriginalConstructionStatus::Failed=>{self.birth.take_failure_into_step(&mut *self.birth_failure.value,cx)?;return Err(invalid("Layout replay initializer retained its construction failure").into())},
    }return Ok(false)
   }
   if !self.birth.terminal_is_empty(){self.birth.close_step(cx)?;return Ok(false)}
   LayoutOriginalReplay::admit(self.source,&mut self.initializer,&mut self.replay,cx)?;return Ok(false)
  }
  if self.owners.is_none()&&self.envelope.is_none(){
   let demand=<BoundedDocumentStoreOwnerProducer as DocumentStoreOwnerProducer<LayoutSnapshot,LayoutMutation>>::source_demands()?;let grant=cx.retained_grant();
   if !retained_clone_grant_admits(grant,demand)||cx.fuel_remaining()==0{return Ok(false)}
   match <BoundedDocumentStoreOwnerProducer as DocumentStoreOwnerProducer<LayoutSnapshot,LayoutMutation>>::admit_sources(grant){
    Ok((owners,progress))=>{self.owners=Some(owners);post(cx,Ok(progress),1)?;}
    Err(refusal)=>{self.owners=refusal.owners;post(cx,Err(refusal.error.with_retained_progress(refusal.progress)),1)?;}
   }return Ok(false)
  }
  if self.envelope.is_none(){
   if self.envelope_actor.value.is_none(){
    if !paid(cx,size_of::<Option<ActorId>>(),0,0,false)?{return Ok(false)}
    let grant=cx.retained_grant();let Some((turn,_))=cx.with_original_effect(grant,|_,effect|actor.0.admit_clone(effect))?else{return Ok(false)};
    let work=turn.work;match turn.result{Ok((alias,progress))=>{*self.envelope_actor.value=Some(ActorId(alias));post(cx,Ok(progress),work)?;}Err(error)=>post(cx,Err(error),work)?}return Ok(false)
   }
   let owners=self.owners.as_mut().ok_or_else(||invalid("Layout hydration catalog is absent"))?;
   if !owners.constructor_is_complete(){
    let grant=cx.retained_grant();let demand=owners.constructor_demands(grant.maximum_copy_bytes)?;
    if !retained_clone_grant_admits(grant,demand){return Ok(false)}
    let Some((result,work))=cx.with_original_effect(grant,|_,effect|owners.admit_constructor(effect))?else{return Ok(false)};
    post(cx,result.map_err(|(error,progress)|error.with_retained_progress(progress)),work)?;return Ok(false)
   }
   LayoutOriginalEnvelopeAdmission::admit(self.source,expected,schema,&mut self.owners,&mut *self.envelope_actor.value,self.expires_at_us,&mut self.envelope,cx)?;return Ok(false)
  }
  let copy=size_of::<Option<LayoutOriginalEnvelopeAdmission>>()+size_of::<Option<Box<dyn LayoutOriginalReplayRecipient>>>()+size_of::<bool>();
  if !paid(cx,copy,0,0,false)?{return Ok(false)}
  *envelope=self.envelope.take();*replay=self.replay.take();self.handed=true;Ok(true)
 }
 /// 📏️ Quotes the next actual partial-owner retirement.
 pub fn retirement_demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{
  if self.terminal_is_empty(){return Ok(Default::default())}
  if !self.closing{return Ok(RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()})}
  if self.birth.failure_untaken(){return Ok(self.birth.close_demand())}
  if !self.birth.terminal_is_empty(){return Ok(self.birth.close_demand())}
  if let Some(owner)=self.initializer.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<Box<LayoutReplayInitializer>>>(),release_bytes:size_of::<LayoutReplayInitializer>(),depth:1,..Default::default()})}else{owner.retirement_demands(copy)}}
  if let Some(owner)=self.replay.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<Box<dyn LayoutOriginalReplayRecipient>>>(),release_bytes:size_of_val(owner.as_ref()),depth:1,..Default::default()})}else{owner.retirement_demands(copy)}}
  if let Some(owner)=self.envelope.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<LayoutOriginalEnvelopeAdmission>>(),depth:1,..Default::default()})}else{owner.retirement_demands(copy)}}
  if let Some(owners)=self.owners.as_ref(){return if owners.uninstalled_owners_terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<DocumentStoreOwners<LayoutSnapshot,LayoutMutation>>>(),depth:1,..Default::default()})}else{owners.uninstalled_owners_demands(copy)}}
  if !self.alias.terminal_is_empty(){return self.alias.close_demands(copy)}
  if !self.envelope_actor.terminal_is_empty(){return self.envelope_actor.close_demands(copy)}
  if !self.birth_failure.terminal_is_empty(){return self.birth_failure.close_demands(copy)}
  Ok(Default::default())
 }
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if self.terminal_is_empty(){return Ok(true)}if !self.closing{if !paid(cx,size_of::<bool>(),0,0,true)?{return Ok(false)}self.closing=true;return Ok(false)}
  if self.birth.failure_untaken(){self.birth.take_failure_into_step(&mut *self.birth_failure.value,cx)?;return Ok(false)}
  if !self.birth.terminal_is_empty(){self.birth.close_step(cx)?;return Ok(false)}
  if let Some(owner)=self.initializer.as_mut(){
   if !owner.terminal_is_empty(){owner.close_step(cx)?;return Ok(false)}
   if !paid(cx,size_of::<Option<Box<LayoutReplayInitializer>>>(),0,size_of::<LayoutReplayInitializer>(),true)?{return Ok(false)}self.initializer.take();return Ok(false)
  }
  if let Some(owner)=self.replay.as_mut(){
   if !owner.terminal_is_empty(){owner.close_step(cx)?;return Ok(false)}
   let bytes=size_of_val(owner.as_ref());if !paid(cx,size_of::<Option<Box<dyn LayoutOriginalReplayRecipient>>>(),0,bytes,true)?{return Ok(false)}self.replay.take();return Ok(false)
  }
  if let Some(owner)=self.envelope.as_mut(){
   if !owner.terminal_is_empty(){owner.close_step(cx)?;return Ok(false)}
   if !paid(cx,size_of::<Option<LayoutOriginalEnvelopeAdmission>>(),0,0,true)?{return Ok(false)}self.envelope.take();return Ok(false)
  }
  if let Some(owners)=self.owners.as_mut(){
   if !owners.uninstalled_owners_terminal_is_empty(){
    let demand=owners.uninstalled_owners_demands(cx.retained_grant().maximum_copy_bytes)?;
    semio_framework_job::close_original_effect_step(cx,demand,|effect|{let result=owners.close_uninstalled_owners_step(effect).map_err(semio_framework_value::OriginalRetirementFailure::from);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})})?;return Ok(false)
   }
   if !paid(cx,size_of::<Option<DocumentStoreOwners<LayoutSnapshot,LayoutMutation>>>(),0,0,true)?{return Ok(false)}self.owners.take();return Ok(false)
  }
  if !self.alias.terminal_is_empty(){let d=self.alias.close_demands(cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,d,|effect|self.alias.close_step(effect).map(RetainedCloneStep::Progress))?;return Ok(false)}
  if !self.envelope_actor.terminal_is_empty(){let d=self.envelope_actor.close_demands(cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,d,|effect|self.envelope_actor.close_step(effect).map(RetainedCloneStep::Progress))?;return Ok(false)}
  if !self.birth_failure.terminal_is_empty(){let d=self.birth_failure.close_demands(cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,d,|effect|self.birth_failure.close_step(effect).map(RetainedCloneStep::Progress))?;return Ok(false)}
  Ok(true)
 }
 pub fn terminal_is_empty(&self)->bool{self.alias.terminal_is_empty()&&self.envelope_actor.terminal_is_empty()&&self.birth.terminal_is_empty()&&self.birth_failure.terminal_is_empty()&&self.initializer.is_none()&&self.owners.is_none()&&self.envelope.is_none()&&self.replay.is_none()}
}
impl Drop for LayoutReplayAdmission{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"Layout replay admission requires paid closure")}}

#[cfg(test)]
mod tests{
 use super::*;
 use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
 fn clock()->Option<u64>{Some(1)}
 fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:20000,maximum_copy_bytes:2000000,maximum_capacity_bytes:2000000,maximum_release_bytes:2000000,maximum_depth:64}}
 #[test]
 fn protected_actor_alias_rejects_foreign_source_and_closes_after_cancel(){
  let law:serde_json::Value=serde_json::from_str(include_str!("replay-admission.json")).unwrap();
  let grant=stock();let mut caller=OriginalJobFixtureCaller::admit(OperationId(1051),Generation(1),grant,clock,100000,1000000);
  let mut foreign=OriginalJobFixtureCaller::admit(OperationId(1052),Generation(1),grant,clock,100000,1000000);let mut epoch=1;
  let source=caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;Ok(OriginalSourceBinding::borrow(cx))}).unwrap();
  let mut owner=LayoutReplayAdmission::new(source,100000);let mut actor=Some(ActorId(law["actor"].as_str().unwrap().into()));
  let mut expected=None;let mut schema=None;let mut envelope=None;let mut replay=None;
  assert!(foreign.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;owner.advance(&mut expected,&mut schema,actor.as_ref().unwrap(),&mut envelope,&mut replay,cx)}).is_err());
  assert!(owner.alias.value.is_none());epoch+=1;
  assert!(!caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;owner.advance(&mut expected,&mut schema,actor.as_ref().unwrap(),&mut envelope,&mut replay,cx)}).unwrap());
  assert_eq!(owner.alias.value.as_ref().unwrap().0.as_str(),actor.as_ref().unwrap().0.as_str());
  assert_eq!(owner.alias.value.as_ref().unwrap().0.as_ptr(),actor.as_ref().unwrap().0.as_ptr());
  assert_eq!(law["retainedAliases"].as_u64().unwrap(),2);caller.cancel().cancel_now();
  for _ in 0..4096{epoch+=1;if caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;owner.close_step(cx)}).unwrap(){break}}
  assert!(owner.terminal_is_empty());assert_eq!(actor.as_ref().unwrap().0.as_str(),law["actor"].as_str().unwrap());drop(owner);caller.retire(grant);foreign.retire(grant);
 }
}
