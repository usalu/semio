//! 📃️ Begins the existing FILE_DESCRIPTION grammar on the accepted original paged lexer.
use super::natural_paged_opening::IfcPagedHeaderLexer;
use super::natural_paged_record::IfcPagedRecordFailure;
use crate::io::{NativeStepDescriptionPrefix,NativeStepTextPiece,NativeStepToken};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::{NaturalFilePagedSource,StepContext};
use semio_plugin::__job::{OriginalTurnFailure,receive_original_retained_work};
use std::mem::size_of;

/// 🪢️ Retains the accepted opening, authentic lexer and first description tokens together.
pub(super) struct IfcPagedDescription{header:IfcPagedHeaderLexer,prefix:NativeStepDescriptionPrefix,token:Option<NativeStepToken>,text:Option<NativeStepTextPiece>}
impl IfcPagedDescription{
 /// 🌱️ A refused admission preserves the accepted original header lexer.
 pub(super) fn admit(input:&mut Option<IfcPagedHeaderLexer>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if let Some(owner)=output.as_ref(){if input.is_some(){return Err(ValueError::invariant("paged STEP description has two sources").into())}owner.header.lexer().validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;return Ok(true)}
  let header=input.as_ref().ok_or_else(||ValueError::invariant("paged STEP header lexer is absent"))?;let (_,length)=header.lexer().validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;if header.lexer().offset()!=header.opening_end(){return Err(ValueError::invariant("paged STEP opening frontier changed").into())}if cx.is_cancelled()||cx.should_yield(){return Ok(false)}
  let demand=RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<IfcPagedHeaderLexer>>()+NativeStepDescriptionPrefix::admission_demand().copy_bytes,depth:2,..Default::default()};let grant=cx.retained_grant();if grant.maximum_items<2{return Ok(false)}let frontier=header.opening_end();
  let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.funds(demand,2)?||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let mut prefix=None;let made=NativeStepDescriptionPrefix::admit(length,frontier,&mut prefix,effect)?;let Some(prefix)=prefix else{return Ok(RetainedCloneStep::Progress(made.unwrap_or_default()))};*output=Some(Self{header:input.take().expect("paid accepted original header"),prefix,token:None,text:None});Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:2,copied_bytes:demand.copy_bytes,..Default::default()}))})?else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_some())
 }
 /// ✅️ The required record name and exact outer-list token are retained.
 pub(super) fn ready(&self)->bool{self.prefix.ready()}
 /// 📍️ Borrows exact original record and list extents only under the same Source.
 pub(super) fn frontier(&self,cx:&StepContext<'_>)->Result<Option<(usize,usize,usize)>,OriginalTurnFailure>{self.header.lexer().validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;Ok(self.prefix.origin().zip(self.prefix.outer_range()).map(|(origin,(start,end))|(origin,start,end)))}
 /// 👣️ Advances an original page byte, token handoff or existing header grammar decision.
 pub(super) fn advance(&mut self,cx:&mut StepContext<'_>)->Result<bool,IfcPagedRecordFailure>{
  self.header.lexer().validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;if cx.is_cancelled()||cx.should_yield()||self.ready(){return Ok(false)}
  if self.text.is_some(){let demand=RetirementDemand{copy_bytes:size_of::<Option<NativeStepTextPiece>>(),depth:1,..Default::default()};let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.funds(demand,1)?||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.text=None;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?else{return Ok(false)};let moved=result.as_ref().is_ok_and(|step|step.progress().copied_items!=0);receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;return Ok(moved)}
  if self.token.is_some(){let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|self.prefix.advance(&mut self.token,effect))?else{return Ok(false)};return match result{Ok(step)=>{let moved=step.is_some();receive_original_retained_work(cx,RetainedWorkOutcome{result:Ok::<_,ValueError>(RetainedCloneStep::Progress(step.unwrap_or_default())),work})?;Ok(moved)},Err(error)=>{let offset=error.offset;let failure=match receive_original_retained_work(cx,RetainedWorkOutcome{result:Err(error.cause),work}){Err(failure)=>failure,Ok(_)=>return Err(ValueError::invariant("paged STEP description refusal lost its error").into())};let offset=if failure.receipt_refusal.is_none()&&failure.context_refusal.is_none()&&failure.work_refusal.is_none(){Some(offset)}else{None};Err(IfcPagedRecordFailure{original:failure,offset})}}}
  if self.header.lexer_mut().take(&mut self.token,&mut self.text,cx)?{return Ok(true)}self.header.lexer_mut().advance(cx)
 }
 /// ♻️ Returns the pending original token, header grammar and exact source pages.
 pub(super) fn close_step(&mut self,output:&mut Option<NaturalFilePagedSource>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.header.lexer().validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;
  if self.token.is_some()||self.text.is_some(){let demand=RetirementDemand{copy_bytes:size_of::<Option<NativeStepToken>>()+size_of::<Option<NativeStepTextPiece>>(),depth:1,..Default::default()};let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.funds(demand,1)?||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.token=None;self.text=None;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;return Ok(false)}
  if !self.prefix.terminal_is_empty(){let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|self.prefix.close(effect))?else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result:result.map(|value|RetainedCloneStep::Progress(value.unwrap_or_default())),work})?;return Ok(false)}self.header.lexer_mut().close_step(output,cx)
 }
}

#[cfg(test)]
#[path = "natural-paged-description-tests.rs"]
mod tests;
