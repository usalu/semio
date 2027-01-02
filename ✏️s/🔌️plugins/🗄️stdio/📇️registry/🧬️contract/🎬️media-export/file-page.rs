//! 📦️ Original fragments into credited segmented media pages.

use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneClose};
use semio_plugin::app::{ArtifactMediaExportCredit, ArtifactOutputChunks};
use std::mem::size_of;

/// 🧩️ A bounded physical fragment and its exact original offset.
pub trait NaturalFileFragment { fn offset(&self)->usize; fn bytes(&self)->&[u8]; }
/// 🛂️ A validated physical producer observable by the shared credited page.
pub trait NaturalFileProof { fn complete(&self)->bool; fn validated_bytes(&self)->Option<usize>; }
fn changed() -> ValueError { ValueError::invariant("IFC output page changed original Source or fragment frontier") }
fn quote(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 2, ..Default::default() } }
fn pay(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand) -> Result<bool, ValueError> {
 if !effect.funds(demand,1)? { return Ok(false); } if !effect.performed(1)? { return Err(changed()); } Ok(true)
}
/// 🧳️ Holds one exact-size output page and a bounded offset into the current fragment.
pub struct NaturalFilePage {
 issuer: OriginalSourceTurnIssuerIdentity, page: Option<Vec<u8>>, retirement: RetainedCloneClose,
 fragment_offset: usize, written: usize, closing: bool,
}
impl NaturalFilePage {
 /// 📏️ Quotes the fixed receiving owner.
 pub fn admission_demand()->RetirementDemand { quote(size_of::<Option<Self>>()) }
 /// 🌱️ Binds page custody to its original Source issuer.
 pub fn admit(output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  let issuer=effect.work_source_turn().map(|turn|turn.issuer()).ok_or_else(changed)?;if output.is_some(){return Err(changed())}let demand=Self::admission_demand();if !pay(effect,demand)?{return Ok(None)}
  *output=Some(Self{issuer,page:None,retirement:RetainedCloneClose::default(),fragment_offset:0,written:0,closing:false});Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
 }
 fn check(&self,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{if effect.work_source_turn().map(|turn|turn.issuer())!=Some(self.issuer){return Err(changed())}Ok(())}
 /// 📐️ Quotes one page allocation or one bounded fragment copy.
 pub fn next_demand<F:NaturalFileFragment>(&self,fragment:&Option<F>)->Result<Option<RetirementDemand>,ValueError>{
  if self.closing||self.page.as_ref().is_some_and(|p|p.len()==ArtifactOutputChunks::CHUNK_BYTES){return Ok(None)}
  let Some(fragment)=fragment.as_ref()else{return Ok(None)};
  if self.page.is_none(){return Ok(Some(RetirementDemand{capacity_bytes:ArtifactOutputChunks::CHUNK_BYTES,..quote(size_of::<Option<Vec<u8>>>())}))}
  let remaining=fragment.bytes().len().checked_sub(self.fragment_offset).ok_or_else(changed)?;let room=ArtifactOutputChunks::CHUNK_BYTES-self.page.as_ref().expect("page").len();
  Ok(Some(quote(remaining.min(room)+2*size_of::<usize>()+size_of::<Option<F>>())))
 }
 /// 👣️ Copies at most one original fragment into the private page.
 pub fn append<F:NaturalFileFragment>(&mut self,fragment:&mut Option<F>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  self.check(effect)?;let demand=self.next_demand(fragment)?.ok_or_else(changed)?;if !pay(effect,demand)?{return Ok(None)}
  if self.page.is_none(){let mut page=Vec::new();let result=page.try_reserve_exact(ArtifactOutputChunks::CHUNK_BYTES);let capacity=page.capacity();*effect.actual()=Some(capacity);self.page=Some(page);let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:capacity,..Default::default()};if result.is_err()||capacity>demand.capacity_bytes{return Err(changed().with_retained_progress(progress))}return Ok(Some(progress))}
  let source=fragment.as_ref().ok_or_else(changed)?;if source.offset().checked_add(self.fragment_offset)!=Some(self.written){return Err(changed())}
  let page=self.page.as_mut().expect("page");let count=(source.bytes().len()-self.fragment_offset).min(ArtifactOutputChunks::CHUNK_BYTES-page.len());if count==0{return Err(changed())}page.extend_from_slice(&source.bytes()[self.fragment_offset..self.fragment_offset+count]);self.fragment_offset+=count;self.written=self.written.checked_add(count).ok_or_else(changed)?;if self.fragment_offset==source.bytes().len(){*fragment=None;self.fragment_offset=0}
  Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
 }
 /// 🧱️ Indicates when the private page can be pushed without a short intermediate page.
 pub fn ready<F:NaturalFileFragment,P:NaturalFileProof>(&self,proof:&P,fragment:&Option<F>)->bool{
  self.page.as_ref().is_some_and(|page|!page.is_empty()&&(page.len()==ArtifactOutputChunks::CHUNK_BYTES||proof.complete()&&fragment.is_none()&&self.fragment_offset==0&&proof.validated_bytes()==Some(self.written)))
 }
 /// 📤️ Pushes a full or validated final page using the actual output and credit authorities.
 pub fn push<F:NaturalFileFragment,P:NaturalFileProof>(&mut self,proof:&P,fragment:&Option<F>,chunks:&ArtifactOutputChunks,credit:&ArtifactMediaExportCredit,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.closing||cx.original_source_turn_identity().map(|turn|turn.issuer())!=Some(self.issuer){return Err(changed().into())}
  let expected=proof.validated_bytes().ok_or_else(changed)?;if expected>chunks.maximum(){return Err(changed().into())}
  let page=self.page.as_ref().ok_or_else(changed)?;let ready=page.len()==ArtifactOutputChunks::CHUNK_BYTES||proof.complete()&&fragment.is_none()&&self.fragment_offset==0&&self.written==expected;
  if page.is_empty()||!ready{return Err(changed().into())}chunks.push_original(&mut self.page,Some(credit),cx)
 }
 /// 🔏️ Seals only after the actual output has received the complete validated extent.
 pub fn seal<F:NaturalFileFragment,P:NaturalFileProof>(&self,proof:&P,fragment:&Option<F>,chunks:&ArtifactOutputChunks,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.closing||cx.original_source_turn_identity().map(|turn|turn.issuer())!=Some(self.issuer){return Err(changed().into())}let expected=proof.validated_bytes().ok_or_else(changed)?;
  if !proof.complete()||fragment.is_some()||self.page.is_some()||self.fragment_offset!=0||self.written!=expected||chunks.bytes()!=expected{return Err(changed().into())}chunks.seal_original(cx)
 }
 /// 📏️ Quotes the next page retirement step.
 pub fn close_demand(&self,body:usize)->Result<Option<(RetirementDemand,u64)>,ValueError>{
  if !self.closing{return Ok(Some((quote(size_of::<bool>()),1)))}if self.page.is_some()||!self.retirement.is_empty(){return Ok(Some((self.retirement.next_owner_demands::<Vec<u8>>(self.page.is_some(),&None,body)?,self.retirement.next_owner_work::<Vec<u8>>(self.page.is_some(),&None,body)?)))}Ok(None)
 }
 /// ♻️ Returns a partially filled page to the same Source.
 pub fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  let before=effect.performed_work();if let Err(error)=self.check(effect){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})}
  if self.closing&&(!self.retirement.is_empty()){return self.retirement.step_granted(effect.grant().maximum_copy_bytes,effect)}
  let result:Result<RetainedCloneStep,ValueError>=(||{if !self.closing{let demand=quote(size_of::<bool>());if !pay(effect,demand)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.closing=true;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}if self.page.is_some(){return Ok(self.retirement.begin_granted(&mut self.page,effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default())))}Ok(RetainedCloneStep::Complete(Default::default()))})();RetainedWorkPoll::Complete(RetainedWorkOutcome{result:result.map_err(Into::into),work:effect.performed_work()-before})
 }
 /// ✅️ The current page and allocation retirement are empty.
 pub fn terminal_is_empty(&self)->bool{self.closing&&self.page.is_none()&&self.retirement.is_empty()}
}
impl Drop for NaturalFilePage{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"IFC natural page requires original paid close")}}
