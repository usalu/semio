//! 📥️ Original response and intent inputs remain owned through deferred dispatch and paid source return.
pub use semio_plugin_reactor_receiving_source::{ReceivingSource,begin,begun,forgotten,retired,retired_poll};
use std::cell::{Cell, RefCell};
use super::{guest_turn_executing_us,intent_step_repeats};
use crate::{DIRTY_INTENT_INSTANCE_CAPACITY, DirtyIntentBatch, RetainedUiIntent, collect_original_publication_receipts, native_close_key, retain_refused_publication, route_exchange_output};
use semio_framework::kernel::{Effect, Event};
use semio_plugin_reactor_tasks::REGISTRY;
#[cfg(all(target_arch = "wasm32", target_env = "p2"))]
use semio_framework::kernel::RequestOutcome;
use semio_plugin_reactor_lifecycle::{REACTOR_CLOSES, instance_lifetime, life_reactor_close::ReactorCloseRegistry};
use semio_plugin_actor_host::requests;
use semio_ui_contract as ui_contract;
use semio_framework_job::{OriginalCallerSourceLoan, OriginalConstructionAdmission, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use std::mem::ManuallyDrop;
pub use semio_plugin_reactor_staged_forms::{auxiliary,forms};

/// 🧹️ Releases one empty page inside the turn's own original effect, settling its performed work; a denied quote leaves the page for the next turn.
fn release_page(cx:&mut StepContext<'_>,release:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<semio_framework_value::PagedListReleaseOutcome,semio_framework_value::PagedListReleaseFailure>)->Result<(),OriginalTurnFailure>{
 let grant=cx.retained_grant();let Some((turn,performed))=cx.with_original_effect(grant,|_,effect|release(effect))?else{return Ok(())};cx.consume_work(performed);
 match turn.result{
  Ok(semio_framework_value::PagedListReleaseOutcome::Ready(step))=>Ok(cx.consume_retained(RetainedCloneProgress{copied_items:1,released_bytes:step.released_allocation_bytes,..Default::default()})?),
  Ok(semio_framework_value::PagedListReleaseOutcome::Denied)=>Ok(()),
  Err(semio_framework_value::PagedListReleaseFailure::Release(_))=>Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"intent backing release refused").into()),
  Err(semio_framework_value::PagedListReleaseFailure::Work(error))=>Err(error.into()),
 }
}
fn completion_key<PA: semio_plugin_reactor_app::PluginApp>(
    runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,
    instance: u32,
    original: bool,
) -> Option<instance_lifetime::NativeCloseKey> {
    native_close_key(runtime, instance).ok().or_else(|| {
        if !original { return None; }
        REACTOR_CLOSES.with(|closes| {
            let closes = closes.try_borrow().ok()?;
            closes.slots.get(ReactorCloseRegistry::index(instance))
                .filter(|close| close.instance == instance && close.active && !close.complete).map(|close| close.key)
        })
    })
}

