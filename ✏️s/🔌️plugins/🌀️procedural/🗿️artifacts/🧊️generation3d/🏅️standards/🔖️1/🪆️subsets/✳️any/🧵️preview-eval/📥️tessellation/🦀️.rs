//! 📥️ Original command custody, canonical receiving and ledger closure share one initiating context.
use super::*;
use semio_framework_job::{OriginalTurnFailure,InteractiveJobCloseStep};
use semio_framework_value::{DslValue,RetirementDemand,ValueError,ValueRefusalKind};
use semio_os_flow_preview::{echoed_fault,PreviewScopeCopy};
/// 🧠️ The actual evaluation command owns its donated reply through Dictionary/cache receiving and addressed publication.
pub struct PreviewEvalReceive{receiver:Option<semio_os_flow::FlowEvaluationReplyReceiver>,scope:PreviewScopeCopy,folded:bool,closing:bool}
impl PreviewEvalReceive{
 pub fn new()->Self{Self{receiver:None,scope:PreviewScopeCopy::new(),folded:false,closing:false}}
 pub fn configure_scope(&mut self,windows:[Option<&'static str>;2],panels:[Option<&'static str>;2]){self.scope.configure(windows,panels);}
 pub fn is_folded(&self)->bool{self.folded}
 pub fn receive(&mut self,payload:&mut FlowEvalResolve,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.receiver.is_some(){return Ok(true)}let g=cx.retained_grant();if cx.is_cancelled()||cx.should_yield()||g.maximum_items==0||g.maximum_depth==0{return Ok(false)}
  if let Some(fault)=payload.fault.take(){cx.consume_fuel(1);let original=OriginalTurnFailure::from(echoed_fault(fault));let receipt_refusal=cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()}).err();return Err(OriginalTurnFailure{receipt_refusal,..original})}
  if !payload.input_valid{cx.consume_fuel(1);return Err(OriginalTurnFailure::debit_original(ValueError::literal(ValueRefusalKind::InvalidValue,"original reply routing input is malformed").with_retained_progress(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()}),cx))}
  self.scope.admit(cx);let output=std::mem::replace(&mut payload.output,DslValue::Null);match semio_os_flow::FlowEvaluationReplyReceiver::new(output,cx){Ok(receiver)=>{self.receiver=Some(receiver);Ok(true)},Err((failure,source))=>{match source{semio_os_flow::FlowEvaluationReplyIntakeSource::Value(output)=>payload.output=output,semio_os_flow::FlowEvaluationReplyIntakeSource::Receiver(receiver)=>self.receiver=Some(receiver)}Err(failure)}}
 }
 pub fn demands(&self,payload:&FlowEvalResolve,session:&FlowEvalSession,body:usize)->Result<RetirementDemand,ValueError>{if let Some(receiver)=self.receiver.as_ref(){return receiver.next_demands(session,body,&payload.window_id)}self.scope.demands(body)}
 pub fn step(&mut self,payload:&FlowEvalResolve,session:&mut FlowEvalSession,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.folded{return Ok(true)}let receiver=self.receiver.as_mut().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original evaluation reply was not donated"))?;let address=semio_os_flow::FlowEvaluationReplyAddress{node_hash:payload.node_hash,window_id:&payload.window_id,window_kind_id:&payload.window_kind_id};if receiver.step(session,&address,cx)?{self.receiver=None;self.folded=true;}Ok(self.folded)}
 pub fn publish_scope(&mut self,cx:&mut StepContext<'_>)->Result<Option<semio_framework::kernel::UiDirtyScope>,OriginalTurnFailure>{self.scope.step(cx)}
 pub fn begin_close(&mut self){self.closing=true;if let Some(receiver)=self.receiver.as_mut(){receiver.begin_close()}self.scope.begin_close()}
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if let Some(receiver)=self.receiver.as_ref(){return receiver.next_close_demands(body)}self.scope.close_demands(body)}
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{self.begin_close();if let Some(receiver)=self.receiver.as_mut(){let step=receiver.close_step(cx)?;if receiver.terminal_is_empty(){self.receiver=None;}return Ok(InteractiveJobCloseStep::Pending{progress:step.progress()})}self.scope.close_step(cx)}
 pub fn terminal_is_empty(&self)->bool{self.receiver.as_ref().is_none_or(semio_os_flow::FlowEvaluationReplyReceiver::terminal_is_empty)&&self.scope.terminal_is_empty()}
}
