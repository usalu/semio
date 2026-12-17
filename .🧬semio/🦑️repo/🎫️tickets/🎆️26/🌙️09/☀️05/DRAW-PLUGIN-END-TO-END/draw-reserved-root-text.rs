//! 🔠️ Produces a retained canonical root while keeping both append addresses pinned.
use std::{marker::PhantomPinned,pin::Pin};
use semio_framework_value::{OriginalRetirementPoll,OriginalRetirementFailure,RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,paged::{PagedUtf8,PagedUtf8AppendCursor},retained_clone::{RetainedCloneClose,retained_clone_grant_admits}};
use semio_s_artifact_draw_drawing_model::raster_blob::RasterReference;

pub struct RootText{reference:RasterReference,hex:[u8;64],text:Option<PagedUtf8<64>>,cursor:PagedUtf8AppendCursor,retirement:RetainedCloneClose,pin:PhantomPinned}
impl RootText{
 pub fn new(reference:RasterReference)->Result<Self,ValueError>{reference.validate().map_err(|_|ValueError::invariant("invalid raster reference"))?;Ok(Self{hex:reference.blob.root_hex(),reference,text:Some(PagedUtf8::default()),cursor:Default::default(),retirement:Default::default(),pin:PhantomPinned})}
 pub fn advance(self:Pin<&mut Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
  let this=unsafe{self.get_unchecked_mut()};let text=this.text.as_mut().expect("root output already taken");let source=std::str::from_utf8(&this.hex).expect("digest hex is ASCII");this.cursor.advance_funded(source,text,effect.grant().maximum_copy_bytes,effect)
 }
 pub fn is_ready(self:Pin<&Self>)->bool{self.cursor.complete}
 pub fn begin_close(self:Pin<&mut Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
  let before=effect.performed_work();let result=(||{let this=unsafe{self.get_unchecked_mut()};if this.cursor.close_started(){return Ok(Default::default())}let d=RetirementDemand{copy_bytes:1,depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(ValueError::invariant("root append close refused"))}this.cursor.begin_close();Ok(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()})})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
 pub fn close_cursor(self:Pin<&mut Self>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{let this=unsafe{self.get_unchecked_mut()};this.cursor.close_step(body,effect)}
 pub fn cursor_is_empty(self:Pin<&Self>)->bool{self.cursor.terminal_is_empty()}
 pub fn cursor_close_started(self:Pin<&Self>)->bool{self.cursor.close_started()}
 pub fn cursor_demand(self:Pin<&Self>,body:usize)->Result<RetirementDemand,ValueError>{semio_framework_value::ErasedSnapshotRetirement::next_demand(&self.cursor,body)}
 pub fn text_demand(self:Pin<&Self>,body:usize)->Result<RetirementDemand,ValueError>{self.retirement.next_owner_demands::<PagedUtf8<64>>(self.text.is_some(),&None,body)}
 pub fn close_text(self:Pin<&mut Self>,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  let this=unsafe{self.get_unchecked_mut()};if !this.cursor.terminal_is_empty(){return RetainedWorkPoll::Complete(RetainedWorkOutcome{work:0,result:Err(ValueError::invariant("close root cursor first").into())})}
  if this.retirement.is_empty(){let turn=this.retirement.begin_granted(&mut this.text,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{work:turn.work,result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(OriginalRetirementFailure::from)})}else{this.retirement.step_granted(body,effect)}
 }
 pub fn terminal_is_empty(self:Pin<&Self>)->bool{self.cursor.terminal_is_empty()&&self.text.is_none()&&self.retirement.is_empty()}
 pub fn take(self:Pin<&mut Self>,out:&mut Option<(RasterReference,PagedUtf8<64>)>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
  let before=effect.performed_work();let result=(||{let this=unsafe{self.get_unchecked_mut()};if !this.cursor.terminal_is_empty()||!this.cursor.complete||!this.retirement.is_empty()||out.is_some(){return Err(ValueError::invariant("root output is not ready"))}let d=RetirementDemand{copy_bytes:std::mem::size_of::<(RasterReference,PagedUtf8<64>)>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(ValueError::invariant("root output work refused"))}*out=Some((this.reference,this.text.take().ok_or_else(||ValueError::invariant("root output already taken"))?));Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
}
