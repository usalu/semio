//! 🧬️ Any typed command whose schema derives `OpBinary` becomes an original command producer: the declared action bridge (or an already born command) is encoded into its exact sealed wire across funded turns.
use semio_framework::{Fault,FaultCode,FaultOrigin,action_bus::{RetainedToolWireInput,ToolWirePage,TOOL_WIRE_PAGE_BYTES}};
use semio_framework_job::{StepContext,OriginalConstructionAdmission,OriginalConstructionFailure,OriginalTurnFailure,OriginalSourceBinding,OriginalConstructionDemand,InteractiveJobCloseStep};
use semio_framework_value::{DslValue,RetirementDemand,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll,OriginalRetirementPoll,ValueError,ValueRefusalKind,native_decoding::construction::NativeConstructionScope,retained_clone::RetainedCloneClose,retirement::RetireOwned};
use std::mem::{ManuallyDrop,size_of};
use super::original_action_command::{ArtifactOriginalCommandProducer,ArtifactOriginalCommandProducerFactory};
use semio_os_kernel::OpBinary;
fn actual<O>(result:&Result<(O,RetainedCloneProgress),ValueError>,reported:&mut Option<usize>){if let Ok((_,progress))=result{if progress.retained_capacity_bytes!=0&&reported.is_none(){*reported=Some(progress.retained_capacity_bytes)}}}
/// 🚨️ A constructor's own refusal is the failure the caller sees; its complete causes stay in the resident admission until closure retires them.
fn built<O>(cx:&mut StepContext<'_>,admission:&mut OriginalConstructionAdmission,output:&mut Option<O>,demand:OriginalConstructionDemand,construct:impl FnOnce()->Result<(O,RetainedCloneProgress),ValueError>)->Result<bool,OriginalTurnFailure>{let mut refused=None;let settled=semio_framework_job::admit_original_construction_settled(cx,admission,output,demand,1,|_,reported|{let result=construct();actual(&result,reported);if let Err(error)=&result{refused=Some(error.clone())}RetainedWorkOutcome{result,work:1}});match refused{Some(error)=>Err(error.into()),None=>settled}}
fn built_with<O>(cx:&mut StepContext<'_>,admission:&mut OriginalConstructionAdmission,output:&mut Option<O>,demand:OriginalConstructionDemand,construct:impl FnOnce(&mut NativeConstructionScope<'_,'_>)->Result<(O,RetainedCloneProgress),ValueError>)->Result<bool,OriginalTurnFailure>{semio_framework_job::admit_original_construction_settled(cx,admission,output,demand,1,|control,reported|{let result=construct(control);actual(&result,reported);RetainedWorkOutcome{result,work:1}})}
/// 🪜️ A one-unit state change settles through the resident admission and its resident marker, so a pending turn never repeats the change.
fn stepped(cx:&mut StepContext<'_>,admission:&mut OriginalConstructionAdmission,marker:&mut Option<()>,demand:RetirementDemand,apply:impl FnOnce()->Result<(),ValueError>)->Result<bool,OriginalTurnFailure>{let settled=built(cx,admission,marker,original(demand),||apply().map(|()|((),progress(demand))))?;if settled{marker.take();}Ok(settled)}
/// ⚰️ Retires the resident admission's settled control metadata before its owner reaches terminal closure.
fn unbuilt(cx:&mut StepContext<'_>,admission:&mut OriginalConstructionAdmission)->Result<bool,OriginalTurnFailure>{if admission.terminal_is_empty(){return Ok(true)}admission.close_step(cx)?;Ok(admission.terminal_is_empty())}
fn retired(cx:&mut StepContext<'_>,demand:RetirementDemand,advance:impl FnOnce(&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{semio_framework_job::close_original_effect_step(cx,demand,advance)}
fn settled(effect:&mut RetainedAllocationEffect<'_>,result:Result<RetainedCloneStep,ValueError>)->OriginalRetirementPoll{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:result.map_err(Into::into),work:effect.performed_work()})}
fn unit(effect:&mut RetainedAllocationEffect<'_>,run:impl FnOnce()->RetainedCloneStep)->OriginalRetirementPoll{let paid=effect.performed(1).and_then(|admitted|if admitted{Ok(())}else{Err(ValueError::literal(ValueRefusalKind::WorkLimit,"command producer exceeded its original work"))});match paid{Ok(())=>settled(effect,Ok(run())),Err(error)=>settled(effect,Err(error))}}
fn begun<T:RetireOwned>(retirement:&mut RetainedCloneClose,value:&mut Option<T>,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{let turn=retirement.begin_granted(value,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into),work:turn.work})}
/// 📏️ The default runtime-originated wire ceiling; action owners select their own command bound before encoding.
pub const RUNTIME_COMMAND_WIRE_MAXIMUM:usize=65_536;
/// 🚫️ The command fault of an encoding above the ceiling its owner declared; it refuses that command alone.
pub const COMMAND_WIRE_MAXIMUM_FAULT_CODE:&str="plugin.command-wire-exceeds-maximum";
/// 🌉️ The app's declared bridge from an action id and its arguments to its typed command.
pub type OriginalCommandBirth<C>=fn(&str,&mut Option<DslValue>,&mut Option<Fault>)->Result<C,Fault>;
const BIRTH:u8=0;const ENCODE:u8=1;const WIRE:u8=2;const PAGES:u8=3;const SEAL:u8=4;const RELEASE:u8=5;const READY:u8=6;const TAKEN:u8=7;const MEASURE:u8=8;
/// 🩻️ The producer's lost-invariant refusal, naming the line of the invariant that broke.
macro_rules! broken{()=>{ValueError::new(ValueRefusalKind::InvariantViolated,format!("command producer lost its original command, encoding or wire at op-binary line {}",line!()))}}
fn checked_maximum(maximum:usize)->Result<usize,ValueError>{if maximum==0||maximum>(u32::MAX as usize).min(isize::MAX as usize){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"command wire maximum is outside portable allocation bounds"))}Ok(maximum)}
fn header<T>()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<T>(),depth:1,..Default::default()}}
fn original(d:RetirementDemand)->OriginalConstructionDemand{OriginalConstructionDemand{items:1,copy_bytes:d.copy_bytes,capacity_bytes:d.capacity_bytes,release_bytes:d.release_bytes,depth:d.depth}}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,released_bytes:d.release_bytes}}
fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
/// 📏️ The declared maximum is only a ceiling: the encoding is measured first and quoted at its counted length, so the caller's ledger is never charged for bytes no command has.
/// 🧳️ The original command box, its one OpBinary encoding and the wire pages stay here until the typed source takes command and wire together.
struct OpBinaryProducer<C>{binding:OriginalSourceBinding,decoder:(semio_framework_value::retained_clone::NativeAllocationIdentity,u64),body:usize,birth:Option<OriginalCommandBirth<C>>,command:ManuallyDrop<Option<Box<C>>>,bytes:ManuallyDrop<Option<Vec<u8>>>,input:ManuallyDrop<Option<RetainedToolWireInput>>,failure:ManuallyDrop<Option<OriginalConstructionFailure>>,offset:usize,phase:u8,maximum:usize,extent:usize,maximum_for:fn(&C)->usize,closing:bool,retirement:RetainedCloneClose,construction:OriginalConstructionAdmission,unit:Option<()>}
impl<C:RetireOwned+OpBinary+Send+Sync+'static> OpBinaryProducer<C>{
 fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if !self.binding.matches(cx){return Err(broken!().into())}if cx.native_receiving_identity()!=Some(self.decoder){return Err(broken!().into())}Ok(())}
 fn length(&self)->Result<usize,ValueError>{self.bytes.as_ref().map(Vec::len).ok_or_else(||broken!())}
 /// 📏️ A step never quotes a body larger than its own turn grants, so a producer born under a larger grant cannot stall on a step no later turn can afford.
 fn step_body(&self,_cx:&StepContext<'_>)->usize{self.body}
 fn release_quote(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.retirement.is_empty(){self.retirement.demands(body)}else if self.bytes.is_some(){self.retirement.next_owner_demands::<Vec<u8>>(true,&None,body)}else{Ok(Default::default())}}
 fn close_quote(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.closing{return Ok(header::<bool>())}if !self.retirement.is_empty(){return self.retirement.demands(body)}if self.construction.failure_untaken(){return Ok(self.construction.take_failure_demand().physical())}if self.failure.is_some(){return self.retirement.next_owner_demands::<OriginalConstructionFailure>(true,&None,body)}if self.bytes.is_some(){return self.retirement.next_owner_demands::<Vec<u8>>(true,&None,body)}if self.command.is_some(){return self.retirement.next_owner_demands::<Box<C>>(true,&None,body)}if self.input.is_some(){return self.retirement.next_owner_demands::<RetainedToolWireInput>(true,&None,body)}Ok(self.construction.close_demand())}
 fn step_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if self.closing{return self.close_quote(body)}Ok(match self.phase{
  BIRTH=>RetirementDemand{copy_bytes:2*size_of::<Option<Box<C>>>()+size_of::<usize>(),capacity_bytes:size_of::<C>(),depth:1,..Default::default()},
  MEASURE=>{checked_maximum(self.maximum)?;header::<usize>()},
  ENCODE=>RetirementDemand{copy_bytes:size_of::<Option<Vec<u8>>>(),capacity_bytes:self.extent,depth:1,..Default::default()},
  WIRE=>RetainedToolWireInput::original_birth_demands(self.length()?,self.maximum)?,
  PAGES=>RetirementDemand{copy_bytes:3*size_of::<ToolWirePage>()+(self.length()?-self.offset).min(TOOL_WIRE_PAGE_BYTES),depth:1,..Default::default()},
  SEAL=>header::<u8>(),RELEASE=>self.release_quote(body)?,_=>Default::default()})}
 fn owned_is_empty(&self)->bool{self.command.is_none()&&self.bytes.is_none()&&self.input.is_none()&&self.failure.is_none()&&self.retirement.is_empty()}
 fn release_bytes(&mut self,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{let body=self.step_body(cx);let d=self.release_quote(body)?;retired(cx,d,|effect|{if !self.retirement.is_empty(){return self.retirement.step_granted(body,effect)}if self.bytes.is_some(){return begun(&mut self.retirement,&mut self.bytes,effect)}settled(effect,Ok(RetainedCloneStep::Complete(Default::default())))})?;Ok(())}
}
impl<C:RetireOwned+OpBinary+Send+Sync+'static> ArtifactOriginalCommandProducer<C> for OpBinaryProducer<C>{
 fn demands(&self,_action:&str,_args:&Option<DslValue>,_fault:&Option<Fault>,_body:usize)->Result<RetirementDemand,ValueError>{self.step_demands(self.body)}
 fn advance(&mut self,action:&str,args:&mut Option<DslValue>,fault:&mut Option<Fault>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if self.closing{return Err(ValueError::literal(ValueRefusalKind::Canceled,"command production was closed before its wire was complete").into())}if self.phase!=BIRTH{if let Some(fault)=fault.take(){return Err(fault.into())}}if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"command production was cancelled").into())}if self.ready(){return Ok(true)}
  let d=self.step_demands(self.step_body(cx))?;
  match self.phase{
   BIRTH=>{let birth=self.birth.ok_or_else(||broken!())?;let mut refused=None;let result=built(cx,&mut self.construction,&mut self.command,original(d),||match birth(action,args,fault){Ok(command)=>Ok((Box::new(command),progress(d))),Err(fault)=>{refused=Some(fault);Err(broken!())}});if let Some(fault)=refused{return Err(fault.into())}result?;if let Some(command)=self.command.as_ref(){self.maximum=(self.maximum_for)(command);checked_maximum(self.maximum)?;self.phase=MEASURE}},
   MEASURE=>{let mut refused=None;let result=stepped(cx,&mut self.construction,&mut self.unit,d,||{let bytes=OpBinary::encode_op(&**self.command.as_ref().ok_or_else(||broken!())?).map_err(|error|ValueError::new(ValueRefusalKind::InvalidValue,error.to_string()))?;if bytes.len()>self.maximum{refused=Some(Fault::new(FaultOrigin::Framework,FaultCode::new(COMMAND_WIRE_MAXIMUM_FAULT_CODE),format!("command wire exceeds its declared maximum: {} bytes over {}",bytes.len(),self.maximum)));return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"command wire exceeds its declared maximum"))}self.extent=bytes.len();Ok(())});if let Some(fault)=refused{return Err(fault.into())}if result?{self.phase=ENCODE}},
   ENCODE=>{let result=built(cx,&mut self.construction,&mut self.bytes,original(d),||{let mut bytes=OpBinary::encode_op(&**self.command.as_ref().ok_or_else(||broken!())?).map_err(|error|ValueError::new(ValueRefusalKind::InvalidValue,error.to_string()))?;if bytes.len()!=self.extent{return Err(broken!())}bytes.shrink_to_fit();let retained=progress(RetirementDemand{capacity_bytes:bytes.capacity(),..d});Ok((bytes,retained))});result?;if self.bytes.is_some(){self.phase=WIRE}},
   WIRE=>{let length=self.length()?;built(cx,&mut self.construction,&mut self.input,original(d),||RetainedToolWireInput::admit_original(length,self.maximum,grant(d))?.ok_or_else(||broken!()))?;if self.input.is_some(){self.phase=PAGES}},
   PAGES=>{let length=self.length()?;if self.unit.is_none()&&self.offset==length{self.phase=SEAL;return Ok(false)}let count=(length-self.offset).min(TOOL_WIRE_PAGE_BYTES);stepped(cx,&mut self.construction,&mut self.unit,d,||{let page=ToolWirePage::try_copy_from(&self.bytes.as_ref().ok_or_else(||broken!())?[self.offset..self.offset+count]).map_err(|_|broken!())?;self.input.as_mut().ok_or_else(||broken!())?.admit_page(page).map_err(|_|broken!())?;self.offset+=count;Ok(())})?;},
   SEAL=>{if stepped(cx,&mut self.construction,&mut self.unit,d,||{self.input.as_mut().ok_or_else(||broken!())?.seal().map_err(|_|broken!())?;Ok(())})?{self.phase=RELEASE}},
   RELEASE=>{self.release_bytes(cx)?;if self.bytes.is_none()&&self.retirement.is_empty(){self.phase=READY}},
   _=>return Err(ValueError::new(ValueRefusalKind::InvariantViolated,format!("command producer advanced after its wire was complete: phase {} command {} input {} sealed {} bytes {} retirement_empty {}",self.phase,self.command.is_some(),self.input.is_some(),self.input.as_ref().is_some_and(RetainedToolWireInput::original_is_sealed),self.bytes.is_some(),self.retirement.is_empty())).into()),
  }
  Ok(self.ready())
 }
 fn ready(&self)->bool{!self.closing&&self.phase==READY&&self.command.is_some()&&self.input.as_ref().is_some_and(RetainedToolWireInput::original_is_sealed)&&self.bytes.is_none()&&self.retirement.is_empty()}
 fn take_demands(&self)->Result<RetirementDemand,ValueError>{if !self.ready(){return Err(broken!())}Ok(header::<(Option<Box<C>>,Option<Box<C>>,Option<RetainedToolWireInput>,Option<RetainedToolWireInput>,u8)>())}
 fn take_into(&mut self,command:&mut Option<Box<C>>,wire:&mut Option<RetainedToolWireInput>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if command.is_some()||wire.is_some(){return Err(broken!().into())}let d=self.take_demands()?;stepped(cx,&mut self.construction,&mut self.unit,d,||{*command=self.command.take();*wire=self.input.take();self.phase=TAKEN;Ok(())})?;Ok(self.phase==TAKEN)}
 fn close_demands(&self,_body:usize)->Result<RetirementDemand,ValueError>{self.close_quote(self.body)}
 fn close_items(&self)->usize{if !self.closing{1}else if self.construction.failure_untaken(){self.construction.take_failure_demand().items}else if self.owned_is_empty(){self.construction.close_items()}else{1}}
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.terminal_is_empty(){return Ok(true)}self.validate(cx)?;
  if !self.closing{let d=header::<bool>();retired(cx,d,|effect|unit(effect,||{self.closing=true;RetainedCloneStep::Progress(progress(d))}))?;return Ok(false)}
  if self.construction.failure_untaken(){self.construction.take_failure_into_step(&mut self.failure,cx)?;return Ok(false)}
  if self.owned_is_empty(){return unbuilt(cx,&mut self.construction)}
  let body=self.step_body(cx);let d=self.close_quote(body)?;
  retired(cx,d,|effect|{if !self.retirement.is_empty(){return self.retirement.step_granted(body,effect)}if self.failure.is_some(){return begun(&mut self.retirement,&mut self.failure,effect)}if self.bytes.is_some(){return begun(&mut self.retirement,&mut self.bytes,effect)}if self.command.is_some(){return begun(&mut self.retirement,&mut self.command,effect)}if self.input.is_some(){return begun(&mut self.retirement,&mut self.input,effect)}settled(effect,Ok(RetainedCloneStep::Complete(Default::default())))})?;
  Ok(false)
 }
 fn terminal_is_empty(&self)->bool{self.owned_is_empty()&&self.construction.terminal_is_empty()}
}
impl<C> Drop for OpBinaryProducer<C>{fn drop(&mut self){assert!(std::thread::panicking()||(self.command.is_none()&&self.bytes.is_none()&&self.input.is_none()&&self.failure.is_none()&&self.retirement.is_empty()&&self.construction.terminal_is_empty()),"command producer requires funded closure")}}
/// 🏭️ Births one producer into its slot: `make` supplies an already born command (runtime-originated), `birth` the declared action bridge; exactly one is expected.
pub fn admit_op_binary_producer<C:RetireOwned+OpBinary+Send+Sync+'static>(make:impl FnOnce()->Option<Box<C>>,birth:Option<OriginalCommandBirth<C>>,maximum_for:fn(&C)->usize,cx:&mut StepContext<'_>,admission:&mut OriginalConstructionAdmission,output:&mut Option<Box<dyn ArtifactOriginalCommandProducer<C>>>)->Result<bool,OriginalTurnFailure>{
 let binding=OriginalSourceBinding::borrow(cx);let body=cx.retained_grant().maximum_copy_bytes;let d=producer_birth_demands::<C>();
 built_with(cx,admission,output,original(d),|control|{let command=make();if command.is_none()&&birth.is_none(){return Err(broken!())}let maximum=command.as_ref().map_or(0,|command|maximum_for(command));let phase=if command.is_some(){MEASURE}else{BIRTH};let decoder=(control.ledger_identity(),control.retirement_recipient_identity().ok_or_else(||broken!())?);Ok((Box::new(OpBinaryProducer::<C>{binding,decoder,body,birth,command:ManuallyDrop::new(command),bytes:ManuallyDrop::new(None),input:ManuallyDrop::new(None),failure:ManuallyDrop::new(None),offset:0,phase,maximum,extent:0,maximum_for,closing:false,retirement:Default::default(),construction:Default::default(),unit:None})as Box<dyn ArtifactOriginalCommandProducer<C>>,progress(d)))})
}
fn producer_birth_demands<C:RetireOwned+OpBinary+Send+Sync+'static>()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<OpBinaryProducer<C>>(),capacity_bytes:size_of::<OpBinaryProducer<C>>(),depth:1,..Default::default()}}
/// 🧬️ The declared action bridge and its owner-selected command wire ceiling share one original producer.
pub struct OriginalActionCommandBridge<C>(pub OriginalCommandBirth<C>,pub fn(&C)->usize);
impl<C:RetireOwned+OpBinary+Send+Sync+'static> ArtifactOriginalCommandProducerFactory<C> for OriginalActionCommandBridge<C>{
 fn birth_demands(&self)->Result<RetirementDemand,ValueError>{Ok(producer_birth_demands::<C>())}
 fn admit(&self,cx:&mut StepContext<'_>,admission:&mut OriginalConstructionAdmission,output:&mut Option<Box<dyn ArtifactOriginalCommandProducer<C>>>)->Result<bool,OriginalTurnFailure>{admit_op_binary_producer(||None,Some(self.0),self.1,cx,admission,output)}
}
