//! 🪡️ Writer's original typing algebra moves whole edits and composes borrowed splice inputs boundedly.
use semio_framework_job::{StepContext,OriginalConstructionAdmission,OriginalSourceBinding,OriginalCallerSourceLoan,OriginalTurnFailure,OriginalConstructionDemand,admit_original_construction_settled,close_original_retained_step,close_original_effect_step};
use semio_framework_value::{RetirementDemand,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,OriginalRetirementPoll,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneClose,NativeAllocationIdentity}};
use semio_plugin_decl_app::tool_contract::{OriginalTypingFoldPolicy,ArtifactOriginalTypingFoldFactory,ArtifactOriginalTypingFoldProducer};
use semio_framework_tool_typing_edit::OriginalTypingFold;
use semio_framework_text_splice_native::{TextSpliceView,OriginalTextSpliceComposer,OriginalTextSpliceComposition};
use semio_s_artifact_writer_writer_operations::{op::WriterMutation,schema::mutations::splice_text::SpliceText};
use std::mem::{ManuallyDrop,size_of};

/// 🏛️ The statically declared Writer algebra never falls back to a borrowed Clone callback.
pub static WRITER_ORIGINAL_TYPING_FOLD:WriterOriginalTypingFoldFactory=WriterOriginalTypingFoldFactory;
/// 🧭️ The concrete Writer producer is selected for its canonical mutation type.
pub fn original_typing_fold()->OriginalTypingFoldPolicy<WriterMutation>{OriginalTypingFoldPolicy::Factory(&WRITER_ORIGINAL_TYPING_FOLD)}
/// 🏭️ Writer declares one original producer for both whole-text and range-text edits.
pub struct WriterOriginalTypingFoldFactory;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"Writer typing fold changed its original source or mutation pair")}
fn fixed<T>()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<T>(),depth:1,..Default::default()}}
fn demand(d:RetirementDemand)->OriginalConstructionDemand{OriginalConstructionDemand{items:1,copy_bytes:d.copy_bytes,capacity_bytes:d.capacity_bytes,release_bytes:d.release_bytes,depth:d.depth}}
fn receipt(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,released_bytes:d.release_bytes}}
fn construct<T>(actual:&mut Option<usize>,build:impl FnOnce()->Result<(T,RetainedCloneProgress),ValueError>)->RetainedWorkOutcome<(T,RetainedCloneProgress)>{let result=build();if let Ok((_,progress))=&result{if progress.retained_capacity_bytes!=0&&actual.is_none(){*actual=Some(progress.retained_capacity_bytes)}}RetainedWorkOutcome{result,work:1}}
fn settle<O>(cx:&mut StepContext<'_>,admission:&mut OriginalConstructionAdmission,output:&mut Option<O>,d:RetirementDemand,build:impl FnOnce()->Result<(O,RetainedCloneProgress),ValueError>)->Result<bool,OriginalTurnFailure>{admit_original_construction_settled(cx,admission,output,demand(d),1,|_,actual|construct(actual,build))}
fn stepped(step:Result<RetainedCloneStep,ValueError>)->RetainedWorkOutcome{RetainedWorkOutcome{result:step,work:1}}
fn begun(turn:RetainedWorkOutcome<Option<RetainedCloneStep>>)->OriginalRetirementPoll{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into),work:turn.work})}
fn pair(previous:&[WriterMutation],incoming:&[WriterMutation])->(usize,usize,usize,usize){(previous.as_ptr()as usize,previous.len(),incoming.as_ptr()as usize,incoming.len())}
fn views<'a>(previous:&'a[WriterMutation],incoming:&'a[WriterMutation])->Option<(TextSpliceView<'a>,TextSpliceView<'a>)>{
 let([WriterMutation::SpliceText(a)],[WriterMutation::SpliceText(b)])=(previous,incoming)else{return None};
 let view=|p:&'a SpliceText|TextSpliceView{start:p.start,deleted:p.deleted.as_str(),insert:p.insert.as_str(),before:p.before.as_str(),after:p.after.as_str()};
 Some((view(a),view(b)))
}
impl ArtifactOriginalTypingFoldFactory<WriterMutation> for WriterOriginalTypingFoldFactory{
 fn birth_demands(&self,_:&[WriterMutation],_:&[WriterMutation],_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{capacity_bytes:size_of::<WriterOriginalTypingFold>(),..fixed::<WriterOriginalTypingFold>()})}
 fn admit(&self,previous:&[WriterMutation],incoming:&[WriterMutation],cx:&mut StepContext<'_>,output:&mut Option<Box<dyn ArtifactOriginalTypingFoldProducer<WriterMutation>>>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?;
  let d=self.birth_demands(previous,incoming,cx.retained_grant().maximum_copy_bytes)?;let binding=OriginalSourceBinding::borrow(cx);let identity=pair(previous,incoming);let body=cx.retained_grant().maximum_copy_bytes;
  let mut admission=OriginalConstructionAdmission::default();let mut fold:Option<Box<WriterOriginalTypingFold>>=None;
  let settled=admit_original_construction_settled(cx,&mut admission,&mut fold,demand(d),1,|native,actual|construct(actual,||{let decoder=(native.ledger_identity(),native.retirement_recipient_identity().ok_or_else(invalid)?);Ok((Box::new(WriterOriginalTypingFold{binding,decoder,identity,body,phase:0,closing:false,caller:ManuallyDrop::new(None),composer:ManuallyDrop::new(None),composition:ManuallyDrop::new(None),decision:ManuallyDrop::new(None),retirement:Default::default(),construction:Default::default()}),receipt(d)))}))?;
  if let Some(mut owner)=fold.take(){std::mem::swap(&mut owner.construction,&mut admission);*output=Some(owner as Box<dyn ArtifactOriginalTypingFoldProducer<WriterMutation>>)}
  Ok(settled)
 }
}
struct WriterOriginalTypingFold{
 binding:OriginalSourceBinding,decoder:(NativeAllocationIdentity,u64),identity:(usize,usize,usize,usize),body:usize,phase:u8,closing:bool,
 caller:ManuallyDrop<Option<OriginalCallerSourceLoan>>,composer:ManuallyDrop<Option<Box<OriginalTextSpliceComposer>>>,composition:ManuallyDrop<Option<OriginalTextSpliceComposition>>,decision:ManuallyDrop<Option<OriginalTypingFold<WriterMutation>>>,retirement:RetainedCloneClose,construction:OriginalConstructionAdmission,
}
impl WriterOriginalTypingFold{
 fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{
  if !self.binding.matches(cx)||cx.native_receiving_identity()!=Some(self.decoder){return Err(invalid().into())}
  if let Some(caller)=self.caller.as_ref(){caller.validate_context(cx)?;}Ok(())
 }
 fn validate_close(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{
  if !self.binding.matches(cx)||cx.native_receiving_identity()!=Some(self.decoder){return Err(invalid().into())}
  if let Some(caller)=self.caller.as_ref(){if !caller.terminal_is_empty(){caller.validate_retirement_context(cx)?;}}Ok(())
 }
 fn validate_pair(&self,previous:&[WriterMutation],incoming:&[WriterMutation])->Result<(),ValueError>{if self.identity!=pair(previous,incoming){return Err(invalid())}Ok(())}
 fn transition(&mut self,phase:u8,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let d=fixed::<u8>();let mut done=None;let mut admission=std::mem::take(&mut self.construction);let settled=settle(cx,&mut admission,&mut done,d,||{self.phase=phase;Ok(((),receipt(d)))});self.construction=admission;settled}
 fn close_composer(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let Some(composer)=self.composer.as_mut()else{return Ok(true)};
  if !composer.terminal_is_empty(){composer.close_step(cx)?;return Ok(false)}
  let d=OriginalTextSpliceComposer::release_demands();close_original_retained_step(cx,d,|_|{drop(self.composer.take());stepped(Ok(RetainedCloneStep::Complete(receipt(d))))})?;Ok(self.composer.is_none())
 }
 fn make_decision(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let composed=matches!(self.composition.as_ref(),Some(OriginalTextSpliceComposition::Composed(_)));
  let d=RetirementDemand{capacity_bytes:if composed{size_of::<WriterMutation>()}else{0},..fixed::<(OriginalTextSpliceComposition,OriginalTypingFold<WriterMutation>,WriterMutation,u8)>()};
  let mut admission=std::mem::take(&mut self.construction);let settled=settle(cx,&mut admission,&mut self.decision,d,||{
   let result=match self.composition.take().ok_or_else(invalid)?{
    OriginalTextSpliceComposition::Composed(splice)=>{let mut net=Vec::with_capacity(1);net.push(WriterMutation::SpliceText(SpliceText{start:splice.start,deleted:splice.deleted,insert:splice.insert,before:splice.before,after:splice.after}));OriginalTypingFold::Net(net)},
    OriginalTextSpliceComposition::Cancelled=>OriginalTypingFold::Net(Vec::new()),
    OriginalTextSpliceComposition::Disjoint=>OriginalTypingFold::Split,
   };self.phase=3;Ok((result,receipt(d)))
  });self.construction=admission;settled
 }
}
impl ArtifactOriginalTypingFoldProducer<WriterMutation> for WriterOriginalTypingFold{
 fn demands(&self,previous:&[WriterMutation],incoming:&[WriterMutation],body:usize)->Result<RetirementDemand,ValueError>{
  self.validate_pair(previous,incoming)?;
  if self.closing{return self.close_demands(body)}
  if self.caller.is_none(){return Ok(RetirementDemand{depth:1,..Default::default()})}
  match self.phase{
   0=>if views(previous,incoming).is_some(){if self.composer.is_none(){Ok(OriginalTextSpliceComposer::birth_demands())}else{Ok(fixed::<u8>())}}else{Ok(fixed::<(OriginalTypingFold<WriterMutation>,u8)>())},
   1=>{let(a,b)=views(previous,incoming).ok_or_else(invalid)?;let composer=self.composer.as_ref().ok_or_else(invalid)?;if self.composition.is_some(){Ok(fixed::<u8>())}else if composer.ready(){composer.take_demands()}else{composer.demands(a,b,body)}},
   2=>if let Some(composer)=self.composer.as_ref(){if composer.terminal_is_empty(){Ok(OriginalTextSpliceComposer::release_demands())}else{composer.close_demands(body)}}else{let composed=matches!(self.composition.as_ref(),Some(OriginalTextSpliceComposition::Composed(_)));Ok(RetirementDemand{capacity_bytes:if composed{size_of::<WriterMutation>()}else{0},..fixed::<(OriginalTextSpliceComposition,OriginalTypingFold<WriterMutation>,WriterMutation,u8)>()})},
   3|4=>Ok(Default::default()),
   _=>Err(invalid()),
  }
 }
 fn advance(&mut self,previous:&[WriterMutation],incoming:&[WriterMutation],cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;self.validate_pair(previous,incoming)?;if self.closing{return Err(invalid().into())}if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"Writer original typing fold was cancelled").into())}if self.ready(){return Ok(true)}
  if self.caller.is_none(){cx.original_source_parent()?.admit_loan(&mut self.caller,cx)?;return Ok(false)}
  match self.phase{
   0=>{if let Some((a,b))=views(previous,incoming){if self.composer.is_none(){OriginalTextSpliceComposer::admit(a,b,semio_ui_scene_views::TEXT_SPLICE_CONTEXT_SCALARS,cx,&mut self.construction,&mut self.composer)?;}else{self.transition(1,cx)?;}}else{let replace=matches!((previous,incoming),([WriterMutation::EditText(_)],[WriterMutation::EditText(_)]));let d=fixed::<(OriginalTypingFold<WriterMutation>,u8)>();let mut admission=std::mem::take(&mut self.construction);let settled=settle(cx,&mut admission,&mut self.decision,d,||{self.phase=3;Ok((if replace{OriginalTypingFold::ReplaceIncoming}else{OriginalTypingFold::Split},receipt(d)))});self.construction=admission;settled?;}},
   1=>{if self.composition.is_some(){self.transition(2,cx)?;}else{let(a,b)=views(previous,incoming).ok_or_else(invalid)?;let composer=self.composer.as_mut().ok_or_else(invalid)?;if composer.ready(){composer.take_into(&mut self.composition,cx)?;}else{composer.advance(a,b,cx)?;}}},
   2=>{if self.composer.is_some(){self.close_composer(cx)?;}else{self.make_decision(cx)?;}},
   _=>return Err(invalid().into()),
  }Ok(self.ready())
 }
 fn ready(&self)->bool{self.phase==3&&!self.closing&&self.decision.is_some()}
 fn take_demands(&self)->Result<RetirementDemand,ValueError>{if !self.ready(){return Err(invalid())}Ok(fixed::<(Option<OriginalTypingFold<WriterMutation>>,u8)>())}
 fn take_into(&mut self,output:&mut Option<OriginalTypingFold<WriterMutation>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if output.is_some(){return Err(invalid().into())}let d=self.take_demands()?;let mut admission=std::mem::take(&mut self.construction);let settled=settle(cx,&mut admission,output,d,||{self.phase=4;Ok((self.decision.take().ok_or_else(invalid)?,receipt(d)))});self.construction=admission;settled
 }
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if !self.closing{return Ok(fixed::<bool>())}
  if let Some(composer)=self.composer.as_ref(){return if composer.terminal_is_empty(){Ok(OriginalTextSpliceComposer::release_demands())}else{composer.close_demands(body)}}
  if !self.retirement.is_empty(){return self.retirement.demands(self.body)}
  if self.composition.is_some(){return self.retirement.next_owner_demands::<OriginalTextSpliceComposition>(true,&None,self.body)}
  if self.decision.is_some(){return self.retirement.next_owner_demands::<OriginalTypingFold<WriterMutation>>(true,&None,self.body)}
  if let Some(caller)=self.caller.as_ref(){return Ok(caller.retirement_demands())}Ok(fixed::<u8>())
 }
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate_close(cx)?;if self.terminal_is_empty(){return Ok(true)}
  if !self.closing{let d=fixed::<bool>();close_original_retained_step(cx,d,|_|{self.closing=true;stepped(Ok(RetainedCloneStep::Progress(receipt(d))))})?;return Ok(false)}
  if self.composer.is_some(){self.close_composer(cx)?;return Ok(false)}
  if !self.retirement.is_empty(){let d=self.retirement.demands(self.body)?;let body=self.body;close_original_effect_step(cx,d,|effect|self.retirement.step_granted(body,effect))?;return Ok(false)}
  if self.composition.is_some(){let d=self.retirement.next_owner_demands::<OriginalTextSpliceComposition>(true,&None,self.body)?;close_original_effect_step(cx,d,|effect|begun(self.retirement.begin_granted(&mut self.composition,effect)))?;return Ok(false)}
  if self.decision.is_some(){let d=self.retirement.next_owner_demands::<OriginalTypingFold<WriterMutation>>(true,&None,self.body)?;close_original_effect_step(cx,d,|effect|begun(self.retirement.begin_granted(&mut self.decision,effect)))?;return Ok(false)}
  if let Some(caller)=self.caller.as_mut(){caller.close_step(cx.original_source_parent()?,cx)?;if caller.terminal_is_empty(){drop(self.caller.take());}return Ok(false)}
  if !self.construction.terminal_is_empty(){self.construction.close_step(cx)?;return Ok(false)}
  let d=fixed::<u8>();close_original_retained_step(cx,d,|_|{self.phase=5;stepped(Ok(RetainedCloneStep::Complete(receipt(d))))})?;Ok(self.terminal_is_empty())
 }
 fn terminal_is_empty(&self)->bool{self.phase==5&&self.caller.is_none()&&self.composer.is_none()&&self.composition.is_none()&&self.decision.is_none()&&self.retirement.is_empty()&&self.construction.terminal_is_empty()}
}
impl Drop for WriterOriginalTypingFold{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"Writer original typing producer requires paid closure")}}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
