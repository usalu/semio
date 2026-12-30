//! 🕹️ Owner-scoped pick lifecycle under the original mounted operation.
use super::pending::{with_session,PendingPickSession};
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{ValueError,ValueRefusalKind};
use semio_plugin::{ArtifactInferenceSessionAccess,ArtifactInstanceOperationOwnerHandle};

/// 🚦️ Lifecycle action sent by a compatible host.
#[derive(Clone,Copy)]
pub enum Control{Begin,Finish,Abort}
impl Control{fn code(self)->u8{match self{Self::Begin=>1,Self::Finish=>2,Self::Abort=>3}}}
/// 🧵️ One operation's source-bound mounted session lookup and lifecycle progress.
#[derive(Default,semio_framework_value::RetireOwned)]
#[value(send_only)]
pub struct PickControl{access:ArtifactInferenceSessionAccess<PendingPickSession>,binding:Option<(u8,usize,usize,u64,u64)>,done:bool}
impl PickControl{
 pub fn done(&self)->bool{self.done}
 /// 🎟️ Applies only the original command's control to its actual instance owner.
 pub fn step(&mut self,owner:&ArtifactInstanceOperationOwnerHandle,kind:Control,sequence:Option<&str>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let(address,length)=sequence.map_or((0,0),|text|(text.as_ptr() as usize,text.len()));let binding=(kind.code(),address,length,cx.operation().0,cx.generation().0);if self.binding.is_some_and(|known|known!=binding){return Err(ValueError::invariant("pick control source changed").into())}if self.done{return Ok(true)}if cx.fuel_remaining()==0{return Ok(false)}self.binding=Some(binding);
  let result=with_session(owner,&mut self.access,cx,|session,cx|match(kind,sequence){(Control::Begin,Some(sequence))=>session.begin_sequence(sequence,cx),(Control::Finish,Some(sequence))=>session.end_sequence(sequence,true,cx),(Control::Abort,Some(sequence))=>session.end_sequence(sequence,false,cx),(Control::Abort,None)=>session.abort_unscoped(cx),_=>Err(ValueError::literal(ValueRefusalKind::InvalidValue,"a pick sequence is required").into())})?;self.done=result.unwrap_or(false);Ok(self.done)
 }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
