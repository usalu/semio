//! ♻️ Returns a confirmed page and both raster leases under bounded original effects.
use std::sync::Arc;
use semio_framework_pixels::PagedRaster;
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,paged::PagedBytes,retained_clone::retained_clone_grant_admits,retirement::{arc_custody::ArcLease,controlled::ControlledRetirement}};
use semio_plugin::{__job::{OriginalTurnFailure,StepContext,close_original_effect_step},reserved_blob_pages::{ReservedBlobPageExchange,guard::SourceGuard}};
use super::blob_owner::DrawReservedBlobOwner;

type Page=PagedBytes<{usize::MAX}>;
pub struct PageRetirement{page:Option<ControlledRetirement<Page>>,lease:Option<ControlledRetirement<ArcLease<PagedRaster>>>,done:bool}
impl Default for PageRetirement{fn default()->Self{Self{page:None,lease:None,done:false}}}
impl PageRetirement{
 pub fn reset(&mut self){assert!(self.done&&self.page.is_none()&&self.lease.is_none());self.done=false}
 pub fn is_done(&self)->bool{self.done}
 pub fn close_demand(&self,owner:&DrawReservedBlobOwner<Arc<ReservedBlobPageExchange>>,body:usize)->Result<RetirementDemand,ValueError>{
  if self.done{return Ok(Default::default())}let copy=|bytes|RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
  if owner.cursor.as_ref().is_some_and(|c|!c.source_returned()){return Ok(copy(std::mem::size_of::<Arc<PagedRaster>>()))}
  if self.page.is_none()&&!owner.page.retained_bytes().terminal_is_empty(){return Ok(copy(std::mem::size_of::<Page>()+std::mem::size_of::<ControlledRetirement<Page>>()))}
  if let Some(page)=self.page.as_ref().filter(|p|!p.terminal_is_empty()){return page.next_demand(body)}
  if owner.cursor.is_some(){return Ok(copy(std::mem::size_of_val(&owner.cursor)))}
  if self.lease.is_none()&&owner.returned.is_some(){return Ok(copy(std::mem::size_of::<Arc<PagedRaster>>()+std::mem::size_of::<ControlledRetirement<ArcLease<PagedRaster>>>()))}
  if let Some(lease)=self.lease.as_ref().filter(|l|!l.terminal_is_empty()){return lease.next_demand(body)}
  Ok(copy(std::mem::size_of::<Self>()+std::mem::size_of_val(&owner.copy)))
 }
 pub fn advance(&mut self,owner:&mut DrawReservedBlobOwner<Arc<ReservedBlobPageExchange>>,guard:&SourceGuard,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.done{return Ok(true)}
  let dispatch=guard.verify_parent(cx)?;
  if owner.cursor.as_ref().is_some_and(|c|!c.source_returned()){
   let grant=cx.retained_grant();let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|owner.return_cursor_source(&dispatch,effect).result)? else{return Ok(false)};
   cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;return Ok(false)
  }
  if self.page.is_none()&&!owner.page.retained_bytes().terminal_is_empty(){
   let grant=cx.retained_grant();let demand=RetirementDemand{copy_bytes:std::mem::size_of::<Page>()+std::mem::size_of::<ControlledRetirement<Page>>(),depth:1,..Default::default()};
   if cx.retirement_should_yield()||cx.fuel_remaining()==0||!retained_clone_grant_admits(grant,demand){return Ok(false)}
   let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|{if !dispatch.permits(effect){return Err(ValueError::invariant("page retirement source changed"))}if effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneProgress::default())}self.page=Some(ControlledRetirement::retain(std::mem::take(&mut owner.page)));Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})})? else{return Ok(false)};
   cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;return Ok(false)
  }
  if let Some(page)=self.page.as_mut().filter(|p|!p.terminal_is_empty()){let body=cx.retained_grant().maximum_copy_bytes;let demand=page.next_demand(body)?;close_original_effect_step(cx,demand,|effect|page.step(body,effect))?;return Ok(false)}
  if owner.cursor.is_some(){
   if owner.closing{let grant=cx.retained_grant();let demand=RetirementDemand{copy_bytes:std::mem::size_of_val(&owner.cursor),depth:1,..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()==0||!retained_clone_grant_admits(grant,demand){return Ok(false)}let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|{if !dispatch.permits(effect)||owner.cursor.as_ref().is_none_or(|cursor|!cursor.source_returned()){return Err(ValueError::invariant("cancelled cursor still owns a raster"))}if effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneProgress::default())}owner.cursor.take();Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})})? else{return Ok(false)};cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;return Ok(false)}
   let grant=cx.retained_grant();let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|owner.record_page(&dispatch,effect).result)? else{return Ok(false)};cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;return Ok(false)
  }
  if self.lease.is_none()&&owner.returned.is_some(){
   let grant=cx.retained_grant();let demand=RetirementDemand{copy_bytes:std::mem::size_of::<Arc<PagedRaster>>()+std::mem::size_of::<ControlledRetirement<ArcLease<PagedRaster>>>(),depth:1,..Default::default()};
   if cx.retirement_should_yield()||cx.fuel_remaining()==0||!retained_clone_grant_admits(grant,demand){return Ok(false)}
   let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|{if !dispatch.permits(effect){return Err(ValueError::invariant("lease retirement source changed"))}if effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneProgress::default())}self.lease=Some(ControlledRetirement::retain(ArcLease::new(owner.returned.take().unwrap())));Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})})? else{return Ok(false)};
   cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;return Ok(false)
  }
  if let Some(lease)=self.lease.as_mut().filter(|l|!l.terminal_is_empty()){let body=cx.retained_grant().maximum_copy_bytes;let demand=lease.next_demand(body)?;close_original_effect_step(cx,demand,|effect|lease.step(body,effect))?;return Ok(false)}
  let page_empty=if owner.closing{self.page.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)}else{self.page.as_ref().is_some_and(ControlledRetirement::terminal_is_empty)};let lease_empty=if owner.closing{self.lease.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)}else{self.lease.as_ref().is_some_and(ControlledRetirement::terminal_is_empty)};if !page_empty||!lease_empty{return Ok(false)}
  let grant=cx.retained_grant();let demand=RetirementDemand{copy_bytes:std::mem::size_of::<Self>()+std::mem::size_of_val(&owner.copy),depth:1,..Default::default()};
  if cx.retirement_should_yield()||cx.fuel_remaining()==0||!retained_clone_grant_admits(grant,demand){return Ok(false)}
  let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|{if !dispatch.permits(effect){return Err(ValueError::invariant("page completion source changed"))}if effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneProgress::default())}self.page.take();self.lease.take();owner.copy.take();self.done=true;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})})? else{return Ok(false)};
  cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;Ok(progress.copied_items!=0)
 }
}
