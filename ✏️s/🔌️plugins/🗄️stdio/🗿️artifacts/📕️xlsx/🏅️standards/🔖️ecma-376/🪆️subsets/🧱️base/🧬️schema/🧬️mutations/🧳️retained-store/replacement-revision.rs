//! 🧮 Paid post-replacement revision and resident traversal frames.
use crate::{RootSelection,revision_frames::{RevisionFrames,RevisionBytes},quote_replacement_inverse_views,replacement_inverse_views_quote,project_replacement_inverse_views};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff,snapshot::XlsxSnapshot};
use semio_s_artifact_stdio_xlsx_base_retained_inverse::{SetCellReplacementSource,ReplacementCellRevision,ReplacementCellSources,ReplacementRevisionStep,ReplacementRevisionScratch,ReplacementDiffBinding};
use std::mem::size_of;
type Id=(u64,usize,usize,usize);
#[derive(Clone,Copy)] struct Binding{mutation:Id,snapshot:Id,diff:Id,issuer:OriginalSourceTurnIssuerIdentity}
/// 🧳 Keeps the exact replacement revision and paid traversal frames until inverse transfer.
#[derive(Default)]
pub struct ReplacementRevisionDrive{binding:Option<Binding>,revision:Option<ReplacementCellRevision>,frames:RevisionFrames,workbook:RevisionBytes,shared:RevisionBytes,minimum:usize,ready:bool,closing:bool}
impl ReplacementRevisionDrive{
    fn check<M>(&self,mutation:RetainedCloneRef<'_,M>,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{
        if self.binding.is_some_and(|b|b.mutation!=mutation.reference_identity()||b.snapshot!=snapshot.reference_identity()||b.diff!=diff.reference_identity()||effect.work_source_turn().map(|t|t.issuer())!=Some(b.issuer)){return Err(fault());}Ok(())
    }
    fn quantum(body:usize,maximum:u64,minimum:usize)->usize{
        body.min(128).min(usize::try_from(maximum/2).unwrap_or(usize::MAX)).max(minimum).max(1)
    }
    /// 📏 Quotes source binding, a paid revision turn, or resident frame growth.
    pub fn quote<'a,M:SetCellReplacementSource>(&self,selection:&RootSelection,snapshot:RetainedCloneRef<'a,XlsxSnapshot>,mutation:RetainedCloneRef<'a,M>,binding:&ReplacementDiffBinding,diff:RetainedCloneRef<'a,XlsxDiff>,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        if self.closing||self.ready{return Err(fault());}
        if self.frames.pending(){return add(self.frames.quote()?,(metadata(),1));}
        if self.workbook.pending(){return add(self.workbook.quote()?,(metadata(),1));}
        if self.shared.pending(){return add(self.shared.quote()?,(metadata(),1));}
        let views=replacement_inverse_views_quote::<M>(selection.is_authored().ok_or_else(fault)?)?;
        let child=if self.revision.is_none(){(ReplacementCellRevision::custody_quote(),8)}
            else{ReplacementCellRevision::advance_quote(Self::quantum(body,maximum,self.minimum))?};
        quote_replacement_inverse_views(selection,snapshot,mutation,binding,diff,|_|Ok(()))?;
        add(add(views,child)?,(metadata(),1))
    }
    /// ⏭ Pays original views and advances a revision or its resident scratch growth.
    pub fn advance<'a,M:SetCellReplacementSource>(&mut self,selection:&RootSelection,snapshot:RetainedCloneRef<'a,XlsxSnapshot>,mutation:RetainedCloneRef<'a,M>,binding:&ReplacementDiffBinding,diff:RetainedCloneRef<'a,XlsxDiff>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        let before=effect.performed_work();
        let result=(||{
            selection.check_sources(mutation,snapshot,effect)?;self.check(mutation,snapshot,diff,effect)?;
            let(demand,work)=self.quote(selection,snapshot,mutation,binding,diff,body,maximum)?;
            if work>maximum||body<demand.copy_bytes||effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){return Ok(pending());}
            if !effect.performed(1)?{return Err(fault());}
            let mut mark=progress(metadata());
            if self.frames.pending(){let turn=self.frames.advance(effect).result.map_err(|e|carry(e,mark))?;return Ok(RetainedCloneStep::Progress(mark.checked_add(turn.progress())?));}
            if self.workbook.pending(){let turn=self.workbook.advance(effect).result.map_err(|e|carry(e,mark))?;return Ok(RetainedCloneStep::Progress(mark.checked_add(turn.progress())?));}
            if self.shared.pending(){let turn=self.shared.advance(effect).result.map_err(|e|carry(e,mark))?;return Ok(RetainedCloneStep::Progress(mark.checked_add(turn.progress())?));}
            let(views,_,paid)=project_replacement_inverse_views(selection,snapshot,mutation,binding,diff,effect).result.map_err(|e|carry(e,mark))?.ok_or_else(||fault().with_retained_progress(mark))?;
            mark=mark.checked_add(paid)?;
            if self.binding.is_none(){let issuer=effect.work_source_turn().ok_or_else(fault)?.issuer();self.binding=Some(Binding{mutation:mutation.reference_identity(),snapshot:snapshot.reference_identity(),diff:diff.reference_identity(),issuer});}
            let sources=ReplacementCellSources{worksheet:views.worksheet,before:views.before,after:views.after,path:views.path};
            if self.revision.is_none(){
                let p=ReplacementCellRevision::receive(views.snapshot,sources,&mut self.revision,effect).result.map_err(|e|carry(e,mark))?.ok_or_else(||fault().with_retained_progress(mark))?;
                return Ok(RetainedCloneStep::Progress(mark.checked_add(p)?));
            }
            let turn=self.revision.as_mut().ok_or_else(fault)?.advance(views.snapshot,sources,ReplacementRevisionScratch{frames:self.frames.slice()?,workbook_path:self.workbook.slice()?,shared_string_path:self.shared.slice()?},Self::quantum(body,maximum,self.minimum),effect).result.map_err(|e|carry(e,mark))?;
            Ok(match turn{
                ReplacementRevisionStep::Progress(p)=>RetainedCloneStep::Progress(mark.checked_add(p)?),
                ReplacementRevisionStep::NeedBudget(p,n)=>{self.minimum=self.minimum.max(n);RetainedCloneStep::Progress(mark.checked_add(p)?)},
                ReplacementRevisionStep::NeedFrames(p,n)=>{self.frames.request(n,effect).map_err(|e|carry(e,mark.saturating_add(p)))?;RetainedCloneStep::Progress(mark.checked_add(p)?)},
                ReplacementRevisionStep::NeedWorkbookPath(p,n)=>{self.workbook.request(n,effect).map_err(|e|carry(e,mark.saturating_add(p)))?;RetainedCloneStep::Progress(mark.checked_add(p)?)},
                ReplacementRevisionStep::NeedSharedStringPath(p,n)=>{self.shared.request(n,effect).map_err(|e|carry(e,mark.saturating_add(p)))?;RetainedCloneStep::Progress(mark.checked_add(p)?)},
                ReplacementRevisionStep::Ready(p)=>{self.ready=true;RetainedCloneStep::Complete(mark.checked_add(p)?)},
            })
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 🔐 Borrows the completed source-bound revision for native inverse preparation.
    pub fn proof(&self)->Option<&ReplacementCellRevision>{self.revision.as_ref().filter(|_|self.ready&&!self.closing)}
    /// ⏳ Reports whether source-free close has begun.
    pub fn close_started(&self)->bool{self.closing}
    /// 📏 Quotes fixed close-start custody.
    pub fn begin_close_quote(&self)->RetirementDemand{if self.closing{RetirementDemand::default()}else{fixed(size_of::<bool>())}}
    /// ⛽ Quotes close-start Work.
    pub fn begin_close_work_demand(&self)->u64{u64::from(!self.closing)}
    /// 🛑 Starts ordered retirement of scratch and revision custody.
    pub fn begin_close_paid(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
        if let Some(b)=self.binding{if effect.work_source_turn().map(|t|t.issuer())!=Some(b.issuer){return RetainedWorkOutcome{result:Err(fault()),work:0};}}
        semio_framework_value::retained_clone::start_retained_close(&mut self.closing,effect)
    }
    /// 📏 Quotes source-free scratch, revision, or binding retirement.
    pub fn close_quote(&self)->Result<(RetirementDemand,u64),ValueError>{
        if !self.closing{return Err(fault());}
        if !self.shared.empty(){return self.shared.close_quote();}
        if !self.workbook.empty(){return self.workbook.close_quote();}
        if !self.frames.empty(){return self.frames.close_quote();}
        if self.revision.is_some(){return Ok((ReplacementCellRevision::custody_quote(),1));}
        if self.binding.is_some(){return Ok((metadata(),1));}
        Ok((RetirementDemand::default(),0))
    }
    /// ♻️ Returns the next exact resident owner under its original Source issuer.
    pub fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep>{
        let before=effect.performed_work();let result=(||{
            if let Some(b)=self.binding{if effect.work_source_turn().map(|t|t.issuer())!=Some(b.issuer){return Err(fault());}}
            let(d,w)=self.close_quote()?;if w==0{return Ok(RetainedCloneStep::Complete(Default::default()));}
            if effect.remaining_work_units()?<w||!retained_clone_grant_admits(effect.grant(),d){return Ok(pending());}
            if !self.shared.empty(){return self.shared.close(effect).result;}
            if !self.workbook.empty(){return self.workbook.close(effect).result;}
            if !self.frames.empty(){return self.frames.close(effect).result;}
            if self.revision.is_some(){let p=ReplacementCellRevision::retire(&mut self.revision,effect).result?.ok_or_else(fault)?;return Ok(RetainedCloneStep::Progress(p));}
            if !effect.performed(1)?{return Err(fault());}self.binding=None;self.minimum=0;self.ready=false;Ok(RetainedCloneStep::Complete(progress(d)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ✅ Reports return of all original revision and scratch custody.
    pub fn terminal_is_empty(&self)->bool{self.closing&&self.binding.is_none()&&self.revision.is_none()&&self.frames.empty()&&self.workbook.empty()&&self.shared.empty()}
}
fn metadata()->RetirementDemand{fixed(size_of::<Option<Binding>>()+size_of::<usize>()+size_of::<bool>()+size_of::<Option<usize>>()+size_of::<Option<OriginalSourceTurnIssuerIdentity>>()+size_of::<usize>()+size_of::<bool>())}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}}
fn pending()->RetainedCloneStep{RetainedCloneStep::Progress(Default::default())}
fn add(a:(RetirementDemand,u64),b:(RetirementDemand,u64))->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand{copy_bytes:a.0.copy_bytes.checked_add(b.0.copy_bytes).ok_or_else(fault)?,capacity_bytes:a.0.capacity_bytes.checked_add(b.0.capacity_bytes).ok_or_else(fault)?,release_bytes:a.0.release_bytes.checked_add(b.0.release_bytes).ok_or_else(fault)?,depth:a.0.depth.max(b.0.depth),..Default::default()},a.1.checked_add(b.1).ok_or_else(fault)?))}
fn carry(e:ValueError,p:RetainedCloneProgress)->ValueError{{ let retained = p.saturating_add(e.retained_progress()); e.with_retained_progress(retained) }}
fn fault()->ValueError{ValueError::invariant("Store replacement revision source or paid custody changed")}
