//! 📖️ Receives the exact selected folder SPR under its admitted original Source.

#![cfg(not(target_arch = "wasm32"))]

extern crate semio_os_kernel as store;
use semio_framework_job::{close_original_source_effect_step,OriginalNativeRetirement,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress as Progress,RetirementDemand as Demand,ValueError,ValueRefusalKind,paged::PagedBytes,retained_clone::retained_clone_grant_admits,retirement::controlled::ControlledRetirement};
use std::mem::size_of;

#[path="🗂️history-decode/🦀️.rs"]
pub mod history_decode;
#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

#[path="📜️history/🦀️.rs"]
pub mod history;

pub type Pages=PagedBytes<{isize::MAX as usize}>;
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}
fn pay(cx:&mut StepContext<'_>,bytes:usize,work:u64,closing:bool)->Result<bool,OriginalTurnFailure>{if (if closing{cx.retirement_should_yield()}else{cx.should_yield()||cx.is_cancelled()})||cx.fuel_remaining()<work||!retained_clone_grant_admits(cx.retained_grant(),Demand{copy_bytes:bytes,depth:1,..Default::default()}){return Ok(false)}cx.consume_retained(Progress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(work);Ok(true)}

/// 🧳️ Holds the selected descriptor and all received pages until same-Source retirement.
pub struct FolderPairSprIngress{
 source:Option<store::sync::NativeFolderPairSource>,seal:store::sync::NativeFolderPairSeal,binding:Option<OriginalSourceBinding>,
 pages:Option<Pages>,pages_close:Option<ControlledRetirement<Pages>>,staged:Option<store::sync::NativeFolderSprPeek>,offset:usize,
 hash:Option<framework_hash::Sha256>,verified:bool,
}
impl FolderPairSprIngress{
 /// 🆕️ Keeps the selected exact file until this receiver is admitted to its original Source.
 pub fn new(source:store::sync::NativeFolderPairSource)->Self{let seal=source.seal();Self{source:Some(source),seal,binding:None,pages:Some(Pages::default()),pages_close:None,staged:None,offset:0,hash:Some(framework_hash::Sha256::new()),verified:false}}
 fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{cx.original_source_parent()?.validate_borrowed_context(cx)?;if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(invalid("folder pair receiving changed its original Source").into())}Ok(())}
 /// 🪪️ Returns the captured pair identity for the final current-record check.
 pub fn seal(&self)->store::sync::NativeFolderPairSeal{self.seal}
 /// 📥️ Advances a bounded source page, one paid decoded byte, or a staged frontier.
 pub fn advance(&mut self,cx:&mut StepContext<'_>,cancelled:&impl Fn()->bool)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if cx.is_cancelled()||cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"folder SPR receiving cancelled").into())}if self.pages_close.is_some(){return Err(invalid("folder SPR receiving is closing").into())}
  if self.binding.is_none(){if pay(cx,size_of::<Option<OriginalSourceBinding>>(),1,false)?{self.binding=Some(OriginalSourceBinding::borrow(cx))}return Ok(false)}
  if self.verified{return Ok(true)}
  let pages=self.pages.as_ref().ok_or_else(||invalid("folder SPR pages are absent"))?;
  if self.staged.is_none()&&pages.len()==self.seal.spr_extent{if pay(cx,size_of::<bool>(),1,false)?{let digest=self.hash.take().ok_or_else(||invalid("folder SPR hash is absent"))?.finalize();if digest!=self.seal.spr_sha256{return Err(invalid("folder SPR bytes differ from their seal").into())}self.verified=true}return Ok(false)}
  if self.staged.is_none(){let count=(self.seal.spr_extent-pages.len()).min(64);if !pay(cx,count+size_of::<Option<store::sync::NativeFolderSprPeek>>(),count as u64,false)?{return Ok(false)}self.staged=Some(self.source.as_mut().ok_or_else(||invalid("folder SPR descriptor is absent"))?.stage_spr_next(count,cancelled).map_err(|error|if error.kind()==std::io::ErrorKind::Interrupted{ValueError::literal(ValueRefusalKind::Canceled,"folder SPR receiving cancelled")}else{invalid("folder SPR physical read failed")})?.ok_or_else(||invalid("folder SPR ended before its sealed extent"))?);return Ok(false)}
  let peek=self.staged.unwrap();let length=store::sync::NativeFolderPairSource::peek_length(peek);
  if self.offset==length{if pay(cx,size_of::<Option<store::sync::NativeFolderSprPeek>>()+size_of::<usize>(),1,false)?{self.source.as_mut().ok_or_else(||invalid("folder SPR descriptor is absent"))?.commit_spr_peek(peek).map_err(|_|invalid("folder SPR frontier changed before receipt"))?;self.staged=None;self.offset=0}return Ok(false)}
  let d=pages.byte_backing_demand()?;let grant=cx.retained_grant();
  if d!=Demand::default(){if !retained_clone_grant_admits(grant,d){return Ok(false)}let pages=self.pages.as_mut().ok_or_else(||invalid("folder SPR pages are absent"))?;let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|{if !effect.performed(1)?{return Ok(Progress::default())}let mut progress=pages.reserve_byte_backing(effect.grant())?;progress.copied_bytes+=d.copy_bytes;Ok::<_,ValueError>(progress)})?else{return Ok(false)};cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));let progress=result?;cx.consume_retained(progress)?;return Ok(false)}
  let count=(length-self.offset).min(64).min(grant.maximum_copy_bytes.saturating_sub(size_of::<usize>()));if count==0||grant.maximum_items==0||grant.maximum_depth==0{return Ok(false)}
  let bytes=self.source.as_ref().ok_or_else(||invalid("folder SPR descriptor is absent"))?.staged_spr(peek).map_err(|_|invalid("folder SPR staged page changed"))?;let pages=self.pages.as_mut().ok_or_else(||invalid("folder SPR pages are absent"))?;let hash=&mut self.hash;let offset=&mut self.offset;
  let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|{let mut copied=0;let result=(||{let hash=hash.as_mut().ok_or_else(||invalid("folder SPR hash is absent"))?;for byte in &bytes[*offset..*offset+count]{if pages.byte_backing_demand()?!=Demand::default()||!effect.performed(1)?{break}pages.push_reserved_byte(*byte)?;hash.update(&[*byte]);*offset+=1;copied+=1}Ok::<_,ValueError>(())})();let progress=Progress{copied_items:usize::from(copied!=0),copied_bytes:if copied==0{0}else{copied+size_of::<usize>()},..Default::default()};result.map(|()|progress).map_err(|error|error.with_retained_progress(progress))})?else{return Ok(false)};cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));match result{Ok(progress)=>cx.consume_retained(progress)?,Err(error)=>return Err(OriginalTurnFailure::debit_original(error,cx))}Ok(false)
 }
 /// 🪢️ Borrows fully received pages; the caller must still revalidate the captured seal.
 pub fn with_pages_step(&self,cx:&mut StepContext<'_>,receive:impl FnOnce(&Pages,&mut StepContext<'_>)->Result<(),OriginalTurnFailure>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if !self.verified{return Ok(false)}let closing=cx.original_retirement_active();if !pay(cx,size_of::<&Pages>(),1,closing)?{return Ok(false)}receive(self.pages.as_ref().ok_or_else(||invalid("folder SPR pages are absent"))?,cx)?;Ok(true)}
 /// ♻️ Returns the exact descriptor and all pages under their original Source.
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if self.pages.is_some(){if !pay(cx,size_of::<Option<Pages>>(),1,true)?{return Ok(false)}self.pages_close=Some(ControlledRetirement::retain(self.pages.take().unwrap()));return Ok(false)}
  if let Some(owner)=self.pages_close.as_mut(){if owner.terminal_is_empty(){if !pay(cx,size_of::<Option<ControlledRetirement<Pages>>>(),1,true)?{return Ok(false)}self.pages_close.take();return Ok(false)}let body=cx.retained_grant().maximum_copy_bytes;let d=owner.next_demand(body)?;close_original_source_effect_step(cx,d,|effect|owner.step(body,effect))?;return Ok(false)}
  if self.source.is_some(){if !pay(cx,size_of::<Option<store::sync::NativeFolderPairSource>>(),1,true)?{return Ok(false)}self.source.take();self.staged=None;self.hash.take();return Ok(false)}Ok(self.terminal_is_empty())
 }
 pub fn terminal_is_empty(&self)->bool{self.source.is_none()&&self.pages.is_none()&&self.pages_close.is_none()}
}
impl OriginalNativeRetirement for FolderPairSprIngress{fn close_on_source(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.close_step(cx)}fn terminal_is_empty(&self)->bool{Self::terminal_is_empty(self)}}
impl Drop for FolderPairSprIngress{fn drop(&mut self){assert!(std::thread::panicking()||self.binding.is_none()||self.terminal_is_empty(),"folder pair receiver requires original paid retirement")}}
