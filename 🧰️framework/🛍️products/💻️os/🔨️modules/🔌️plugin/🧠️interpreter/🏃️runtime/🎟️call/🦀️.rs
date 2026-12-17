//! 🎟️ Guest calls borrow the existing paid Core and authentic physical context throughout their retained machine phases.
use super::{OwnedRuntime,OwnedGuestInstance};
use semio_plugin_interpreter::{OwnedSemioExport,ExportKind,Value};
use semio_plugin_interpreter_instance::{CoreOriginalInvocationStatus};
use semio_framework_actor::{RetainedTurnInput,OriginalGuestExecutionBudget,OriginalGuestExecutionReceipt};
use semio_framework_job::{StepContext,OriginalTurnFailure};
use semio_framework_value::{RetainedCloneProgress,ValueError,ValueRefusalKind};
use std::mem::size_of;
#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase{Opening,Driving,Capturing,Closing,Ready,Aborting}
/// 🪢️ The inline call frontier keeps its exact original input and arguments until its actual machine is funded closed.
pub struct OwnedOriginalCall{export:OwnedSemioExport,arguments:[Value;OwnedSemioExport::MAX_SCALAR_ARGUMENTS],count:usize,input:RetainedTurnInput,phase:Phase,result:Option<Value>,retirement:bool,unit_retirement_epoch:Option<u64>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OwnedOriginalCallStatus{Pending,Ready,Cancelled,Deadline}
pub struct OwnedOriginalCallProgress{pub result:Result<OwnedOriginalCallStatus,OriginalTurnFailure>,pub execution:Option<OriginalGuestExecutionReceipt>}
#[derive(Clone,Copy)]
pub struct OwnedOriginalCallResult{pub input:RetainedTurnInput,pub value:Option<Value>}
/// 🧊️ Only the actual Ready acknowledgment call can seal its return-frame identity.
pub struct OwnedActorFailureAckFrame{instance:usize,source:semio_framework_job::OriginalSourceBinding,reference:semio_framework_actor::ActorFailureCallReference,pointer:u32,length:u32,address:usize}
/// ✅️ The exact actual deallocator return seals this same-instance cleanup capability.
pub struct OwnedActorFailureAcknowledged{instance:usize,source:semio_framework_job::OriginalSourceBinding,reference:semio_framework_actor::ActorFailureCallReference,address:usize,length:u32}
impl OwnedActorFailureAcknowledged{pub fn matches_header(&self,address:usize,length:usize)->bool{self.address==address&&self.length as usize==length}pub fn reference(&self)->semio_framework_actor::ActorFailureCallReference{self.reference}pub fn proves(&self,state:&OwnedGuestInstance,cx:&StepContext<'_>)->bool{self.instance==state as*const OwnedGuestInstance as usize&&self.source.matches(cx)}}
pub(super) fn ack_metadata(cx:&mut StepContext<'_>,items:usize,bytes:usize)->Result<bool,OriginalTurnFailure>{let grant=cx.retained_grant();if cx.retirement_should_yield()||grant.maximum_items<items||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0||cx.fuel_remaining()<items as u64{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:items,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(items as u64);Ok(true)}
impl OwnedGuestInstance{
 pub fn original_call_requires_execution(&self)->bool{self.original_call.as_ref().is_some_and(|owner|owner.phase==Phase::Driving)&&!self.original_core.as_ref().is_some_and(|core|core.original_host_call_pending()||core.invocation_values().is_some())&&!self.original_host.as_ref().is_some_and(|host|host.reply_pending())}
 pub(super) fn original_call_has_result(&self)->bool{
  self.original_call.as_ref().is_some_and(|owner|matches!(owner.phase,Phase::Capturing|Phase::Closing|Phase::Ready)||owner.phase==Phase::Driving&&self.original_core.as_ref().is_some_and(|core|core.invocation_values().is_some()))
 }
 pub fn original_call_is_pending(&self)->bool{self.original_call.is_some()}
}
impl OwnedRuntime{
 /// 📒️ Reads this instance's retained ledger by category.
 pub fn original_retained_ledger(&self,state:&OwnedGuestInstance)->Option<[u64;20]>{state.original_core.as_ref().map(|core|core.retained_ledger_snapshot())}
 /// 🧮️ Quotes only a returned callee held by this Source-owned Core.
 pub fn original_returned_frame_demand(&self,state:&OwnedGuestInstance,cx:&StepContext<'_>)->Result<Option<semio_framework_value::RetirementDemand>,OriginalTurnFailure>{
  let core=state.original_core.as_ref().ok_or_else(||refused("original guest call has no actual paid Core"))?;
  core.returned_frame_demand(state.artifact.original_actor_module(),cx)
 }
 /// 🧾️ Reads the actual frozen SAF1 bytes before any acknowledgment-header deallocation.
 pub fn capture_actor_failure_ack_step(&self,state:&OwnedGuestInstance,out:&mut Option<OwnedActorFailureAckFrame>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{validate(state,cx)?;if out.is_some(){return Err(refused("acknowledgment frame is already captured").into())}let call=state.original_call.as_ref().ok_or_else(||refused("acknowledgment call is absent"))?;if call.phase!=Phase::Ready||call.export!=OwnedSemioExport::AcknowledgeActorFailure{return Err(refused("acknowledgment requires its actual Ready export").into())}let Some(Value::I64(word))=call.result else{return Err(refused("acknowledgment is not an actual header").into())};let semio_plugin_guest_contract::operation_authority::owned_result::OwnedReturn::Bytes{pointer,length}=semio_plugin_guest_contract::operation_authority::owned_result::decode(word as u64)?else{return Err(refused("acknowledgment lacks its framed result").into())};let bytes=super::original_unit::extent(state,super::original_unit::memory_index(state)?,pointer,length as usize)?;let(frame,_)=semio_plugin_guest_contract::original_actor_context::ActorFailureFixedReceipt::read(bytes)?;if call.count!=21{return Err(refused("acknowledgment has another scalar extent").into())}let mut words=[0;semio_framework_actor::OriginalJobBudget::SCALAR_ARGUMENT_COUNT];for(index,value)in call.arguments[2..call.count].iter().enumerate(){let Value::I64(value)=value else{return Err(refused("acknowledgment scope has another scalar type").into())};words[index]=*value as u64;}let budget=semio_framework_actor::OriginalJobBudget::from_scalar_arguments(words)?;super::original_unit::validate_budget(budget,cx)?;if frame.input!=budget.input||!frame.spent.fits(budget.retained_policy)||frame.work_units_spent>budget.fuel{return Err(refused("acknowledgment changed its actual issued scope").into())}if frame.refusal.is_some()||!matches!(frame.status,semio_plugin_guest_contract::original_actor_context::ActorFailureStatus::Acknowledge{acknowledged:true})||call.arguments.get(0)!=Some(&Value::I64(frame.reference.failed_epoch as i64))||call.arguments.get(1)!=Some(&Value::I64(frame.reference.call_kind.tag()as i64)){return Err(refused("acknowledgment changed its exact original call reference").into())}if !ack_metadata(cx,1,size_of::<Option<OwnedActorFailureAckFrame>>())?{return Ok(false)}*out=Some(OwnedActorFailureAckFrame{instance:state as*const OwnedGuestInstance as usize,source:semio_framework_job::OriginalSourceBinding::borrow(cx),reference:frame.reference,pointer,length,address:bytes.as_ptr()as usize});Ok(true)}
 /// 📤️ Both opaque records remain in their preborn slots until the actual same-range Deallocate Ready.
 pub fn finish_actor_failure_ack_step(&self,state:&OwnedGuestInstance,frame:&mut Option<OwnedActorFailureAckFrame>,out:&mut Option<OwnedActorFailureAcknowledged>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{validate(state,cx)?;let proof=frame.as_ref().ok_or_else(||refused("acknowledgment frame is absent"))?;let call=state.original_call.as_ref().ok_or_else(||refused("acknowledgment deallocator is absent"))?;if out.is_some()||proof.instance!=state as*const OwnedGuestInstance as usize||!proof.source.matches(cx)||call.phase!=Phase::Ready||call.export!=OwnedSemioExport::Deallocate||call.result.is_some()||call.count!=2||call.arguments[0]!=Value::I32(proof.pointer as i32)||call.arguments[1]!=Value::I32(proof.length as i32){return Err(refused("acknowledgment handback differs from its actual same-instance deallocator").into())}if !ack_metadata(cx,2,size_of::<Option<OwnedActorFailureAckFrame>>()+size_of::<Option<OwnedActorFailureAcknowledged>>())?{return Ok(false)}let proof=frame.take().unwrap();*out=Some(OwnedActorFailureAcknowledged{instance:proof.instance,source:proof.source,reference:proof.reference,address:proof.address,length:proof.length});Ok(true)}
 /// 🧭️ Reveals only the actual export of the same Source-validated Ready scalar frontier.
 pub fn original_call_export(&self,state:&OwnedGuestInstance,cx:&StepContext<'_>)->Result<Option<OwnedSemioExport>,OriginalTurnFailure>{validate(state,cx)?;Ok(state.original_call.as_ref().filter(|call|call.phase==Phase::Ready).map(|call|call.export))}
 pub fn original_deallocate_returned(&self,state:&OwnedGuestInstance,cx:&StepContext<'_>)->Result<Option<(usize,usize)>,OriginalTurnFailure>{validate(state,cx)?;let o=state.original_call.as_ref().ok_or_else(||refused("deallocator absent"))?;if o.phase!=Phase::Ready{return Ok(None)}if !super::original_unit::failure_service_allowed(state,o.export,&o.arguments[..o.count])||o.export!=OwnedSemioExport::Deallocate||o.result.is_some(){return Err(refused("deallocator result invalid").into())}let(Value::I32(p),Value::I32(n))=(o.arguments[0],o.arguments[1])else{return Err(refused("deallocator arguments invalid").into())};let b=super::original_unit::extent(state,super::original_unit::memory_index(state)?,p as u32,n as u32 as usize)?;Ok(Some((b.as_ptr()as usize,b.len())))}
 /// 📖️ Borrows exact frozen bytes before choosing Source-ready escrow or pre-Source bootstrap grammar.
 pub fn with_original_scalar_header(&self,state:&OwnedGuestInstance,cx:&mut StepContext<'_>,receive:impl FnOnce(OwnedSemioExport,&[u8],&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{
  use semio_plugin_guest_contract::operation_authority::owned_result::{decode,OwnedReturn};
  validate(state,cx)?;
  let owner=state.original_call.as_ref().ok_or_else(||refused("scalar result is absent"))?;
  if !super::original_unit::failure_service_allowed(state,owner.export,&owner.arguments[..owner.count])||owner.phase!=Phase::Ready{return Ok(false)}
  let Some(Value::I64(word))=owner.result else{return Err(refused("scalar header is not an actual byte result").into())};
  let (pointer,length)=match decode(word as u64)?{
   OwnedReturn::Bytes{pointer,length}=>(pointer,length),
   OwnedReturn::Refusal(kind)=>{
    if std::env::var_os("SEMIO_MCP_POLL_TRACE").is_some_and(|enabled|enabled=="1")&&!state.diagnostics().is_empty(){
     let bytes=state.diagnostics();
     eprintln!("guest refusal {kind:?} diagnostics={:?}",String::from_utf8_lossy(&bytes[bytes.len().saturating_sub(2048)..]));
    }
    let message=match owner.export{
     OwnedSemioExport::AdmitActorContext=>"guest refused actor context admission before framing its header",
     OwnedSemioExport::CloseActorContext=>"guest refused actor context retirement before framing its header",
     OwnedSemioExport::Poll=>"guest refused the poll call before framing its header",
     OwnedSemioExport::CloseActorOutput=>"guest refused output retirement before framing its header",
     _=>"guest refused the scalar call before framing its header"
    };
    return Err(ValueError::literal(kind,message).into())
   }
  };
  let memory=super::original_unit::memory_index(state)?;
  let bytes=super::original_unit::extent(state,memory,pointer,length as usize)?;
  receive(owner.export,bytes,cx)?;
  Ok(true)
 }
 /// 🪙️ Borrows only the escrow named by an actual frozen scalar result.
 pub fn with_original_scalar_escrow(&self,state:&OwnedGuestInstance,cx:&mut StepContext<'_>,receive:impl FnOnce(&[u8],&[u8],&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{
  use OwnedSemioExport::*;validate(state,cx)?;let owner=state.original_call.as_ref().ok_or_else(||refused("scalar result is absent"))?;if (state.original_unit.is_some()&&!super::original_unit::failed_input_serves(state,owner.export))||owner.phase!=Phase::Ready||!matches!(owner.export,AdmitActorContext|CloseActorContext|Poll|CloseActorOutput|StartJob|StepJob|ReadJobOutput|AcknowledgeJobOutput|CancelJob|CloseJobs|PublishActorFailure|ReadActorFailure|AcknowledgeActorFailure|AcknowledgeJobOutputChunk|AcknowledgeActorFailureChunk){return Err(refused("scalar result is not frozen").into())}let Some(Value::I64(word))=owner.result else{return Err(refused("scalar result is not a word").into())};let memory=match state.artifact.original_actor_module().export("memory"){Some(ExportKind::Memory(index))=>*index,_=>return Err(refused("guest memory is absent").into())};let data=state.original_memory(memory).ok_or_else(||refused("guest memory is absent"))?;let(raw,bytes)=semio_plugin_guest_contract::original_actor_context::borrowed_scalar_escrow(data,word as u64)?;receive(raw,bytes,cx)?;Ok(true)
 }
 /// 🧹️ Identifies an unfinished ordinary scalar that must be aborted to retire its original Core.
 pub fn original_scalar_must_abort(&self,state:&OwnedGuestInstance,cx:&StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  validate(state,cx)?;
  Ok(state.original_call.as_ref().is_some_and(|owner|!owner.retirement&&!owner.export.is_original_retirement())&&!state.original_call_has_result())
 }
 /// 🎟️ Converts only an actual cleanup export to its same Source retirement loan before VM credit is issued.
 pub fn prepare_original_call_retirement_step(&self,state:&mut OwnedGuestInstance,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{validate(state,cx)?;if !cx.original_retirement_active(){return Err(refused("original cleanup requires its authenticated retirement loan").into())}let owner=state.original_call.as_mut().ok_or_else(||refused("original cleanup has no retained call"))?;if owner.retirement{return Ok(true)}if !owner.export.is_original_retirement(){return Err(refused("original retirement cannot resume a semantic export").into())}if !retirement_metadata(cx,size_of::<bool>())?{return Ok(false)}owner.retirement=true;Ok(true)}
 /// 👁️ A taken scalar result lends only its actual exported memory while its original Source remains bound.
 pub fn with_original_memory_bytes(&self,state:&OwnedGuestInstance,pointer:u32,length:usize,cx:&mut StepContext<'_>,receive:impl FnOnce(&[u8],&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<(),OriginalTurnFailure>{validate(state,cx)?;if state.original_call.is_some()||(state.original_unit.is_some()&&!super::original_unit::service_range(state,pointer,length)){return Err(refused("scalar output memory remains owned by an outstanding call frontier").into())}let memory=match state.artifact.original_actor_module().export("memory"){Some(ExportKind::Memory(memory))=>*memory,_=>return Err(refused("scalar result has no actual exported memory").into())};let bytes=state.original_memory(memory).ok_or_else(||refused("scalar result exported memory is absent"))?;let start=pointer as usize;let end=start.checked_add(length).filter(|end|*end<=bytes.len()).ok_or_else(||refused("scalar result exceeds its actual exported memory"))?;receive(&bytes[start..end],cx)}
 pub fn begin_original_call_step(&self,state:&mut OwnedGuestInstance,export:OwnedSemioExport,arguments:&[Value],cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.begin_original_call_inner(state,export,arguments,None,cx)}
 pub(super) fn begin_original_unit_scalar_step(&self,state:&mut OwnedGuestInstance,export:OwnedSemioExport,arguments:&[Value],continuation:super::original_unit::UnitContinuation<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.begin_original_call_inner(state,export,arguments,Some(continuation),cx)}
 fn begin_original_call_inner(&self,state:&mut OwnedGuestInstance,export:OwnedSemioExport,arguments:&[Value],continuation:Option<super::original_unit::UnitContinuation<'_>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  validate(state,cx)?;if !std::ptr::fn_addr_eq(self.original_clock,cx.clock_source()){return Err(refused("original guest call requires its actual embedding clock").into())}if state.poisoned{return Err(refused("original guest call requires a usable retained instance").into())}if !super::original_unit::failure_service_allowed(state,export,arguments){return Err(refused("original scalar call cannot cross a retained byte-unit frontier").into())}if state.original_call.is_some(){return Err(refused("original guest call still owns its preceding machine").into())}if arguments.len()>OwnedSemioExport::MAX_SCALAR_ARGUMENTS{return Err(refused("original guest call exceeds its declared inline argument extent").into())}let retirement=cx.original_retirement_active();let unit_retirement_epoch=if retirement&&!export.is_original_retirement(){
   Some(continuation.and_then(|proof|proof.retirement_receipt_epoch(export,arguments,cx)).ok_or_else(||refused("original retirement cannot admit a semantic export"))?)
  }else{None};if (cx.is_cancelled()&&!retirement)||!(if retirement{retirement_metadata(cx,size_of::<OwnedOriginalCall>())?}else{metadata(cx,size_of::<OwnedOriginalCall>())?}){return Ok(false)}let mut values=[Value::I64(0);OwnedSemioExport::MAX_SCALAR_ARGUMENTS];values[..arguments.len()].copy_from_slice(arguments);let input=RetainedTurnInput::borrow_original(cx)?;state.original_call=Some(OwnedOriginalCall{export,arguments:values,count:arguments.len(),input,phase:Phase::Opening,result:None,retirement,unit_retirement_epoch});Ok(true)
 }
 pub fn advance_original_call_step(&self,state:&mut OwnedGuestInstance,execution:Option<OriginalGuestExecutionBudget>,cx:&mut StepContext<'_>)->Result<OwnedOriginalCallProgress,OriginalTurnFailure>{self.advance_original_call_step_with_host(state,execution,None,cx)}
 pub fn advance_original_call_step_receiving(&self,state:&mut OwnedGuestInstance,execution:Option<OriginalGuestExecutionBudget>,receiver:&mut dyn super::OriginalOperationReceiving,cx:&mut StepContext<'_>)->Result<OwnedOriginalCallProgress,OriginalTurnFailure>{self.advance_original_call_step_with_host(state,execution,Some(receiver),cx)}
 fn advance_original_call_step_with_host(&self,state:&mut OwnedGuestInstance,execution:Option<OriginalGuestExecutionBudget>,receiver:Option<&mut dyn super::OriginalOperationReceiving>,cx:&mut StepContext<'_>)->Result<OwnedOriginalCallProgress,OriginalTurnFailure>{
  validate(state,cx)?;let retirement=cx.original_retirement_active();let completed=state.original_call_has_result();{let owner=state.original_call.as_mut().ok_or_else(||refused("original guest call has no admitted frontier"))?;if retirement&&!owner.retirement{
    if owner.export.is_original_retirement(){
     if execution.is_some(){return Err(refused("original cleanup metadata must settle before VM authorization").into())}
     if !retirement_metadata(cx,size_of::<bool>())?{return Ok(OwnedOriginalCallProgress{result:Ok(OwnedOriginalCallStatus::Pending),execution:None})}
     owner.retirement=true;
    }else if !completed||execution.is_some(){
     return Err(refused("original retirement cannot resume a semantic export").into());
    }
   }if owner.retirement&&!retirement{return Err(refused("original cleanup requires its authenticated retirement loan").into())}}if state.original_call.as_ref().is_some_and(|owner|owner.phase==Phase::Driving)&&(state.original_core.as_ref().is_some_and(|core|core.original_host_call_pending())||state.original_host.as_ref().is_some_and(|host|host.reply_pending())){if execution.is_some(){return Err(refused("original host reply cannot borrow another VM execution budget").into())}let host=state.original_host.as_mut().ok_or_else(||refused("original guest has no retained host import owner"))?;semio_plugin_interpreter_imports::advance(host,state.original_core.as_mut().unwrap(),state.artifact.original_actor_module(),receiver,cx)?;return Ok(OwnedOriginalCallProgress{result:Ok(OwnedOriginalCallStatus::Pending),execution:None})}let owner=state.original_call.as_mut().ok_or_else(||refused("original guest call has no admitted frontier"))?;if owner.phase==Phase::Aborting{return Err(refused("original guest call cannot resume during its actual cleanup").into())}if execution.is_some()!=(owner.phase==Phase::Driving&&!completed){return Err(refused("original guest execution authorization differs from its actual machine phase").into())}let module=state.artifact.original_actor_module();let core=state.original_core.as_mut().unwrap();
  if let Some(issued)=execution{
   let mut input=RetainedTurnInput::borrow_original(cx)?;
   input.grant=cx.retained_grant();
   let execution=OriginalGuestExecutionBudget{input,deadline_us:cx.deadline_us(),..issued};
   execution.validate_narrowing(issued)?;
   let call=match core.advance_scalar(module,execution,cx){
    Ok(call)=>call,
    Err(error)=>return Ok(OwnedOriginalCallProgress{result:Err(error),execution:Some(OriginalGuestExecutionReceipt{budget:execution,spent_fuel:Some(0),submitted:false})})
   };
   let result=(||match call.result{
    Ok(CoreOriginalInvocationStatus::Complete)=>{if (if owner.retirement{retirement_metadata(cx,size_of::<Phase>())?}else{metadata(cx,size_of::<Phase>())?}){owner.phase=Phase::Capturing;}Ok(OwnedOriginalCallStatus::Pending)},
    Ok(CoreOriginalInvocationStatus::Host|CoreOriginalInvocationStatus::Pending)=>Ok(OwnedOriginalCallStatus::Pending),
    Ok(CoreOriginalInvocationStatus::Cancelled)=>Ok(OwnedOriginalCallStatus::Cancelled),
    Ok(CoreOriginalInvocationStatus::Deadline)=>Ok(OwnedOriginalCallStatus::Deadline),
    Err(failure)=>Err(failure)
   })();
   return Ok(OwnedOriginalCallProgress{result,execution:Some(call.execution)})
  }
  let status=if cx.is_cancelled()&&!retirement{OwnedOriginalCallStatus::Cancelled}else if cx.deadline_exceeded()&&!retirement{OwnedOriginalCallStatus::Deadline}else{match owner.phase{
   Phase::Opening=>{let function=match module.export(owner.export.core_name()){Some(ExportKind::Function(function))=>*function,_=>return Err(refused("original guest call has no actual defined export").into())};if !core.resources().is_some_and(|core|core.active()){let arguments=&owner.arguments[..owner.count];if let Some(epoch)=owner.unit_retirement_epoch{core.begin_input_retirement_step(module,&self.input_retirement,epoch,arguments,cx)?;}else{core.begin_function_step(module,function,arguments,cx)?;}}else if (if retirement{retirement_metadata(cx,size_of::<Phase>())?}else{metadata(cx,size_of::<Phase>())?}){owner.phase=Phase::Driving;}OwnedOriginalCallStatus::Pending},
   Phase::Driving if completed=>{if (if retirement{retirement_metadata(cx,size_of::<Phase>())?}else{metadata(cx,size_of::<Phase>())?}){owner.phase=Phase::Capturing;}OwnedOriginalCallStatus::Pending},
   Phase::Capturing=>{let value=match core.invocation_values(){Some([])=>None,Some([value])=>Some(*value),_=>return Err(refused("original guest call requires its declared scalar result extent").into())};if (if retirement{retirement_metadata(cx,size_of::<Option<Value>>()+size_of::<Phase>())?}else{metadata(cx,size_of::<Option<Value>>()+size_of::<Phase>())?}){owner.result=value;owner.phase=Phase::Closing;}OwnedOriginalCallStatus::Pending},
   Phase::Closing=>{if core.close_invocation_step(module,cx)?&&(if retirement{retirement_metadata(cx,size_of::<Phase>())?}else{metadata(cx,size_of::<Phase>())?}){owner.phase=Phase::Ready;OwnedOriginalCallStatus::Ready}else{OwnedOriginalCallStatus::Pending}},
   Phase::Ready=>OwnedOriginalCallStatus::Ready,
   Phase::Driving|Phase::Aborting=>unreachable!()
  }};Ok(OwnedOriginalCallProgress{result:Ok(status),execution:None})
 }
 /// 📥️ The actual Ready result moves only into its funded preborn recipient slot.
 pub fn take_original_call_result_into_step(&self,state:&mut OwnedGuestInstance,out:&mut Option<OwnedOriginalCallResult>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{validate(state,cx)?;if out.is_some(){return Err(refused("original scalar recipient is occupied").into())}let owner=state.original_call.as_ref().ok_or_else(||refused("original guest result has no retained call"))?;if owner.retirement&&!cx.original_retirement_active(){return Err(refused("original cleanup result requires its retirement loan").into())}if owner.phase!=Phase::Ready{return Ok(false)}let service=super::original_unit::service_result(state,owner.export,owner.result)?;let bytes=size_of::<Option<OwnedOriginalCall>>()+size_of::<Option<OwnedOriginalCallResult>>()+if service.is_some(){size_of::<Option<(OwnedSemioExport,u32,u32)>>()}else{0};if !ack_metadata(cx,2+usize::from(service.is_some()),bytes)?{return Ok(false)}let owner=state.original_call.take().unwrap();if let Some(service)=service{super::original_unit::record_service_result(state,service);}*out=Some(OwnedOriginalCallResult{input:owner.input,value:owner.result});Ok(true)}
 pub fn close_original_call_step(&self,state:&mut OwnedGuestInstance,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if state.original_call.is_none(){return Ok(true)}validate(state,cx)?;let owner=state.original_call.as_mut().unwrap();if owner.phase!=Phase::Aborting{if !retirement_metadata(cx,size_of::<Phase>())?{return Ok(false)}owner.phase=Phase::Aborting;}if !state.original_core.as_mut().unwrap().close_invocation_step(state.artifact.original_actor_module(),cx)?{return Ok(false)}if !retirement_metadata(cx,size_of::<OwnedOriginalCall>())?{return Ok(false)}state.original_call.take();Ok(true)
 }
}
pub(super) fn validate(state:&OwnedGuestInstance,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{state.original_source.as_ref().ok_or_else(||refused("original guest call requires its retained genuine source"))?.validate_context(cx)?;let epoch=cx.original_source_epoch().ok_or_else(||refused("original guest call requires its actual issued epoch"))?;let input=state.original_startup_input.ok_or_else(||refused("original guest call requires its actual final startup input"))?;if epoch<input.epoch||state.original_call.as_ref().is_some_and(|owner|epoch<owner.input.epoch){return Err(refused("original guest call precedes its actual initiating input").into())}state.original_core.as_ref().ok_or_else(||refused("original guest call has no actual paid Core"))?.validate_original_context(state.artifact.original_actor_module(),cx)}
pub(super) fn metadata(cx:&mut StepContext<'_>,copy:usize)->Result<bool,OriginalTurnFailure>{let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth==0{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;cx.consume_fuel(1);Ok(true)}
pub(super) fn retirement_metadata(cx:&mut StepContext<'_>,copy:usize)->Result<bool,OriginalTurnFailure>{let grant=cx.retained_grant();if cx.retirement_should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth==0{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;cx.consume_fuel(1);Ok(true)}
fn refused(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::UnsupportedOwner,message)}


#[cfg(test)]
mod original_retirement_export_law{use super::*;#[test]fn only_confirmed_cleanup_exports_can_enter_original_retirement(){let fixture:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/retirement-exports.json")).unwrap();for export in OwnedSemioExport::ALL.iter(){let name=format!("{export:?}");let expected=fixture["cleanup"].as_array().unwrap().iter().any(|value|value.as_str()==Some(name.as_str()));assert_eq!(export.is_original_retirement(),expected,"{name}");}}}
