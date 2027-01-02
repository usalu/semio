//! 🔤️ Retains the validated original pages with the actual paid STEP lexical machine.
use super::natural_paged_utf8::IfcPagedUtf8;
use super::natural_paged_record::IfcPagedRecordFailure;
use crate::io::{NativeStepSubsetLexer,NativeStepTextPiece,NativeStepToken};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::{NaturalFilePagedSource,StepContext};
use semio_plugin::__job::{OriginalTurnFailure,receive_original_retained_work};
use std::mem::size_of;

/// 🪢️ Holds the validated page reader, lexical state and both pending emission slots.
pub(super) struct IfcPagedLexer {source:IfcPagedUtf8,lexer:NativeStepSubsetLexer,bytes:[u8;256],base:usize,token:Option<NativeStepToken>,text:Option<NativeStepTextPiece>}
impl IfcPagedLexer {
 /// 🌱️ Denied admission leaves the exact validated reader with its caller.
 pub(super) fn admit(input:&mut Option<IfcPagedUtf8>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if let Some(owner)=output.as_ref(){if input.is_some(){return Err(ValueError::invariant("paged STEP lexer has two sources").into())}owner.source.validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;return Ok(true)}
  let source=input.as_mut().ok_or_else(||ValueError::invariant("paged STEP lexer source is absent"))?;let (position,length)=source.validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP lexer requires validated UTF-8"))?;
  if cx.is_cancelled()||cx.should_yield(){return Ok(false)}if position!=0{source.rewind_validated(cx)?;return Ok(false)}
  let demand=RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<IfcPagedUtf8>>()+NativeStepSubsetLexer::admission_demand().copy_bytes,depth:2,..Default::default()};let grant=cx.retained_grant();
  if grant.maximum_items<2{return Ok(false)}
  let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.funds(demand,2)?||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let mut lexer=None;let made=NativeStepSubsetLexer::admit_feed(length,&mut lexer,effect)?;let Some(lexer)=lexer else{return Ok(RetainedCloneStep::Progress(made.unwrap_or_default()))};*output=Some(Self{source:input.take().expect("paid original page source"),lexer,bytes:[0;256],base:0,token:None,text:None});Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:2,copied_bytes:demand.copy_bytes,..Default::default()}))})?else{return Ok(false)};
  receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_some())
 }
 /// ✅️ Reports completion only after both exact emissions have been taken.
 pub(super) fn complete(&self)->bool{self.lexer.complete()&&self.token.is_none()&&self.text.is_none()}
 /// 📍️ Borrows the current physical byte frontier.
 pub(super) fn offset(&self)->usize{self.lexer.offset()}
 /// 🪪️ Checks the original page custody for a downstream token consumer.
 pub(super) fn validated_extent(&self,cx:&StepContext<'_>)->Result<Option<(usize,usize)>,OriginalTurnFailure>{self.source.validated_extent(cx)}
 /// 🌱️ A fresh semantic consumer starts before any token or byte is consumed.
 pub(super) fn fresh(&self)->bool{self.lexer.offset()==0&&self.token.is_none()&&self.text.is_none()&&!self.lexer.complete()}
 /// 👣️ Advances the existing lexer over one authenticated page byte or one bounded page read.
 pub(super) fn advance(&mut self,cx:&mut StepContext<'_>)->Result<bool,IfcPagedRecordFailure>{
  let (position,length)=self.source.validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;if cx.is_cancelled()||cx.should_yield()||self.token.is_some()||self.text.is_some()||self.lexer.complete(){return Ok(false)}
  let at=self.lexer.offset();if at>position||position>length||self.base>at{return Err(ValueError::invariant("paged STEP lexer frontier changed").into())}
  if at==position&&position<length{if self.base!=position{let demand=RetirementDemand{copy_bytes:size_of::<usize>(),depth:1,..Default::default()};let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.funds(demand,1)?||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.base=position;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?else{return Ok(false)};let moved=result.as_ref().is_ok_and(|step|step.progress().copied_items!=0);receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;return Ok(moved)}return Ok(self.source.read_validated(&mut self.bytes,cx)?.is_some())}
  let byte=if at<position{Some(*self.bytes.get(at-self.base).ok_or_else(||ValueError::invariant("paged STEP lexer byte is absent"))?)}else{None};let grant=cx.retained_grant();
  let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|self.lexer.advance_feed(at,byte,&mut self.token,&mut self.text,effect))?else{return Ok(false)};
  match result{Ok(step)=>{let moved=step.is_some();receive_original_retained_work(cx,RetainedWorkOutcome{result:Ok::<_,ValueError>(RetainedCloneStep::Progress(step.unwrap_or_default())),work})?;Ok(moved)},Err(error)=>{let offset=error.offset;let failure=match receive_original_retained_work(cx,RetainedWorkOutcome{result:Err(error.cause),work}){Err(failure)=>failure,Ok(_)=>return Err(ValueError::invariant("paged STEP lexer refusal lost its error").into())};let offset=if failure.receipt_refusal.is_none()&&failure.context_refusal.is_none()&&failure.work_refusal.is_none(){Some(offset)}else{None};Err(IfcPagedRecordFailure{original:failure,offset})}}
 }
 /// 📤️ Donates the exact pending token and text piece only after a funded Source turn.
 pub(super) fn take(&mut self,token:&mut Option<NativeStepToken>,text:&mut Option<NativeStepTextPiece>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.source.validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;if token.is_some()||text.is_some(){return Err(ValueError::invariant("paged STEP lexer output is occupied").into())}if self.token.is_none()&&self.text.is_none()||cx.is_cancelled()||cx.should_yield(){return Ok(false)}
  let demand=RetirementDemand{copy_bytes:2*size_of::<Option<NativeStepToken>>()+2*size_of::<Option<NativeStepTextPiece>>(),depth:1,..Default::default()};let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.funds(demand,1)?||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*token=self.token.take();*text=self.text.take();Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?else{return Ok(false)};let moved=result.as_ref().is_ok_and(|step|step.progress().copied_items!=0);receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(moved)
 }
 /// ♻️ Returns pending inline outputs, the lexer and exact original pages during retirement.
 pub(super) fn close_step(&mut self,output:&mut Option<NaturalFilePagedSource>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.source.validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;
  if self.token.is_some()||self.text.is_some(){let demand=RetirementDemand{copy_bytes:size_of::<Option<NativeStepToken>>()+size_of::<Option<NativeStepTextPiece>>(),depth:1,..Default::default()};let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.funds(demand,1)?||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.token=None;self.text=None;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;return Ok(false)}
  if !self.lexer.terminal_is_empty(){let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|self.lexer.close(effect))?else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result:result.map(|value|RetainedCloneStep::Progress(value.unwrap_or_default())),work})?;return Ok(false)}self.source.return_source(output,cx)
 }
}

#[cfg(test)]
#[path = "natural-paged-lexer-tests.rs"]
mod tests;
