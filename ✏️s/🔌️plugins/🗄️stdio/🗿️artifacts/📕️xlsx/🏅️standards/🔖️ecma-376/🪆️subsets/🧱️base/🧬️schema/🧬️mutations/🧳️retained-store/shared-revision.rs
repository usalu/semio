//! 🔤 Paid resident revision traversal for a provisional shared-string cell.
use crate::revision_frames::{RevisionBytes,RevisionFrames};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_retained_inverse::{ReplacementCellRevision,ReplacementCellSources,ReplacementRevisionScratch,ReplacementRevisionStep};
use std::mem::size_of;
type Id=(u64,usize,usize,usize);
#[derive(Clone,Copy)] struct Binding{snapshot:Id,worksheet:Id,cell:Id,path:[usize;3],issuer:OriginalSourceTurnIssuerIdentity}
/// 🧳 Retains the exact original shared-cell proof and its three paid scratch buffers.
#[derive(Default)]
pub struct SharedCellRevisionDrive{binding:Option<Binding>,revision:Option<ReplacementCellRevision>,frames:RevisionFrames,workbook:RevisionBytes,shared:RevisionBytes,minimum:usize,ready:bool,closing:bool}
impl SharedCellRevisionDrive{
 fn check(&self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,s:ReplacementCellSources<'_, '_, '_>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{
  if s.before.reference_identity()!=s.after.reference_identity(){return Err(fault());}
  if self.binding.is_some_and(|b|b.snapshot!=snapshot.reference_identity()||b.worksheet!=s.worksheet.reference_identity()||b.cell!=s.before.reference_identity()||b.path!=s.path||effect.work_source_turn().map(|t|t.issuer())!=Some(b.issuer)){return Err(fault());}Ok(())
 }
 fn quantum(body:usize,maximum:u64,minimum:usize)->usize{body.min(128).min(usize::try_from(maximum/2).unwrap_or(usize::MAX)).max(minimum).max(1)}
 /// 📏 Quotes the next cursor or scratch-growth turn.
 pub fn quote(&self,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
  if self.closing||self.ready{return Err(fault());}
  if self.frames.pending(){return add(self.frames.quote()?,(metadata(),1));}
  if self.workbook.pending(){return add(self.workbook.quote()?,(metadata(),1));}
  if self.shared.pending(){return add(self.shared.quote()?,(metadata(),1));}
  let child=if self.revision.is_none(){(ReplacementCellRevision::custody_quote(),8)}else{ReplacementCellRevision::advance_quote(Self::quantum(body,maximum,self.minimum))?};add(child,(metadata(),1))
 }
 /// ⏭ Advances the same issued original cell or its resident scratch, preserving partial state.
 pub fn advance(&mut self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,sources:ReplacementCellSources<'_, '_, '_>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
  let before=effect.performed_work();let result=(||{
   self.check(snapshot,sources,effect)?;let(d,w)=self.quote(body,maximum)?;
   if w>maximum||body<d.copy_bytes||effect.remaining_work_units()?<w||!retained_clone_grant_admits(effect.grant(),d){return Ok(pending());}
   if !effect.performed(1)?{return Err(fault());}let mut mark=progress(metadata());
   if self.binding.is_none(){self.binding=Some(Binding{snapshot:snapshot.reference_identity(),worksheet:sources.worksheet.reference_identity(),cell:sources.before.reference_identity(),path:sources.path,issuer:effect.work_source_turn().ok_or_else(fault)?.issuer()});}
   if self.frames.pending(){return Ok(RetainedCloneStep::Progress(mark.checked_add(self.frames.advance(effect).result.map_err(|e|carry(e,mark))?.progress())?));}
   if self.workbook.pending(){return Ok(RetainedCloneStep::Progress(mark.checked_add(self.workbook.advance(effect).result.map_err(|e|carry(e,mark))?.progress())?));}
   if self.shared.pending(){return Ok(RetainedCloneStep::Progress(mark.checked_add(self.shared.advance(effect).result.map_err(|e|carry(e,mark))?.progress())?));}
   if self.revision.is_none(){let p=ReplacementCellRevision::receive(snapshot,sources,&mut self.revision,effect).result.map_err(|e|carry(e,mark))?.ok_or_else(||fault().with_retained_progress(mark))?;return Ok(RetainedCloneStep::Progress(mark.checked_add(p)?));}
   let turn=self.revision.as_mut().ok_or_else(fault)?.advance(snapshot,sources,ReplacementRevisionScratch{frames:self.frames.slice()?,workbook_path:self.workbook.slice()?,shared_string_path:self.shared.slice()?},Self::quantum(body,maximum,self.minimum),effect).result.map_err(|e|carry(e,mark))?;
   let p=match turn{ReplacementRevisionStep::Progress(p)=>p,ReplacementRevisionStep::NeedBudget(p,n)=>{self.minimum=self.minimum.max(n);p},ReplacementRevisionStep::NeedFrames(p,n)=>{self.frames.request(n,effect).map_err(|e|carry(e,mark.saturating_add(p)))?;p},ReplacementRevisionStep::NeedWorkbookPath(p,n)=>{self.workbook.request(n,effect).map_err(|e|carry(e,mark.saturating_add(p)))?;p},ReplacementRevisionStep::NeedSharedStringPath(p,n)=>{self.shared.request(n,effect).map_err(|e|carry(e,mark.saturating_add(p)))?;p},ReplacementRevisionStep::Ready(p)=>{self.ready=true;p}};
   mark=mark.checked_add(p)?;Ok(if self.ready{RetainedCloneStep::Complete(mark)}else{RetainedCloneStep::Progress(mark)})
  })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
 /// 🔐 Returns the completed proof while its source custody remains live.
 pub fn proof(&self)->Option<&ReplacementCellRevision>{self.revision.as_ref().filter(|_|self.ready&&!self.closing)}
 /// 📏 Quotes close admission.
 pub fn begin_close_quote(&self)->RetirementDemand{if self.closing{RetirementDemand::default()}else{fixed(size_of::<bool>())}}
 /// 🛑 Begins source-free retirement under the issuing Source.
 pub fn begin_close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress>{
  if self.binding.is_some_and(|b|effect.work_source_turn().map(|t|t.issuer())!=Some(b.issuer)){return RetainedWorkOutcome{result:Err(fault()),work:0};}
  semio_framework_value::retained_clone::start_retained_close(&mut self.closing,effect)
 }
 /// 📏 Quotes the next scratch or proof handback.
 pub fn close_quote(&self)->Result<(RetirementDemand,u64),ValueError>{if !self.closing{return Err(fault());}if !self.shared.empty(){return self.shared.close_quote();}if !self.workbook.empty(){return self.workbook.close_quote();}if !self.frames.empty(){return self.frames.close_quote();}if self.revision.is_some(){return Ok((ReplacementCellRevision::custody_quote(),1));}if self.binding.is_some(){return Ok((metadata(),1));}Ok((RetirementDemand::default(),0))}
 /// ♻ Returns each live owner in reverse order without borrowing the original cell.
 pub fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{let before=effect.performed_work();let result=(||{
  if self.binding.is_some_and(|b|effect.work_source_turn().map(|t|t.issuer())!=Some(b.issuer)){return Err(fault());}let(d,w)=self.close_quote()?;if w==0{return Ok(RetainedCloneStep::Complete(Default::default()));}if effect.remaining_work_units()?<w||!retained_clone_grant_admits(effect.grant(),d){return Ok(pending());}
  if !self.shared.empty(){return self.shared.close(effect).result;}if !self.workbook.empty(){return self.workbook.close(effect).result;}if !self.frames.empty(){return self.frames.close(effect).result;}if self.revision.is_some(){let p=ReplacementCellRevision::retire(&mut self.revision,effect).result?.ok_or_else(fault)?;return Ok(RetainedCloneStep::Progress(p));}
  if !effect.performed(1)?{return Err(fault());}self.binding=None;self.minimum=0;self.ready=false;Ok(RetainedCloneStep::Complete(progress(d)))
 })();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// ✅ Confirms all scratch and source custody has been paid back.
 pub fn terminal_is_empty(&self)->bool{self.closing&&self.binding.is_none()&&self.revision.is_none()&&self.frames.empty()&&self.workbook.empty()&&self.shared.empty()}
}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn metadata()->RetirementDemand{fixed(size_of::<Option<Binding>>()+size_of::<usize>()+size_of::<bool>())}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}}
fn pending()->RetainedCloneStep{RetainedCloneStep::Progress(Default::default())}
fn add(a:(RetirementDemand,u64),b:(RetirementDemand,u64))->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand{copy_bytes:a.0.copy_bytes.checked_add(b.0.copy_bytes).ok_or_else(fault)?,capacity_bytes:a.0.capacity_bytes.checked_add(b.0.capacity_bytes).ok_or_else(fault)?,release_bytes:a.0.release_bytes.checked_add(b.0.release_bytes).ok_or_else(fault)?,depth:a.0.depth.max(b.0.depth),..Default::default()},a.1.checked_add(b.1).ok_or_else(fault)?))}
fn carry(e:ValueError,p:RetainedCloneProgress)->ValueError{let r=p.saturating_add(e.retained_progress());e.with_retained_progress(r)}
fn fault()->ValueError{ValueError::invariant("shared revision source, phase or custody changed")}
