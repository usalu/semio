//! 📚️ Consumes the actual paged lexical owner through the existing STEP opening grammar.
use super::natural_paged_lexer::IfcPagedLexer;
use super::natural_paged_record::IfcPagedRecordFailure;
use crate::io::{NativeStepOpeningTokens,NativeStepTextPiece,NativeStepToken};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::{NaturalFilePagedSource,StepContext};
use semio_plugin::__job::{OriginalTurnFailure,receive_original_retained_work};
use std::mem::size_of;

/// 🪢️ Keeps authentic pages, lexer and pending grammar token in the same original owner.
pub(super) struct IfcPagedOpening {lexer:IfcPagedLexer,opening:NativeStepOpeningTokens,token:Option<NativeStepToken>,text:Option<NativeStepTextPiece>}
/// 🪪️ Carries the exact lexer with its accepted original exchange-opening frontier.
pub(super) struct IfcPagedHeaderLexer {lexer:IfcPagedLexer,opening_end:usize}
impl IfcPagedHeaderLexer{
 /// 📍️ Borrows the accepted original exchange frontier.
 pub(super) fn opening_end(&self)->usize{self.opening_end}
 /// 📖️ Borrows the exact associated original lexer.
 pub(super) fn lexer(&self)->&IfcPagedLexer{&self.lexer}
 /// 🪢️ Advances only the associated original lexer.
 pub(super) fn lexer_mut(&mut self)->&mut IfcPagedLexer{&mut self.lexer}
}
impl IfcPagedOpening {
 /// 🌱️ A refused admission leaves the untouched lexical owner in its input slot.
 pub(super) fn admit(input:&mut Option<IfcPagedLexer>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if let Some(owner)=output.as_ref(){if input.is_some(){return Err(ValueError::invariant("paged STEP opening has two sources").into())}owner.lexer.validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;return Ok(true)}
  let lexer=input.as_ref().ok_or_else(||ValueError::invariant("paged STEP opening lexer is absent"))?;let (_,length)=lexer.validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;if !lexer.fresh(){return Err(ValueError::invariant("paged STEP opening requires a fresh original lexer").into())}if cx.is_cancelled()||cx.should_yield(){return Ok(false)}
  let demand=RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<IfcPagedLexer>>()+NativeStepOpeningTokens::admission_demand().copy_bytes,depth:2,..Default::default()};let grant=cx.retained_grant();if grant.maximum_items<2{return Ok(false)}
  let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.funds(demand,2)?||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let mut opening=None;let made=NativeStepOpeningTokens::admit(length,&mut opening,effect)?;let Some(opening)=opening else{return Ok(RetainedCloneStep::Progress(made.unwrap_or_default()))};*output=Some(Self{lexer:input.take().expect("paid original lexer"),opening,token:None,text:None});Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:2,copied_bytes:demand.copy_bytes,..Default::default()}))})?else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_some())
 }
 /// ✅️ The same grammar accepted the original opening tokens.
 pub(super) fn ready(&self)->bool{self.opening.ready()}
 /// 📍️ Borrows the accepted original byte frontier.
 pub(super) fn offset(&self)->usize{self.opening.offset()}
 /// 👣️ Advances one original byte, paid token handoff or existing grammar decision.
 pub(super) fn advance(&mut self,cx:&mut StepContext<'_>)->Result<bool,IfcPagedRecordFailure>{
  self.lexer.validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;if cx.is_cancelled()||cx.should_yield()||self.ready(){return Ok(false)}
  if self.text.is_some(){let demand=RetirementDemand{copy_bytes:size_of::<Option<NativeStepTextPiece>>(),depth:1,..Default::default()};let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.funds(demand,1)?||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.text=None;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?else{return Ok(false)};let moved=result.as_ref().is_ok_and(|step|step.progress().copied_items!=0);receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;return Ok(moved)}
  if self.token.is_some(){let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|self.opening.advance(&mut self.token,effect))?else{return Ok(false)};return match result{Ok(step)=>{let moved=step.is_some();receive_original_retained_work(cx,RetainedWorkOutcome{result:Ok::<_,ValueError>(RetainedCloneStep::Progress(step.unwrap_or_default())),work})?;Ok(moved)},Err(error)=>{let offset=error.offset;let failure=match receive_original_retained_work(cx,RetainedWorkOutcome{result:Err(error.cause),work}){Err(failure)=>failure,Ok(_)=>return Err(ValueError::invariant("paged STEP opening refusal lost its error").into())};let offset=if failure.receipt_refusal.is_none()&&failure.context_refusal.is_none()&&failure.work_refusal.is_none(){Some(offset)}else{None};Err(IfcPagedRecordFailure{original:failure,offset})}}}
  if self.lexer.take(&mut self.token,&mut self.text,cx)?{return Ok(true)}self.lexer.advance(cx)
 }
 /// 🎁️ Returns the same lexical owner and its exact next byte after successful grammar.
 pub(super) fn finish(input:&mut Option<Self>,output:&mut Option<IfcPagedHeaderLexer>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if let Some(header)=output.as_ref(){if input.is_some(){return Err(ValueError::invariant("paged STEP opening finish has two sources").into())}header.lexer.validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;return Ok(true)}
  let owner=input.as_mut().ok_or_else(||ValueError::invariant("paged STEP opening owner is absent"))?;owner.lexer.validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;if !owner.ready()||owner.token.is_some()||owner.text.is_some()||owner.opening.offset()!=owner.lexer.offset(){return Err(ValueError::invariant("paged STEP opening is incomplete").into())}if cx.is_cancelled()||cx.should_yield(){return Ok(false)}
  if !owner.opening.terminal_is_empty(){let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|owner.opening.close(effect))?else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result:result.map(|value|RetainedCloneStep::Progress(value.unwrap_or_default())),work})?;return Ok(false)}
  let demand=RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<IfcPagedHeaderLexer>>(),depth:1,..Default::default()};let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.funds(demand,1)?||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let Self{lexer,opening,..}=input.take().expect("paid completed opening owner");let opening_end=opening.offset();*output=Some(IfcPagedHeaderLexer{lexer,opening_end});Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_some())
 }
 /// ♻️ Returns pending inline output, the grammar and original pages under retirement.
 pub(super) fn close_step(&mut self,output:&mut Option<NaturalFilePagedSource>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.lexer.validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;
  if self.token.is_some()||self.text.is_some(){let demand=RetirementDemand{copy_bytes:size_of::<Option<NativeStepToken>>()+size_of::<Option<NativeStepTextPiece>>(),depth:1,..Default::default()};let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.funds(demand,1)?||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.token=None;self.text=None;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;return Ok(false)}
  if !self.opening.terminal_is_empty(){let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|self.opening.close(effect))?else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result:result.map(|value|RetainedCloneStep::Progress(value.unwrap_or_default())),work})?;return Ok(false)}self.lexer.close_step(output,cx)
 }
}

#[cfg(test)]
#[path = "natural-paged-opening-tests.rs"]
mod tests;
