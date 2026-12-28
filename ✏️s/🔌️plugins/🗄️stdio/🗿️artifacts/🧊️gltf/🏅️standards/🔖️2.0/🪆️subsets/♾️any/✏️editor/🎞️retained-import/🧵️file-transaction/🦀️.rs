//! 🧵️ One original file command through the mounted pick, stopping at assembly custody.
use super::command_input::CommandInput;
use super::file_stage::FileStage;
use super::metadata::Metadata;
use super::pending::{Files,FinishTurn,PickStart};
use super::super::GltfAnyEditCommand;
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind,retirement::controlled::ControlledRetirement};
use semio_plugin::ArtifactInstanceOperationOwnerHandle;

const FILE_BYTES:usize=crate::editor::gltf::commands::import::MAXIMUM_FILE_BYTES;
const PICK_BYTES:usize=4*FILE_BYTES;
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}

/// 🏁️ A complete non-final file, or the final retained package awaiting assembly.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FileOutcome{Pending,Staged,ReadyForAssembly}

/// 🧺️ Operation-owned custody through decoding and mounted staging.
pub struct FileTransaction{input:CommandInput,metadata:ControlledRetirement<Metadata>,stage:ControlledRetirement<FileStage>,finish:ControlledRetirement<FinishTurn>,empty_start:Option<PickStart>,received:bool,remaining_set:bool,pick_retired:bool}
impl Default for FileTransaction{fn default()->Self{Self{input:Default::default(),metadata:ControlledRetirement::retain(Metadata::default()),stage:ControlledRetirement::retain(FileStage::default()),finish:ControlledRetirement::retain(FinishTurn::default()),empty_start:None,received:false,remaining_set:false,pick_retired:false}}}
impl FileTransaction{
 pub fn received(&self)->bool{self.received}
 pub fn receive(&mut self,command:&mut GltfAnyEditCommand,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.received{return Ok(true)}let ready=self.input.receive(command,cx)?;self.received=ready;Ok(ready)}
 /// ⏱️ Advances one admitted piece, leaving final assembly to the next work boundary.
 pub fn step(&mut self,owner:&ArtifactInstanceOperationOwnerHandle,command:&GltfAnyEditCommand,cx:&mut StepContext<'_>)->Result<FileOutcome,OriginalTurnFailure>{
  if !self.received{return Err(invalid("file command source is not admitted").into())}let(index,total)=self.input.counts(command)?;let key=self.input.key(command)?;let metadata=self.metadata.original_mut().ok_or_else(||invalid("file metadata is closing"))?;let stage=self.stage.original_mut().ok_or_else(||invalid("file staging is closing"))?;let finish=self.finish.original_mut().ok_or_else(||invalid("file finish is closing"))?;
  if !metadata.captured(){let name=self.input.name(command)?;metadata.capture(index,name,key,cx)?;return Ok(FileOutcome::Pending)}
  if index==0&&!metadata.start_ready(){metadata.build_start(total,FILE_BYTES,PICK_BYTES,cx)?;return Ok(FileOutcome::Pending)}
  if !self.remaining_set{let start=if index==0{metadata.start_mut().ok_or_else(||invalid("pick start is not ready"))?}else{&mut self.empty_start};let Some(remaining)=stage.prepare(owner,index,total,key,start,cx)? else{return Ok(FileOutcome::Pending)};self.input.tighten_remaining(remaining)?;self.remaining_set=true;return Ok(FileOutcome::Pending)}
  if !metadata.file_ready(){if !self.input.ready()&&!self.input.handoff_started(){self.input.advance(cx)?;return Ok(FileOutcome::Pending)}if self.input.output_mut().is_none(){self.input.handoff(cx)?;return Ok(FileOutcome::Pending)}let bytes=self.input.output_mut().ok_or_else(||invalid("decoded bytes are not ready"))?;metadata.build_file(bytes,cx)?;return Ok(FileOutcome::Pending)}
  if !stage.done(){let(start,file)=metadata.sources_mut(index==0).ok_or_else(||invalid("file owners are not ready"))?;stage.step(owner,index,total,key,start,file,cx)?;return Ok(FileOutcome::Pending)}
  if index+1<total{return Ok(FileOutcome::Staged)}
  if !finish.done(){stage.finish(owner,key,finish,cx)?;return Ok(FileOutcome::Pending)}
  if !self.pick_retired{self.pick_retired=stage.retire_completed(owner,cx)?;return Ok(FileOutcome::Pending)}
  Ok(FileOutcome::ReadyForAssembly)
 }
 /// 📦️ Borrows the settled final work's package, never the mounted session's intermediate slot.
 pub fn files_mut(&mut self)->Option<&mut Option<Files>>{self.finish.original_mut()?.files_mut()}
 /// 📏️ Quotes the next actual operation-owned close frontier.
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.input.empty(){return self.input.close_demands(body)}if !self.metadata.terminal_is_empty(){return self.metadata.selected_demand(body)}if !self.stage.terminal_is_empty(){return self.stage.selected_demand(body)}if !self.finish.terminal_is_empty(){return self.finish.selected_demand(body)}Ok(Default::default())}
 /// ♻️ Closes the original input and each work owner incrementally.
 pub fn close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if !self.input.empty(){self.input.close(cx)?;return Ok(false)}macro_rules! retire{($owner:ident)=>{if !self.$owner.terminal_is_empty(){super::retirement::step(&mut self.$owner,cx)?;return Ok(false)}}}retire!(metadata);retire!(stage);retire!(finish);Ok(true)}
 pub fn empty(&self)->bool{self.input.empty()&&self.metadata.terminal_is_empty()&&self.stage.terminal_is_empty()&&self.finish.terminal_is_empty()&&self.empty_start.is_none()}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
