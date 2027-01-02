//! 📇️ Paid graph index remains authenticated to its original snapshot lease.
use super::{DrawingSnapshot,source,index};
use protocol::{RetainedFlight,retained_conclude,retained_routed};
use std::mem::{ManuallyDrop,size_of};
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementFailure,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,RetirementPollExit,ValueError,retained_clone::{OriginalEffectCallbackMode,OriginalEffectInvocationIdentity,OriginalEffectReply,OriginalEffectReplyComplete,forward_original_value_reply,RetainedCloneBinding,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneRef,RetainedCloneStep,retained_clone_grant_admits}};

/// 📇️ Owns one paid ancestry walk and index under its exact original snapshot alias.
#[derive(Default)]
pub(super) struct AuthenticatedGraphIndex{binding:Option<RetainedCloneBinding>,source:Option<&'static DrawingSnapshot>,walk:source::Walk,index:index::Index,count:usize,phase:u8,error:Option<&'static str>,flight:RetainedFlight,graph_claimed:bool,claim_lent:bool,claim_route:Option<OriginalEffectInvocationIdentity>,claim_reply:ManuallyDrop<Option<Result<RetainedCloneProgress,ValueError>>>,closing:bool}
impl AuthenticatedGraphIndex{
 const OVERHEAD:usize=1024;
 fn fault()->ValueError{ValueError::invariant("Drawing graph index source or custody changed")}
 fn nested(mut d:RetirementDemand)->Result<RetirementDemand,ValueError>{d.copy_bytes=d.copy_bytes.checked_add(Self::OVERHEAD).ok_or_else(Self::fault)?;d.depth=d.depth.checked_add(1).ok_or_else(Self::fault)?;Ok(d)}
 fn child(g:RetainedCloneGrant)->RetainedCloneGrant{RetainedCloneGrant{maximum_copy_bytes:g.maximum_copy_bytes.saturating_sub(Self::OVERHEAD),maximum_depth:g.maximum_depth.saturating_sub(1),..g}}
 fn receipt(mut p:RetainedCloneProgress)->RetainedCloneProgress{p.copied_items=p.copied_items.max(1);p.copied_bytes=p.copied_bytes.saturating_add(Self::OVERHEAD);p}
 fn failure(error:ValueError)->ValueError{let progress=Self::receipt(error.retained_progress());error.with_retained_progress(progress)}
 fn snapshot(&self)->&'static DrawingSnapshot{self.source.expect("authenticated Drawing graph snapshot")}
 /// 📏️ Quotes the next bound ancestry or index action.
 pub fn demand(&self,s:RetainedCloneRef<'_,DrawingSnapshot>)->Result<RetirementDemand,ValueError>{
  if self.closing{return Err(Self::fault())}let binding=s.binding_demand(&self.binding)?;if self.binding.is_none(){return Self::nested(binding.unwrap_or_default())}if self.error.is_some()||self.phase==6{return Ok(Default::default())}match self.phase{2=>Self::nested(self.walk.demand()?),3=>Self::nested(index::Index::reserve_demand(self.count)?),4=>Self::nested(index::Index::initialize_demand()),5 if !self.index.pending()=>Self::nested(self.walk.demand()?),_=>Self::nested(RetirementDemand{depth:1,..Default::default()})}
 }
 /// ⛽️ Quotes the exact next walk, alias or fixed index turn.
 pub fn work_demand(&self,s:RetainedCloneRef<'_,DrawingSnapshot>)->Result<u64,ValueError>{self.demand(s)?;if self.binding.is_none(){return s.binding_work_demand(&self.binding)}if self.error.is_some()||self.phase==6{return Ok(0)}if self.phase==2||self.phase==5&&!self.index.pending(){self.walk.work_demand()}else{Ok(1)}}
 /// 🪡️ Advances one original-backed index step without copying any layer or identity.
 pub fn advance(&mut self,s:RetainedCloneRef<'_,DrawingSnapshot>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress>{let before=effect.performed_work();let result=(||{
  let grant=effect.grant();let demand=self.demand(s)?;let work=self.work_demand(s)?;if work==0||effect.remaining_work_units()?<work||!retained_clone_grant_admits(grant,demand){return Ok(Default::default())}
  if self.binding.is_none(){let turn=s.bind(&mut self.binding,&mut effect.nested(Self::child(grant)));let progress=turn.result.map_err(Self::failure)?.unwrap_or_default();if self.binding.is_some(){self.source=Some(unsafe{&*(s.get() as *const DrawingSnapshot)});self.phase=1;}return Ok(Self::receipt(progress))}
  if self.phase!=2&&(self.phase!=5||self.index.pending())&&!effect.performed(1)?{return Ok(Default::default())}
  let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};match self.phase{
   1=>{self.walk.start(self.snapshot());self.phase=2},
   2=>{let(turn,p,error)=self.walk.advance(&mut effect.nested(Self::child(grant))).map_err(Self::failure)?;progress=Self::receipt(p);if let Some(error)=error{self.error=Some(error)}else{match turn{source::WalkTurn::Node(_)=>self.count=self.count.checked_add(1).ok_or_else(||Self::fault().with_retained_progress(progress))?,source::WalkTurn::Done=>self.phase=3,source::WalkTurn::Progress=>{}}}},
   3=>{progress=Self::receipt(self.index.reserve(self.count,&mut effect.nested(Self::child(grant))).map_err(Self::failure)?);self.phase=4},
   4=>{progress=Self::receipt(self.index.initialize(Self::child(grant)).map_err(Self::failure)?);if self.index.initialized(){self.walk.start(self.snapshot());self.phase=5}},
   5=>if self.index.pending(){if let Some(error)=self.index.step(){self.error=Some(error)}}else{let(turn,p,error)=self.walk.advance(&mut effect.nested(Self::child(grant))).map_err(Self::failure)?;progress=Self::receipt(p);if let Some(error)=error{self.error=Some(error)}else{match turn{source::WalkTurn::Node(node)=>self.index.begin_key(0,&crate::layer_base(node).id,index::Target::Layer(node)),source::WalkTurn::Done=>self.phase=6,source::WalkTurn::Progress=>{}}}},
   _=>return Err(Self::fault()),
  }Ok(progress)
 })();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// ✅️ The index finished or semantically refused.
 pub fn done(&self)->bool{self.phase==6||self.error.is_some()}
 /// 🚫️ Returns the selected source or identity refusal.
 pub fn error(&self)->Option<&'static str>{self.error}
 /// 📏️ Quotes the durable one-use claim against the same original source.
 pub fn claim_demand(&self,s:RetainedCloneRef<'_,DrawingSnapshot>)->Result<RetirementDemand,ValueError>{if self.closing||self.graph_claimed||self.claim_route.is_some()||self.claim_reply.is_some()||self.phase!=6||self.error.is_some()||s.binding_demand(&self.binding)?.is_some(){return Err(Self::fault())}let copy=size_of::<Option<OriginalEffectInvocationIdentity>>().checked_mul(2).and_then(|v|v.checked_add(size_of::<Option<Result<RetainedCloneProgress,ValueError>>>().checked_mul(2)?)).and_then(|v|v.checked_add(size_of::<bool>())).ok_or_else(Self::fault)?;Ok(RetirementDemand{copy_bytes:copy,depth:1,..Default::default()})}
 /// ⛽️ Quotes the original route, source check, claim and durable receipt.
 pub fn claim_work_demand(&self,s:RetainedCloneRef<'_,DrawingSnapshot>)->Result<u64,ValueError>{self.claim_demand(s)?;RetainedCloneRef::<DrawingSnapshot>::check_binding_work(&self.binding).checked_add(3).ok_or_else(Self::fault)}
 fn record_claim(&mut self,s:RetainedCloneRef<'_,DrawingSnapshot>,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,ValueError>{let invocation=effect.invocation().ok_or_else(Self::fault)?;if invocation.mode()!=OriginalEffectCallbackMode::Receive||invocation.source_turn().is_none()||invocation.source_turn()!=effect.work_source_turn(){return Err(Self::fault())}let identity=invocation.identity();let demand=self.claim_demand(s)?;let work=self.claim_work_demand(s)?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(false)}if !effect.performed(1)?{return Err(Self::fault())}self.claim_route=Some(identity);let result=(||{if s.check_binding_paid(&self.binding,effect).result?!=Some(true){return Err(Self::fault())}if !effect.performed(1)?{return Err(Self::fault())}self.graph_claimed=true;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})})();*self.claim_reply=Some(result);if !effect.performed(1)?{return Err(Self::fault())}Ok(true)}
 fn forward_claim<'r>(&mut self,s:RetainedCloneRef<'_,DrawingSnapshot>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneProgress,OriginalRetirementFailure>,mode:OriginalEffectCallbackMode)->Result<OriginalEffectReplyComplete<'r,RetainedCloneProgress,OriginalRetirementFailure>,ValueError>{let invocation=effect.invocation().ok_or_else(Self::fault)?;if invocation.mode()!=mode||invocation.source_turn().is_none()||invocation.source_turn()!=effect.work_source_turn()||self.claim_route!=Some(invocation.identity())||self.claim_reply.is_none()||s.binding_demand(&self.binding)?.is_some(){return Err(Self::fault())}let mut scope=reply.scope(&mut self.claim_route,invocation.identity())?;let done=forward_original_value_reply(&mut *self.claim_reply,scope.borrow()?)?;drop(done);Ok(scope.forwarded())}
 /// 🪪️ Records the one-use claim in the original durable reply.
 pub fn claim_into<'r>(&mut self,s:RetainedCloneRef<'_,DrawingSnapshot>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneProgress,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneProgress,OriginalRetirementFailure>,ValueError>{if !self.record_claim(s,effect)?{return Ok(reply.complete(Ok(Default::default())))}self.forward_claim(s,effect,reply,OriginalEffectCallbackMode::Receive)}
 /// 🔁️ Returns the recorded claim without claiming the index twice.
 pub fn recover_claim_into<'r>(&mut self,s:RetainedCloneRef<'_,DrawingSnapshot>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneProgress,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneProgress,OriginalRetirementFailure>,ValueError>{self.forward_claim(s,effect,reply,OriginalEffectCallbackMode::Recover)}
 /// 📏️ Quotes the one-time view of a settled original claim.
 pub fn lend_demand(&self,s:RetainedCloneRef<'_,DrawingSnapshot>)->Result<RetirementDemand,ValueError>{if self.closing||!self.graph_claimed||self.claim_lent||self.claim_route.is_some()||self.claim_reply.is_some()||self.phase!=6||self.error.is_some()||s.binding_demand(&self.binding)?.is_some(){return Err(Self::fault())}let copy=size_of::<index::Slots<'_>>().checked_mul(2).and_then(|v|v.checked_add(size_of::<Option<index::Slots<'_>>>()*2)).and_then(|v|v.checked_add(size_of::<bool>())).ok_or_else(Self::fault)?;Ok(RetirementDemand{copy_bytes:copy,depth:1,..Default::default()})}
 /// ⛽️ Quotes original source authentication and one view handoff.
 pub fn lend_work_demand(&self,s:RetainedCloneRef<'_,DrawingSnapshot>)->Result<u64,ValueError>{self.lend_demand(s)?;RetainedCloneRef::<DrawingSnapshot>::check_binding_work(&self.binding).checked_add(1).ok_or_else(Self::fault)}
 /// 📏️ Quotes the concrete future layout without lending a runnable index view.
 pub fn graph_construction_demand(&self,s:super::graph_sources::GraphSourceRefs<'_>,owner:&mut super::graph_sources::GraphSourceBindings)->Result<RetirementDemand,ValueError>{if !owner.ready(){return Err(Self::fault())}owner.demand(s)?;let mut demand=self.lend_demand(s.snapshot)?;let preview=super::graph_sources::scoped_graph(owner,self.index.slots(),s);let bytes=super::graph_sources::future_exchange_copy(&preview)?;drop(preview);demand.copy_bytes=demand.copy_bytes.checked_add(bytes).ok_or_else(Self::fault)?;Ok(demand)}
 /// 👁️ Lends indexed slots once after the durable claim has settled.
 pub fn lend<'a>(&'a mut self,s:RetainedCloneRef<'_,DrawingSnapshot>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(index::Slots<'a>,RetainedCloneProgress)>,ValueError>{let demand=self.lend_demand(s)?;let work=self.lend_work_demand(s)?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(None)}if s.check_binding_paid(&self.binding,effect).result?!=Some(true){return Err(Self::fault())}if !effect.performed(1)?{return Err(Self::fault())}self.claim_lent=true;Ok(Some((self.index.slots(),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})))}
 /// 🛑️ Starts close only after all borrowed graph continuations and claim replies have ended.
 pub fn begin_close(&mut self)->Result<(),ValueError>{if self.claim_route.is_some()||self.claim_reply.is_some(){return Err(Self::fault())}self.closing=true;Ok(())}
 /// 📏️ Quotes continuation-free index, ancestry or original alias retirement.
 pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.closing{return Err(Self::fault())}if !self.index.terminal_is_empty(){return Self::nested(self.index.close_demand())}if !self.walk.terminal_is_empty(){return Self::nested(self.walk.close_demand()?)}Self::nested(RetainedCloneBinding::close_demand(&self.binding,body.saturating_sub(Self::OVERHEAD))?)}
 /// ⛽️ Quotes the selected close action.
 pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.closing{return Err(Self::fault())}if !self.index.terminal_is_empty()||!self.walk.terminal_is_empty(){return Ok(1)}RetainedCloneBinding::close_work_demand(&self.binding,body.saturating_sub(Self::OVERHEAD))}
 /// 👶️ Indicates a selected original retirement birth.
 pub fn requires_original_birth(&self)->bool{self.index.terminal_is_empty()&&self.walk.terminal_is_empty()&&RetainedCloneBinding::requires_original_birth(&self.binding)}
 /// 🪪️ Indicates a selected original retirement loan.
 pub fn requires_original_control(&self)->bool{self.index.terminal_is_empty()&&self.walk.terminal_is_empty()&&RetainedCloneBinding::requires_original_control(&self.binding)}
 /// 👶️ Advances the selected original retirement birth.
 pub fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{RetainedCloneBinding::close_original_birth_step(&mut self.binding,original,grant)}
 /// ↩️ Closes the index before returning or recovering the original snapshot alias.
 pub fn close_reply<'r>(&mut self,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>,recover:bool)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  let base=effect.performed_work();let mut work=0;let result=(||->Result<RetainedCloneStep,RetirementPollExit>{if !self.closing{return Err(Self::fault().into())}let grant=effect.grant();if !recover{let demand=self.close_demand(body)?;let selected=self.close_work_demand(body)?;if !retained_clone_grant_admits(grant,demand)||effect.remaining_work_units()?<selected{return Ok(RetainedCloneStep::Progress(Default::default()))}
   if !self.index.terminal_is_empty(){if !effect.performed(1)?{return Err(Self::fault().into())}let p=self.index.close_step(Self::child(grant)).map_err(Self::failure)?;return Ok(RetainedCloneStep::Progress(Self::receipt(p)))}
   if !self.walk.terminal_is_empty(){let p=self.walk.close_step(&mut effect.nested(Self::child(grant))).map_err(Self::failure)?;return Ok(RetainedCloneStep::Progress(Self::receipt(p)))}self.source=None;
  }
  let loaned=if recover{self.flight.loaned().unwrap_or(false)}else{self.requires_original_control()};if loaned&&original.is_none(){return Err(Self::fault().into())}let loan=if loaned{original.as_deref_mut()}else{None};let inner=body.saturating_sub(Self::OVERHEAD);let child=Self::child(grant);let step=retained_routed!(self.flight,effect,recover,1,inner,0,loan,work,|r|if loaned{RetainedCloneBinding::close_original_into(&mut self.binding,original.as_deref_mut().ok_or_else(Self::fault)?,inner,&mut effect.nested(child),r)}else{RetainedCloneBinding::close_into(&mut self.binding,inner,&mut effect.nested(child),r)},if loaned{RetainedCloneBinding::recover_close_original_into(&mut self.binding,original.as_deref_mut().ok_or_else(Self::fault)?,inner,&mut effect.nested(child),r)}else{RetainedCloneBinding::recover_close_into(&mut self.binding,inner,&mut effect.nested(child),r)})?;Ok(if self.terminal_is_empty(){RetainedCloneStep::Complete(Self::receipt(step.progress()))}else{RetainedCloneStep::Progress(Self::receipt(step.progress()))})
  })();let work=work.max(effect.performed_work().saturating_sub(base));retained_conclude(effect,base,result,work,|step|step.progress(),reply)
 }
 /// 🕳️ No bound source, index, walk or effect remains.
 pub fn terminal_is_empty(&self)->bool{self.binding.is_none()&&self.source.is_none()&&self.index.terminal_is_empty()&&self.walk.terminal_is_empty()&&self.flight.idle()&&self.claim_route.is_none()&&self.claim_reply.is_none()}
}
impl Drop for AuthenticatedGraphIndex{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"Drawing graph index retains original custody")}}


