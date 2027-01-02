//! 📖️ A funded UTF-8 frontier over the original paged natural-file owner.
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::{NaturalFilePagedRead,NaturalFilePagedSource,StepContext};
use semio_plugin::__job::{OriginalTurnFailure,receive_original_retained_work};
use std::mem::size_of;

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub(super) enum PagedUtf8Step { Yield, Progress, Valid, Invalid }

/// 🪢️ Keeps the original page reader and at most three incomplete UTF-8 bytes.
pub(super) struct IfcPagedUtf8 {
 reader:NaturalFilePagedRead, bytes:[u8;256], base:usize, checked:usize, tail:[u8;3], tail_len:usize, valid:bool, invalid:bool,
}

fn inspect_utf8_window(input:&[u8],mut tail:[u8;3],mut tail_len:usize)->([u8;3],usize,usize,bool,u64){
 let mut inspected=0usize;let mut invalid=false;let mut performed=0u64;
 for &byte in input{
  let mut next=[0u8;4];next[..tail_len].copy_from_slice(&tail[..tail_len]);next[tail_len]=byte;let extent=tail_len+1;performed+=extent as u64;
  match std::str::from_utf8(&next[..extent]){
   Ok(_)=>tail_len=0,
   Err(error) if error.error_len().is_none()&&extent<=tail.len()=>{tail[..extent].copy_from_slice(&next[..extent]);tail_len=extent;},
   Err(_)=>invalid=true,
  }
  inspected+=1;if invalid{break}
 }
 (tail,tail_len,inspected,invalid,performed)
}

