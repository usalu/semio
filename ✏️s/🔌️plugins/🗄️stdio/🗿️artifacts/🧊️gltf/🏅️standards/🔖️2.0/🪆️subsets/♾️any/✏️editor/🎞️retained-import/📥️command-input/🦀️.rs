//! 📥️ Bounded original-command intake for one file operation.
use super::arguments::{Arguments,Field};
use super::pending::PickKey;
use super::PayloadIntake;
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{DslValue,ValueError};

/// 🧵️ Retains the original payload and bounded argument traversal for one command.
pub struct CommandInput{arguments:Arguments,intake:PayloadIntake}
impl CommandInput{
 /// 📏️ Uses the original caller’s per-file and aggregate pick limits.
 pub fn new(file_bytes:usize,pick_bytes:usize)->Self{Self{arguments:Default::default(),intake:PayloadIntake::new(file_bytes,pick_bytes)}}
 pub fn withdrawn(&self)->bool{self.intake.withdrawn()}
 pub fn ready(&self)->bool{self.intake.ready()}
 pub fn handoff_started(&self)->bool{self.intake.handoff_started()}
 /// 📥️ Scans the original command, validates its counts, and withdraws its source under admission.
 pub fn receive(&mut self,args:&mut DslValue,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !self.arguments.scan(args,cx)?{return Ok(false)}self.arguments.counts(args)?;let payload=self.arguments.payload_mut(args)?;self.intake.receive(payload,cx)
 }
 pub fn counts(&self,args:&DslValue)->Result<(usize,usize),ValueError>{self.arguments.counts(args)}
 pub fn name<'a>(&self,args:&'a DslValue)->Result<&'a str,ValueError>{Ok(self.arguments.text(args,Field::Name).unwrap_or("model.gltf"))}
 pub fn key<'a>(&self,args:&'a DslValue)->Result<PickKey<'a>,ValueError>{Ok(PickKey{sequence:self.arguments.text(args,Field::Sequence),mode:self.arguments.text(args,Field::Mode),id:self.arguments.text(args,Field::Id),slot:self.arguments.text(args,Field::Slot)})}
 pub fn tighten_remaining(&mut self,remaining:usize)->Result<(),ValueError>{self.intake.tighten_remaining(remaining)}
 pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.intake.advance(cx)}
 pub fn handoff(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.intake.handoff(cx)}
 pub fn output_mut(&mut self)->Option<&mut Option<Vec<u8>>>{self.intake.output_mut()}
 pub fn close_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{self.intake.close_demands(body)}
 pub fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.intake.close(cx)}
 pub fn empty(&self)->bool{self.intake.empty()}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
