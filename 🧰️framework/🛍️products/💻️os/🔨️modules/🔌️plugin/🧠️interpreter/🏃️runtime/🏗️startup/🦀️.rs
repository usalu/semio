//! 🌱️ One original caller opens resources, drives the actual start and reads its borrowed channel under unchanged VM receipts.
use super::*;
use semio_plugin_interpreter::{CoreInstance,ExportKind};
use semio_plugin_interpreter_instance::{CoreInstanceOpening,CoreOriginalInvocationStatus};
use semio_framework_actor::{OriginalGuestExecutionBudget,OriginalGuestExecutionReceipt};
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,ValueError,ValueRefusalKind};
use std::mem::{ManuallyDrop,size_of};
#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase{Resources,StartOpening,StartDriving,StartClosing,ChannelOpening,ChannelDriving,ChannelParsing,ChannelClosing,Ready,Closing}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OwnedActorStartupStatus{Pending,Ready,Cancelled,Deadline,ChannelMismatch{expected:u32,observed:u32}}
pub struct OwnedActorStartupCall{pub result:Result<OwnedActorStartupStatus,OriginalTurnFailure>,pub execution:Option<OriginalGuestExecutionReceipt>}
/// 🪢️ Keeps the genuine original source, actual partial storage and borrowed version until final paid ownership transfer.
pub struct OwnedActorStartup{host:Option<semio_plugin_interpreter_imports::OriginalHostState>,artifact:ManuallyDrop<Option<Arc<OwnedSemioArtifact>>>,opening:ManuallyDrop<Option<CoreInstanceOpening>>,phase:Phase,channel:Option<u32>,witness:usize,final_source:ManuallyDrop<Option<semio_framework_job::OriginalCallerSourceLoan>>}
impl OwnedRuntime{
 pub fn begin_actor_startup(&self,compiled:&OwnedCompiledGuest,cx:&mut StepContext<'_>)->Result<Option<OwnedActorStartup>,OriginalTurnFailure>{
  if !std::ptr::fn_addr_eq(self.original_clock,cx.clock_source()){return Err(refused("Owned startup requires its original embedding clock").into())}
  if cx.is_cancelled()||!metadata(cx,size_of::<OwnedActorStartup>())?{return Ok(None)}
  let module=compiled.artifact.original_actor_module();
  let opening=CoreInstanceOpening::begin_actor(module,compiled.actor_preparation.as_deref(),Some(&self.input_retirement),cx)?;
  let Some(opening)=opening else{return Ok(None)};
  let host=semio_plugin_interpreter_imports::OriginalHostState::new(cx)?;
  Ok(Some(OwnedActorStartup{host:Some(host),artifact:ManuallyDrop::new(Some(Arc::clone(&compiled.artifact))),opening:ManuallyDrop::new(Some(opening)),phase:Phase::Resources,channel:None,witness:Arc::as_ptr(&compiled.artifact)as usize,final_source:ManuallyDrop::new(None)}))
 }