#[cfg(test)]
mod tests {
 use super::*;
 use semio_framework_value_clone_source_testing::{FixtureSource,drive::drive_reply};
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:256}}
 fn document()->DrawingSnapshot{let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧪️.json")).unwrap();serde_json::from_value(fixture["base"].clone()).unwrap()}
 #[test]
 fn index_is_source_bound_and_cancels_each_frontier(){
  for frontier in [0,1,2,3,5,20,100,100000]{
   let mut source=FixtureSource::from_owner(document());let mut foreign=FixtureSource::from_owner(document());let mut index=AuthenticatedGraphIndex::default();let mut capacity=0usize;let mut released=0usize;
   for _ in 0..frontier{
    let denied=drive_reply(Default::default(),256,|r|r.as_ref().map_or_else(ValueError::retained_progress,|p:&RetainedCloneProgress|*p),|effect,reply,recover|{assert!(!recover);Ok(reply.complete(index.advance(source.borrow(),effect).result))}).result.unwrap();assert_eq!(denied,Default::default());
    let progress=drive_reply(grant(),256,|r|r.as_ref().map_or_else(ValueError::retained_progress,|p:&RetainedCloneProgress|*p),|effect,reply,recover|{assert!(!recover);Ok(reply.complete(index.advance(source.borrow(),effect).result))}).result.unwrap();capacity+=progress.retained_capacity_bytes;
    if index.done(){let law:serde_json::Value=serde_json::from_str(include_str!("../⏱️graph-program/🧪️tests/🔣️.json")).unwrap();assert!(index.error().is_none());assert!(index.claim_demand(source.borrow()).is_ok());assert!(index.claim_demand(foreign.borrow()).is_err());assert_eq!(index.claim_work_demand(source.borrow()).unwrap(),law["claimWork"].as_u64().unwrap());
     let denied=drive_reply(grant(),law["deniedClaimWork"].as_u64().unwrap(),|r|r.as_ref().map_or_else(OriginalRetirementFailure::retained_progress,|p:&RetainedCloneProgress|*p),|effect,reply,recover|if recover{index.recover_claim_into(source.borrow(),effect,reply)}else{index.claim_into(source.borrow(),effect,reply)}).result.unwrap();assert_eq!(denied,Default::default());
     let claimed=drive_reply(grant(),law["claimWork"].as_u64().unwrap(),|r|r.as_ref().map_or_else(OriginalRetirementFailure::retained_progress,|p:&RetainedCloneProgress|*p),|effect,reply,recover|{if recover{index.recover_claim_into(source.borrow(),effect,reply)}else{assert!(index.record_claim(source.borrow(),effect)?);assert!(index.begin_close().is_err());Ok(reply.pending())}}).result.unwrap();assert_eq!(claimed.copied_items,law["expected"]["claimCount"].as_u64().unwrap() as usize);assert!(index.claim_demand(source.borrow()).is_err());assert!(index.lend_demand(source.borrow()).is_ok());assert_eq!(index.lend_work_demand(source.borrow()).unwrap(),6);
     drive_reply(grant(),5,|r|r.as_ref().map_or_else(ValueError::retained_progress,|p:&RetainedCloneProgress|*p),|effect,reply,recover|{assert!(!recover);assert!(index.lend(source.borrow(),effect)?.is_none());Ok(reply.complete(Ok(Default::default())))}).result.unwrap();let progress=drive_reply(grant(),6,|r|r.as_ref().map_or_else(ValueError::retained_progress,|p:&RetainedCloneProgress|*p),|effect,reply,recover|{assert!(!recover);let view=index.lend(source.borrow(),effect)?;let progress=view.map_or(Default::default(),|(_,p)|p);Ok(reply.complete(Ok(progress)))}).result.unwrap();assert!(progress.copied_items>0);assert!(index.lend_demand(source.borrow()).is_err());break}
   }
   if frontier>0{assert!(index.demand(foreign.borrow()).is_err());}
   index.begin_close().unwrap();let mut turns=0;while !index.terminal_is_empty(){let step=drive_reply(grant(),256,|r|r.as_ref().map_or_else(OriginalRetirementFailure::retained_progress,|p:&RetainedCloneStep|p.progress()),|effect,reply,recover|index.close_reply(None,16<<20,effect,reply,recover)).result.unwrap();capacity+=step.progress().retained_capacity_bytes;released+=step.progress().released_bytes;turns+=1;assert!(turns<100000)}assert_eq!(capacity,released);
   while !source.terminal_is_empty(){source.close_once().unwrap()}while !foreign.terminal_is_empty(){foreign.close_once().unwrap()}
  }
 }
}
