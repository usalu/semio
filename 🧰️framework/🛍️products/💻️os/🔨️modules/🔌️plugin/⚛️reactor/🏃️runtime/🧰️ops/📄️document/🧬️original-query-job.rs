//! 🧬️ A normal registered job receives protected actor authority before its typed query body.
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneGrant,RetirementDemand,ValueError,ValueRefusalKind,retirement::controlled::ControlledRetirement};
use semio_plugin_reactor_jobs::{BoundedJob,IoRunControl,SqliteSnapshotControl,JobStep};
use crate::{protocol::ActorId,OriginalQueryActorReceiver};
use std::mem::{size_of,size_of_val};
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
fn paid(cx:&mut StepContext<'_>,copy:usize,capacity:usize,release:usize,retiring:bool)->Result<bool,OriginalTurnFailure>{
 let grant=cx.retained_grant();if (if retiring{cx.retirement_should_yield()}else{cx.should_yield()})||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copy||grant.maximum_capacity_bytes<capacity||grant.maximum_release_bytes<release||cx.fuel_remaining()==0{return Ok(false)}
 cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:capacity,released_bytes:release})?;cx.consume_fuel(1);Ok(true)
}
/// 🏭️ A registered typed codec retains partial work and closes it on the initiating Source.
pub trait OriginalQueryFactory{
 fn source(&self)->OriginalSourceBinding;
 fn capability(&self)->&'static str;
 fn prepare(&mut self,request:&[u8],actor:&ActorId,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>;
 fn take_job(&mut self,request:&mut Option<Vec<u8>>,actor:&mut Option<ActorId>,output:&mut Option<Box<dyn BoundedJob>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>;
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>;
 fn retirement_demands(&self,copy:usize)->Result<RetirementDemand,ValueError>;
 fn terminal_is_empty(&self)->bool;
}
struct QueryJob{
 binding:OriginalSourceBinding,capability:&'static str,request:Option<Vec<u8>>,request_close:Option<ControlledRetirement<Vec<u8>>>,
 factory:Option<Box<dyn OriginalQueryFactory>>,receiver:Option<Box<OriginalQueryActorReceiver>>,actor:Option<ActorId>,actor_close:Option<ControlledRetirement<ActorId>>,
 child:Option<Box<dyn BoundedJob>>,received:bool,ready:bool,cancelled:bool,child_cancelled:bool,
}
impl QueryJob{
 fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if !self.binding.matches(cx){return Err(invalid("query job changed its Source").into())}cx.original_source_parent()?;Ok(())}
 fn close_receiver(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let Some(owner)=self.receiver.as_mut()else{return Ok(true)};
  if !owner.terminal_is_empty(){owner.close_step(cx)?;return Ok(false)}
  if !paid(cx,size_of::<Option<Box<OriginalQueryActorReceiver>>>(),0,size_of::<OriginalQueryActorReceiver>(),true)?{return Ok(false)}
  self.receiver.take();Ok(true)
 }
 fn close_factory(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let Some(factory)=self.factory.as_mut()else{return Ok(true)};
  if factory.source()!=self.binding||factory.capability()!=self.capability{return Err(invalid("query factory changed its binding").into())}
  if !factory.terminal_is_empty(){factory.close_step(cx)?;return Ok(false)}
  let bytes=size_of_val(factory.as_ref());if !paid(cx,size_of::<Option<Box<dyn OriginalQueryFactory>>>(),0,bytes,true)?{return Ok(false)}
  self.factory.take();Ok(true)
 }
}
impl BoundedJob for QueryJob{
 fn step(&mut self,io:&mut IoRunControl<'_,'_>,snapshot:&mut SqliteSnapshotControl<'_>,cx:&mut StepContext<'_>)->Result<JobStep,OriginalTurnFailure>{
  self.validate(cx)?;if self.cancelled||cx.is_cancelled(){return Ok(JobStep::Running(None))}
  if let Some(child)=self.child.as_mut(){if self.factory.is_none(){return child.step(io,snapshot,cx)}}
  if !self.received{
   if self.receiver.is_none(){OriginalQueryActorReceiver::admit(&mut self.receiver,cx)?;return Ok(JobStep::Running(None))}
   let receiver=self.receiver.as_mut().unwrap();if !receiver.advance(cx)?{return Ok(JobStep::Running(None))}
   if !paid(cx,size_of::<bool>(),0,0,false)?{return Ok(JobStep::Running(None))}if receiver.take_actor(&mut self.actor,cx)?{self.received=true}return Ok(JobStep::Running(None))
  }
  if !self.close_receiver(cx)?{return Ok(JobStep::Running(None))}
  let factory=self.factory.as_mut().ok_or_else(||invalid("query typed factory is absent"))?;
  if factory.source()!=self.binding||factory.capability()!=self.capability{return Err(invalid("query typed factory changed its Source or capability").into())}
  if !self.ready{
   let request=self.request.as_deref().ok_or_else(||invalid("query original request is absent"))?;
   let actor=self.actor.as_ref().ok_or_else(||invalid("query protected actor is absent"))?;
   if !paid(cx,size_of::<bool>(),0,0,false)?{return Ok(JobStep::Running(None))}self.ready=factory.prepare(request,actor,cx)?;return Ok(JobStep::Running(None))
  }
  if self.child.is_none(){
   let ready=factory.take_job(&mut self.request,&mut self.actor,&mut self.child,cx)?;
   if ready&&(self.request.is_some()||self.actor.is_some()||self.child.is_none()){return Err(invalid("query factory did not transfer its exact owners").into())}
   if !ready&&(self.request.is_none()||self.actor.is_none()||self.child.is_some()){return Err(invalid("query factory changed owners without a completed handoff").into())}
   return Ok(JobStep::Running(None))
  }
  self.close_factory(cx)?;Ok(JobStep::Running(None))
 }
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;
  if let Some(child)=self.child.as_mut(){
   if !self.child_cancelled{if !paid(cx,size_of::<bool>(),0,0,true)?{return Ok(false)}child.cancel();self.child_cancelled=true;return Ok(false)}
   if !child.terminal_drop_is_shallow(){child.close_step(cx)?;return Ok(false)}
   let size=size_of_val(child.as_ref());if !paid(cx,size_of::<Option<Box<dyn BoundedJob>>>(),0,size,true)?{return Ok(false)}self.child.take();return Ok(false)
  }
  if !self.close_factory(cx)?{return Ok(false)}
  if self.actor.is_some(){if !paid(cx,size_of::<Option<ActorId>>()+size_of::<Option<ControlledRetirement<ActorId>>>(),0,0,true)?{return Ok(false)}self.actor_close=Some(ControlledRetirement::retain(self.actor.take().unwrap()));return Ok(false)}
  if let Some(actor)=self.actor_close.as_mut(){if !actor.terminal_is_empty(){let grant=cx.retained_grant();let Some((poll,_))=cx.with_original_effect(grant,|_,effect|actor.step(grant.maximum_copy_bytes,effect))?else{return Ok(false)};let turn=semio_framework_value::RetirementPollExit::settled(poll).map_err(|_|invalid("query actor retirement is pending"))?;semio_framework_job::receive_original_retained_work(cx,turn)?;return Ok(false)}if !paid(cx,size_of::<Option<ControlledRetirement<ActorId>>>(),0,0,true)?{return Ok(false)}self.actor_close.take();return Ok(false)}
  if self.request.is_some(){if !paid(cx,size_of::<Option<Vec<u8>>>()+size_of::<Option<ControlledRetirement<Vec<u8>>>>(),0,0,true)?{return Ok(false)}self.request_close=Some(ControlledRetirement::retain(self.request.take().unwrap()));return Ok(false)}
  if let Some(request)=self.request_close.as_mut(){if !request.terminal_is_empty(){let grant=cx.retained_grant();let Some((poll,_))=cx.with_original_effect(grant,|_,effect|request.step(grant.maximum_copy_bytes,effect))?else{return Ok(false)};let turn=semio_framework_value::RetirementPollExit::settled(poll).map_err(|_|invalid("query request retirement is pending"))?;semio_framework_job::receive_original_retained_work(cx,turn)?;return Ok(false)}if !paid(cx,size_of::<Option<ControlledRetirement<Vec<u8>>>>(),0,0,true)?{return Ok(false)}self.request_close.take();return Ok(false)}
  self.close_receiver(cx)
 }
 fn retirement_demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{
  if let Some(child)=self.child.as_ref(){if !self.child_cancelled{return Ok(RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()})}if !child.terminal_drop_is_shallow(){return child.retirement_demands(copy)}return Ok(RetirementDemand{copy_bytes:size_of::<Option<Box<dyn BoundedJob>>>(),release_bytes:size_of_val(child.as_ref()),depth:1,..Default::default()})}
  if let Some(factory)=self.factory.as_ref(){if !factory.terminal_is_empty(){return factory.retirement_demands(copy)}return Ok(RetirementDemand{copy_bytes:size_of::<Option<Box<dyn OriginalQueryFactory>>>(),release_bytes:size_of_val(factory.as_ref()),depth:1,..Default::default()})}
  if self.actor.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<ActorId>>()+size_of::<Option<ControlledRetirement<ActorId>>>(),depth:1,..Default::default()})}
  if let Some(actor)=self.actor_close.as_ref(){return if actor.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<ControlledRetirement<ActorId>>>(),depth:1,..Default::default()})}else{actor.next_demand(copy)}}
  if self.request.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<Vec<u8>>>()+size_of::<Option<ControlledRetirement<Vec<u8>>>>(),depth:1,..Default::default()})}
  if let Some(request)=self.request_close.as_ref(){return if request.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<ControlledRetirement<Vec<u8>>>>(),depth:1,..Default::default()})}else{request.next_demand(copy)}}
  if let Some(receiver)=self.receiver.as_ref(){return if receiver.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<Box<OriginalQueryActorReceiver>>>(),release_bytes:size_of::<OriginalQueryActorReceiver>(),depth:1,..Default::default()})}else{receiver.retirement_demands(copy)}}
  Ok(Default::default())
 }
 fn cancel(&mut self){self.cancelled=true}
 fn checkpoint(&self)->Option<Vec<u8>>{None}
 fn replay_input(&self)->Option<&[u8]>{self.request.as_deref().or_else(||self.child.as_ref().and_then(|child|child.replay_input()))}
 fn terminal_drop_is_shallow(&self)->bool{self.child.is_none()&&self.factory.is_none()&&self.actor.is_none()&&self.actor_close.is_none()&&self.request.is_none()&&self.request_close.is_none()&&self.receiver.is_none()}
}
/// 📏️ Quotes the boxed query job, its typed factory and both original handle transfers.
pub fn original_query_factory_demands<F:OriginalQueryFactory+'static>(input:&Option<Vec<u8>>,restored:&Option<Vec<u8>>)->Result<RetainedCloneGrant,ValueError>{
 if input.is_none()||restored.is_some(){return Err(invalid("original query admission changed its request or restore"))}
 Ok(RetainedCloneGrant{maximum_items:2,maximum_copy_bytes:0,maximum_capacity_bytes:size_of::<QueryJob>()+size_of::<F>(),maximum_release_bytes:0,maximum_depth:1})
}
/// 🎟️ Moves the actual original request into one regular job body that builds its typed factory on the initiating Source.
pub fn admit_original_query_factory<F:OriginalQueryFactory+'static>(input:&mut Option<Vec<u8>>,restored:&Option<Vec<u8>>,capability:&'static str,cx:&mut StepContext<'_>,build:fn(OriginalSourceBinding)->F)->Result<Option<Box<dyn BoundedJob>>,ValueError>{
 let demand=original_query_factory_demands::<F>(input,restored)?;if capability.is_empty(){return Err(invalid("original query admission lacks its capability"))}
 cx.original_source_parent().map_err(|_|invalid("original query admission lost its Source"))?;let source=OriginalSourceBinding::borrow(cx);let grant=cx.retained_grant();
 if cx.is_cancelled()||cx.should_yield()||!cx.retained_recipient_is_admitted()||grant.maximum_items<demand.maximum_items||grant.maximum_depth<demand.maximum_depth||grant.maximum_capacity_bytes<demand.maximum_capacity_bytes{return Ok(None)}
 let factory:Box<dyn OriginalQueryFactory>=Box::new(build(source));if factory.source()!=source||factory.capability()!=capability{return Err(invalid("original query factory changed its Source or capability"))}
 cx.consume_retained(RetainedCloneProgress{copied_items:demand.maximum_items,retained_capacity_bytes:demand.maximum_capacity_bytes,..Default::default()})?;cx.consume_fuel(1);
 Ok(Some(Box::new(QueryJob{binding:source,capability,request:input.take(),request_close:None,factory:Some(factory),receiver:None,actor:None,actor_close:None,child:None,received:false,ready:false,cancelled:false,child_cancelled:false})))
}