 pub fn take_actor_startup_step(&self,owner:&mut Option<OwnedActorStartup>,compiled:&OwnedCompiledGuest,input:semio_framework_actor::RetainedTurnInput,cx:&mut StepContext<'_>)->Result<Option<OwnedGuestInstance>,OriginalTurnFailure>{
  let state=owner.as_mut().ok_or_else(||refused("Owned startup final transfer has no retained owner"))?;state.validate(compiled)?;state.opening.as_ref().unwrap().validate_original_context(compiled.artifact.original_actor_module(),cx)?;if !state.ready()||input!=semio_framework_actor::RetainedTurnInput::borrow_original(cx)?||!std::ptr::fn_addr_eq(self.original_clock,cx.clock_source()){return Err(refused("Owned startup final transfer requires its actual ready owner and initiating caller input").into())}if cx.is_cancelled()||cx.should_yield(){return Ok(None)}
  if state.final_source.is_none(){let parent=cx.original_source_parent()?;parent.admit_loan(&mut *state.final_source,cx)?;return Ok(None)}state.final_source.as_ref().unwrap().validate_context(cx)?;if !metadata(cx,size_of::<OwnedGuestInstance>())?{return Ok(None)}let instance_id=self.next_instance_id.fetch_update(std::sync::atomic::Ordering::AcqRel,std::sync::atomic::Ordering::Acquire,|value|value.checked_add(1)).map_err(|_|refused("Owned startup instance identity allocator exhausted"))?;let original_input=semio_framework_actor::RetainedTurnInput::borrow_original(cx)?;let mut state=owner.take().unwrap();let original_core=state.opening.take();let original_source=state.final_source.take();let artifact=state.artifact.take().unwrap();Ok(Some(OwnedGuestInstance{original_job_clock:cx.original_clock_binding().map(|binding|(binding,cx.clock_source())),artifact,actor:None,original_core:ManuallyDrop::new(original_core),original_source:ManuallyDrop::new(original_source),original_startup_input:Some(original_input),original_call:None,original_unit:None,original_host:state.host.take(),pending:None,original_receipt:None,poisoned:false,diagnostics:Vec::new(),context:0,next_resource:1,instance_id}))
 }
 pub fn close_original_actor_step(&self,owner:&mut Option<OwnedGuestInstance>,compiled:&OwnedCompiledGuest,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let Some(state)=owner.as_mut()else{return Ok(true)};
  if !self.advance_original_actor_close_step(state,compiled,cx)?{return Ok(false)}
  owner.take();
  Ok(true)
 }
 /// 📍️ Closes native instance custody in place and returns readiness to release its spent inline owner.
 pub fn advance_original_actor_close_step(&self,state:&mut OwnedGuestInstance,compiled:&OwnedCompiledGuest,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate_original_actor_retirement(state,compiled,cx)?;
  if state.original_unit.is_some(){self.close_owned_original_unit_call_step(state,cx)?;return Ok(false)}
  if state.original_call.is_some(){self.close_original_call_step(state,cx)?;return Ok(false)}
  if let Some(host)=state.original_host.as_mut(){if !host.close_step(cx)?{return Ok(false)}if !retirement_metadata(cx,size_of::<semio_plugin_interpreter_imports::OriginalHostState>())?{return Ok(false)}state.original_host.take();return Ok(false)}
  if let Some(core)=state.original_core.as_mut(){if !core.terminal_is_empty(){core.close_step(compiled.artifact.original_actor_module(),cx)?;return Ok(false)}}if !retirement_metadata(cx,size_of::<OwnedGuestInstance>())?{return Ok(false)}let parent=cx.original_source_parent()?;state.original_source.as_mut().unwrap().close_step(parent,cx)?;if !state.original_source.as_ref().unwrap().terminal_is_empty(){return Ok(false)}state.original_source.take();state.original_core.take();Ok(true)
 }
 pub fn validate_original_actor_retirement(&self,state:&OwnedGuestInstance,compiled:&OwnedCompiledGuest,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if !Arc::ptr_eq(&state.artifact,&compiled.artifact){return Err(refused("Owned instance close requires its retained compiled artifact witness").into())}state.original_source.as_ref().ok_or_else(||refused("Owned instance close requires its actual retained original source"))?.validate_retirement_context(cx)?;if cx.original_source_epoch().is_none_or(|epoch|state.original_startup_input.is_none_or(|input|epoch<input.epoch)){return Err(refused("Owned instance close cannot precede its actual final transfer input").into())}if state.actor.is_some()||state.pending.is_some()||state.original_receipt.is_some()||!state.diagnostics.is_empty(){return Err(refused("Owned instance close must first return its actual operation and diagnostic owners").into())}Ok(())}
}
impl OwnedActorStartup{
 pub fn validate_original_context(&self,compiled:&OwnedCompiledGuest,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{self.validate(compiled)?;self.opening.as_ref().ok_or_else(||refused("Owned startup has no retained original Core"))?.validate_original_context(compiled.artifact.original_actor_module(),cx)}
 fn validate(&self,compiled:&OwnedCompiledGuest)->Result<(),OriginalTurnFailure>{if self.witness!=Arc::as_ptr(&compiled.artifact)as usize{return Err(refused("Owned startup requires its same compiled artifact witness").into())}Ok(())}
 pub fn requires_execution(&self)->bool{matches!(self.phase,Phase::StartDriving|Phase::ChannelDriving)&&!self.opening.as_ref().is_some_and(|core|core.original_host_call_pending())&&!self.host.as_ref().is_some_and(|host|host.reply_pending())}
 pub fn ready(&self)->bool{self.phase==Phase::Ready}
 pub fn original_resources(&self)->Option<&CoreInstance>{self.ready().then(||self.opening.as_ref()?.resources()).flatten()}
 pub fn observed_channel(&self)->Option<u32>{self.channel}
 pub fn advance_step(&mut self,compiled:&OwnedCompiledGuest,cx:&mut StepContext<'_>,execution:Option<OriginalGuestExecutionBudget>)->Result<OwnedActorStartupCall,OriginalTurnFailure>{
  self.validate(compiled)?;if self.phase==Phase::Closing{return Err(refused("Owned startup cannot resume while its original owner closes").into())}if execution.is_some()!=self.requires_execution(){return Err(refused("Owned startup execution authorization must match its actual VM phase").into())}let module=compiled.artifact.original_actor_module();let opening=self.opening.as_mut().ok_or_else(||refused("Owned startup resources are absent"))?;opening.validate_original_context(module,cx)?;
  if matches!(self.phase,Phase::StartDriving|Phase::ChannelDriving)&&(opening.original_host_call_pending()||self.host.as_ref().is_some_and(|host|host.reply_pending())){let host=self.host.as_mut().ok_or_else(||refused("Owned startup has no retained original import owner"))?;semio_plugin_interpreter_imports::advance(host,opening,module,None,cx)?;return Ok(OwnedActorStartupCall{result:Ok(OwnedActorStartupStatus::Pending),execution:None})}
  if let Some(issued) = execution {
   let mut input = semio_framework_actor::RetainedTurnInput::borrow_original(cx)?;
   input.grant = cx.retained_grant();
   let execution = OriginalGuestExecutionBudget { input, fuel: issued.fuel, deadline_us: issued.deadline_us.min(cx.deadline_us()) };
   execution.validate_narrowing(issued)?;
   let call = opening.advance_scalar(module, execution, cx)?;
   let result = match call.result {
    Ok(CoreOriginalInvocationStatus::Complete) => {
     self.phase = if self.phase == Phase::StartDriving { Phase::StartClosing } else { Phase::ChannelParsing };
     Ok(OwnedActorStartupStatus::Pending)
    }
    Ok(CoreOriginalInvocationStatus::Host | CoreOriginalInvocationStatus::Pending) => Ok(OwnedActorStartupStatus::Pending),
    Ok(CoreOriginalInvocationStatus::Cancelled) => Ok(OwnedActorStartupStatus::Cancelled),
    Ok(CoreOriginalInvocationStatus::Deadline) => Ok(OwnedActorStartupStatus::Deadline),
    Err(failure) => Err(failure),
   };
   return Ok(OwnedActorStartupCall { result, execution: Some(call.execution) });
  }
  let status=if cx.is_cancelled(){OwnedActorStartupStatus::Cancelled}else if cx.deadline_exceeded(){OwnedActorStartupStatus::Deadline}else{match self.phase{
   Phase::Resources=>{
    match compiled.actor_preparation.as_deref(){
     Some(prepared)=>{if opening.advance_prepared(module,prepared,cx)?{self.phase=Phase::ChannelOpening;}}
     None=>{if opening.advance(module,cx)?{self.phase=Phase::StartOpening;}}
    }
    OwnedActorStartupStatus::Pending
   },
   Phase::StartOpening=>{if let Some(function)=module.original_start_function(){if opening.begin_function_step(module,function,&[],cx)?{self.phase=Phase::StartDriving}}else{self.phase=Phase::ChannelOpening}OwnedActorStartupStatus::Pending},
   Phase::StartClosing=>{if opening.close_invocation_step(module,cx)?{self.phase=Phase::ChannelOpening}OwnedActorStartupStatus::Pending},
   Phase::ChannelOpening=>{let function=match module.export(OwnedSemioExport::ChannelVersion.core_name()){Some(ExportKind::Function(function))=>*function,_=>return Err(refused("Owned startup requires its declared channel export").into())};if opening.begin_function_step(module,function,&[],cx)?{self.phase=Phase::ChannelDriving}OwnedActorStartupStatus::Pending},
   Phase::ChannelParsing=>{let packed=match opening.invocation_values(){Some([Value::I64(value)])=>*value as u64,_=>return Err(refused("Owned startup channel requires its actual packed scalar result").into())};let pointer=(packed as u32)as usize;let length=(packed>>32)as usize;let bytes=opening.resources().and_then(|core|core.memory(0)).and_then(|memory|pointer.checked_add(length).and_then(|end|memory.get(pointer..end))).ok_or_else(||refused("Owned startup channel exceeds its original memory"))?;if !metadata(cx,length)?{OwnedActorStartupStatus::Pending}else{let version=channel_integer(bytes)?;self.channel=Some(version);if version!=semio_os_kernel::CHANNEL_VERSION{OwnedActorStartupStatus::ChannelMismatch{expected:semio_os_kernel::CHANNEL_VERSION,observed:version}}else{self.phase=Phase::ChannelClosing;OwnedActorStartupStatus::Pending}}},
   Phase::ChannelClosing=>{if opening.close_invocation_step(module,cx)?{self.phase=Phase::Ready;OwnedActorStartupStatus::Ready}else{OwnedActorStartupStatus::Pending}},
   Phase::Ready=>OwnedActorStartupStatus::Ready,
   Phase::StartDriving|Phase::ChannelDriving|Phase::Closing=>unreachable!()
  }};Ok(OwnedActorStartupCall{result:Ok(status),execution:None})
 }
 pub fn terminal_is_empty(&self)->bool{self.artifact.is_none()&&self.opening.is_none()&&self.final_source.is_none()&&self.host.is_none()}
 pub fn close_step(&mut self,compiled:&OwnedCompiledGuest,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.terminal_is_empty(){return Ok(true)}self.validate(compiled)?;self.phase=Phase::Closing;if let Some(host)=self.host.as_mut(){self.opening.as_ref().unwrap().validate_original_context(compiled.artifact.original_actor_module(),cx)?;if !host.close_step(cx)?{return Ok(false)}if !retirement_metadata(cx,size_of::<semio_plugin_interpreter_imports::OriginalHostState>())?{return Ok(false)}self.host.take();return Ok(false)}if let Some(source)=self.final_source.as_mut(){let parent=cx.original_source_parent()?;source.close_step(parent,cx)?;if source.terminal_is_empty(){self.final_source.take();}return Ok(false)}if self.artifact.is_some(){self.opening.as_ref().unwrap().validate_original_context(compiled.artifact.original_actor_module(),cx)?;if retirement_metadata(cx,size_of::<Arc<OwnedSemioArtifact>>())?{self.artifact.take();}return Ok(false)}if let Some(opening)=self.opening.as_mut(){if opening.close_step(compiled.artifact.original_actor_module(),cx)?{self.opening.take();}}Ok(self.terminal_is_empty())
 }
}
impl Drop for OwnedActorStartup{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"Owned startup reached Drop before original storage/source closure or paid final transfer")}}
fn refused(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::UnsupportedOwner,message)}
fn metadata(cx:&mut StepContext<'_>,copy:usize)->Result<bool,OriginalTurnFailure>{let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth==0{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;cx.consume_fuel(1);Ok(true)}

/// 🔢️ Reads the owned guest channel as its original canonical JSON integer, refusing signs, leading zeros and u32 overflow.
fn channel_integer(bytes:&[u8])->Result<u32,ValueError>{let bytes=bytes.trim_ascii();if bytes.is_empty()||(bytes.len()>1&&bytes[0]==b'0'){return Err(refused("Owned startup channel is not its original JSON integer"))}bytes.iter().try_fold(0u32,|value,byte|{if !byte.is_ascii_digit(){return Err(refused("Owned startup channel is not its original JSON integer"))}value.checked_mul(10).and_then(|value|value.checked_add(u32::from(byte-b'0'))).ok_or_else(||refused("Owned startup channel exceeds its declared integer width"))})}

#[cfg(test)]
mod tests{
//! 🤝️ Actual whole owned ABI startup admits its borrowed channel and returns every physical and VM receipt.
use super::*;
use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
use semio_framework_value::RetainedCloneGrant;
fn clock()->Option<u64>{Some(1000)}
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:2_000_000,maximum_capacity_bytes:2_000_000,maximum_release_bytes:2_000_000,maximum_depth:64}}
fn observed<T>(run:impl FnOnce()->T)->(T,(usize,usize)){let(value,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(run);(value,(heap.requested_bytes,heap.released_bytes))}
fn core_bytes(component:&[u8])->&[u8]{assert_eq!(component[8],1);let mut pc=9;let mut length=0;let mut shift=0;loop{let byte=component[pc];pc+=1;length|=usize::from(byte&127)<<shift;shift+=7;if byte&128==0{break}}&component[pc..pc+length]}
/// 🌱️ Actual ABI startup reads its channel output from guest memory.
#[test]
fn original_owned_startup_admits_borrowed_channel_with_measured_vm_and_paid_final_close(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();assert_eq!(fixture["channelVersion"].as_u64().unwrap(),u64::from(semio_os_kernel::CHANNEL_VERSION));let bytes=super::super::owned_runtime_tests::owned_channel_guest(semio_os_kernel::CHANNEL_VERSION);let engine=wasmtime::Engine::default();let module=wasmtime::Module::new(&engine,core_bytes(&bytes)).unwrap();let mut store=wasmtime::Store::new(&engine,());let oracle=wasmtime::Instance::new(&mut store,&module,&[]).unwrap();let packed=oracle.get_typed_func::<(),i64>(&mut store,OwnedSemioExport::ChannelVersion.core_name()).unwrap().call(&mut store,()).unwrap()as u64;let memory=oracle.get_memory(&mut store,"memory").unwrap().data(&store);let pointer=packed as u32 as usize;let version: u32=serde_json::from_slice(&memory[pointer..pointer+(packed>>32)as usize]).unwrap();assert_eq!(version,semio_os_kernel::CHANNEL_VERSION);
 let runtime=OwnedRuntime::new(clock);let compiled=runtime.compile_component(&bytes).unwrap();let stock=grant();let mut caller=OriginalJobFixtureCaller::admit(OperationId(71),Generation(3),stock,clock,100000,100000);let mut epoch=1;let(owner,heap)=observed(||caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;runtime.begin_actor_startup(&compiled,cx)}).unwrap());assert_eq!(heap,(0,0));let mut owner=owner.unwrap();let mut born=0;let mut released=0;let mut execution=0;let mut turns=0;
 while !owner.ready(){epoch+=1;assert!(epoch<=1000,"[startup] owner not ready after 1000 turns of one guest fuel each: no startup progress");let(call,heap)=observed(||caller.turn(RetainedCloneGrant{maximum_copy_bytes:1024,..stock},|cx|{cx.bind_original_source_epoch(epoch)?;let original_input=semio_framework_actor::RetainedTurnInput::borrow_original(cx)?;let budget=owner.requires_execution().then(||OriginalGuestExecutionBudget{input:original_input,fuel:1,deadline_us:cx.deadline_us()});owner.advance_step(&compiled,cx,budget)}).unwrap());assert_eq!((caller.receipt().retained_capacity_bytes,caller.receipt().released_bytes),heap);born+=heap.0;released+=heap.1;if let Some(receipt)=call.execution{assert!(receipt.spent_fuel.is_some_and(|fuel|fuel<=1));execution+=receipt.spent_fuel.unwrap();}assert!(matches!(call.result.unwrap(),OwnedActorStartupStatus::Pending|OwnedActorStartupStatus::Ready));turns+=1;assert!(turns<150)}assert_eq!(execution,fixture["expectedInstructions"].as_u64().unwrap());assert_eq!(owner.observed_channel(),Some(version));let pointer=owner.original_resources().unwrap().memory(0).unwrap().as_ptr();assert!(!pointer.is_null());caller.cancel().cancel_now();for _ in 0..80{if owner.terminal_is_empty(){break}epoch+=1;let(_,heap)=observed(||caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;owner.close_step(&compiled,cx)}).unwrap());assert_eq!((caller.receipt().retained_capacity_bytes,caller.receipt().released_bytes),heap);released+=heap.1;}assert!(owner.terminal_is_empty());assert_eq!(born,released);assert_eq!(observed(||drop(owner)).1,(0,0));caller.retire(stock);
}

