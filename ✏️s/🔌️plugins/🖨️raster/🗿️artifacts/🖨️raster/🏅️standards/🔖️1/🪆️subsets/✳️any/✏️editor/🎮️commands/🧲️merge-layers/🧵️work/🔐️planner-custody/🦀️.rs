//! 🔐️ Unactivated owner of original materialization custody and funded retirement.
use std::mem::ManuallyDrop;
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{OriginalRetirementOutcome,OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind,retained_clone::RetainedCloneClose,work::RetainedWorkLedger};
use semio_plugin::retained_command::ArtifactCommandInputs;
use semio_s_artifact_raster_raster_editor_commands::{commands::work_app::RasterWorkApp,RasterCommand};
use semio_s_artifact_raster_raster_merge_set::{materialization::SelectionMaterialization,MergeSet};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
#[path="🪪️identity/🦀️.rs"] mod identity;
#[path="📥️selection/🦀️.rs"] pub mod selection;
use self::identity::SourceIdentity;

fn refused(kind:ValueRefusalKind,message:&'static str)->ValueError {ValueError::literal(kind,message)}

/// 🔒️ Holds a materializer until its exact source has transferred or the original owner retires it.
pub struct MaterializationOwner {source:SourceIdentity,data:ManuallyDrop<Option<SelectionMaterialization>>,retirement:RetainedCloneClose,pending:RetirementDemand,closing:bool,failed:bool}
impl MaterializationOwner {
 /// 🌱️ Takes an already funded materializer; its caller must fund the inline owner birth and retain the original sources.
 pub fn new(command:&RasterCommand,snapshot:&RasterSnapshot,ids:&[String],data:SelectionMaterialization)->Self {Self{source:SourceIdentity::new(command,snapshot,ids),data:ManuallyDrop::new(Some(data)),retirement:Default::default(),pending:RetirementDemand{depth:1,..Default::default()},closing:false,failed:false}}
 /// ⛽️ Returns a conservative fixed source traversal ceiling for one step.
 pub fn minimum_work(&self)->u64 {129}
 /// 🎟️ Quotes the next retained demand from the previous original turn.
 pub fn demands(&self)->RetirementDemand {self.pending}
 fn advance(&mut self,command:&RasterCommand,snapshot:&RasterSnapshot,ids:&[String],body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementOutcome {
  let grant=effect.grant();let idle=||RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0};
  let fail=|error:ValueError|RetainedWorkOutcome{result:Err(error.into()),work:0};
  if self.closing||self.failed {return fail(refused(ValueRefusalKind::Canceled,"raster.merge-materialization-inactive"));}
  if !self.source.matches(command,snapshot,ids) {self.failed=true;return fail(refused(ValueRefusalKind::InvariantViolated,"raster.merge-source-revision-changed"));}
  if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,self.pending) {return idle();}
  let remaining=match effect.remaining_work_units() {Ok(value)=>value,Err(error)=>return fail(error)};
  if remaining<self.minimum_work() {return idle();}
  let mut work=RetainedWorkLedger::new(grant);
  let result=self.data.as_mut().unwrap().step(&snapshot.layers,body,false,&mut work,effect.actual());
  if !work.blocked()&&work.receipt()==RetainedCloneProgress::default() {work.copy_bytes(0);}
  self.pending=work.next_demand();let progress=work.receipt();let cpu=128+work.actual_work();
  let result=match result {Ok(done)=>Ok(if done {RetainedCloneStep::Complete(progress)} else {RetainedCloneStep::Progress(progress)}),Err(message)=>{self.failed=true;Err(refused(ValueRefusalKind::InvalidValue,message).with_retained_progress(progress))}};
  let settled=match RetirementPollExit::pay(effect,cpu) {Ok(())=>Ok(()),Err(_)=>Err(refused(ValueRefusalKind::WorkLimit,"raster.merge-materialization-work"))};
  semio_framework_value::settle_original_retirement_work(RetainedWorkOutcome{result,work:cpu},settled)
 }
 /// 🔐️ Validates the captured snapshot issuer and advances only under its original source effect.
 pub fn advance_bound<A:RasterWorkApp>(&mut self,input:&ArtifactCommandInputs<'_,A>,ids:&[String],body:usize,cx:&mut StepContext<'_>)->Result<Option<OriginalRetirementOutcome>,OriginalTurnFailure> {
  if cx.is_cancelled() {self.cancel();return Err(refused(ValueRefusalKind::Canceled,"raster.merge-materialization-cancelled").into());}
  if let Err(error)=input.snapshot_read.validate_current(input.snapshot,cx) {self.failed=true;return Err(error.into());}
  let selected=match selection::selected_ids(input.command,input.interaction) {Ok(selected)=>selected,Err(error)=>{self.failed=true;return Err(error.into());}};
  if selected.as_ptr()!=ids.as_ptr()||selected.len()!=ids.len() {self.failed=true;return Err(refused(ValueRefusalKind::InvariantViolated,"raster.merge-selection-source-changed").into());}
  let grant=cx.retained_grant();
  Ok(cx.with_original_source_effect(grant,|_,effect|self.advance(input.command,input.snapshot,ids,body,effect))?.map(|(turn,_)|turn))
 }
 fn take_output(&mut self,grant:RetainedCloneGrant)->RetainedWorkOutcome<Option<(MergeSet,RetainedCloneProgress)>> {
  if self.closing||self.failed {return RetainedWorkOutcome{result:Ok(None),work:0};}
  let mut work=RetainedWorkLedger::new(grant);let output=self.data.as_mut().and_then(|data|data.take_output(&mut work));let progress=work.receipt();
  let moved=output.is_some();RetainedWorkOutcome{result:Ok(output.map(|output|(output,progress))),work:if moved{1}else{0}}
 }
 /// 📦️ Revalidates source custody before transfer; the caller must seat the output before settling its receipt, and this owner still requires funded close.
 pub fn take_output_bound<A:RasterWorkApp>(&mut self,input:&ArtifactCommandInputs<'_,A>,ids:&[String],cx:&mut StepContext<'_>)->Result<RetainedWorkOutcome<Option<(MergeSet,RetainedCloneProgress)>>,OriginalTurnFailure> {
  if cx.is_cancelled() {self.cancel();return Err(refused(ValueRefusalKind::Canceled,"raster.merge-materialization-cancelled").into());}
  if let Err(error)=input.snapshot_read.validate_current(input.snapshot,cx) {self.failed=true;return Err(error.into());}
  let selected=match selection::selected_ids(input.command,input.interaction) {Ok(selected)=>selected,Err(error)=>{self.failed=true;return Err(error.into());}};
  if selected.as_ptr()!=ids.as_ptr()||selected.len()!=ids.len() {self.failed=true;return Err(refused(ValueRefusalKind::InvariantViolated,"raster.merge-selection-source-changed").into());}
  if !self.source.matches(input.command,input.snapshot,ids) {self.failed=true;return Err(refused(ValueRefusalKind::InvariantViolated,"raster.merge-source-revision-changed").into());}
  Ok(self.take_output(cx.retained_grant()))
 }
 /// 🛑️ Prevents further work while preserving every unfinished owner for retirement.
 pub fn cancel(&mut self) {self.closing=true;}
 /// 📏️ Quotes the next original retirement step.
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError> {self.retirement.next_owner_demands::<SelectionMaterialization>(self.data.is_some(),&None,body)}
 /// ♻️ Advances the original retained close without dropping unfinished buffers.
 pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll {
  if !self.closing {return RetirementPollExit::settle(effect,Err(refused(ValueRefusalKind::InvariantViolated,"raster.merge-close-intent").into()));}
  if !self.retirement.is_empty() {return self.retirement.step_granted(body,effect);}
  let result=self.retirement.begin_granted(&mut self.data,effect).result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into);
  RetirementPollExit::settle(effect,result)
 }
 /// 🏁️ Whether all retained custody has been retired.
 pub fn terminal_is_empty(&self)->bool {self.data.is_none()&&self.retirement.is_empty()}
}
impl Drop for MaterializationOwner {
 fn drop(&mut self) {assert!(std::thread::panicking()||self.terminal_is_empty(),"merge materialization retains original custody until funded close");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.data)}}}
}
#[cfg(test)] #[path="🧪️tests/🦀️.rs"] mod tests;
#[cfg(test)] #[path="🧪️tests/selection.rs"] mod selection_tests;