/// 🎟️ One resident birth frame for the Source owners an input constructs, retired with its admission.
#[doc(hidden)]
#[derive(Default)]
pub struct BirthFrame{pub admission:OriginalConstructionAdmission}
impl BirthFrame{
 pub fn terminal_is_empty(&self)->bool{self.admission.terminal_is_empty()}
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !self.admission.terminal_is_empty(){self.admission.close_step(cx)?;return Ok(false)}
  Ok(true)
 }
}
use semio_plugin_reactor_receiving_completed::{self as completed, ResponseFields, metadata};
pub use semio_plugin_reactor_staged_forms::staged;
#[doc(hidden)]
pub struct RetainedResponse{pub birth:BirthFrame,pub metadata:ManuallyDrop<Option<Box<semio_plugin_runtime_ops::ops_typed_operations::OriginalResponseActionSource>>>,pub instance:Option<u32>,pub key:Option<instance_lifetime::NativeCloseKey>,pub witness:ReceivingSource,pub request:Option<semio_framework::kernel::RequestId>,pub original:bool,pub input:ManuallyDrop<Option<completed::CompletedInput>>,pub fields:ManuallyDrop<Option<ResponseFields>>,pub request_result:ManuallyDrop<Option<Result<Vec<u8>,semio_framework::Fault>>>,pub request_closing:ManuallyDrop<Option<ControlledRetirement<Result<Vec<u8>,semio_framework::Fault>>>>,pub closing:ManuallyDrop<Option<ControlledRetirement<ResponseFields>>>,pub output:ManuallyDrop<Option<semio_plugin_runtime_ops::ops_ingress::PluginExchangeOutput>>,pub failure:ManuallyDrop<Option<OriginalTurnFailure>>,pub finished:bool}
impl RetainedResponse{
 pub async fn step<PA:semio_plugin_reactor_app::PluginApp>(&mut self,runtime:&semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut StepContext<'_>)->Result<Option<semio_plugin_runtime_ops::ops_ingress::PluginExchangeOutput>,OriginalTurnFailure>{
  if !self.witness.admit(cx)?||cx.should_yield(){return Ok(None)}
  if self.finished{if let Some(source)=self.metadata.as_mut(){if !source.terminal_is_empty(){source.close_step(runtime,cx).await?;return Ok(None)}let d=semio_plugin_runtime_ops::ops_typed_operations::OriginalResponseActionSource::release_demand();retired_poll(cx,d,|_|{self.metadata.take();semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok(semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,released_bytes:d.release_bytes,..Default::default()})),work:1})})?;return Ok(None)}}
  if self.finished&&!self.birth.terminal_is_empty(){self.birth.close_step(cx)?;return Ok(None)}
  if self.finished&&self.output.is_some(){if !metadata(cx)?{return Ok(None)}return Ok(self.output.take())}
  if let Some(input)=self.input.as_mut(){
   if self.finished||cx.is_cancelled(){self.finished=true;if !input.close_step(cx)?{return Ok(None)}if !metadata(cx)?{return Ok(None)}self.input.take();return Ok(None)}
   if self.fields.is_none()&&self.request_result.is_none(){match input.step(cx){Ok(Some(completed::CompletedResult::Response(fields)))=>{*self.fields=Some(fields);return Ok(None)},Ok(Some(completed::CompletedResult::Request(result)))=>{*self.request_result=Some(result);return Ok(None)},Ok(None)=>return Ok(None),Err(failure)=>{*self.failure=Some(failure);self.finished=true;return Ok(None)}}}
  }else if self.request.is_some()&&!self.finished{return Ok(None)}
  if !self.finished{
   if self.instance.is_none_or(|instance|completion_key(runtime,instance,self.original)!=self.key)||cx.is_cancelled(){self.finished=true;return Ok(None)}
   if self.request_result.is_some(){
    if !metadata(cx)?{return Ok(None)}
    let result=REGISTRY.with(|registry|if self.original{registry.resolve_document_original(self.request.unwrap(),&mut self.request_result)}else{registry.resolve_original(self.request.unwrap(),&mut self.request_result)});
    self.finished=!matches!(result,Err(requests::ReplyDeliveryRefusal::Busy));
    return Ok(None)
   }
   if self.metadata.is_none(){semio_plugin_runtime_ops::ops_typed_operations::OriginalResponseActionSource::admit(self.instance.unwrap(),cx,&mut self.birth.admission,&mut self.metadata)?;return Ok(None)}
   let(action,args,fault)=self.fields.as_mut().unwrap();
   match semio_plugin_runtime_ops::ops_typed_operations::plugin_dispatch_response_action(runtime,self.instance.unwrap(),action.as_deref().unwrap(),args,fault,self.metadata.as_mut().unwrap(),identity,cx).await{
    Ok(None)=>return Ok(None),Ok(Some(mut output))=>{if let Err(refusal)=collect_original_publication_receipts(&mut output,cx){*self.failure=Some(retain_refused_publication(self.instance.unwrap(),output,refusal,cx));}else{*self.output=Some(output)}self.finished=true;return Ok(None)},Err(failure)=>{*self.failure=Some(failure);self.finished=true;return Ok(None)}
   }
  }
  if let Some(owner)=self.request_closing.as_mut(){if !owner.terminal_is_empty(){retired_poll(cx,owner.selected_demand(cx.retained_grant().maximum_copy_bytes)?,|effect|{let body=effect.grant().maximum_copy_bytes;owner.step(body,effect)})?;return Ok(None)}if !metadata(cx)?{return Ok(None)}self.request_closing.take();return Ok(None)}
  if self.request_result.is_some(){if !metadata(cx)?{return Ok(None)}let result=self.request_result.take().unwrap();match ControlledRetirement::new(result){Ok(owner)=>*self.request_closing=Some(owner),Err((failure,result))=>{*self.request_result=Some(result);return Err(failure.into())}}return Ok(None)}
  if let Some(owner)=self.closing.as_mut(){if !owner.terminal_is_empty(){retired_poll(cx,owner.selected_demand(cx.retained_grant().maximum_copy_bytes)?,|effect|{let body=effect.grant().maximum_copy_bytes;owner.step(body,effect)})?;return Ok(None)}if !metadata(cx)?{return Ok(None)}self.closing.take();return Ok(None)}
  if self.fields.is_some(){if !metadata(cx)?{return Ok(None)}let fields=self.fields.take().unwrap();match ControlledRetirement::new(fields){Ok(owner)=>*self.closing=Some(owner),Err((failure,fields))=>{*self.fields=Some(fields);return Err(failure.into())}}return Ok(None)}
  if !self.birth.terminal_is_empty(){self.birth.close_step(cx)?;return Ok(None)}
  if !self.witness.close(cx)?{return Ok(None)}
  if !metadata(cx)?{return Ok(None)}if let Some(request)=self.request.take(){REGISTRY.with(|registry|if self.original{registry.release_document_original(request)}else{registry.release_completed(request)});}if let Some(failure)=self.failure.take(){return Err(failure)}Ok(self.output.take())
 }
 pub fn terminal(&self)->bool{self.finished&&self.birth.terminal_is_empty()&&self.metadata.is_none()&&self.request.is_none()&&self.input.is_none()&&self.fields.is_none()&&self.request_result.is_none()&&self.request_closing.is_none()&&self.closing.is_none()&&self.witness.source_is_returned()&&self.output.is_none()&&self.failure.is_none()}
}
impl Drop for RetainedResponse{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal(),"original response requires source retirement before terminal drop")}}
thread_local!{static RESPONSES:RefCell<semio_framework_async::LazySlots<RetainedResponse,{requests::REQUEST_SLOTS}>>=const{RefCell::new(semio_framework_async::LazySlots::new())};static RESPONSE_CURSOR:Cell<usize>=const{Cell::new(0)};}
#[doc(hidden)]
pub fn retain_completed<PA:semio_plugin_reactor_app::PluginApp>(runtime:&semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,donor:&mut Option<Event>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
 let (req,original)=match donor.as_ref(){Some(Event::Completed{req,..})=>(*req,REGISTRY.with(|registry|registry.current_range_pending_instance(*req).is_some())),Some(Event::DocumentOriginalCompleted{req,..})=>(*req,true),_=>return Ok(false)};
 let instance=REGISTRY.with(|registry|if original{registry.original_pending_instance(req)}else{registry.continuation_instance(req).or_else(||registry.pending_instance(req))});
 let key=instance.and_then(|instance|completion_key(runtime,instance,original));
 RESPONSES.with(|slots|{
  let mut slots=slots.borrow_mut();
  let index=if let Some(index)=slots.iter().position(|slot|slot.as_ref().is_some_and(|owner|owner.request==Some(req)&&owner.original==original&&owner.witness.identity==(cx.operation(),cx.generation()))){index}else{
   let Some(index)=slots.iter().position(Option::is_none)else{return Ok(false)};
   let witness=ReceivingSource::new(cx)?;if !metadata(cx)?{return Ok(false)}
   slots[index]=Some(RetainedResponse{birth:Default::default(),metadata:ManuallyDrop::new(None),instance,key,witness,request:Some(req),original,input:ManuallyDrop::new(None),fields:ManuallyDrop::new(None),request_result:ManuallyDrop::new(None),request_closing:ManuallyDrop::new(None),closing:ManuallyDrop::new(None),output:ManuallyDrop::new(None),failure:ManuallyDrop::new(None),finished:false});return Ok(false)
  };
  let owner=slots[index].as_mut().unwrap();
  if owner.input.is_some(){return Ok(false)}
  if !owner.witness.admit(cx)?||!metadata(cx)?{return Ok(false)}
  let continuation=if original{None}else{REGISTRY.with(|registry|registry.take_continuation(req))};
  let partial=if original{REGISTRY.with(|registry|registry.take_original_pending_partial(req))}else if continuation.is_none(){REGISTRY.with(|registry|registry.take_pending_partial(req))}else{None};
  let event=donor.take().expect("borrowed Completed input remains resident through admission");
  *owner.input=Some(match continuation{Some(continuation)=>completed::CompletedInput::new(event,continuation),None=>completed::CompletedInput::new_request(event,partial.unwrap_or_default())});owner.finished=cx.is_cancelled()||key.is_none();Ok(true)
 })
}
#[doc(hidden)]
pub async fn advance_responses<PA:semio_plugin_reactor_app::PluginApp>(runtime:&semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,effects:&mut Vec<Effect>,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{let start=RESPONSE_CURSOR.get();let selected=RESPONSES.with(|slots|slots.borrow_mut().take_next_occupied_slot(start));let Some((index,mut owner))=selected else{return Ok(())};let result=match owner.step(runtime,identity,cx).await{Ok(Some(output))=>{if let Err(failure)=route_exchange_output(owner.instance.expect("only a live response owns publication"),output,effects,cx){assert!(owner.failure.is_none(),"original response retains one refused output handback");*owner.failure=Some(failure);}Ok(())},Ok(None)=>Ok(()),Err(failure)=>Err(failure)};RESPONSE_CURSOR.set((index+1)%requests::REQUEST_SLOTS);if !owner.terminal(){RESPONSES.with(|slots|slots.borrow_mut()[index]=Some(owner))}result}
#[doc(hidden)]
pub fn response_pending()->bool{RESPONSES.with(|slots|slots.borrow().resident_slots().iter().any(Option::is_some))}
pub(super) fn response_key_empty(key:instance_lifetime::NativeCloseKey)->bool{RESPONSES.with(|slots|slots.borrow().resident_slots().iter().flatten().all(|owner|owner.key!=Some(key)))}

struct RetainedIntents{pub birth:BirthFrame,pub witness:ReceivingSource,pub batches:ManuallyDrop<ui_contract::UiFixedList<DirtyIntentBatch,DIRTY_INTENT_INSTANCE_CAPACITY>>,pub current:ManuallyDrop<Option<DirtyIntentBatch>>,pub value:ManuallyDrop<Option<ui_contract::UiValueRetirement>>,pub outputs:ManuallyDrop<[Option<(u32,semio_plugin_runtime_ops::ops_ingress::PluginExchangeOutput)>;DIRTY_INTENT_INSTANCE_CAPACITY]>,output_count:usize,current_key:Option<instance_lifetime::NativeCloseKey>,dirty_cursor:usize,pub intent_source:ManuallyDrop<Option<Box<semio_plugin_runtime_ops::ops_typed_operations::OriginalIntentActionSource>>>,intent_done:bool,pub failure:ManuallyDrop<Option<OriginalTurnFailure>>,pub closing:bool}
impl RetainedIntents{
 async fn close_intent_source<PA:semio_plugin_reactor_app::PluginApp>(&mut self,runtime:&semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,advance:bool,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let Some(source)=self.intent_source.as_mut()else{return Ok(true)};let intent=self.current.as_mut().and_then(|batch|batch.intents.get_mut(self.dirty_cursor)).map(|entry|&mut entry.intent).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original intent continuation lost its actual batch cell"))?;if !source.terminal_is_empty(){source.close_step(runtime,intent,cx).await?;return Ok(false)}let mut d=semio_plugin_runtime_ops::ops_typed_operations::OriginalIntentActionSource::release_demands();d.copy_bytes=std::mem::size_of::<(usize,bool)>();retired_poll(cx,d,|_|{self.intent_source.take();if advance{self.dirty_cursor+=1;self.intent_done=false;}semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok(semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()})),work:1})})?;Ok(false)}
 async fn close_current<PA:semio_plugin_reactor_app::PluginApp>(&mut self,runtime:&semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !self.close_intent_source(runtime,false,cx).await?{return Ok(false)}
  let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(false)}
  if let Some(value)=self.value.as_mut(){if value.terminal_is_empty(){if !metadata(cx)?{return Ok(false)}self.value.take();return Ok(false)}if grant.maximum_copy_bytes==0{return Ok(false)}let step=value.close_step(1,grant.maximum_copy_bytes).map_err(|reason|ValueError::literal(ValueRefusalKind::InvariantViolated,reason))?;if step.progressed{cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:step.released_bytes,..Default::default()})?;cx.consume_fuel(1)}return Ok(false)}
  let Some(batch)=self.current.as_mut()else{return Ok(true)};
  if let Some(entry)=batch.intents.last_mut(){let intent=&mut entry.intent;if let Some(value)=intent.args.take().or_else(||intent.input.take()){*self.value=Some(ui_contract::UiValueRetirement::new(value));metadata(cx)?;return Ok(false)}if grant.maximum_copy_bytes<std::mem::size_of::<RetainedUiIntent>()||grant.maximum_depth<batch.intents.next_pop_depth_demand().map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"intent pop depth quote refused"))?{return Ok(false)}batch.intents.pop();cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<RetainedUiIntent>(),..Default::default()})?;cx.consume_fuel(1);return Ok(false)}
  if !batch.intents.terminal_is_empty(){let release=batch.intents.next_release_allocation_bytes().map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"intent backing release quote refused"))?;if grant.maximum_release_bytes<release||grant.maximum_depth<batch.intents.next_release_depth_demand().map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"intent backing depth quote refused"))?{return Ok(false)}release_page(cx,|effect|batch.intents.release_empty_page(effect))?;return Ok(false)}
  if !metadata(cx)?{return Ok(false)}self.current.take();self.current_key=None;self.dirty_cursor=0;Ok(true)
 }
 pub async fn step<PA:semio_plugin_reactor_app::PluginApp>(&mut self,runtime:&semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !self.witness.admit(cx)?||cx.should_yield(){return Ok(false)}
  if self.current.is_some(){
   if !self.closing{
    let instance=self.current.as_ref().unwrap().instance;
    if native_close_key(runtime,instance).ok()!=self.current_key||cx.is_cancelled(){self.closing=true;return Ok(false)}
    if self.intent_done{self.close_intent_source(runtime,true,cx).await?;return Ok(false)}
    if self.dirty_cursor==self.current.as_ref().unwrap().intents.len(){if metadata(cx)?{self.closing=true;}return Ok(false)}
    let entry=self.current.as_mut().unwrap().intents.get_mut(self.dirty_cursor).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original intent batch cursor changed"))?;
    let intent=&mut entry.intent;
    if self.intent_source.is_none(){semio_plugin_runtime_ops::ops_typed_operations::OriginalIntentActionSource::admit(instance,intent,entry.origin,cx,&mut self.birth.admission,&mut self.intent_source)?;return Ok(false)}
    match semio_plugin_runtime_ops::ops_typed_operations::plugin_dispatch_intent(runtime,instance,intent,self.intent_source.as_mut().unwrap(),identity,cx).await{Ok(None)=>return Ok(false),Ok(Some(mut output))=>{if let Err(refusal)=collect_original_publication_receipts(&mut output,cx){*self.failure=Some(retain_refused_publication(instance,output,refusal,cx));self.closing=true;}else{self.outputs[self.output_count]=Some((instance,output));self.output_count+=1;self.intent_done=true;}return Ok(false)},Err(failure)=>{*self.failure=Some(failure);self.closing=true;return Ok(false)}}
   }
   if !self.close_current(runtime,cx).await?{return Ok(false)}self.closing=self.failure.is_some()||cx.is_cancelled();return Ok(false)
  }
  if !self.batches.is_empty(){let grant=cx.retained_grant();if grant.maximum_items==0||grant.maximum_copy_bytes<std::mem::size_of::<DirtyIntentBatch>()||grant.maximum_depth<self.batches.next_pop_depth_demand().map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"intent batch pop quote refused"))?{return Ok(false)}*self.current=self.batches.pop();self.current_key=self.current.as_ref().and_then(|batch|native_close_key(runtime,batch.instance).ok());cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<DirtyIntentBatch>(),..Default::default()})?;cx.consume_fuel(1);return Ok(false)}
  if !self.batches.terminal_is_empty(){let grant=cx.retained_grant();let release=self.batches.next_release_allocation_bytes().map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"intent batch release quote refused"))?;if grant.maximum_release_bytes<release||grant.maximum_depth<self.batches.next_release_depth_demand().map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"intent batch release depth refused"))?{return Ok(false)}release_page(cx,|effect|self.batches.release_empty_page(effect))?;return Ok(false)}
  if !self.birth.terminal_is_empty(){self.birth.close_step(cx)?;return Ok(false)}
  self.witness.close(cx)
 }
 pub fn terminal(&self)->bool{self.birth.terminal_is_empty()&&self.batches.terminal_is_empty()&&self.current.is_none()&&self.value.is_none()&&self.intent_source.is_none()&&self.witness.source_is_returned()&&self.outputs.iter().all(Option::is_none)&&self.failure.is_none()}
}
impl Drop for RetainedIntents{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal(),"original intent batch requires complete input and outcome retirement")}}
thread_local!{static INTENTS:RefCell<Option<RetainedIntents>>=const{RefCell::new(None)};}
pub(super) fn retain_intents(source:&mut ui_contract::UiFixedList<DirtyIntentBatch,DIRTY_INTENT_INSTANCE_CAPACITY>,cx:&StepContext<'_>)->Result<bool,OriginalTurnFailure>{if source.terminal_is_empty(){return Ok(true)}INTENTS.with(|slot|{let mut slot=slot.borrow_mut();if slot.is_some(){return Ok(false)}let witness=ReceivingSource::new(cx)?;*slot=Some(RetainedIntents{birth:Default::default(),witness,batches:ManuallyDrop::new(std::mem::replace(source,ui_contract::UiFixedList::empty())),current:ManuallyDrop::new(None),value:ManuallyDrop::new(None),outputs:ManuallyDrop::new([const{None};DIRTY_INTENT_INSTANCE_CAPACITY]),output_count:0,current_key:None,dirty_cursor:0,intent_source:ManuallyDrop::new(None),intent_done:false,failure:ManuallyDrop::new(None),closing:false});Ok(true)})}
pub(super) async fn advance_intents<PA:semio_plugin_reactor_app::PluginApp>(runtime:&semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,effects:&mut Vec<Effect>,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{let Some(mut owner)=INTENTS.with(|slot|slot.borrow_mut().take())else{return Ok(())};let result=loop{let before=(cx.fuel_remaining(),cx.retained_progress());let result=owner.step(runtime,identity,cx).await;if !matches!(result,Ok(false))||!intent_step_repeats((cx.fuel_remaining(),cx.retained_progress())!=before,owner.output_count!=0,cx.should_yield(),guest_turn_executing_us()){break result}};for index in 0..owner.outputs.len(){if let Some((instance,output))=owner.outputs[index].take(){if let Err(failure)=route_exchange_output(instance,output,effects,cx){INTENTS.with(|slot|*slot.borrow_mut()=Some(owner));return Err(failure)}}}owner.output_count=0;match result{Ok(true)=>match owner.failure.take(){Some(failure)=>Err(failure),None=>Ok(())},result=>{INTENTS.with(|slot|*slot.borrow_mut()=Some(owner));result.map(|_|())}}}
pub(super) fn intent_key_empty(key:instance_lifetime::NativeCloseKey)->bool{INTENTS.with(|slot|slot.borrow().as_ref().is_none_or(|owner|owner.batches.iter().all(|batch|batch.instance!=key.instance())&&owner.current.as_ref().is_none_or(|batch|batch.instance!=key.instance())&&owner.outputs.iter().flatten().all(|(instance,_)|*instance!=key.instance())))}
pub(super) fn intent_pending()->bool{INTENTS.with(|slot|slot.borrow().is_some())}

