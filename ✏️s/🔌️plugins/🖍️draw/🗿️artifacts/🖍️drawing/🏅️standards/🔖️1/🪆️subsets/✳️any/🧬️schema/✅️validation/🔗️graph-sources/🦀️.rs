//! 🔗️ Paid graph source aliases stay bound to the exact original projections.
use super::{DrawingSnapshot,Text};
use std::mem::size_of;
use protocol::{RetainedFlight,retained_conclude,retained_routed};
use semio_framework_value::{RetainedAllocationEffect,RetainedWorkOutcome,RetirementDemand,ValueError,OriginalRetirementFailure,OriginalRetirementCloseLoan,OriginalRetirementPoll,RetainedWorkPoll,RetirementPollExit,retained_clone::{OriginalEffectReply,OriginalEffectReplyComplete,RetainedCloneBinding,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneRef,RetainedCloneStep,retained_clone_grant_admits}};
type Operands=semio_framework_value_persistent::list::PagedList<Text,{usize::MAX}>;

/// 🔎️ Borrows the two original owners and the two exact authored projections.
#[derive(Clone,Copy)]
pub(super) struct GraphSourceRefs<'a>{pub snapshot:RetainedCloneRef<'a,DrawingSnapshot>,pub target:RetainedCloneRef<'a,String>,pub operands:RetainedCloneRef<'a,Operands>}
/// 🪪️ A paid source witness keeps both issuers and their projections borrowed across turns.
pub(super) struct VerifiedGraphSources<'a>{owner:&'a mut GraphSourceBindings,sources:GraphSourceRefs<'a>}
/// 🧭️ Constructs the same borrowed graph continuation used by the layout quote.
pub(super) fn scoped_graph<'a>(owner:&'a mut GraphSourceBindings,slots:super::index::Slots<'a>,sources:GraphSourceRefs<'a>)->impl std::future::Future<Output=Result<(),&'static str>>+'a{async move{let _owner=owner;super::program::graph_for_source(slots,sources.target.get(),sources.operands.get()).await}}
/// 📏️ Quotes the concrete continuation and its resident option exchanges.
pub(super) fn future_exchange_copy<F>(_:&F)->Result<usize,ValueError>{size_of::<F>().checked_mul(2).and_then(|n|n.checked_add(size_of::<Option<(F,RetainedCloneProgress)>>().checked_mul(2)?)).ok_or_else(GraphSourceBindings::invalid)}
/// 🪢️ Holds original aliases until the graph continuation is closed.
#[derive(Default)]
pub(super) struct GraphSourceBindings{snapshot_binding:Option<RetainedCloneBinding>,target_binding:Option<RetainedCloneBinding>,operands_binding:Option<RetainedCloneBinding>,flight:RetainedFlight,closing:bool}
impl GraphSourceBindings{
 fn invalid()->ValueError{ValueError::invariant("Drawing graph source custody changed")}
 /// 📏️ Quotes the next exact alias after checking every existing projection.
 pub fn demand(&self,s:GraphSourceRefs<'_>)->Result<RetirementDemand,ValueError>{
  if self.closing||s.target.source_identity()!=s.operands.source_identity(){return Err(Self::invalid())}let a=s.snapshot.binding_demand(&self.snapshot_binding)?;let b=s.target.binding_demand(&self.target_binding)?;let c=s.operands.binding_demand(&self.operands_binding)?;Ok(a.or(b).or(c).unwrap_or(RetirementDemand{depth:1,..Default::default()}))
 }
 /// ⛽️ Quotes paid checks of all three projections and the next alias duplication.
 pub fn work_demand(&self,s:GraphSourceRefs<'_>)->Result<u64,ValueError>{
  self.demand(s)?;let checks=[self.snapshot_binding.is_some(),self.target_binding.is_some(),self.operands_binding.is_some()].into_iter().map(|present|if present{5}else{1}).sum::<u64>();
  let work=if self.snapshot_binding.is_none(){s.snapshot.binding_work_demand(&self.snapshot_binding)?}else if self.target_binding.is_none(){s.target.binding_work_demand(&self.target_binding)?}else if self.operands_binding.is_none(){s.operands.binding_work_demand(&self.operands_binding)?}else{0};checks.checked_add(work).ok_or_else(Self::invalid)
 }
 /// 🪡️ Checks source identities and acquires at most one original alias under the grant.
 pub fn advance(&mut self,s:GraphSourceRefs<'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress>{
  let before=effect.performed_work();let result=(||{let demand=self.demand(s)?;let work=self.work_demand(s)?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(Default::default())}
   for checked in [s.snapshot.check_binding_paid(&self.snapshot_binding,effect).result?,s.target.check_binding_paid(&self.target_binding,effect).result?,s.operands.check_binding_paid(&self.operands_binding,effect).result?]{if checked.is_none(){return Err(Self::invalid())}}
   let turn=if self.snapshot_binding.is_none(){s.snapshot.bind(&mut self.snapshot_binding,effect)}else if self.target_binding.is_none(){s.target.bind(&mut self.target_binding,effect)}else if self.operands_binding.is_none(){s.operands.bind(&mut self.operands_binding,effect)}else{return Ok(Default::default())};Ok(turn.result?.unwrap_or_default())
  })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
 /// ✅️ All source owners and exact projections are held.
 pub fn ready(&self)->bool{!self.closing&&self.snapshot_binding.is_some()&&self.target_binding.is_some()&&self.operands_binding.is_some()}
 /// 📏️ Quotes a scoped witness of the exact bound sources.
 pub fn authenticate_demand(&self,s:GraphSourceRefs<'_>)->Result<RetirementDemand,ValueError>{if !self.ready(){return Err(Self::invalid())}let mut demand=self.demand(s)?;let copy=std::mem::size_of::<VerifiedGraphSources<'_>>().checked_mul(2).and_then(|v|v.checked_add(std::mem::size_of::<Option<VerifiedGraphSources<'_>>>()*2)).ok_or_else(Self::invalid)?;demand.copy_bytes=demand.copy_bytes.max(copy);demand.depth=demand.depth.max(1);Ok(demand)}
 /// ⛽️ Quotes three original binding checks and one witness transition.
 pub fn authenticate_work_demand(&self,s:GraphSourceRefs<'_>)->Result<u64,ValueError>{self.authenticate_demand(s)?;self.work_demand(s)?.checked_add(1).ok_or_else(Self::invalid)}
 /// 🪪️ Authenticates both source owners once and lends a witness that forbids concurrent closure.
 pub fn authenticate<'a>(&'a mut self,s:GraphSourceRefs<'a>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(VerifiedGraphSources<'a>,RetainedCloneProgress)>,ValueError>{let demand=self.authenticate_demand(s)?;let work=self.authenticate_work_demand(s)?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(None)}self.advance(s,effect).result?;if !effect.performed(1)?{return Err(Self::invalid())}Ok(Some((VerifiedGraphSources{owner:self,sources:s},RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})))}
 /// 🛑️ Starts closure after the caller has retired its graph continuation.
 pub fn begin_close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{if self.closing{return Ok(Default::default())}let demand=RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?==0{return Ok(Default::default())}if !effect.performed(1)?{return Err(Self::invalid())}self.closing=true;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})}
 /// 📏️ Quotes the next original-source alias return in reverse order.
 pub fn close_demand(&self,s:GraphSourceRefs<'_>,body:usize)->Result<RetirementDemand,ValueError>{if !self.closing{return Err(Self::invalid())}if self.operands_binding.is_some(){RetainedCloneBinding::bound_close_demand(&self.operands_binding,s.operands,body)}else if self.target_binding.is_some(){RetainedCloneBinding::bound_close_demand(&self.target_binding,s.target,body)}else{RetainedCloneBinding::bound_close_demand(&self.snapshot_binding,s.snapshot,body)}}
 /// ⛽️ Quotes the selected original-source alias return.
 pub fn close_work_demand(&self,s:GraphSourceRefs<'_>,body:usize)->Result<u64,ValueError>{if !self.closing{return Err(Self::invalid())}if self.operands_binding.is_some(){RetainedCloneBinding::bound_close_work_demand(&self.operands_binding,s.operands,body)}else if self.target_binding.is_some(){RetainedCloneBinding::bound_close_work_demand(&self.target_binding,s.target,body)}else{RetainedCloneBinding::bound_close_work_demand(&self.snapshot_binding,s.snapshot,body)}}
 /// ↩️ Returns the selected alias to its still-live original source.
 pub fn close_into<'r>(&mut self,s:GraphSourceRefs<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{if !self.closing{return Err(Self::invalid())}if self.operands_binding.is_some(){RetainedCloneBinding::close_bound_into(&mut self.operands_binding,s.operands,body,effect,reply)}else if self.target_binding.is_some(){RetainedCloneBinding::close_bound_into(&mut self.target_binding,s.target,body,effect,reply)}else{RetainedCloneBinding::close_bound_into(&mut self.snapshot_binding,s.snapshot,body,effect,reply)}}
 /// 🧭️ Selects the same alias throughout an interrupted close.
 fn route(&self)->u8{self.flight.route().unwrap_or(if self.operands_binding.is_some(){1}else if self.target_binding.is_some(){2}else if self.snapshot_binding.is_some(){3}else{0})}
 fn selected(&self)->Option<&Option<RetainedCloneBinding>>{match self.route(){1=>Some(&self.operands_binding),2=>Some(&self.target_binding),3=>Some(&self.snapshot_binding),_=>None}}
 fn selected_mut(&mut self)->Option<&mut Option<RetainedCloneBinding>>{match self.route(){1=>Some(&mut self.operands_binding),2=>Some(&mut self.target_binding),3=>Some(&mut self.snapshot_binding),_=>None}}
 /// 📏️ Quotes the selected alias even after its original producer has been released.
 pub fn close_owned_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.closing{return Err(Self::invalid())}self.selected().map_or(Ok(Default::default()),|binding|RetainedCloneBinding::close_demand(binding,body))}
 /// ⛽️ Quotes the selected alias retirement work.
 pub fn close_owned_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.closing{return Err(Self::invalid())}self.selected().map_or(Ok(0),|binding|RetainedCloneBinding::close_work_demand(binding,body))}
 /// 👶️ Indicates a selected original retirement birth.
 pub fn requires_original_birth(&self)->bool{self.selected().is_some_and(RetainedCloneBinding::requires_original_birth)}
 /// 🪪️ Indicates a selected original retirement loan.
 pub fn requires_original_control(&self)->bool{self.selected().is_some_and(RetainedCloneBinding::requires_original_control)}
 /// 👶️ Advances the selected original retirement birth without changing alias order.
 pub fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{match self.selected_mut(){Some(binding)=>RetainedCloneBinding::close_original_birth_step(binding,original,grant),None=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(Self::invalid().into()),work:0})}}
 /// ↩️ Closes or recovers the selected alias under its original retirement authority.
 pub fn close_owned_reply<'r>(&mut self,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>,recover:bool)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  let base=effect.performed_work();let mut work=0;let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
   if !self.closing{return Err(Self::invalid().into())}if !recover{let demand=self.close_owned_demand(body)?;let selected=self.close_owned_work_demand(body)?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<selected{return Ok(RetainedCloneStep::Progress(Default::default()))}}
   let route=self.route();if route==0{return Ok(RetainedCloneStep::Complete(Default::default()))}let loaned=if recover{self.flight.loaned().unwrap_or(false)}else{self.requires_original_control()};if loaned&&original.is_none(){return Err(Self::invalid().into())}
   macro_rules! close_binding{($field:ident,$route:expr)=>{{let loan=if loaned{original.as_deref_mut()}else{None};retained_routed!(self.flight,effect,recover,$route,body,0,loan,work,|r|if loaned{RetainedCloneBinding::close_original_into(&mut self.$field,original.as_deref_mut().ok_or_else(Self::invalid)?,body,effect,r)}else{RetainedCloneBinding::close_into(&mut self.$field,body,effect,r)},if loaned{RetainedCloneBinding::recover_close_original_into(&mut self.$field,original.as_deref_mut().ok_or_else(Self::invalid)?,body,effect,r)}else{RetainedCloneBinding::recover_close_into(&mut self.$field,body,effect,r)})}}}
   Ok(match route{1=>close_binding!(operands_binding,1)?,2=>close_binding!(target_binding,2)?,3=>close_binding!(snapshot_binding,3)?,_=>return Err(Self::invalid().into())})
  })();let work=work.max(effect.performed_work().saturating_sub(base));retained_conclude(effect,base,result,work,|step|step.progress(),reply)
 }
 /// 🕳️ No original graph source alias remains.
 pub fn terminal_is_empty(&self)->bool{self.flight.idle()&&self.snapshot_binding.is_none()&&self.target_binding.is_none()&&self.operands_binding.is_none()}
}
impl<'a> VerifiedGraphSources<'a>{
 /// 📏️ Quotes the one-use claim and exact concrete future exchange.
 pub fn graph_demand(&mut self,index:&super::graph_index::AuthenticatedGraphIndex)->Result<RetirementDemand,ValueError>{index.graph_construction_demand(self.sources,&mut *self.owner)}
 /// 🧮️ Quotes the two physical claim and construction items.
 pub fn graph_items_demand(&self)->usize{2}
 /// ⛽️ Quotes the index source check, claim and future construction.
 pub fn graph_work_demand(&mut self,index:&super::graph_index::AuthenticatedGraphIndex)->Result<u64,ValueError>{self.graph_demand(index)?;index.lend_work_demand(self.sources.snapshot)?.checked_add(1).ok_or_else(GraphSourceBindings::invalid)}
 /// 🧭️ Constructs a paid borrowed future after the exact one-use index claim.
 pub fn graph(mut self,index:&'a mut super::graph_index::AuthenticatedGraphIndex,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(impl std::future::Future<Output=Result<(),&'static str>>+'a,RetainedCloneProgress)>,ValueError>{let demand=self.graph_demand(index)?;let work=self.graph_work_demand(index)?;if effect.grant().maximum_items<self.graph_items_demand()||!retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(None)}let claim=index.lend_demand(self.sources.snapshot)?;let future_copy=demand.copy_bytes.checked_sub(claim.copy_bytes).ok_or_else(GraphSourceBindings::invalid)?;let(slots,progress)=index.lend(self.sources.snapshot,effect)?.ok_or_else(GraphSourceBindings::invalid)?;if !effect.performed(1)?{return Err(GraphSourceBindings::invalid())}let future=scoped_graph(self.owner,slots,self.sources);let creation=RetainedCloneProgress{copied_items:1,copied_bytes:future_copy,..Default::default()};Ok(Some((future,progress.checked_add(creation)?)))}

}
impl Drop for GraphSourceBindings{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"Drawing graph sources retain original aliases")}}