/// 📤️ Final storage retains its Core and Source through paid close.
#[test]
fn original_owned_startup_final_transfer_preserves_same_core_and_paid_source(){
 let bytes=super::super::owned_runtime_tests::owned_channel_guest(semio_os_kernel::CHANNEL_VERSION);let runtime=OwnedRuntime::new(clock);let compiled=runtime.compile_component(&bytes).unwrap();let stock=grant();let mut caller=OriginalJobFixtureCaller::admit(OperationId(71),Generation(3),stock,clock,100000,100000);let mut epoch=1;let mut owner=caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;runtime.begin_actor_startup(&compiled,cx)}).unwrap();let mut born=0;let mut released=0;for _ in 0..150{if owner.as_ref().unwrap().ready(){break}epoch+=1;let(_,heap)=observed(||caller.turn(RetainedCloneGrant{maximum_copy_bytes:1024,..stock},|cx|{cx.bind_original_source_epoch(epoch)?;let owner=owner.as_mut().unwrap();let original_input=semio_framework_actor::RetainedTurnInput::borrow_original(cx)?;let execution=owner.requires_execution().then(||OriginalGuestExecutionBudget{input:original_input,fuel:1,deadline_us:cx.deadline_us()});let call=owner.advance_step(&compiled,cx,execution)?;call.result?;Ok(())}).unwrap());assert_eq!((caller.receipt().retained_capacity_bytes,caller.receipt().released_bytes),heap);born+=heap.0;released+=heap.1;}assert!(owner.as_ref().unwrap().ready());let original_pointer=owner.as_ref().unwrap().original_resources().unwrap().memory(0).unwrap().as_ptr();epoch+=1;assert!(caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;runtime.take_actor_startup_step(&mut owner,&compiled,semio_framework_actor::RetainedTurnInput::borrow_original(cx)?,cx)}).unwrap().is_none());assert!(owner.as_ref().unwrap().final_source.is_some());epoch+=1;let(taken,heap)=observed(||caller.turn(RetainedCloneGrant{maximum_copy_bytes:0,..stock},|cx|{cx.bind_original_source_epoch(epoch)?;runtime.take_actor_startup_step(&mut owner,&compiled,semio_framework_actor::RetainedTurnInput::borrow_original(cx)?,cx)}).unwrap());assert!(taken.is_none());assert_eq!(heap,(0,0));assert_eq!(caller.receipt(),Default::default());assert_eq!(owner.as_ref().unwrap().original_resources().unwrap().memory(0).unwrap().as_ptr(),original_pointer);epoch+=1;let(taken,heap)=observed(||caller.turn(RetainedCloneGrant{maximum_copy_bytes:4096,..stock},|cx|{cx.bind_original_source_epoch(epoch)?;runtime.take_actor_startup_step(&mut owner,&compiled,semio_framework_actor::RetainedTurnInput::borrow_original(cx)?,cx)}).unwrap());assert_eq!(heap,(0,0));let mut instance=Some(taken.unwrap());assert!(owner.is_none());assert_eq!(caller.receipt().copied_bytes,size_of::<OwnedGuestInstance>());assert_eq!(instance.as_ref().unwrap().original_startup_input().unwrap().epoch,epoch);assert_eq!(instance.as_mut().unwrap().original_core_mut().unwrap().1.resources().unwrap().memory(0).unwrap().as_ptr(),original_pointer);assert!(instance.as_ref().unwrap().actor.is_none());let mut foreign=OriginalJobFixtureCaller::admit(OperationId(71),Generation(3),stock,clock,100000,100000);let(result,heap)=observed(||foreign.turn(stock,|cx|{cx.bind_original_source_epoch(epoch+1)?;runtime.close_original_actor_step(&mut instance,&compiled,cx)}));assert!(result.is_err());assert_eq!(heap,(0,0));assert!(instance.is_some());foreign.retire(stock);caller.cancel().cancel_now();for _ in 0..100{if instance.is_none(){break}epoch+=1;let(_,heap)=observed(||caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;runtime.close_original_actor_step(&mut instance,&compiled,cx)}).unwrap());assert_eq!((caller.receipt().retained_capacity_bytes,caller.receipt().released_bytes),heap);released+=heap.1;}assert!(instance.is_none());assert_eq!(born,released);caller.retire(stock);
}

}

