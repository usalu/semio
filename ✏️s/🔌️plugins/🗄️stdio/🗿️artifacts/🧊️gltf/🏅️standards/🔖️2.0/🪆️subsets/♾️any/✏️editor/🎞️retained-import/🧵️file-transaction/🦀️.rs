//! 🧵️ One original file command through the mounted pick, stopping at assembly custody.
use super::command_input::CommandInput;
use super::file_stage::FileStage;
use super::metadata::Metadata;
use super::pending::{Files,FinishTurn,PickDecision,PickStart};
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{DslValue,RetirementDemand,ValueError,ValueRefusalKind,retirement::controlled::ControlledRetirement};
use semio_plugin::ArtifactInstanceOperationOwnerHandle;

fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}

/// 🏁️ A complete non-final file, or the final retained package awaiting assembly.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FileOutcome{Pending,Staged,ReadyForAssembly}

/// 🧺️ Operation-owned custody through decoding and mounted staging.
pub struct FileTransaction{input:CommandInput,metadata:ControlledRetirement<Metadata>,stage:ControlledRetirement<FileStage>,finish:ControlledRetirement<FinishTurn>,empty_start:Option<PickStart>,file_bytes:usize,pick_bytes:usize,received:bool,remaining_set:bool,pick_retired:bool,closing:bool}
impl FileTransaction{
 /// 📏️ Uses the original caller’s per-file and aggregate pick limits.
 pub fn new(file_bytes:usize,pick_bytes:usize)->Self{Self{input:CommandInput::new(file_bytes,pick_bytes),metadata:ControlledRetirement::retain(Metadata::default()),stage:ControlledRetirement::retain(FileStage::default()),finish:ControlledRetirement::retain(FinishTurn::default()),empty_start:None,file_bytes,pick_bytes,received:false,remaining_set:false,pick_retired:false,closing:false}}
 pub fn received(&self)->bool{self.received}
 pub fn receive(&mut self,args:&mut DslValue,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.received{return Ok(true)}let ready=self.input.receive(args,cx)?;self.received=ready;Ok(ready)}
 /// ⏱️ Advances one admitted piece, leaving final assembly to the next work boundary.
 pub fn step(&mut self,owner:&ArtifactInstanceOperationOwnerHandle,args:&DslValue,cx:&mut StepContext<'_>)->Result<FileOutcome,OriginalTurnFailure>{
  if !self.received{return Err(invalid("file command source is not admitted").into())}let(index,total)=self.input.counts(args)?;let key=self.input.key(args)?;let metadata=self.metadata.original_mut().ok_or_else(||invalid("file metadata is closing"))?;let stage=self.stage.original_mut().ok_or_else(||invalid("file staging is closing"))?;let finish=self.finish.original_mut().ok_or_else(||invalid("file finish is closing"))?;
  if !metadata.captured(){let name=self.input.name(args)?;metadata.capture(index,name,key,cx)?;return Ok(FileOutcome::Pending)}
  if index==0&&!metadata.start_ready(){metadata.build_start(total,self.file_bytes,self.pick_bytes,cx)?;return Ok(FileOutcome::Pending)}
  if !self.remaining_set{let start=if index==0{metadata.start_mut().ok_or_else(||invalid("pick start is not ready"))?}else{&mut self.empty_start};let Some(remaining)=stage.prepare(owner,index,total,key,start,cx)? else{return Ok(FileOutcome::Pending)};self.input.tighten_remaining(remaining)?;self.remaining_set=true;return Ok(FileOutcome::Pending)}
  if !metadata.file_ready(){if !self.input.ready()&&!self.input.handoff_started(){self.input.advance(cx)?;return Ok(FileOutcome::Pending)}if self.input.output_mut().is_none(){self.input.handoff(cx)?;return Ok(FileOutcome::Pending)}let bytes=self.input.output_mut().ok_or_else(||invalid("decoded bytes are not ready"))?;metadata.build_file(bytes,cx)?;return Ok(FileOutcome::Pending)}
  if !stage.done(){let(start,file)=metadata.sources_mut(index==0).ok_or_else(||invalid("file owners are not ready"))?;stage.step(owner,index,total,key,start,file,cx)?;return Ok(FileOutcome::Pending)}
  if index+1<total{return Ok(FileOutcome::Staged)}
  if !finish.done(){stage.finish(owner,key,finish,cx)?;return Ok(FileOutcome::Pending)}
  if !self.pick_retired{self.pick_retired=stage.retire_completed(owner,cx)?;return Ok(FileOutcome::Pending)}
  Ok(FileOutcome::ReadyForAssembly)
 }
 /// 🪪️ Lends the final pick target only after its mounted identity has retired.
 pub fn decision(&self,cx:&StepContext<'_>)->Option<PickDecision<'_>>{if self.closing||!self.pick_retired{return None}self.finish.original()?.decision(cx)}
 /// 🗂️ Lends the original completed identity and files together to the finishing operation.
 pub fn completed(&self,cx:&StepContext<'_>)->Option<(PickDecision<'_>,&Files)>{if self.closing||!self.pick_retired{return None}let finish=self.finish.original()?;Some((finish.decision(cx)?,finish.files()?))}
 /// 📦️ Borrows the settled final work's package, never the mounted session's intermediate slot.
 pub fn files_mut(&mut self)->Option<&mut Option<Files>>{self.finish.original_mut()?.files_mut()}
 /// 📏️ Quotes the next actual operation-owned close frontier.
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.input.empty(){return self.input.close_demands(body)}if !self.metadata.terminal_is_empty(){return self.metadata.selected_demand(body)}if !self.stage.terminal_is_empty(){return self.stage.selected_demand(body)}if !self.finish.terminal_is_empty(){return self.finish.selected_demand(body)}Ok(Default::default())}
 /// ♻️ Closes the original input and each work owner incrementally.
 pub fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.closing=true;if !self.input.empty(){self.input.close(cx)?;return Ok(false)}macro_rules! retire{($owner:ident)=>{if !self.$owner.terminal_is_empty(){super::retirement::step(&mut self.$owner,cx)?;return Ok(false)}}}retire!(metadata);retire!(stage);retire!(finish);Ok(true)}
 pub fn empty(&self)->bool{self.input.empty()&&self.metadata.terminal_is_empty()&&self.stage.terminal_is_empty()&&self.finish.terminal_is_empty()&&self.empty_start.is_none()}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path="🧪️tests/mode-tests.rs"]
mod mode_tests;
