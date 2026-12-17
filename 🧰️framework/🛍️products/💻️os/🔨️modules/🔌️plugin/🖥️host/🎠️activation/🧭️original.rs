//! 🎟️ Original actor activation retains its reservation and phased Owned startup until paid handoff.
use super::*;
use semio_framework_actor::{OriginalGuestExecutionBudget,RetainedTurnInput};
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{ValueError,ValueRefusalKind};
use semio_plugin_host_guest_runtime::{GuestActorOpening,GuestInstance};
use semio_plugin_interpreter_runtime::OwnedActorStartupCall;

/// 🪜 Reports the actual startup call, including its unchanged execution receipt.
pub enum OriginalActivationStep{Pending,Startup(OwnedActorStartupCall),Ready}
/// 🧳 Keeps the exact reservation and original physical owners through refusal or cancellation.
pub struct OriginalActivationOpening{reservation:Option<KernelActivationReservation>,opening:Option<GuestActorOpening>,instance:Option<GuestInstance>,issued:RetainedTurnInput,binding:Option<semio_framework_job::OriginalSourceBinding>,closing:bool}
impl OriginalActivationOpening{
 pub fn new(kernel:&Kernel,reservation:KernelActivationReservation)->Result<Self,KernelActivationReservation>{if !kernel.reservation_is_current(&reservation){return Err(reservation)}let Some(issued)=kernel.retained_turn(reservation.actor())else{return Err(reservation)};Ok(Self{reservation:Some(reservation),opening:None,instance:None,issued,binding:None,closing:false})}
 pub fn actor(&self)->Option<ActorId>{self.reservation.as_ref().map(KernelActivationReservation::actor)}
 pub fn requires_execution(&self)->bool{self.opening.as_ref().is_some_and(GuestActorOpening::requires_execution)}
 pub fn ready(&self)->bool{self.instance.is_some()}
 /// 🚀 Runs one actual Source-bound startup step without replacing the guest's return.
 pub fn advance(&mut self,runtime:&GuestRuntimes,compiled:&CompiledHandle,execution:Option<OriginalGuestExecutionBudget>,cx:&mut StepContext<'_>)->Result<OriginalActivationStep,OriginalTurnFailure>{
  if self.closing{return Err(refusal("activation cleanup has already begun").into())}self.validate_source(cx)?;let actor=self.actor().ok_or_else(||refusal("activation reservation was already transferred"))?;
  if self.instance.is_some(){if execution.is_some(){return Err(refusal("ready activation has no execution loan").into())}return Ok(OriginalActivationStep::Ready)}
  if self.opening.is_none(){if execution.is_some(){return Err(refusal("startup admission has no execution loan").into())}self.opening=runtime.begin_original_actor_step(compiled,actor,cx)?;return Ok(OriginalActivationStep::Pending)}
  if self.opening.as_ref().is_some_and(GuestActorOpening::ready){if execution.is_some(){return Err(refusal("startup transfer has no execution loan").into())}let input=RetainedTurnInput::borrow_original(cx)?;self.instance=runtime.take_original_actor_step(&mut self.opening,compiled,input,cx)?;return Ok(if self.instance.is_some(){OriginalActivationStep::Ready}else{OriginalActivationStep::Pending})}
  Ok(OriginalActivationStep::Startup(runtime.advance_original_actor_step(self.opening.as_mut().unwrap(),compiled,execution,cx)?))
 }
 /// 🧹 Closes the same physical partial startup or instance under its original Source.
 pub fn close_step(&mut self,runtime:&GuestRuntimes,compiled:&CompiledHandle,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.binding.is_some(){self.validate_source(cx)?}self.closing=true;if let Some(instance)=self.instance.as_mut(){if !runtime.close_original_instance_step(instance,compiled,cx)?{return Ok(false)}self.instance.take();return Ok(false)}
  runtime.close_original_actor_step(&mut self.opening,compiled,cx)
 }
 fn validate_source(&mut self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{
  cx.original_source_parent()?;let input=RetainedTurnInput::borrow_original(cx)?;let expected=self.issued;let grant=input.grant;let original=expected.grant;
  if (input.operation,input.generation,input.work.clock_binding,input.work.absolute_deadline_us)!=(expected.operation,expected.generation,expected.work.clock_binding,expected.work.absolute_deadline_us)||input.epoch<expected.epoch||input.work.fuel>expected.work.fuel||grant.maximum_items>original.maximum_items||grant.maximum_copy_bytes>original.maximum_copy_bytes||grant.maximum_capacity_bytes>original.maximum_capacity_bytes||grant.maximum_release_bytes>original.maximum_release_bytes||grant.maximum_depth>original.maximum_depth{return Err(refusal("activation Source differs from its reserved actor input").into())}
  match self.binding{Some(binding)if !binding.matches(cx)=>Err(refusal("activation requires its same original Source").into()),Some(_)=>Ok(()),None=>{self.binding=Some(semio_framework_job::OriginalSourceBinding::borrow(cx));Ok(())}}
 }
 /// 📤 Transfers the exact completed instance and its still-live kernel reservation together.
 pub fn into_ready(mut self)->Result<(KernelActivationReservation,GuestInstance),Self>{if self.closing||self.opening.is_some()||self.instance.is_none()||self.reservation.is_none(){return Err(self)}Ok((self.reservation.take().unwrap(),self.instance.take().unwrap()))}
 /// ↩️ Returns the reservation only after its original startup has been paid closed.
 pub async fn abort(&mut self,kernel:&mut Kernel)->Result<bool,semio_framework_actor::activation::KernelActivationFault>{if self.opening.is_some()||self.instance.is_some(){return Ok(false)}let Some(reservation)=self.reservation.take()else{return Ok(true)};match kernel.abort_activation(reservation).await{Ok(())=>Ok(true),Err(rejected)=>{self.reservation=Some(rejected.reservation);Err(rejected.reason)}}}
}
impl Drop for OriginalActivationOpening{fn drop(&mut self){assert!(std::thread::panicking()||(self.reservation.is_none()&&self.opening.is_none()&&self.instance.is_none()),"original activation reached Drop before reservation and startup returned")}}
fn refusal(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}
