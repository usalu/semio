//! ✍️ Paid decision staging for one selected worksheet cell replacement.
use crate::{ReplacementDraftDrive,ReplacementEqualityDrive,RootSelection,RootSelectionStep};
use semio_framework_replication_retained::retained::{Done,Reply,RetainedMutationDecision};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll,OriginalRetirementCloseLoan,OriginalRetirementPoll,RetirementDemand,ValueError,retained_clone::{RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff,snapshot::XlsxSnapshot};
use semio_s_artifact_stdio_xlsx_base_retained_inverse::{SetCellReplacementSource,ReplacementSelectionSources,StoreReplacementSelection,StoreReplacementDraft,StoreReplacementEquality,NumericReplacementLayout};
use std::mem::size_of;

#[derive(Clone,Copy)] enum Stage { SelectBirth,Select,EqualityBirth,Equality,EqualityResult,Layout,DraftBirth,Draft,Ready,Refused }
/// 🧳 Keeps selection, authored equality and the exact unpublished diff together.
#[derive(Default)]
pub struct ReplacementDecision {
    selection:Option<RootSelection>, equality:Option<StoreReplacementEquality>, equality_drive:ReplacementEqualityDrive,
    equal:Option<bool>, layout:Option<NumericReplacementLayout>, draft:Option<StoreReplacementDraft>, draft_drive:ReplacementDraftDrive,
    refusal:Option<&'static str>, delivered:bool, closing:bool, draft_closing:bool,
}
impl ReplacementDecision {
    fn stage(&self)->Result<Stage,ValueError>{
        if self.closing||self.delivered{return Err(fault());}
        if self.refusal.is_some(){return Ok(Stage::Refused);}
        let Some(selection)=self.selection.as_ref() else{return Ok(Stage::SelectBirth);};
        let Some(authored)=selection.is_authored() else{return Ok(Stage::Select);};
        if authored && self.equal.is_none(){
            return Ok(match self.equality.as_ref(){None=>Stage::EqualityBirth,Some(owner) if owner.ready()=>Stage::EqualityResult,Some(_)=>Stage::Equality});
        }
        if self.equal==Some(true){return Ok(Stage::Ready);}
        if let Some(draft)=self.draft.as_ref(){return Ok(if draft.published(){Stage::Ready}else{Stage::Draft});}
        if !authored && self.layout.is_none(){return Ok(Stage::Layout);}
        Ok(Stage::DraftBirth)
    }
    /// 📏 Quotes the selected proof, equality, native draft, or final decision turn.
    pub fn quote<'a,M:SetCellReplacementSource>(&self,mutation:RetainedCloneRef<'a,M>,snapshot:RetainedCloneRef<'a,XlsxSnapshot>,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        let selection=self.selection.as_ref();
        match self.stage()? {
            Stage::SelectBirth=>RootSelection::receive_quote::<M>(),
            Stage::Select=>add(selection.ok_or_else(fault)?.advance_quote::<M>(selection_budget(body,maximum))?,(fixed(size_of::<Option<&'static str>>()),1)),
            Stage::EqualityBirth=>add(add(selection.ok_or_else(fault)?.sources_quote::<M>()?,StoreReplacementSelection::original_node_quote()?)?,StoreReplacementEquality::receive_quote()?),
            Stage::Equality=>self.equality_drive.quote(selection.ok_or_else(fault)?,snapshot,mutation,self.equality.as_ref().ok_or_else(fault)?,body,maximum),
            Stage::EqualityResult=>add((StoreReplacementEquality::result_quote(),1),(fixed(size_of::<Option<bool>>()),1)),
            Stage::Layout=>add(selection.ok_or_else(fault)?.sources_quote::<M>()?,StoreReplacementSelection::numeric_layout_quote()?),
            Stage::DraftBirth=>{
                let selection=selection.ok_or_else(fault)?;let mut q=selection.sources_quote::<M>()?;
                if selection.is_authored()==Some(true){q=add(q,(StoreReplacementDraft::receive_demand(),StoreReplacementDraft::receive_work()?))?;}
                else{q=add(add(q,StoreReplacementSelection::numeric_draft_sources_quote()?)?,StoreReplacementDraft::receive_numeric_quote()?)?;}Ok(q)
            }
            Stage::Draft=>self.draft_drive.quote(selection.ok_or_else(fault)?,snapshot,mutation,self.draft.as_ref().ok_or_else(fault)?,body,maximum),
            Stage::Ready|Stage::Refused=>Ok((RetirementDemand::default(),0)),
        }
    }
    /// ⏭ Advances the actual selected owner once; native child replies retain their original scope.
    pub fn advance_into<'reply,'a,M:SetCellReplacementSource>(
        &mut self,mutation:RetainedCloneRef<'a,M>,snapshot:RetainedCloneRef<'a,XlsxSnapshot>,body:usize,maximum:u64,
        effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'reply>,recover:bool,
    )->Result<Done<'reply>,ValueError>{
        let stage=self.stage()?;
        if !recover {
            let(demand,work)=self.quote(mutation,snapshot,body,maximum)?;
            if work>maximum || effect.remaining_work_units()?<work || body<demand.copy_bytes || !retained_clone_grant_admits(effect.grant(),demand){
                return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));
            }
        }
        match stage {
            Stage::Equality=>return self.equality_drive.advance_into(self.selection.as_ref().ok_or_else(fault)?,snapshot,mutation,self.equality.as_mut().ok_or_else(fault)?,body,maximum,effect,reply.progress(),recover),
            Stage::Draft=>return self.draft_drive.advance_into(self.selection.as_ref().ok_or_else(fault)?,snapshot,mutation,self.draft.as_mut().ok_or_else(fault)?,body,maximum,effect,reply,recover),
            _ if recover=>return Err(fault()),
            _=>{}
        }
        let result=(||->Result<RetainedCloneStep,ValueError>{
            match stage {
                Stage::SelectBirth=>{
                    let mark=RootSelection::receive(mutation,snapshot,&mut self.selection,effect).result?.ok_or_else(fault)?;
                    Ok(RetainedCloneStep::Progress(mark))
                }
                Stage::Select=>{
                    if !effect.performed(1)?{return Err(fault());}
                    let mark=progress(size_of::<Option<&'static str>>());
                    let turn=self.selection.as_mut().ok_or_else(fault)?.advance(mutation,snapshot,selection_budget(body,maximum),effect).result.map_err(|e|{ let retained = mark.saturating_add(e.retained_progress()); e.with_retained_progress(retained) })?.ok_or_else(fault)?;
                    Ok(match turn {
                        RootSelectionStep::Progress(p)|RootSelectionStep::Ready(p)=>RetainedCloneStep::Progress(mark.checked_add(p)?),
                        RootSelectionStep::NeedWork(p,_)=>RetainedCloneStep::Progress(mark.checked_add(p)?),
                        RootSelectionStep::Refused(p,why)=>{self.refusal=Some(why);RetainedCloneStep::Complete(mark.checked_add(p)?)},
                    })
                }
                Stage::EqualityBirth=>{
                    let selection=self.selection.as_ref().ok_or_else(fault)?;
                    let (sources,mut mark)=selection.sources(mutation,snapshot,effect).result?.ok_or_else(fault)?;
                    let ReplacementSelectionSources::Authored(authored)=sources else{return Err(fault());};
                    let(original,p)=selection.selected().ok_or_else(fault)?.original_node(snapshot,sources,effect).result.map_err(|e|carry(e,mark))?.ok_or_else(||fault().with_retained_progress(mark))?;
                    mark=mark.checked_add(p)?;
                    let p=StoreReplacementEquality::receive(original,authored.node,&mut self.equality,effect).result.map_err(|e|carry(e,mark))?.ok_or_else(||fault().with_retained_progress(mark))?;
                    Ok(RetainedCloneStep::Progress(mark.checked_add(p)?))
                }
                Stage::EqualityResult=>{
                    let (equal,mark)=self.equality.as_ref().ok_or_else(fault)?.result(effect).result?.ok_or_else(fault)?;
                    if !effect.performed(1)?{return Err(fault().with_retained_progress(mark));}
                    self.equal=Some(equal);
                    let p=mark.checked_add(progress(size_of::<Option<bool>>()))?;
                    Ok(if equal{RetainedCloneStep::Complete(p)}else{RetainedCloneStep::Progress(p)})
                }
                Stage::Layout=>{
                    let selection=self.selection.as_ref().ok_or_else(fault)?;
                    let (sources,mark)=selection.sources(mutation,snapshot,effect).result?.ok_or_else(fault)?;
                    let ReplacementSelectionSources::Reconstructed(typed)=sources else{return Err(fault());};
                    let(layout,p)=selection.selected().ok_or_else(fault)?.numeric_layout(snapshot,typed,effect).result.map_err(|e|carry(e,mark))?.ok_or_else(||fault().with_retained_progress(mark))?;
                    self.layout=Some(layout);Ok(RetainedCloneStep::Progress(mark.checked_add(p)?))
                }
                Stage::DraftBirth=>{
                    let selection=self.selection.as_ref().ok_or_else(fault)?;
                    let(sources,mut mark)=selection.sources(mutation,snapshot,effect).result?.ok_or_else(fault)?;
                    let chosen=selection.selected().ok_or_else(fault)?;
                    let step=match sources {
                        ReplacementSelectionSources::Authored(authored)=>chosen.start_draft(snapshot,authored,&mut self.draft,effect).map_err(|e|carry(e,mark))?,
                        ReplacementSelectionSources::Reconstructed(typed)=>{
                            let(input,p)=chosen.numeric_draft_sources(snapshot,typed,effect).result.map_err(|e|carry(e,mark))?.ok_or_else(||fault().with_retained_progress(mark))?;
                            mark=mark.checked_add(p)?;
                            StoreReplacementDraft::receive_numeric(input,&mut self.layout,&mut self.draft,effect).map_err(|e|carry(e,mark))?
                        }
                    };
                    if self.draft.is_none(){return Err(fault().with_retained_progress(mark));}
                    Ok(RetainedCloneStep::Progress(mark.checked_add(step.progress())?))
                }
                Stage::Ready|Stage::Refused=>Ok(RetainedCloneStep::Complete(Default::default())),
                Stage::Equality|Stage::Draft=>Err(fault()),
            }
        })();
        Ok(reply.complete(result.map_err(Into::into)))
    }

