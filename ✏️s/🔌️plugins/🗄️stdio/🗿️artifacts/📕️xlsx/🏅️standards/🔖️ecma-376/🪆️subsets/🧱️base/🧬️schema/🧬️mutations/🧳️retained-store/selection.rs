//! 🧭 Bounded root projection and Store cell selection.
use crate::SharedCellRevisionDrive;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_retained_inverse::{SetCellReplacementSource, SetCellReplacementSources, ReplacementSelectionSources, ReplacementSelectionStep, StoreReplacementSelection, project_set_cell_replacement_sources, set_cell_replacement_source_quote};
type Id = (u64, usize, usize, usize);
/// 🚦 Distinguishes a selected cell from an explicitly refused shape.
pub enum RootSelectionStep { Progress(RetainedCloneProgress), NeedWork(RetainedCloneProgress, usize), Ready(RetainedCloneProgress), Refused(RetainedCloneProgress, &'static str) }
/// 🪢 Holds the selected cell against the original mutation and snapshot.
pub struct RootSelection { mutation: Id, snapshot: Id, issuer: OriginalSourceTurnIssuerIdentity, authored: bool, selection: Option<StoreReplacementSelection>, shared: SharedCellRevisionDrive, shared_pending: bool, shared_closing: bool, ready: bool, refused: bool, closing: bool }
impl RootSelection {
    /// 📏 Quotes original projections and selection admission.
    pub fn receive_quote<M>() -> Result<(RetirementDemand,u64),ValueError> {
        add(add(set_cell_replacement_source_quote::<M>()?,SetCellReplacementSources::authored_quote()?)?,add((StoreReplacementSelection::custody_demand(),1),(Self::custody_demand(),1))?)
    }
    /// 📥 Admits the exact root sources using their paid field projections.
    pub fn receive<M: SetCellReplacementSource>(mutation: RetainedCloneRef<'_,M>, snapshot: RetainedCloneRef<'_,XlsxSnapshot>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        run(effect,|effect| {
            if output.is_some() { return Err(fault()); }
            let issuer=effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(fault)?;
            if !funded(effect,Self::receive_quote::<M>()?)? { return Ok(None); }
            let (typed, mut mark)=project_set_cell_replacement_sources(mutation,effect).result?.ok_or_else(fault)?;
            let authored=!typed.requires_reconstruction();
            let sources=if authored { let (s,p)=typed.authored(effect).result.map_err(|e|{ let retained = mark.saturating_add(e.retained_progress()); e.with_retained_progress(retained) })?.ok_or_else(||fault().with_retained_progress(mark))?; mark=mark.checked_add(p)?; ReplacementSelectionSources::Authored(s) } else { ReplacementSelectionSources::Reconstructed(typed) };
            if !effect.performed(1)? { return Err(fault().with_retained_progress(mark)); }
            mark=mark.checked_add(RetainedCloneProgress{copied_items:1,copied_bytes:Self::custody_demand().copy_bytes,..Default::default()})?;
            let mut selection=None;
            mark=mark.checked_add(StoreReplacementSelection::receive(snapshot,sources,&mut selection,effect)?.progress())?;
            if selection.is_none() { return Err(fault().with_retained_progress(mark)); }
            *output=Some(Self { mutation:mutation.reference_identity(),snapshot:snapshot.reference_identity(),issuer,authored,selection,shared:Default::default(),shared_pending:false,shared_closing:false,ready:false,refused:false,closing:false });
            Ok(Some(mark))
        })
    }
    /// ⛽ Quotes repeated exact projections and one native selection turn.
    pub fn advance_quote<M>(&self, maximum:usize)->Result<(RetirementDemand,u64),ValueError>{
        if self.ready || self.refused || self.closing { return Err(fault()); }
        let mut q=set_cell_replacement_source_quote::<M>()?;
        if self.authored { q=add(q,SetCellReplacementSources::authored_quote()?)?; }
        let child=if self.shared_pending {
            if self.shared.proof().is_some(){StoreReplacementSelection::shared_promotion_quote()?}
            else{add(StoreReplacementSelection::shared_revision_sources_quote()?,self.shared.quote(4096,maximum as u64)?)?}
        }else{self.selection.as_ref().ok_or_else(fault)?.next_demand(maximum)?};
        add(add(q,child)?,(RetirementDemand{copy_bytes:2*std::mem::size_of::<bool>(),depth:1,..Default::default()},1))
    }
    /// 🔎 Reissues projections and advances exactly one paid child turn.
    pub fn advance<M:SetCellReplacementSource>(&mut self,mutation:RetainedCloneRef<'_,M>,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RootSelectionStep>>{
        run(effect,|effect| {
            if self.mutation!=mutation.reference_identity() || self.snapshot!=snapshot.reference_identity() || effect.work_source_turn().map(|turn| turn.issuer())!=Some(self.issuer) { return Err(fault()); }
            if !funded(effect,self.advance_quote::<M>(maximum)?)? { return Ok(None); }
            let (typed,mut mark)=project_set_cell_replacement_sources(mutation,effect).result?.ok_or_else(fault)?;
            if self.authored==typed.requires_reconstruction() { return Err(fault().with_retained_progress(mark)); }
            let sources=if self.authored { let (s,p)=typed.authored(effect).result.map_err(|e|{ let retained = mark.saturating_add(e.retained_progress()); e.with_retained_progress(retained) })?.ok_or_else(||fault().with_retained_progress(mark))?;mark=mark.checked_add(p)?;ReplacementSelectionSources::Authored(s) } else { ReplacementSelectionSources::Reconstructed(typed) };
            if !effect.performed(1)? {return Err(fault().with_retained_progress(mark));}
            mark=mark.checked_add(RetainedCloneProgress{copied_items:1,copied_bytes:2*std::mem::size_of::<bool>(),..Default::default()})?;
            if self.shared_pending {
                let selection=self.selection.as_mut().ok_or_else(fault)?;
                if let Some(proof)=self.shared.proof(){
                    let p=selection.promote_shared(snapshot,sources,proof,effect).result.map_err(|e|{let retained=mark.saturating_add(e.retained_progress());e.with_retained_progress(retained)})?.ok_or_else(fault)?;
                    self.shared_pending=false;return Ok(Some(RootSelectionStep::Progress(mark.checked_add(p)?)));
                }
                let (views,p)=selection.project_shared_revision_sources(snapshot,sources,effect).result.map_err(|e|{let retained=mark.saturating_add(e.retained_progress());e.with_retained_progress(retained)})?.ok_or_else(fault)?;
                mark=mark.checked_add(p)?;
                let turn=self.shared.advance(snapshot,views,4096,maximum as u64,effect).result.map_err(|e|{let retained=mark.saturating_add(e.retained_progress());e.with_retained_progress(retained)})?;
                return Ok(Some(RootSelectionStep::Progress(mark.checked_add(turn.progress())?)));
            }
            let turn=self.selection.as_mut().ok_or_else(fault)?.advance(snapshot,sources,maximum,effect).result.map_err(|e|{ let retained = mark.saturating_add(e.retained_progress()); e.with_retained_progress(retained) })?;
            Ok(Some(match turn {
                ReplacementSelectionStep::Progress(p)=>RootSelectionStep::Progress(mark.checked_add(p)?),
                ReplacementSelectionStep::NeedWork(p,n)=>RootSelectionStep::NeedWork(mark.checked_add(p)?,n),
                ReplacementSelectionStep::Shared(p)=>{self.shared_pending=true;RootSelectionStep::Progress(mark.checked_add(p)?)},
                ReplacementSelectionStep::Ready(p)=>{self.ready=true;RootSelectionStep::Ready(mark.checked_add(p)?)},
                ReplacementSelectionStep::Refused(p,why)=>{self.refused=true;RootSelectionStep::Refused(mark.checked_add(p)?,why)},
            }))
        })
    }
    /// 📏 Quotes reissuing the exact selected mutation fields for a downstream child.
    pub fn sources_quote<M>(&self)->Result<(RetirementDemand,u64),ValueError>{
        if !self.ready || self.closing {return Err(fault());}
        let mut q=set_cell_replacement_source_quote::<M>()?;
        if self.authored {q=add(q,SetCellReplacementSources::authored_quote()?)?;} Ok(q)
    }
    /// 📤 Reissues the selected original fields under the same Store issuer and root identities.
    pub fn sources<'a,M:SetCellReplacementSource>(&self,mutation:RetainedCloneRef<'a,M>,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(ReplacementSelectionSources<'a>,RetainedCloneProgress)>>{
        run(effect,|effect|{
            if self.mutation!=mutation.reference_identity() || self.snapshot!=snapshot.reference_identity() || effect.work_source_turn().map(|turn| turn.issuer())!=Some(self.issuer){return Err(fault());}
            if !funded(effect,self.sources_quote::<M>()?)? {return Ok(None);}
            let (typed,mut mark)=project_set_cell_replacement_sources(mutation,effect).result?.ok_or_else(fault)?;
            if self.authored==typed.requires_reconstruction(){return Err(fault().with_retained_progress(mark));}
            let sources=if self.authored {let (s,p)=typed.authored(effect).result.map_err(|e|{ let retained = mark.saturating_add(e.retained_progress()); e.with_retained_progress(retained) })?.ok_or_else(||fault().with_retained_progress(mark))?;mark=mark.checked_add(p)?;ReplacementSelectionSources::Authored(s)}else{ReplacementSelectionSources::Reconstructed(typed)};
            self.selection.as_ref().ok_or_else(fault)?.accepted(snapshot,sources).map_err(|e|{ let retained = mark.saturating_add(e.retained_progress()); e.with_retained_progress(retained) })?;
            Ok(Some((sources,mark)))
        })
    }
    /// 🪪 Verifies the original Source issuer without borrowing its payload.
    pub fn check_issuer(&self,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{if effect.work_source_turn().map(|turn|turn.issuer())!=Some(self.issuer){return Err(fault());}Ok(())}
    /// 🔐 Checks the original root references and Source issuer for a selected child turn.
    pub fn check_sources<M>(&self,mutation:RetainedCloneRef<'_,M>,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{
        if !self.ready || self.closing || self.mutation!=mutation.reference_identity() || self.snapshot!=snapshot.reference_identity() || effect.work_source_turn().map(|turn|turn.issuer())!=Some(self.issuer){return Err(fault());}Ok(())
    }
    /// 🧱 Reports the bound source shape after successful selection.
    pub fn is_authored(&self)->Option<bool>{self.selected().map(|_|self.authored)}
    /// 🔐 Exposes a selected proof only after its successful ready turn.
    pub fn selected(&self)->Option<&StoreReplacementSelection>{self.selection.as_ref().filter(|_|self.ready && !self.closing)}
    /// 📏 Quotes source-free child-first retirement.
    pub fn close_quote(&self)->Result<(RetirementDemand,u64),ValueError>{
        if self.shared_pending||self.shared.proof().is_some()||self.shared_closing {
            let child=if !self.shared_closing{(self.shared.begin_close_quote(),1)}else if !self.shared.terminal_is_empty(){self.shared.close_quote()?}else{(RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()},1)};
            return if self.closing{Ok(child)}else{add(child,(RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()},1))};
        }
        let child=match self.selection.as_ref(){Some(s) if !s.terminal_is_empty()=>s.close_quote()?,Some(_)=>(StoreReplacementSelection::custody_demand(),1),None=>return Ok((RetirementDemand::default(),0))};
        if self.closing{Ok(child)}else{add(child,(RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()},1))}
    }
    /// ♻️ Pays and retires the resident selection or its next live child.
    pub fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        if effect.work_source_turn().map(|turn|turn.issuer())!=Some(self.issuer){return Err(fault());}
        if self.selection.is_none(){return Ok(RetainedCloneStep::Complete(Default::default()));}
        if !funded(effect,self.close_quote()?)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
        let mut mark=RetainedCloneProgress::default();
        if !self.closing{if !effect.performed(1)?{return Err(fault());}self.closing=true;mark=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<bool>(),..Default::default()};}
        if self.shared_pending||self.shared.proof().is_some()||self.shared_closing {
            let step=if !self.shared_closing{let turn=self.shared.begin_close(effect);let p=turn.result?;if turn.work>0{self.shared_closing=true;}RetainedCloneStep::Progress(p)}
                else if !self.shared.terminal_is_empty(){self.shared.close(effect).result?}
                else{if !effect.performed(1)?{return Err(fault());}self.shared_closing=false;self.shared_pending=false;RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<bool>(),..Default::default()})};
            return Ok(RetainedCloneStep::Progress(mark.checked_add(step.progress())?));
        }
        let result=match self.selection.as_mut(){Some(s) if !s.terminal_is_empty()=>s.close(effect),Some(_)=>StoreReplacementSelection::retire(&mut self.selection,effect),None=>Err(fault())}.map_err(|e|{ let retained = mark.saturating_add(e.retained_progress()); e.with_retained_progress(retained) })?;
        let p=mark.checked_add(result.progress())?;Ok(match result{RetainedCloneStep::Progress(_)=>RetainedCloneStep::Progress(p),RetainedCloneStep::Complete(_)=>RetainedCloneStep::Complete(p)})
    }
    pub fn terminal_is_empty(&self)->bool{self.selection.is_none()}
    /// 📏 Quotes custody of the root selector itself.
    pub fn custody_demand()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// 📤 Returns a completely retired root selector from its original slot.
    pub fn retire(output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        let Some(owner)=output.as_ref() else{return Ok(RetainedCloneStep::Complete(Default::default()));};
        if !owner.terminal_is_empty() || effect.work_source_turn().map(|turn| turn.issuer())!=Some(owner.issuer){return Err(fault());}
        let demand=Self::custody_demand();if !funded(effect,(demand,1))? || !effect.performed(1)? {return Ok(RetainedCloneStep::Progress(Default::default()));}
        *output=None;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
    }
}
fn add(a:(RetirementDemand,u64),b:(RetirementDemand,u64))->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand{copy_bytes:a.0.copy_bytes.checked_add(b.0.copy_bytes).ok_or_else(fault)?,capacity_bytes:a.0.capacity_bytes.checked_add(b.0.capacity_bytes).ok_or_else(fault)?,release_bytes:a.0.release_bytes.checked_add(b.0.release_bytes).ok_or_else(fault)?,depth:a.0.depth.max(b.0.depth),..Default::default()},a.1.checked_add(b.1).ok_or_else(fault)?))}
fn funded(e:&RetainedAllocationEffect<'_>,q:(RetirementDemand,u64))->Result<bool,ValueError>{Ok(retained_clone_grant_admits(e.grant(),q.0)&&e.remaining_work_units()? >= q.1)}
fn run<T>(e:&mut RetainedAllocationEffect<'_>,f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<T,ValueError>)->RetainedWorkOutcome<T>{let before=e.performed_work();let result=f(e);RetainedWorkOutcome{result,work:e.performed_work()-before}}
fn fault()->ValueError{ValueError::invariant("Store root selection source or phase changed")}
