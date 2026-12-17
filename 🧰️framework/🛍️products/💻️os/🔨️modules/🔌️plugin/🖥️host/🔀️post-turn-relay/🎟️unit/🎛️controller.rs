//! 🎛️ Source-owned inference continuation; its caller settles each actual guest receipt before advancing.
use super::{GuestRelayInferenceInput,GuestRelayScalarFlow,ColdJobCallPlan,GuestRelayUnitStatus,GuestRelayOutputHome};

use semio_framework_actor::{OriginalGuestExecutionBudget,OriginalGuestExecutionReceipt,OriginalJobBudget};
use semio_framework_job::{OriginalNativeRecipientIdentity,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_pack_json::JsonWriteSource;
use semio_framework_value::{RetainedCloneProgress,ValueError,ValueRefusalKind};
use semio_plugin_guest_contract::original_actor_context::{ColdJobAction,ColdJobFrontier,OriginalActorBootstrapCall,OriginalActorBootstrapStatus,OriginalActorFixedCall,OriginalActorFixedReceipt,OriginalOwnedJobCall};
use semio_plugin_host_guest_runtime::{GuestBootstrapHeaderDeallocateReturned,GuestBootstrapHeaderIdentity,GuestFrozenEscrowIdentity,GuestHeaderDeallocateReturned,GuestInstance,GuestRuntimes};
use semio_plugin_host_wake::{GuestJournaledReceipt,GuestRelayGuestPurpose,GuestRelayGuestSubloan};
use std::mem::size_of;
use semio_framework_job::OriginalNativeRetirement;
use semio_plugin_host_actor_failure::{ActorFailureFetch,ActorFailureFetchStatus,ActorFailureRecipient,ActorFailureRecipientAccepted};
use semio_plugin_host_guest_runtime::{OwnedActorFailureAckFrame,OwnedActorFailureAcknowledged,GuestActorFailureAcknowledged};
use semio_plugin_guest_contract::original_actor_context::ActorFailureCall;
#[derive(Clone,Copy,PartialEq,Eq)]
enum Stage{Encode,NeedLoan,Scalar,Input,InputDrain,Page,Done,Fault,Closing}
#[derive(Clone,Copy)]
enum Receipt{Bootstrap(OriginalActorBootstrapStatus),Actor(OriginalActorFixedCall),Job(OriginalOwnedJobCall),Failure(ActorFailureCall)}
#[derive(Clone,Copy,PartialEq,Eq)]
pub(crate) enum ColdHeader{Bootstrap(GuestBootstrapHeaderIdentity),Journal(GuestFrozenEscrowIdentity)}
/// 🧳️ One native parent owns the donor, current scalar and actual returned receipt until handback.
pub struct GuestRelayColdController{job:u64,kind:&'static str,input:GuestRelayInferenceInput,frontier:Option<ColdJobFrontier>,stage:Stage,loan:Option<GuestRelayGuestSubloan>,budget:Option<OriginalJobBudget>,scalar:Option<GuestRelayScalarFlow>,receipt:Option<Receipt>,header:Option<ColdHeader>,header_length:usize,pub(crate) header_returned:Option<GuestHeaderDeallocateReturned>,pub(crate) bootstrap_returned:Option<GuestBootstrapHeaderDeallocateReturned>,retry:bool,page_cursor:usize,last_execution:Option<OriginalGuestExecutionReceipt>,failure:Option<OriginalTurnFailure>,
 pub(crate) failure_fetch:ActorFailureFetch,
 pub(crate) failure_recipient:ActorFailureRecipient,
 pub(crate) failure_accepted:Option<ActorFailureRecipientAccepted>,
 pub(crate) failure_ack_frame:Option<OwnedActorFailureAckFrame>,
 pub(crate) failure_ack_lower:Option<OwnedActorFailureAcknowledged>,
 pub(crate) failure_ack_host:Option<GuestActorFailureAcknowledged>,
 pub(crate) failure_applied:bool,
 failure_plan:Option<(ColdJobAction,usize,usize)>,
 producer:Option<OriginalNativeRecipientIdentity>,failure_reference:Option<semio_plugin_host_guest_runtime::GuestActorFailureCallReference>}
impl GuestRelayColdController{
 pub fn new(job:u64,kind:&'static str)->Result<Self,ValueError>{Ok(Self{job,kind,input:GuestRelayInferenceInput::new(job,kind)?,frontier:None,stage:Stage::Encode,loan:None,budget:None,scalar:None,receipt:None,header:None,header_length:0,header_returned:None,bootstrap_returned:None,retry:false,page_cursor:0,last_execution:None,failure:None,failure_fetch:ActorFailureFetch::empty(),failure_recipient:ActorFailureRecipient::empty(),failure_accepted:None,failure_ack_frame:None,failure_ack_lower:None,failure_ack_host:None,failure_applied:false,failure_plan:None,producer:None,failure_reference:None})}
 pub(crate) fn failure_service_pending(&self)->bool{
  self.failure_route()&&(self.stage==Stage::Page||self.stage==Stage::NeedLoan&&self.failure_plan.is_none()&&self.action()==ColdJobAction::PublishFailure)
 }
 pub(crate) fn select_failure_step(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  use semio_framework_actor::ActorFailureCallKind as K;
  let Some(plan)=self.failure_fetch.plan_step(cx)? else{return Ok(())};
  let action=match plan.kind{
   K::PublishActorFailure=>ColdJobAction::PublishFailure,
   K::ReadActorFailure=>ColdJobAction::ReadFailure,
   K::BorrowActorFailure=>ColdJobAction::BorrowFailureChunk,
   K::AcknowledgeActorFailureChunk=>ColdJobAction::AcknowledgeFailureChunk,
   K::AcknowledgeActorFailure=>ColdJobAction::AcknowledgeFailure,
   _=>return Err(refused().into()),
  };
  if pay(cx,size_of::<Option<(ColdJobAction,usize,usize)>>(),true)?{self.failure_plan=Some((action,usize::try_from(plan.prefix[2]).map_err(|_|refused())?,usize::try_from(plan.prefix[3]).map_err(|_|refused())?))}
  Ok(())
 }
 pub(crate) fn failure_page(&self)->Option<(u32,usize)>{self.scalar.as_ref().and_then(GuestRelayScalarFlow::page_extent)}
 pub(crate) fn finish_failure_page(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  if self.stage!=Stage::Page||self.action()!=ColdJobAction::BorrowFailureChunk{return Err(refused().into())}
  if pay(cx,size_of::<GuestRelayScalarFlow>()+size_of::<Stage>()+size_of::<Option<(ColdJobAction,usize,usize)>>(),true)?{self.scalar.take();self.failure_plan=None;self.stage=Stage::NeedLoan}
  Ok(())
 }
 fn chunk(&self)->(usize,usize){self.failure_plan.map_or_else(||self.frontier.as_ref().unwrap().chunk(),|(_,offset,length)|(offset,length))}
 pub(crate) fn failure_binding(&mut self)->(&mut ActorFailureFetch,&mut Option<semio_plugin_host_guest_runtime::GuestActorFailureCallReference>){(&mut self.failure_fetch,&mut self.failure_reference)}
 pub(crate) fn failure_reference_slot(&mut self)->&mut Option<semio_plugin_host_guest_runtime::GuestActorFailureCallReference>{&mut self.failure_reference}
 /// 🪪️ Reports whether this frozen signal has its own attested origin.
 pub(crate) fn has_signal_reference(&self)->bool{self.failure_reference.is_some()}
 pub(crate) fn failure_call_planned(&self)->bool{self.failure_plan.is_some()}
 pub(crate) fn reject_secondary_signal(&self,call:&ActorFailureCall,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{
  let producer=self.producer.ok_or_else(refused)?;
  if self.failure_reference.as_ref().ok_or_else(refused)?.reference_for(producer,cx)?!=call.reference{return Err(refused().into())}
  Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"independent actor failure during cold-job cleanup retains its authenticated Source reference").into())
 }
 fn failure_selector(&self,cx:&StepContext<'_>)->Result<Option<semio_framework_actor::ActorFailureCallReference>,OriginalTurnFailure>{if matches!(self.action(),ColdJobAction::PublishFailure|ColdJobAction::ReadFailure|ColdJobAction::BorrowFailureChunk|ColdJobAction::AcknowledgeFailureChunk|ColdJobAction::AcknowledgeFailure){let producer=self.producer.ok_or_else(refused)?;Ok(Some(self.failure_fetch.original_reference().ok_or_else(refused)?.reference_for(producer,cx)?))}else{Ok(None)}}
 pub fn kind(&self)->&'static str{self.kind}
 pub(crate) fn frozen(&self)->Option<crate::FrozenReceiptFrontier>{
  if self.header.is_some(){return None}
  if self.scalar.as_ref().is_some_and(GuestRelayScalarFlow::frozen){return Some(crate::FrozenReceiptFrontier::Scalar)}
  (self.stage==Stage::Input&&self.input.unit().frozen()).then_some(crate::FrozenReceiptFrontier::Unit)
 }
 pub(crate) fn loan(&self)->Option<GuestRelayGuestSubloan>{self.loan}
 pub(crate) fn header(&self)->Option<ColdHeader>{self.header}
 pub(crate) fn scalar_receipt(&self)->bool{self.scalar.is_some()}
 pub(crate) fn draining_receipt(&self)->bool{self.header.is_some()||self.receipt.is_some()}
 pub(crate) fn return_ready(&self)->bool{
  self.scalar.as_ref().is_some_and(GuestRelayScalarFlow::release_ready)||self.stage==Stage::InputDrain&&self.input.unit().header_return_possible()
 }
 pub(crate) fn return_required(&self)->bool{self.scalar_receipt()||self.input.unit().header_return_required()}
 pub(crate) fn accept_bootstrap_step(&mut self,call:&OriginalActorBootstrapCall,identity:GuestBootstrapHeaderIdentity,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let header=ColdHeader::Bootstrap(identity);
  if let Some(held)=self.header{return if held==header{Ok(true)}else{Err(refused().into())}}
  if !matches!(self.action(),ColdJobAction::AdmitActor|ColdJobAction::CloseActor)||Some(call.budget)!=self.budget||self.scalar.as_ref().is_none_or(|scalar|!scalar.frozen()){return Err(refused().into())}
  self.store_header(header,304,Receipt::Bootstrap(call.status),cx)
 }
 pub(crate) fn accept_journaled_step(&mut self,view:&GuestJournaledReceipt<'_>,length:usize,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let header=ColdHeader::Journal(view.identity());
  if let Some(held)=self.header{return if held==header{Ok(true)}else{Err(refused().into())}}
  if self.frozen().is_none(){return Err(refused().into())}
  let(receipt,input)=if view.is_actor_failure(){
   let call=view.actor_failure_call()?;
   if self.failure_route(){
    if self.failure_fetch.original_reference().ok_or_else(refused)?.reference_for(self.producer.ok_or_else(refused)?,cx)?!=call.reference||call.refusal.is_some(){return Err(refused().into())}
    (Receipt::Failure(call),call.input)
   }else{
   if !matches!(call.status,semio_plugin_guest_contract::original_actor_context::ActorFailureStatus::Signal)||self.failure_reference.as_ref().ok_or_else(refused)?.reference_for(self.producer.ok_or_else(refused)?,cx)?!=call.reference{return Err(refused().into())}
   let actor=OriginalActorFixedCall{input:call.input,spent:call.spent,work_units_spent:call.work_units_spent,kind:semio_plugin_guest_contract::original_actor_context::OriginalActorFixedKind::Failure{authority:None}};
   (Receipt::Actor(actor),call.input)
   }
  }else{match self.action(){
   ColdJobAction::AdmitActor|ColdJobAction::AdmitInput|ColdJobAction::CloseActorOutput|ColdJobAction::CloseActor=>{let call=view.actor_call()?;(Receipt::Actor(call),call.input)},
   _=>{let call=view.job_call()?;(Receipt::Job(call),call.input)},
  }};
  if self.budget.is_none_or(|budget|budget.input!=input){return Err(refused().into())}
  self.store_header(header,length,receipt,cx)
 }
 fn store_header(&mut self,header:ColdHeader,length:usize,receipt:Receipt,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !pay(cx,size_of::<Option<ColdHeader>>()+size_of::<Option<Receipt>>()+size_of::<usize>(),false)?{return Ok(false)}
  self.header=Some(header);self.receipt=Some(receipt);self.header_length=length;Ok(true)
 }
 pub(crate) fn finish_header_return_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.header.is_none(){return Ok(true)}
  if self.header_returned.is_some()||self.bootstrap_returned.is_some(){return Ok(false)}
  if !pay(cx,size_of::<Option<ColdHeader>>()+size_of::<usize>(),true)?{return Ok(false)}
  self.header=None;self.header_length=0;Ok(true)
 }
 pub fn action(&self)->ColdJobAction{self.failure_plan.map_or_else(||self.frontier.as_ref().map_or(ColdJobAction::AdmitActor,ColdJobFrontier::action),|plan|plan.0)}
 pub fn required_wire_header(&self)->Option<usize>{super::plan::core_wire_header(&self.action())}
 pub fn needs_loan(&self)->Option<GuestRelayGuestPurpose>{if self.stage!=Stage::NeedLoan{return None}match self.action(){ColdJobAction::AdmitActor|ColdJobAction::AdmitInput|ColdJobAction::CloseJobs|ColdJobAction::CloseActorOutput|ColdJobAction::CloseActor|ColdJobAction::PublishFailure|ColdJobAction::ReadFailure|ColdJobAction::AcknowledgeFailure|ColdJobAction::AcknowledgeFailureChunk=>Some(GuestRelayGuestPurpose::Infrastructure),ColdJobAction::BorrowChunk|ColdJobAction::BorrowFailureChunk|ColdJobAction::Complete=>None,_=>Some(GuestRelayGuestPurpose::Semantic)}}
 pub(crate) fn failure_route(&self)->bool{self.frontier.as_ref().is_some_and(ColdJobFrontier::failure_route)}
 pub fn failed(&self)->bool{self.frontier.as_ref().is_some_and(ColdJobFrontier::failed)}
 pub fn done(&self)->bool{self.stage==Stage::Done}
 pub fn needs_encoding(&self)->bool{self.stage==Stage::Encode}
 pub fn needs_page(&self)->bool{self.stage==Stage::NeedLoan&&matches!(self.action(),ColdJobAction::BorrowChunk|ColdJobAction::BorrowFailureChunk)}
 pub fn has_failure(&self)->bool{self.stage==Stage::Fault&&self.failure.is_some()}
 pub fn failure_transferred(&self)->bool{self.stage==Stage::Fault&&self.failure.is_none()}
 /// 🔤️ The two retained JSON layers are authored before the first guest input call.
 pub fn encode_step<S:JsonWriteSource+?Sized>(&mut self,source:&S,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.stage!=Stage::Encode{return Err(refused().into())}if self.input.encode_step(source,cx)?&&pay(cx,size_of::<Stage>(),false)?{self.stage=Stage::NeedLoan;return Ok(true)}Ok(false)}
 /// 📄️ Binary job inputs retain their exact caller-owned bytes under the same Source.
 pub fn encode_bytes_step(&mut self,source:&[u8],cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.stage!=Stage::Encode{return Err(refused().into())}if self.input.encode_bytes_step(source,cx)?&&pay(cx,size_of::<Stage>(),false)?{self.stage=Stage::NeedLoan;return Ok(true)}Ok(false)}
 /// 🧾️ Feeds verified SQO1 fragments directly into the Source-funded guest Job donor.
 pub fn encode_query_step(&mut self,source:semio_plugin_guest_contract::original_query_wire::OriginalQueryWire<'_>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.stage!=Stage::Encode{return Err(refused().into())}if self.input.encode_query_step(source,cx)?&&pay(cx,size_of::<Stage>(),false)?{self.stage=Stage::NeedLoan;return Ok(true)}Ok(false)}
 /// 🎫️ The descriptor is issued by the actual driver and remains retained until its exact receipt settles.
 pub fn begin_loan_step(&mut self,loan:GuestRelayGuestSubloan,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.needs_loan()!=Some(loan.purpose())||self.loan.is_some(){return Err(refused().into())}let budget=loan.budget();super::plan::require_core_wire(&self.action(),budget)?;if !pay(cx,size_of::<Self>(),false)?{return Ok(false)}
  if self.frontier.is_none(){self.frontier=Some(ColdJobFrontier::new(self.job,budget.input.operation,budget.input.generation,semio_framework_job_payload::JOB_PAYLOAD_OPERATION_BYTES).map_err(|_|refused())?)}
  if self.producer.is_some_and(|producer|producer!=loan.producer_identity()){return Err(refused().into())}self.producer=Some(loan.producer_identity());self.budget=Some(budget);self.loan=Some(loan);if self.action()==ColdJobAction::AdmitInput{self.stage=Stage::Input}else{let(offset,length)=self.chunk();let plan=ColdJobCallPlan::new(self.action(),self.job,self.failure_selector(cx)?,offset,length,budget)?;self.scalar=Some(GuestRelayScalarFlow::new(plan.export,plan.arguments())?);self.stage=Stage::Scalar}Ok(true)
 }
 /// 📄️ Borrowing a frozen guest page uses physical VM currency but admits no guest logical subloan.
 pub fn begin_page_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.stage!=Stage::NeedLoan||!matches!(self.action(),ColdJobAction::BorrowChunk|ColdJobAction::BorrowFailureChunk){return Err(refused().into())}let budget=self.budget.ok_or_else(refused)?;let(offset,length)=self.chunk();let plan=ColdJobCallPlan::new(self.action(),self.job,self.failure_selector(cx)?,offset,length,budget)?;if !pay(cx,size_of::<GuestRelayScalarFlow>(),false)?{return Ok(false)}self.scalar=Some(GuestRelayScalarFlow::page(plan.export,plan.arguments())?);self.stage=Stage::Scalar;Ok(true)}
 pub fn requires_execution(&self,runtime:&GuestRuntimes,instance:&GuestInstance)->Result<bool,OriginalTurnFailure>{match self.stage{Stage::Scalar=>self.scalar.as_ref().ok_or_else(refused)?.requires_execution(runtime,instance),Stage::Input|Stage::InputDrain=>self.input.unit().requires_execution(runtime,instance),_=>Ok(false)}}
 pub fn prepare_execution_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if cx.original_retirement_active()&&!self.failure_route()&&!self.draining_receipt(){return Err(refused().into())}if !pay(cx,size_of::<Option<OriginalGuestExecutionReceipt>>(),false)?{return Ok(false)}self.last_execution=None;match self.stage{Stage::Scalar=>self.scalar.as_mut().ok_or_else(refused)?.prepare_execution_step(cx),Stage::Input|Stage::InputDrain=>self.input.unit_mut().prepare_execution_step(cx),_=>Err(refused().into())}}
 pub fn execution_receipt(&self)->Option<OriginalGuestExecutionReceipt>{self.last_execution}
 /// ▶️ One slice retains the actual frozen result before exposing its receipt to the issuer.
 pub fn advance_step(&mut self,runtime:&GuestRuntimes,instance:&mut GuestInstance,output:&mut GuestRelayOutputHome,execution:Option<OriginalGuestExecutionBudget>,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{if cx.original_retirement_active(){return Err(refused().into())}self.advance_inner(runtime,instance,output,execution,cx)}
 pub(crate) fn retire_receipt_step(&mut self,runtime:&GuestRuntimes,instance:&mut GuestInstance,output:&mut GuestRelayOutputHome,execution:Option<OriginalGuestExecutionBudget>,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  if !cx.original_retirement_active()||!self.draining_receipt()||!matches!(self.stage,Stage::Scalar|Stage::Input|Stage::InputDrain){return Err(refused().into())}
  self.advance_inner(runtime,instance,output,execution,cx)
 }
 pub(crate) fn advance_failure_step(&mut self,runtime:&GuestRuntimes,instance:&mut GuestInstance,output:&mut GuestRelayOutputHome,execution:Option<OriginalGuestExecutionBudget>,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  if !self.failure_route()||!cx.original_retirement_active(){return Err(refused().into())}
  if self.action()==ColdJobAction::Complete{
   if self.failure_fetch.status(cx)?!=ActorFailureFetchStatus::Complete{return Err(refused().into())}
   if pay(cx,size_of::<Stage>(),true)?{self.stage=Stage::Done}
   return Ok(())
  }
  if self.stage!=Stage::Scalar{return Err(refused().into())}
  self.advance_inner(runtime,instance,output,execution,cx)
 }
 fn advance_inner(&mut self,runtime:&GuestRuntimes,instance:&mut GuestInstance,output:&mut GuestRelayOutputHome,execution:Option<OriginalGuestExecutionBudget>,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  if execution.is_none(){if !pay(cx,size_of::<Option<OriginalGuestExecutionReceipt>>(),false)?{return Ok(())}self.last_execution=None;}match self.stage{
   Stage::Scalar=>{
    let scalar=self.scalar.as_mut().ok_or_else(refused)?;
    if scalar.frozen(){
     if self.header.is_some(){scalar.resume_frozen_step(self.header_length,cx)?;}
     return Ok(())
    }
    if scalar.failure().is_none(){
     let done=scalar.advance(runtime,instance,execution,cx)?;
     self.last_execution=scalar.execution_receipt();
     if done{
      if scalar.page_extent().is_some(){if pay(cx,size_of::<Stage>(),false)?{self.stage=Stage::Page}}
      else{self.finish_receipt_step(cx)?;}
      return Ok(())
     }
    }
    if scalar.failure().is_some(){
     let mut captured=None;
     scalar.take_failure_step(cx,|error,_|{captured=error.take();Ok(())})?;
     if let Some(error)=captured{self.failure=Some(error);self.stage=Stage::Fault;}
    }
   },
   Stage::Input|Stage::InputDrain=>{
    let budget=self.budget.ok_or_else(refused)?;
    if self.retry{
     if execution.is_some(){return Err(refused().into())}
     if self.input.unit_mut().repeat_step(runtime,instance,budget,cx)?{self.retry=false}
     return Ok(())
    }
    if self.input.unit().frozen()&&self.header.is_some(){
     if self.input.unit_mut().receive_output_step(runtime,instance,cx,|bytes,_|{OriginalActorFixedReceipt::read(bytes)?;Ok(true)})?{self.stage=Stage::InputDrain}
     return Ok(())
    }
    let status=self.input.unit_mut().advance_step(runtime,instance,budget,execution,cx)?;
    self.last_execution=self.input.unit().execution_receipt();
    match status{
     GuestRelayUnitStatus::AwaitBudget=>{if self.finish_receipt_step(cx)?{self.retry=true}},
     GuestRelayUnitStatus::Complete=>{self.finish_receipt_step(cx)?;},
     GuestRelayUnitStatus::Refused=>{
      let mut captured=None;
      self.input.unit_mut().take_failure_step(cx,|error,_|{captured=error.take();Ok(())})?;
      if let Some(error)=captured{self.failure=Some(error);self.stage=Stage::Fault;}
     },
     _=>{},
    }
   },
   Stage::Page=>{let(pointer,length)=self.scalar.as_ref().ok_or_else(refused)?.page_extent().ok_or_else(refused)?;let(offset,expected)=self.frontier.as_ref().unwrap().chunk();if length!=expected{return Err(refused().into())}let frontier=self.frontier.as_ref().unwrap();let progress=frontier.is_progress();let mut copied=false;
    if progress||output.prepare(frontier.output_length(),cx)?{
     runtime.with_original_scalar_bytes(instance,pointer,length,cx,|bytes,cx|{
      copied=if progress{bytes.len()==expected}else{output.append_page(offset,bytes,&mut self.page_cursor,cx)?};
      Ok(())
     })?
    }if copied&&pay(cx,size_of::<GuestRelayScalarFlow>()+size_of::<Stage>(),false)?{self.frontier.as_mut().unwrap().copied().map_err(|_|refused())?;self.scalar.take();self.page_cursor=0;self.stage=Stage::NeedLoan}},
   Stage::NeedLoan if self.action()==ColdJobAction::Complete=>{let length=self.frontier.as_ref().ok_or_else(refused)?.output_length();if output.prepare(length,cx)?&&output.seal(cx)?&&pay(cx,size_of::<Stage>(),false)?{self.stage=Stage::Done}},
   _=>return Err(refused().into())
  }Ok(())
 }
 /// ✅️ Advances the logical frontier only after the committed header physically returned.
 fn finish_receipt_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.header.is_some(){return Ok(false)}
  let receipt=self.receipt.ok_or_else(refused)?;
  if !pay(cx,size_of::<Receipt>()+size_of::<Option<GuestRelayScalarFlow>>()+size_of::<Stage>()+size_of::<Option<GuestRelayGuestSubloan>>(),false)?{return Ok(false)}
  if !cx.original_retirement_active()||self.failure_route(){
   let frontier=self.frontier.as_mut().ok_or_else(refused)?;
   match receipt{
    Receipt::Bootstrap(OriginalActorBootstrapStatus::Failed(kind))=>return Err(ValueError::literal(kind,"cold actor retained its pre-Source bootstrap failure").into()),
    Receipt::Bootstrap(_)=>{},
    Receipt::Failure(call)=>{
     if !self.failure_applied{return Err(refused().into())}
     if self.failure_fetch.status(cx)?==ActorFailureFetchStatus::Complete{frontier.finish_failure(call.input).map_err(|_|refused())?}
     self.failure_applied=false;self.failure_plan=None;
    },
    Receipt::Actor(call)=>frontier.receive_actor(call).map_err(|_|refused())?,
    Receipt::Job(call)=>frontier.receive_job(call).map_err(|_|refused())?,
   }
  }
  self.receipt=None;self.loan=None;self.scalar.take();self.stage=Stage::NeedLoan;Ok(true)
 }
 /// 📥️ Transfers the complete captured Original failure into its caller-owned receiving slot.
 pub fn take_failure_step(&mut self,cx:&mut StepContext<'_>,receive:impl FnOnce(&mut Option<OriginalTurnFailure>,&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{if self.stage!=Stage::Fault||self.failure.is_none(){return Err(refused().into())}if !pay(cx,size_of::<Option<OriginalTurnFailure>>(),true)?{return Ok(false)}receive(&mut self.failure,cx)?;Ok(self.failure.is_none())}
 /// 🧹️ Partial guest state is aborted only while its parent proceeds to full native instance retirement.
 pub fn close_step(&mut self,runtime:&GuestRuntimes,instance:&mut GuestInstance,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if !self.failure_recipient.close_on_source(cx)?||!self.failure_fetch.close_on_source(cx)?{return Ok(false)}if self.failure.is_some()||self.receipt.is_some()||self.stage!=Stage::Done&&self.frontier.as_ref().is_some_and(ColdJobFrontier::failed){return Err(refused().into())}if let Some(scalar)=self.scalar.as_mut(){if !scalar.close_step(runtime,instance,cx)?{return Ok(false)}if !pay(cx,size_of::<Option<GuestRelayScalarFlow>>(),true)?{return Ok(false)}self.scalar.take();return Ok(false)}if !self.input.terminal_is_empty(){if !self.input.close_step(runtime,instance,cx)?{return Ok(false)}return Ok(false)}if !pay(cx,size_of::<Self>(),true)?{return Ok(false)}self.loan=None;self.receipt=None;self.frontier=None;self.budget=None;self.last_execution=None;self.page_cursor=0;self.retry=false;self.failure_reference=None;self.producer=None;self.stage=Stage::Closing;Ok(true)}
 /// 🌱️ Unopened parents retire their partial JSON owner without inventing a guest instance.
 pub fn close_unopened(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.scalar.is_some()||self.failure.is_some()||self.receipt.is_some()||!self.failure_fetch.terminal_is_empty(){return Err(refused().into())}if !self.input.terminal_is_empty(){if !self.input.close_unopened(cx)?{return Ok(false)}return Ok(false)}if !pay(cx,size_of::<Self>(),true)?{return Ok(false)}self.loan=None;self.receipt=None;self.frontier=None;self.budget=None;self.last_execution=None;self.page_cursor=0;self.retry=false;self.failure_reference=None;self.producer=None;self.stage=Stage::Closing;Ok(true)}
 pub fn terminal_is_empty(&self)->bool{self.stage==Stage::Closing&&self.scalar.is_none()&&self.input.terminal_is_empty()&&self.loan.is_none()&&self.receipt.is_none()&&self.frontier.is_none()&&self.failure.is_none()&&self.budget.is_none()&&self.last_execution.is_none()&&!self.retry&&self.failure_fetch.terminal_is_empty()&&self.failure_recipient.terminal_is_empty()&&self.page_cursor==0&&self.producer.is_none()&&self.failure_reference.is_none()}
}
impl Drop for GuestRelayColdController{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"cold controller requires its Source-funded native retirement")}}
fn pay(cx:&mut StepContext<'_>,bytes:usize,retirement:bool)->Result<bool,OriginalTurnFailure>{let grant=cx.retained_grant();if (if retirement||cx.original_retirement_active(){cx.retirement_should_yield()}else{cx.should_yield()})||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);Ok(true)}
fn refused()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"cold controller changed its actual phase or Source")}

