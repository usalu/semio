//! 📜️ Drives the existing STEP physical grammar over the exact validated paged source.
use super::natural_paged_utf8::IfcPagedUtf8;
use crate::io::{NativeStepRecordCursor,NativeStepRecordLimits,NativeStepRecordStep};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::{NaturalFilePagedSource,StepContext};
use semio_plugin::__job::{OriginalTurnFailure,receive_original_retained_work};
use std::mem::size_of;

/// 🪢️ Holds the validated original pages and their exact physical record scan together.
pub(super) struct IfcPagedRecord {source:IfcPagedUtf8,cursor:NativeStepRecordCursor,bytes:[u8;256],base:usize}

/// 🧭️ Preserves the scanner's original byte offset alongside the settled Source failure.
#[derive(Debug)]
pub(super) struct IfcPagedRecordFailure { pub(super) original:OriginalTurnFailure,pub(super) offset:Option<usize> }
impl From<OriginalTurnFailure> for IfcPagedRecordFailure { fn from(original:OriginalTurnFailure)->Self{Self{original,offset:None}} }
impl From<ValueError> for IfcPagedRecordFailure { fn from(original:ValueError)->Self{Self::from(OriginalTurnFailure::from(original))} }

impl IfcPagedRecord {
 /// 🌱️ Admits the actual validated pages; denial leaves the source in its caller slot.
 pub(super) fn admit(input:&mut Option<IfcPagedUtf8>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if let Some(owner)=output.as_ref(){if input.is_some(){return Err(ValueError::invariant("paged STEP has two source owners").into())}owner.source.validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;return Ok(true)}
  let source=input.as_mut().ok_or_else(||ValueError::invariant("paged STEP source is absent"))?;let (position,length)=source.validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP requires validated UTF-8"))?;
  if cx.is_cancelled()||cx.should_yield(){return Ok(false)}if position!=0{source.rewind_validated(cx)?;return Ok(false)}
  let quote=RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<IfcPagedUtf8>>()+NativeStepRecordCursor::admission_demand().copy_bytes,depth:2,..Default::default()};let grant=cx.retained_grant();
  if grant.maximum_items<2{return Ok(false)}
  let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
   if !effect.funds(quote,2)?||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
   let mut cursor=None;let made=NativeStepRecordCursor::admit_feed(length,NativeStepRecordLimits::framework(),&mut cursor,effect)?;
   let Some(cursor)=cursor else{return Ok(RetainedCloneStep::Progress(made.unwrap_or_default()))};
   *output=Some(Self{source:input.take().expect("original page source"),cursor,bytes:[0;256],base:0});
   Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:2,copied_bytes:quote.copy_bytes,..Default::default()}))
  })?else{return Ok(false)};
  receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_some())
 }
 /// 👣️ Advances one original byte through the shared physical record machine.
 pub(super) fn advance(&mut self,cx:&mut StepContext<'_>)->Result<Option<NativeStepRecordStep>,IfcPagedRecordFailure>{
  let (position,length)=self.source.validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;if cx.is_cancelled()||cx.should_yield(){return Ok(None)}
  let at=self.cursor.offset();if at>position||position>length||self.base>at{return Err(ValueError::invariant("paged STEP source frontier changed").into())}
  if at==position&&position<length{
   if self.base!=position{let demand=RetirementDemand{copy_bytes:size_of::<usize>(),depth:1,..Default::default()};let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.funds(demand,1)?||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.base=position;Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?else{return Ok(None)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;return Ok(None)}
   self.source.read_validated(&mut self.bytes,cx)?;return Ok(None)
  }
  let byte=if at<position{Some(*self.bytes.get(at-self.base).ok_or_else(||ValueError::invariant("paged STEP byte frontier is absent"))?)}else{None};let grant=cx.retained_grant();
  let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|self.cursor.advance_feed(at,byte,effect))?else{return Ok(None)};
  match result{Ok(step)=>{receive_original_retained_work(cx,RetainedWorkOutcome{result:Ok::<_,ValueError>(RetainedCloneStep::Progress(step.progress)),work})?;Ok(Some(step))},Err(error)=>{let offset=error.offset;let failure=match receive_original_retained_work(cx,RetainedWorkOutcome{result:Err(error.cause),work}){Err(failure)=>failure,Ok(_)=>return Err(ValueError::invariant("paged STEP refusal lost its error").into())};let offset=if failure.receipt_refusal.is_none()&&failure.context_refusal.is_none()&&failure.work_refusal.is_none(){Some(offset)}else{None};Err(IfcPagedRecordFailure{original:failure,offset})}}
 }
 /// 🎁️ Returns the same validated page owner after a complete scan for a later paid lexical pass.
 pub(super) fn finish(input:&mut Option<Self>,output:&mut Option<IfcPagedUtf8>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if let Some(source)=output.as_ref(){if input.is_some(){return Err(ValueError::invariant("paged STEP finish has two sources").into())}source.validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;return Ok(true)}
  let owner=input.as_mut().ok_or_else(||ValueError::invariant("paged STEP finish source is absent"))?;owner.source.validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;
  if !owner.cursor.complete(){return Err(ValueError::invariant("paged STEP scan is incomplete").into())}if cx.is_cancelled()||cx.should_yield(){return Ok(false)}
  if !owner.cursor.terminal_is_empty(){let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|owner.cursor.close(effect))?else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result:result.map(|value|RetainedCloneStep::Progress(value.unwrap_or_default())),work})?;return Ok(false)}
  let demand=RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<IfcPagedUtf8>>(),depth:1,..Default::default()};let grant=cx.retained_grant();
  let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.funds(demand,1)?||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}let Self{source,..}=input.take().expect("paid completed record owner");*output=Some(source);Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})?else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_some())
 }
 /// ♻️ Returns the record cursor and the same page source under original retirement.
 pub(super) fn close_step(&mut self,output:&mut Option<NaturalFilePagedSource>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.source.validated_extent(cx)?.ok_or_else(||ValueError::invariant("paged STEP source lost validation"))?;
  if !self.cursor.terminal_is_empty(){let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|self.cursor.close(effect))?else{return Ok(false)};receive_original_retained_work(cx,RetainedWorkOutcome{result:result.map(|value|RetainedCloneStep::Progress(value.unwrap_or_default())),work})?;return Ok(false)}
  self.source.return_source(output,cx)
 }
}

#[cfg(test)]
#[path = "natural-paged-record-tests.rs"]
mod tests;
