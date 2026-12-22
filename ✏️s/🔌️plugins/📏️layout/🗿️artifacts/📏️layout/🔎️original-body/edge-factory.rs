//! 🏭️ Prepares a checked edge job without registering its capability.
use super::*;
use semio_framework_artifact_reference::ArtifactDialect;
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_plugin::reactor::jobs::{BoundedJob,BoundedJobFactory};
use semio_plugin_guest_contract::edge_query_wire::EdgeQueryWire;
use semio_plugin_runtime_ops_document::{OriginalQueryFactory,OriginalEdgeContextReceiver,admit_original_query_factory,original_query_factory_demands};
use std::mem::{size_of,size_of_val};
pub const EDGE_QUERY_KIND:&str="layout.post-apply-edge-query";
fn paid(cx:&mut StepContext<'_>,copy:usize,capacity:usize,release:usize,retiring:bool)->Result<bool,OriginalTurnFailure>{let grant=cx.retained_grant();if (if retiring{cx.retirement_should_yield()}else{cx.should_yield()||cx.is_cancelled()})||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copy||grant.maximum_capacity_bytes<capacity||grant.maximum_release_bytes<release||cx.fuel_remaining()==0{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:capacity,released_bytes:release,..Default::default()})?;cx.consume_fuel(1);Ok(true)}
struct LayoutEdgeFactory{source:OriginalSourceBinding,pair:LayoutQueryPairAdmission,body:Option<LayoutOriginalBody>,context:Option<Box<OriginalEdgeContextReceiver>>,expected_edge:Option<Box<LayoutEdgeExpected>>,checked:bool,admission:Option<LayoutReplayAdmission>,identity:OwnedSlot<PersistedDocumentHydrationIdentity>,schema:OwnedSlot<String>,envelope:Option<LayoutOriginalEnvelopeAdmission>,replay:Option<Box<dyn LayoutOriginalReplayRecipient>>}
impl LayoutEdgeFactory{
 fn new(source:OriginalSourceBinding)->Self{Self{source,pair:LayoutQueryPairAdmission::new(source),body:None,context:None,expected_edge:None,checked:false,admission:None,identity:Default::default(),schema:Default::default(),envelope:None,replay:None}}
 fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{cx.original_source_parent()?.validate_borrowed_context(cx)?;if !self.source.matches(cx){return Err(invalid("edge factory changed its Source").into())}Ok(())}
}
impl OriginalQueryFactory for LayoutEdgeFactory{
 fn source(&self)->OriginalSourceBinding{self.source}
 fn capability(&self)->&'static str{EDGE_QUERY_KIND}
 fn prepare(&mut self,request:&[u8],actor:&ActorId,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if cx.is_cancelled()||cx.should_yield(){return Ok(false)}
  if self.context.is_none(){OriginalEdgeContextReceiver::admit(&mut self.context,cx)?;return Ok(false)}
  let context=self.context.as_mut().unwrap();if !context.advance(cx)?{return Ok(false)}
  if cx.fuel_remaining()<16{return Ok(false)}cx.consume_fuel(16);let wire=EdgeQueryWire::parse(request).ok_or_else(||invalid("invalid edge request"))?;
  if self.body.is_none(){let Some(source)=context.view(cx)? else{return Ok(false)};self.pair.advance_edge(request,source.document.as_bytes(),&mut self.body,cx)?;return Ok(false)}
  if !self.checked{let Some(expected)=self.pair.edge_query_view(request,cx)? else{return Ok(false)};match context.matches_expected(&expected,actor.0.as_str(),cx)?{None=>return Ok(false),Some(false)=>return Err(invalid("edge Source context differs from expected values").into()),Some(true)=>{if !paid(cx,size_of::<bool>(),0,0,false)?{return Ok(false)}self.checked=true;return Ok(false)}}}
  if self.expected_edge.is_none(){LayoutEdgeExpected::admit(wire.query,&mut self.expected_edge,cx)?;return Ok(false)}
  if !self.expected_edge.as_mut().unwrap().advance(wire.query,cx)?{return Ok(false)}
  if self.admission.is_none(){let Some(source)=context.view(cx)? else{return Ok(false)};let document=source.document;let copy=size_of::<PersistedDocumentHydrationIdentity>()+size_of::<String>()+size_of::<LayoutReplayAdmission>();let capacity=document.len()+"s.layout.layout".len()+1+1+"layout.layout".len();if !paid(cx,copy+capacity,capacity,0,false)?{return Ok(false)}*self.identity.value=Some(PersistedDocumentHydrationIdentity{id:document.to_owned(),dialect:Some(ArtifactDialect{artifact_kind:"s.layout.layout".into(),standard:"1".into(),subset:"*".into()})});*self.schema.value=Some("layout.layout".into());self.admission=Some(LayoutReplayAdmission::new(self.source,cx.original_absolute_deadline_us()));return Ok(false)}
  self.admission.as_mut().unwrap().advance(&mut self.identity.value,&mut self.schema.value,actor,&mut self.envelope,&mut self.replay,cx)
 }
 fn take_job(&mut self,request:&mut Option<Vec<u8>>,actor:&mut Option<ActorId>,output:&mut Option<Box<dyn BoundedJob>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if !self.checked{return Err(invalid("edge Source was not checked").into())}super::edge_job::prepare_edge_job(request,actor,&mut self.body,&mut self.envelope,&mut self.replay,&mut self.expected_edge,&mut self.context,output,cx)}
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if !self.pair.terminal_is_empty(){self.pair.close_step(cx)?;return Ok(false)}
  if let Some(owner)=self.admission.as_mut().filter(|owner|!owner.terminal_is_empty()){owner.close_step(cx)?;return Ok(false)}
  if let Some(owner)=self.envelope.as_mut().filter(|owner|!owner.terminal_is_empty()){owner.close_step(cx)?;return Ok(false)}
  if let Some(owner)=self.replay.as_mut(){if !owner.terminal_is_empty(){owner.close_step(cx)?;return Ok(false)}let size=size_of_val(owner.as_ref());if !paid(cx,size_of::<Option<Box<dyn LayoutOriginalReplayRecipient>>>(),0,size,true)?{return Ok(false)}self.replay.take();return Ok(false)}
  if let Some(owner)=self.expected_edge.as_mut(){if !owner.terminal_is_empty(){owner.close_step(cx)?;return Ok(false)}if !paid(cx,size_of::<Option<Box<LayoutEdgeExpected>>>(),0,size_of::<LayoutEdgeExpected>(),true)?{return Ok(false)}self.expected_edge.take();return Ok(false)}
  if let Some(owner)=self.context.as_mut(){if !owner.terminal_is_empty(){owner.close_step(cx)?;return Ok(false)}if !paid(cx,size_of::<Option<Box<OriginalEdgeContextReceiver>>>(),0,size_of::<OriginalEdgeContextReceiver>(),true)?{return Ok(false)}self.context.take();return Ok(false)}
  if let Some(body)=self.body.as_mut().filter(|body|!super::query_factory::body_closed(body)){if body.failure.value.is_some()||body.close_failure.value.is_some(){body.close_slots_step(cx)?}else{body.close_original_step(cx)?};return Ok(false)}
  let copy=cx.retained_grant().maximum_copy_bytes;let demand=if !self.identity.terminal_is_empty(){self.identity.close_demands(copy)?}else if !self.schema.terminal_is_empty(){self.schema.close_demands(copy)?}else{return Ok(true)};
  semio_framework_job::close_original_effect_step(cx,demand,|effect|{let poll=if !self.identity.terminal_is_empty(){self.identity.close_step(effect)}else{self.schema.close_step(effect)};match poll{RetainedWorkPoll::Pending{work}=>RetainedWorkPoll::Pending{work},RetainedWorkPoll::Complete(turn)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(semio_framework_value::RetainedCloneStep::Progress),work:turn.work})}})?;Ok(false)
 }
 fn retirement_demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{
  if !self.pair.terminal_is_empty(){return self.pair.retirement_demands(copy)}if let Some(owner)=self.admission.as_ref().filter(|owner|!owner.terminal_is_empty()){return owner.retirement_demands(copy)}if let Some(owner)=self.envelope.as_ref().filter(|owner|!owner.terminal_is_empty()){return owner.retirement_demands(copy)}
  if let Some(owner)=self.replay.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<Box<dyn LayoutOriginalReplayRecipient>>>(),release_bytes:size_of_val(owner.as_ref()),depth:1,..Default::default()})}else{owner.retirement_demands(copy)}}
  if let Some(owner)=self.expected_edge.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<Box<LayoutEdgeExpected>>>(),release_bytes:size_of::<LayoutEdgeExpected>(),depth:1,..Default::default()})}else{Ok(owner.retirement_demands())}}
  if let Some(owner)=self.context.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<Box<OriginalEdgeContextReceiver>>>(),release_bytes:size_of::<OriginalEdgeContextReceiver>(),depth:1,..Default::default()})}else{Ok(owner.retirement_demands())}}
  if self.body.as_ref().is_some_and(|body|!super::query_factory::body_closed(body)){return Ok(RetirementDemand{depth:1,..Default::default()})}if !self.identity.terminal_is_empty(){return self.identity.close_demands(copy)}if !self.schema.terminal_is_empty(){return self.schema.close_demands(copy)}Ok(Default::default())
 }
 fn terminal_is_empty(&self)->bool{self.pair.terminal_is_empty()&&self.admission.as_ref().is_none_or(LayoutReplayAdmission::terminal_is_empty)&&self.body.as_ref().is_none_or(super::query_factory::body_closed)&&self.envelope.as_ref().is_none_or(LayoutOriginalEnvelopeAdmission::terminal_is_empty)&&self.replay.is_none()&&self.expected_edge.is_none()&&self.context.is_none()&&self.identity.terminal_is_empty()&&self.schema.terminal_is_empty()}
}
/// 🎟️ Registers the source-bound post-apply edge query factory.
pub const EDGE_QUERY_FACTORY:BoundedJobFactory=BoundedJobFactory{demands:|_,input,restored,_|original_query_factory_demands::<LayoutEdgeFactory>(input,restored),admit:|_,input,restored,cx|admit_original_query_factory(input,restored,EDGE_QUERY_KIND,cx,LayoutEdgeFactory::new)};

#[cfg(test)]
mod tests{
 use super::*;use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};use semio_framework_value::RetainedCloneGrant;
 fn clock()->Option<u64>{Some(1)}
 #[test]
 fn edge_factory_refuses_foreign_source_before_reading_input(){
  let grant=RetainedCloneGrant{maximum_items:20000,maximum_copy_bytes:2000000,maximum_capacity_bytes:2000000,maximum_release_bytes:2000000,maximum_depth:64};let mut caller=OriginalJobFixtureCaller::admit(OperationId(1401),Generation(1),grant,clock,100000,1000000);let mut foreign=OriginalJobFixtureCaller::admit(OperationId(1402),Generation(1),grant,clock,100000,1000000);
  let source=caller.turn(grant,|cx|{cx.bind_original_source_epoch(1)?;Ok(OriginalSourceBinding::borrow(cx))}).unwrap();let mut owner=LayoutEdgeFactory::new(source);let actor=ActorId("edge-fixture-actor".into());
  assert!(foreign.turn(grant,|cx|{cx.bind_original_source_epoch(1)?;owner.prepare(&[],&actor,cx)}).is_err());assert!(owner.terminal_is_empty());drop(owner);caller.retire(grant);foreign.retire(grant);
 }
}