#[cfg(test)]
mod tests {
 use super::*;
 use semio_framework_value::retained_clone::RetainedCloneGrant;
 use semio_framework_value_clone_source_testing::{FixtureSource,drive::drive_reply};
 #[derive(semio_framework_value::RetireOwned)]
 struct Authored {target:String,operands:Operands}
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:100000,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:256}}
 #[test]
 fn source_aliases_refuse_foreign_issuers_and_close_each_frontier(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧪️.json")).unwrap();
  for frontier in 0..=3{
   let document:DrawingSnapshot=serde_json::from_value(fixture["base"].clone()).unwrap();
   let foreign:DrawingSnapshot=serde_json::from_value(fixture["base"].clone()).unwrap();
   let mut source=FixtureSource::from_owner(document);let mut other=FixtureSource::from_owner(foreign);
   let mut authored=FixtureSource::from_owner(Authored{target:"target".into(),operands:["operand".into()].into_iter().collect()});
   let mut foreign_authored=FixtureSource::from_owner(Authored{target:"target".into(),operands:["operand".into()].into_iter().collect()});
   let mut bindings=GraphSourceBindings::default();
   let mixed=GraphSourceRefs{snapshot:source.borrow(),target:authored.borrow().project(1,|p|&p.target),operands:foreign_authored.borrow().project(2,|p|&p.operands)};assert!(bindings.demand(mixed).is_err());
   for _ in 0..frontier{
    let refs=GraphSourceRefs{snapshot:source.borrow(),target:authored.borrow().project(1,|p|&p.target),operands:authored.borrow().project(2,|p|&p.operands)};
    let denied=drive_reply(Default::default(),256,|r|r.as_ref().map_or_else(ValueError::retained_progress,|p:&RetainedCloneProgress|*p),|effect,reply,recover|{assert!(!recover);Ok(reply.complete(bindings.advance(refs,effect).result))}).result.unwrap();assert_eq!(denied,Default::default());
    drive_reply(grant(),256,|r|r.as_ref().map_or_else(ValueError::retained_progress,|p:&RetainedCloneProgress|*p),|effect,reply,recover|{assert!(!recover);Ok(reply.complete(bindings.advance(refs,effect).result))}).result.unwrap();
   }
   if frontier>0{let refs=GraphSourceRefs{snapshot:other.borrow(),target:authored.borrow().project(1,|p|&p.target),operands:authored.borrow().project(2,|p|&p.operands)};assert!(bindings.demand(refs).is_err());}
   drive_reply(grant(),256,|r|r.as_ref().map_or_else(ValueError::retained_progress,|p:&RetainedCloneProgress|*p),|effect,reply,recover|{assert!(!recover);Ok(reply.complete(bindings.begin_close(effect)))}).result.unwrap();
   while !bindings.terminal_is_empty(){let refs=GraphSourceRefs{snapshot:source.borrow(),target:authored.borrow().project(1,|p|&p.target),operands:authored.borrow().project(2,|p|&p.operands)};drive_reply(grant(),256,|r|r.as_ref().map_or_else(OriginalRetirementFailure::retained_progress,|p:&RetainedCloneStep|p.progress()),|effect,reply,recover|{assert!(!recover);bindings.close_into(refs,1<<20,effect,reply)}).result.unwrap();}
   while !source.terminal_is_empty(){source.close_once().unwrap()}while !other.terminal_is_empty(){other.close_once().unwrap()}while !authored.terminal_is_empty(){authored.close_once().unwrap()}while !foreign_authored.terminal_is_empty(){foreign_authored.close_once().unwrap()}
  }
 }
 #[test]
 fn authenticated_graph_is_one_use_and_cancellable(){
  use super::super::graph_index::AuthenticatedGraphIndex;
  let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧪️.json")).unwrap();
  for cancel in [false,true]{
   let document:DrawingSnapshot=serde_json::from_value(fixture["base"].clone()).unwrap();let mut source=FixtureSource::from_owner(document);
   let mut authored=FixtureSource::from_owner(Authored{target:"boolean".into(),operands:["shape".into()].into_iter().collect()});
   let mut bindings=GraphSourceBindings::default();for _ in 0..3{let refs=GraphSourceRefs{snapshot:source.borrow(),target:authored.borrow().project(1,|p|&p.target),operands:authored.borrow().project(2,|p|&p.operands)};drive_reply(grant(),256,|r|r.as_ref().map_or_else(ValueError::retained_progress,|p:&RetainedCloneProgress|*p),|effect,reply,recover|{assert!(!recover);Ok(reply.complete(bindings.advance(refs,effect).result))}).result.unwrap();}assert!(bindings.ready());
   let mut index=AuthenticatedGraphIndex::default();for _ in 0..100000{drive_reply(grant(),256,|r|r.as_ref().map_or_else(ValueError::retained_progress,|p:&RetainedCloneProgress|*p),|effect,reply,recover|{assert!(!recover);Ok(reply.complete(index.advance(source.borrow(),effect).result))}).result.unwrap();if index.done(){break}}assert!(index.done()&&index.error().is_none());
   drive_reply(grant(),8,|r|r.as_ref().map_or_else(OriginalRetirementFailure::retained_progress,|p:&RetainedCloneProgress|*p),|effect,reply,recover|if recover{index.recover_claim_into(source.borrow(),effect,reply)}else{index.claim_into(source.borrow(),effect,reply)}).result.unwrap();
   let refs=GraphSourceRefs{snapshot:source.borrow(),target:authored.borrow().project(1,|p|&p.target),operands:authored.borrow().project(2,|p|&p.operands)};
   assert_eq!(bindings.authenticate_work_demand(refs).unwrap(),16);
   drive_reply(grant(),15,|r|r.as_ref().map_or_else(ValueError::retained_progress,|p:&RetainedCloneProgress|*p),|effect,reply,recover|{assert!(!recover);assert!(bindings.authenticate(refs,effect)?.is_none());Ok(reply.complete(Ok(Default::default())))}).result.unwrap();
   drive_reply(grant(),16,|r|r.as_ref().map_or_else(ValueError::retained_progress,|p:&RetainedCloneProgress|*p),|effect,reply,recover|{assert!(!recover);let(witness,progress)=bindings.authenticate(refs,effect)?.expect("exact Work admits source witness");drop(witness);Ok(reply.complete(Ok(progress)))}).result.unwrap();
   let law:serde_json::Value=serde_json::from_str(include_str!("../⏱️graph-program/🧪️tests/🔣️.json")).unwrap();
   drive_reply(grant(),16+law["deniedConstructionWork"].as_u64().unwrap(),|r|r.as_ref().map_or_else(ValueError::retained_progress,|p:&RetainedCloneProgress|*p),|effect,reply,recover|{assert!(!recover);let(mut witness,progress)=bindings.authenticate(refs,effect)?.ok_or_else(||ValueError::invariant("source witness refused"))?;assert_eq!(witness.graph_work_demand(&index)?,law["constructionWork"].as_u64().unwrap());assert!(witness.graph(&mut index,effect)?.is_none());Ok(reply.complete(Ok(progress)))}).result.unwrap();assert!(index.lend_demand(source.borrow()).is_ok());
   let one_item=RetainedCloneGrant{maximum_items:1,..grant()};drive_reply(one_item,100,|r|r.as_ref().map_or_else(ValueError::retained_progress,|p:&RetainedCloneProgress|*p),|effect,reply,recover|{assert!(!recover);let(witness,progress)=bindings.authenticate(refs,effect)?.ok_or_else(||ValueError::invariant("source witness refused"))?;assert_eq!(witness.graph_items_demand(),2);assert!(witness.graph(&mut index,effect)?.is_none());Ok(reply.complete(Ok(progress)))}).result.unwrap();assert!(index.lend_demand(source.borrow()).is_ok());
   drive_reply(grant(),100000,|r|r.as_ref().map_or_else(ValueError::retained_progress,|p:&RetainedCloneProgress|*p),|effect,reply,recover|{
    assert!(!recover);assert_eq!(bindings.authenticate_work_demand(refs)?,16);
    let(mut witness,witness_progress)=bindings.authenticate(refs,effect)?.ok_or_else(||ValueError::invariant("source witness refused"))?;
    assert_eq!(witness.graph_work_demand(&index)?,7);let(future,claim_progress)=witness.graph(&mut index,effect)?.ok_or_else(||ValueError::invariant("graph claim refused"))?;
    let mut pending=Some(future);let(mut program,birth)=unsafe{super::super::graph_program::PaidGraphProgram::admit(&mut pending,effect)}.result?.ok_or_else(||ValueError::invariant("program admission refused"))?;assert!(pending.is_none());
    let mut progress=witness_progress.checked_add(claim_progress)?.checked_add(birth)?;
    for _ in 0..10000{let mut answer=None;let nested=OriginalEffectReply::borrow(&mut answer)?;drop(program.poll_into(effect,nested)?);let step=answer.take().ok_or_else(||ValueError::invariant("graph poll reply missing"))?.map_err(|error|ValueError::invariant("graph poll refused").with_retained_progress(error.retained_progress()))?;progress=progress.checked_add(step)?;if program.result().is_some()||cancel{break}}
    if cancel{assert!(program.needs_poll())}else{assert_eq!(program.result(),Some(&Ok(())))}
    let close_start=program.begin_close(effect).result?;progress=progress.checked_add(close_start)?;
    let mut answer=None;let nested=OriginalEffectReply::borrow(&mut answer)?;drop(program.close_into(effect,nested)?);let close=answer.take().ok_or_else(||ValueError::invariant("graph close reply missing"))?.map_err(|error|ValueError::invariant("graph close refused").with_retained_progress(error.retained_progress()))?;progress=progress.checked_add(close.progress())?;assert!(program.terminal_is_empty());assert_eq!(birth.retained_capacity_bytes,close.progress().released_bytes);
    Ok(reply.complete(Ok(progress)))
   }).result.unwrap();assert!(index.lend_demand(source.borrow()).is_err());
   index.begin_close().unwrap();while !index.terminal_is_empty(){drive_reply(grant(),256,|r|r.as_ref().map_or_else(OriginalRetirementFailure::retained_progress,|p:&RetainedCloneStep|p.progress()),|effect,reply,recover|index.close_reply(None,16<<20,effect,reply,recover)).result.unwrap();}
   drive_reply(grant(),256,|r|r.as_ref().map_or_else(ValueError::retained_progress,|p:&RetainedCloneProgress|*p),|effect,reply,recover|{assert!(!recover);Ok(reply.complete(bindings.begin_close(effect)))}).result.unwrap();while !bindings.terminal_is_empty(){drive_reply(grant(),256,|r|r.as_ref().map_or_else(OriginalRetirementFailure::retained_progress,|p:&RetainedCloneStep|p.progress()),|effect,reply,recover|bindings.close_owned_reply(None,16<<20,effect,reply,recover)).result.unwrap();}
   while !source.terminal_is_empty(){source.close_once().unwrap()}while !authored.terminal_is_empty(){authored.close_once().unwrap()}
  }
 }

}