impl IfcPagedUtf8 {
 /// 🌱️ A denied admission leaves the original source or its temporary reader in place.
 pub(super) fn admit(input:&mut Option<NaturalFilePagedSource>,reader:&mut Option<NaturalFilePagedRead>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if let Some(existing)=output.as_ref(){if input.is_some()||reader.is_some(){return Err(ValueError::invariant("paged IFC decoder has multiple sources").into())}existing.reader.validate(cx)?;return Ok(true)}
  if reader.is_none()&&!NaturalFilePagedRead::admit(input,reader,cx)?{return Ok(false)}
  let original=reader.as_ref().ok_or_else(||ValueError::invariant("paged IFC reader is absent"))?;original.validate(cx)?;
  if cx.should_yield()||cx.is_cancelled(){return Ok(false)}
  let demand=RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<NaturalFilePagedRead>>(),depth:1,..Default::default()};let grant=cx.retained_grant();
  let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
   if !effect.funds(demand,1)?||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
   *output=Some(Self{reader:reader.take().expect("paid original reader"),bytes:[0;256],base:0,checked:0,tail:[0;3],tail_len:0,valid:false,invalid:false});
   Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
  })?else{return Ok(false)};
  receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;Ok(output.is_some())
 }
 /// 📍️ Counts inspected original bytes, including a refused byte.
 pub(super) fn checked(&self)->usize{self.checked}
 /// 👣️ Advances one original page read, fixed-state handoff, or bounded byte-validation turn.
 pub(super) fn advance(&mut self,maximum:usize,cx:&mut StepContext<'_>)->Result<PagedUtf8Step,OriginalTurnFailure>{
  self.reader.validate(cx)?;if cx.is_cancelled()||cx.should_yield(){return Ok(PagedUtf8Step::Yield)}
  if self.valid{return Ok(PagedUtf8Step::Valid)}if self.invalid{return Ok(PagedUtf8Step::Invalid)}
  let length=self.reader.len()?;let position=self.reader.position();
  if self.checked>position||position>length||self.base>self.checked{return Err(ValueError::invariant("paged IFC frontier changed").into())}
  if self.checked==position&&position<length&&self.base==position{
   if maximum==0{return Ok(PagedUtf8Step::Yield)}
   let amount=maximum.min(self.bytes.len());
   return Ok(if self.reader.advance(&mut self.bytes[..amount],cx)?.is_some(){PagedUtf8Step::Progress}else{PagedUtf8Step::Yield});
  }
  let demand=RetirementDemand{copy_bytes:2*size_of::<usize>()+size_of::<[u8;3]>()+2*size_of::<bool>(),depth:1,..Default::default()};let grant=cx.retained_grant();
  let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
   if !effect.funds(demand,1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
   if self.checked==position{
    if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
    if position<length{self.base=position;}else{self.invalid=self.tail_len!=0;self.valid=!self.invalid;}
   }else{
    if maximum==0{return Ok(RetainedCloneStep::Progress(Default::default()))}
    let first=1+self.tail_len as u64;let available=effect.remaining_work_units()?;
    if available<first{return Ok(RetainedCloneStep::Progress(Default::default()))}
    let count=(position-self.checked).min(maximum).min(self.bytes.len()).min(1usize.saturating_add(usize::try_from((available-first)/4).unwrap_or(usize::MAX)));
    let quote=first+4*(count.saturating_sub(1) as u64);
    if !effect.funds(demand,quote)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
    let begin=self.checked-self.base;let end=begin.checked_add(count).ok_or_else(||ValueError::invariant("paged IFC byte frontier overflow"))?;
    let input=self.bytes.get(begin..end).ok_or_else(||ValueError::invariant("paged IFC byte frontier is absent"))?;
    let (tail,tail_len,inspected,invalid,performed)=inspect_utf8_window(input,self.tail,self.tail_len);
    let checked=self.checked+inspected;
    if !effect.performed(performed)?{return Err(ValueError::invariant("paged IFC validation work was refused after admission"))}
    self.tail=tail;self.tail_len=tail_len;self.checked=checked;self.invalid=invalid;
    if checked==length&&!self.invalid{self.invalid=tail_len!=0;self.valid=!self.invalid;}
   }
   Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
  })?else{return Ok(PagedUtf8Step::Yield)};
  let moved=result.as_ref().is_ok_and(|step|step.progress().copied_items!=0);receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
  Ok(if !moved{PagedUtf8Step::Yield}else if self.invalid{PagedUtf8Step::Invalid}else if self.valid{PagedUtf8Step::Valid}else{PagedUtf8Step::Progress})
 }
 /// 🪪️ Observes only the exact validated reader and its original Source turn.
 pub(super) fn validated_extent(&self,cx:&StepContext<'_>)->Result<Option<(usize,usize)>,OriginalTurnFailure>{
  self.reader.validate(cx)?;if !self.valid||self.invalid{return Ok(None)}Ok(Some((self.reader.position(),self.reader.len()?)))
 }
 /// ⏪️ Rewinds only the same successfully validated original page owner.
 pub(super) fn rewind_validated(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.reader.validate(cx)?;if !self.valid||self.invalid{return Err(ValueError::invariant("paged IFC UTF-8 source is not validated").into())}self.reader.rewind(cx)
 }
 /// 📖️ Lends one bounded copy from that same validated source to a subsequent lexical consumer.
 pub(super) fn read_validated(&mut self,output:&mut[u8],cx:&mut StepContext<'_>)->Result<Option<usize>,OriginalTurnFailure>{
  self.reader.validate(cx)?;if !self.valid||self.invalid{return Err(ValueError::invariant("paged IFC UTF-8 source is not validated").into())}self.reader.advance(output,cx)
 }
 /// 🎁️ Returns the untouched original page owner even after cancellation.
 pub(super) fn return_source(&mut self,output:&mut Option<NaturalFilePagedSource>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.reader.return_source(output,cx)}
}

impl Drop for IfcPagedUtf8 {
 fn drop(&mut self){assert!(std::thread::panicking()||self.reader.len().is_err(),"paged IFC source must return before decoder retirement");}
}

#[cfg(test)]
#[path = "natural-paged-utf8-tests.rs"]
mod tests;
