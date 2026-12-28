//! 📥️ Bounded original-command intake for one file operation.
use super::arguments::{Arguments,Field};
use super::pending::PickKey;
use super::PayloadIntake;
use super::super::GltfAnyEditCommand;
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{DslValue,ValueError,ValueRefusalKind};

const FILE_BYTES:usize=crate::editor::gltf::commands::import::MAXIMUM_FILE_BYTES;
const PICK_BYTES:usize=4*FILE_BYTES;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"a file command is required")}
fn args(command:&GltfAnyEditCommand)->Result<&DslValue,ValueError>{match command{GltfAnyEditCommand::Run{tool,args} if tool=="gltfImportFiles"=>Ok(args),_=>Err(invalid())}}
fn args_mut(command:&mut GltfAnyEditCommand)->Result<&mut DslValue,ValueError>{match command{GltfAnyEditCommand::Run{tool,args} if tool=="gltfImportFiles"=>Ok(args),_=>Err(invalid())}}

/// 🧵️ Retains the original payload and bounded argument traversal for one command.
pub struct CommandInput{arguments:Arguments,intake:PayloadIntake}
impl Default for CommandInput{fn default()->Self{Self{arguments:Default::default(),intake:PayloadIntake::new(FILE_BYTES,PICK_BYTES)}}}
impl CommandInput{
 pub fn withdrawn(&self)->bool{self.intake.withdrawn()}
 pub fn ready(&self)->bool{self.intake.ready()}
 pub fn handoff_started(&self)->bool{self.intake.handoff_started()}
 /// 📥️ Scans the original command, validates its counts, and withdraws its source under admission.
 pub fn receive(&mut self,command:&mut GltfAnyEditCommand,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if !self.arguments.scan(args(command)?,cx)?{return Ok(false)}self.arguments.counts(args(command)?)?;let payload=self.arguments.payload_mut(args_mut(command)?)?;self.intake.receive(payload,cx)
 }
 pub fn counts(&self,command:&GltfAnyEditCommand)->Result<(usize,usize),ValueError>{self.arguments.counts(args(command)?)}
 pub fn name<'a>(&self,command:&'a GltfAnyEditCommand)->Result<&'a str,ValueError>{Ok(self.arguments.text(args(command)?,Field::Name).unwrap_or("model.gltf"))}
 pub fn key<'a>(&self,command:&'a GltfAnyEditCommand)->Result<PickKey<'a>,ValueError>{let args=args(command)?;Ok(PickKey{sequence:self.arguments.text(args,Field::Sequence),mode:self.arguments.text(args,Field::Mode),id:self.arguments.text(args,Field::Id),slot:self.arguments.text(args,Field::Slot)})}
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