    /// ⏳ Reports whether an original native decision action requires recovery.
    pub fn pending(&self)->bool{self.equality_drive.pending()||self.draft_drive.pending()}
    /// 🪪 Checks the bound Source issuer if selection has begun.
    pub fn check_issuer(&self,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{if let Some(selection)=self.selection.as_ref(){selection.check_issuer(effect)?;}Ok(())}
    /// 🪢 Borrows the authenticated selection retained for admitted inversion.
    pub fn selection(&self)->Option<&RootSelection>{self.selection.as_ref().filter(|_|self.delivered&&!self.closing)}
    /// 🪪 Borrows the published diff identity only after its transfer to Store.
    pub fn publication(&self)->Option<&semio_s_artifact_stdio_xlsx_base_retained_inverse::ReplacementDiffBinding>{
        if !self.delivered||self.closing{return None;}self.draft.as_ref()?.publication()
    }
    /// 🟰 Reports an admitted no-op after its decision has transferred.
    pub fn unchanged(&self)->bool{self.delivered&&!self.closing&&(self.equal==Some(true)||self.draft.as_ref().is_some_and(StoreReplacementDraft::unchanged))}
    /// 📏 Quotes fixed close-start custody.
    pub fn begin_close_quote(&self)->RetirementDemand{if self.closing{RetirementDemand::default()}else{fixed(size_of::<bool>())}}
    /// ⛽ Quotes close-start Work.
    pub fn begin_close_work_demand(&self)->u64{u64::from(!self.closing)}
    /// ⏳ Reports whether close has begun.
    pub fn close_started(&self)->bool{self.closing}
    /// ✅ Reports a completed admitted decision or an explicit refusal.
    pub fn decision_ready(&self)->bool{matches!(self.stage(),Ok(Stage::Ready|Stage::Refused))}
    /// 🛑 Begins child-first close after any selected action has settled.
    pub fn begin_close_paid(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
        if self.equality_drive.pending()||self.draft_drive.pending(){return RetainedWorkOutcome{result:Err(fault()),work:0};}
        if let Some(selection)=self.selection.as_ref(){if let Err(error)=selection.check_issuer(effect){return RetainedWorkOutcome{result:Err(error),work:0};}}
        semio_framework_value::retained_clone::start_retained_close(&mut self.closing,effect)
    }
    /// 📏 Quotes the next owned child or fixed custody retirement.
    pub fn close_quote(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{
        if !self.closing||self.equality_drive.pending()||self.draft_drive.pending(){return Err(fault());}
        if let Some(owner)=self.equality.as_ref(){
            return if !owner.close_started(){Ok((owner.begin_close_quote(),owner.begin_close_work_demand()))}
                else if !owner.terminal_is_empty(){owner.close_quote(body)}
                else{Ok((fixed(size_of::<Option<StoreReplacementEquality>>()),1))};
        }
        if let Some(draft)=self.draft.as_ref(){
            return if !self.draft_closing{Ok((fixed(2*size_of::<bool>()),2))}
                else if !draft.terminal_is_empty(){draft.close_quote(body)}
                else{Ok((fixed(size_of::<Option<StoreReplacementDraft>>()),1))};
        }
        if self.layout.is_some(){return Ok((fixed(size_of::<Option<NumericReplacementLayout>>()),1));}
        if let Some(selection)=self.selection.as_ref(){return if selection.terminal_is_empty(){Ok((RootSelection::custody_demand(),1))}else{selection.close_quote()};}
        Ok((RetirementDemand::default(),0))
    }
    /// 👶 Reports whether the current native child needs its original Birth loan.
    pub fn requires_original_birth(&self)->bool{
        if let Some(owner)=self.equality.as_ref(){return owner.close_started()&&!owner.terminal_is_empty()&&owner.requires_original_birth();}
        self.draft_closing&&self.draft.as_ref().is_some_and(|owner|!owner.terminal_is_empty()&&owner.requires_original_birth())
    }
    /// 🪢 Reports whether the current native child needs its original close control.
    pub fn requires_original_control(&self)->bool{
        if let Some(owner)=self.equality.as_ref(){return owner.close_started()&&!owner.terminal_is_empty()&&owner.requires_original_control();}
        self.draft_closing&&self.draft.as_ref().is_some_and(|owner|!owner.terminal_is_empty()&&owner.requires_original_control())
    }
    /// 👶 Advances the exact selected native Birth retirement.
    pub fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        if let Some(owner)=self.equality.as_mut(){return owner.close_original_birth_step(original,grant);}
        if let Some(owner)=self.draft.as_mut(){return owner.close_original_birth_step(original,grant);}
        RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(fault().into()),work:0})
    }
    /// ♻️ Closes the selected native child or pays one fixed custody handback.
    pub fn close_into<'reply>(&mut self,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'reply>,recover:bool)->Result<Done<'reply>,ValueError>{
        if !self.closing||self.equality_drive.pending()||self.draft_drive.pending(){return Err(fault());}
        if let Some(selection)=self.selection.as_ref(){selection.check_issuer(effect)?;}
        if let Some(owner)=self.equality.as_mut(){
            if !owner.close_started(){if recover||original.is_some(){return Err(fault());}return owner.begin_close_into(effect,reply.progress());}
            if !owner.terminal_is_empty(){return owner.close_into(original,body,effect,reply.progress(),recover);}
        }
        if self.equality.is_none(){if let Some(draft)=self.draft.as_mut(){
            if !self.draft_closing {
                if recover||original.is_some(){return Err(fault());}
                let demand=fixed(2*size_of::<bool>());
                if effect.remaining_work_units()?<2||!retained_clone_grant_admits(effect.grant(),demand){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));}
                if !effect.performed(1)?{return Err(fault());}
                let mark=progress(size_of::<bool>());
                let turn=draft.begin_close_paid(effect);
                let result=turn.result.map_err(|e|{ let retained = mark.saturating_add(e.retained_progress()); e.with_retained_progress(retained) }).and_then(|p|mark.checked_add(p));
                if turn.work!=0&&result.is_ok(){self.draft_closing=true;}
                return Ok(reply.complete(result.map(RetainedCloneStep::Progress).map_err(Into::into)));
            }
            if !draft.terminal_is_empty(){return draft.close_into(original,body,effect,reply.progress(),recover);}
        }}
        if recover||original.is_some(){return Err(fault());}
        let(demand,work)=self.close_quote(body)?;
        if work==0{return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))));}
        if effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));}
        if self.equality.is_some(){if !effect.performed(1)?{return Err(fault());}self.equality=None;return Ok(reply.complete(Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes)))));}
        if self.draft.is_some(){if !effect.performed(1)?{return Err(fault());}self.draft=None;return Ok(reply.complete(Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes)))));}
        if self.layout.is_some(){if !effect.performed(1)?{return Err(fault());}self.layout=None;return Ok(reply.complete(Ok(RetainedCloneStep::Progress(progress(demand.copy_bytes)))));}
        let selection=self.selection.as_mut().ok_or_else(fault)?;
        let step=if selection.terminal_is_empty(){RootSelection::retire(&mut self.selection,effect)?}else{selection.close(effect)?};
        Ok(reply.complete(Ok(RetainedCloneStep::Progress(step.progress()))))
    }
    /// ✅ All nested owners and original source bindings have been returned.
    pub fn terminal_is_empty(&self)->bool{self.closing&&self.selection.is_none()&&self.equality.is_none()&&self.draft.is_none()&&self.layout.is_none()&&!self.equality_drive.pending()&&!self.draft_drive.pending()}

    /// 📤 Transfers the genuine published diff, a paid no-op, or an explicit refusal.
    pub fn take_decision(&mut self)->RetainedMutationDecision<XlsxDiff>{
        let result=match self.stage().expect("replacement decision phase"){
            Stage::Ready if self.equal==Some(true)=>RetainedMutationDecision::Admitted(XlsxDiff::default(),Vec::new()),
            Stage::Ready=>RetainedMutationDecision::Admitted(self.draft.as_mut().and_then(StoreReplacementDraft::take_diff).expect("published replacement diff"),Vec::new()),
            Stage::Refused=>RetainedMutationDecision::Refused(Vec::new()),
            _=>panic!("replacement decision is not ready"),
        };self.delivered=true;result
    }
}
fn selection_budget(body:usize,maximum:u64)->usize{body.min(128).min(usize::try_from(maximum / 2).unwrap_or(usize::MAX))}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn progress(copy_bytes:usize)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:copy_bytes,..Default::default()}}
fn add(a:(RetirementDemand,u64),b:(RetirementDemand,u64))->Result<(RetirementDemand,u64),ValueError>{
    Ok((RetirementDemand{copy_bytes:a.0.copy_bytes.checked_add(b.0.copy_bytes).ok_or_else(fault)?,capacity_bytes:a.0.capacity_bytes.checked_add(b.0.capacity_bytes).ok_or_else(fault)?,release_bytes:a.0.release_bytes.checked_add(b.0.release_bytes).ok_or_else(fault)?,depth:a.0.depth.max(b.0.depth),..Default::default()},a.1.checked_add(b.1).ok_or_else(fault)?))
}
fn carry(error:ValueError,mark:RetainedCloneProgress)->ValueError{{ let retained = mark.saturating_add(error.retained_progress()); error.with_retained_progress(retained) }}
fn fault()->ValueError{ValueError::invariant("Store replacement decision source or phase changed")}