fn retirement_metadata(cx:&mut StepContext<'_>,copy:usize)->Result<bool,OriginalTurnFailure>{let grant=cx.retained_grant();if cx.retirement_should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth==0{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;cx.consume_fuel(1);Ok(true)}

#[cfg(test)]
mod host_clock_tests{
 use super::*;
 use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
 use semio_framework_value::RetainedCloneGrant;
 fn clock()->Option<u64>{Some(1000)}
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:2_000_000,maximum_capacity_bytes:2_000_000,maximum_release_bytes:2_000_000,maximum_depth:64}}
 /// 🕰️ Owned startup services its clock and retires measured backing.
 #[test]
 fn original_startup_host_clock_uses_actual_binding_and_paid_import_reply(){
  let fixture:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let row=&fixture["clockImport"];assert_eq!(clock(),Some(row["clockMicroseconds"].as_u64().unwrap()));let stock=grant();let mut caller=OriginalJobFixtureCaller::admit(OperationId(71),Generation(3),stock,clock,1000000,1000000);let bytes=crate::channel_fixture::owned_clock_guest(semio_os_kernel::CHANNEL_VERSION,caller.original_clock_binding());let runtime=OwnedRuntime::new(clock);let compiled=runtime.compile_component(&bytes).unwrap();let mut epoch=1;let mut owner=caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;runtime.begin_actor_startup(&compiled,cx)}).unwrap().unwrap();let mut born=0;let mut released=0;let mut vm=0;
  for _ in 0..250{if owner.ready(){break}epoch+=1;let(call,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(RetainedCloneGrant{maximum_copy_bytes:4096,..stock},|cx|{cx.bind_original_source_epoch(epoch)?;let input=semio_framework_actor::RetainedTurnInput::borrow_original(cx)?;let execution=owner.requires_execution().then(||OriginalGuestExecutionBudget{input,fuel:1,deadline_us:cx.deadline_us()});owner.advance_step(&compiled,cx,execution)}).unwrap());assert_eq!((caller.receipt().retained_capacity_bytes,caller.receipt().released_bytes),(heap.requested_bytes,heap.released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;if let Some(execution)=call.execution{vm+=execution.spent_fuel.unwrap()}assert!(matches!(call.result.unwrap(),OwnedActorStartupStatus::Pending|OwnedActorStartupStatus::Ready));}
  assert!(owner.ready());assert_eq!(vm,row["expectedInstructions"].as_u64().unwrap());let pointer=row["pointer"].as_u64().unwrap()as usize;let actual=&owner.original_resources().unwrap().memory(0).unwrap()[pointer..pointer+16];let expected:Vec<u8>=row["expectedHex"].as_str().unwrap().as_bytes().chunks_exact(2).map(|pair|u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect();assert_eq!(actual,expected.as_slice());caller.cancel().cancel_now();
  for _ in 0..200{if owner.terminal_is_empty(){break}epoch+=1;let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(stock,|cx|{cx.bind_original_source_epoch(epoch)?;owner.close_step(&compiled,cx)}).unwrap());assert_eq!((caller.receipt().retained_capacity_bytes,caller.receipt().released_bytes),(heap.requested_bytes,heap.released_bytes));released+=heap.released_bytes;}assert!(owner.terminal_is_empty());assert_eq!(born,released);caller.retire(stock);
 }

}

#[cfg(test)]
#[path="🧪️tests/source-clock-reply.rs"]
mod source_clock_reply_tests;
