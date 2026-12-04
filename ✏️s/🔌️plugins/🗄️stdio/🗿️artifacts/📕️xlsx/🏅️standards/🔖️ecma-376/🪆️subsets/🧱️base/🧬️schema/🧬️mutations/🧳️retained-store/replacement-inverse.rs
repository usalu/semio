//! ↩️ Paid scoped preparation of the exact selected cell inverse.
use crate::{RootSelection,ReplacementInverseViewsReceipt,replacement_inverse_views_quote,quote_replacement_inverse_views,project_replacement_inverse_views,recover_replacement_inverse_views};
use semio_framework_replication_retained::retained::{Done,Reply};
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,retained_clone::{OriginalEffectCallbackMode,OriginalEffectInvocationIdentity,OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff,snapshot::{XlsxCellValue,XlsxSnapshot}};
use semio_s_artifact_stdio_xlsx_base_retained_inverse::{SetCellReplacementSource,ReplacementInverseRow,ReplacementCellRevision,ReplacementDiffBinding,StoreReplacementInverseDraft};
use std::mem::size_of;

#[derive(Clone,Copy,PartialEq,Eq)]
struct Receipt{invocation:OriginalEffectInvocationIdentity,views:ReplacementInverseViewsReceipt,paid:RetainedCloneProgress,child_maximum:u64}
/// 🧳 Keeps exact original inverse capture and its pending native reply together.
pub struct ReplacementInverseDrive<M:ReplacementInverseRow<XlsxCellValue>+semio_framework_value::retirement::RetireOwned>{
    draft:Option<StoreReplacementInverseDraft<M>>,receipt:Option<Receipt>,issuer:Option<OriginalSourceTurnIssuerIdentity>,
    proof:Option<usize>,delivered:bool,closing:bool,draft_closing:bool,
}
impl<M:ReplacementInverseRow<XlsxCellValue>+semio_framework_value::retirement::RetireOwned> Default for ReplacementInverseDrive<M>{
    fn default()->Self{Self{draft:None,receipt:None,issuer:None,proof:None,delivered:false,closing:false,draft_closing:false}}
}
impl<M:ReplacementInverseRow<XlsxCellValue>+semio_framework_value::retirement::RetireOwned> ReplacementInverseDrive<M>{
    /// ⏳ Reports whether an original inverse child must be recovered first.
    pub fn pending(&self)->bool{self.receipt.is_some()}
    /// ✅ Reports successful handoff into the caller's original output slot.
    pub fn delivered(&self)->bool{self.delivered&&!self.closing}
    fn check(&self,proof:&ReplacementCellRevision,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{
        if self.closing||self.issuer.is_some_and(|issuer|effect.work_source_turn().map(|t|t.issuer())!=Some(issuer))
            ||self.proof.is_some_and(|original|original!=std::ptr::from_ref(proof) as usize){return Err(fault());}Ok(())
    }
    /// 📏 Quotes source projections, the current inverse child, or its paid handoff.
    pub fn quote<'a>(&self,selection:&RootSelection,snapshot:RetainedCloneRef<'a,XlsxSnapshot>,mutation:RetainedCloneRef<'a,M>,
        binding:&ReplacementDiffBinding,diff:RetainedCloneRef<'a,XlsxDiff>,proof:&ReplacementCellRevision,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError> where M:SetCellReplacementSource{
        if self.closing||self.delivered||self.pending()||self.proof.is_some_and(|p|p!=std::ptr::from_ref(proof) as usize){return Err(fault());}
        let Some(draft)=self.draft.as_ref() else{return add(replacement_inverse_views_quote::<M>(selection.is_authored().ok_or_else(fault)?)?,add(StoreReplacementInverseDraft::<M>::receive_quote(),(metadata(),1))?);};
        if draft.ready(){return add((StoreReplacementInverseDraft::<M>::take_quote(),1),(fixed(size_of::<bool>()),1));}
        let projection=add(replacement_inverse_views_quote::<M>(selection.is_authored().ok_or_else(fault)?)?,(fixed(size_of::<Option<Receipt>>()),1))?;
        let child=quote_replacement_inverse_views(selection,snapshot,mutation,binding,diff,|views|draft.advance_quote(selection.selected().ok_or_else(fault)?,views,body.saturating_sub(projection.0.copy_bytes),maximum.saturating_sub(projection.1)))?;
        add(projection,child)
    }
    /// ⏭ Pays original views once and forwards or recovers the exact inverse operation.
    pub fn advance_into<'reply,'a>(&mut self,selection:&RootSelection,snapshot:RetainedCloneRef<'a,XlsxSnapshot>,mutation:RetainedCloneRef<'a,M>,
        binding:&ReplacementDiffBinding,diff:RetainedCloneRef<'a,XlsxDiff>,proof:&ReplacementCellRevision,output:&mut Option<Vec<M>>,body:usize,maximum:u64,
        effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'reply>,recover:bool)->Result<Done<'reply>,ValueError> where M:SetCellReplacementSource{
        selection.check_sources(mutation,snapshot,effect)?;self.check(proof,effect)?;
        if self.delivered||output.is_some(){return Err(fault());}
        if !recover{
            let(demand,work)=self.quote(selection,snapshot,mutation,binding,diff,proof,body,maximum)?;
            if work>maximum||body<demand.copy_bytes||effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){return Ok(reply.complete(Ok(pending())));}
        }
        if self.draft.is_none(){
            if recover||self.pending(){return Err(fault());}
            let(views,_,mut mark)=project_replacement_inverse_views(selection,snapshot,mutation,binding,diff,effect).result?.ok_or_else(fault)?;
            if !effect.performed(1).map_err(|e|carry(e,mark))?{return Err(fault().with_retained_progress(mark));}
            mark=mark.checked_add(progress(metadata()))?;
            let paid=StoreReplacementInverseDraft::<M>::receive(selection.selected().ok_or_else(fault)?,views,proof,&mut self.draft,effect).result.map_err(|e|carry(e,mark))?.ok_or_else(||fault().with_retained_progress(mark))?;
            self.issuer=effect.work_source_turn().map(|turn|turn.issuer());self.proof=Some(std::ptr::from_ref(proof) as usize);
            return Ok(reply.complete(Ok(RetainedCloneStep::Progress(mark.checked_add(paid)?))));
        }
        if self.draft.as_ref().is_some_and(StoreReplacementInverseDraft::ready){
            if recover||self.pending(){return Err(fault());}
            if !effect.performed(1)?{return Err(fault());}
            let mark=progress(fixed(size_of::<bool>()));
            let step=self.draft.as_mut().ok_or_else(fault)?.take(output,effect).map_err(|e|carry(e,mark))?;
            if output.is_none(){return Err(fault().with_retained_progress(mark.saturating_add(step.progress())));}
            self.delivered=true;
            return Ok(reply.complete(Ok(RetainedCloneStep::Complete(mark.checked_add(step.progress())?))));
        }
        let invocation=effect.invocation().ok_or_else(fault)?;
        if invocation.mode()!=if recover{OriginalEffectCallbackMode::Recover}else{OriginalEffectCallbackMode::Receive}{return Err(fault());}
        let identity=invocation.identity();let before=effect.performed_work();
        let(views,key)=if recover{
            let key=self.receipt.ok_or_else(fault)?;if key.invocation!=identity{return Err(fault());}
            (recover_replacement_inverse_views(&key.views,selection,snapshot,mutation,binding,diff,effect)?,key)
        }else{
            if self.pending(){return Err(fault());}
            let(views,receipt,mut paid)=project_replacement_inverse_views(selection,snapshot,mutation,binding,diff,effect).result?.ok_or_else(fault)?;
            if !effect.performed(1).map_err(|e|carry(e,paid))?{return Err(fault().with_retained_progress(paid));}
            paid.copied_bytes=paid.copied_bytes.checked_add(size_of::<Option<Receipt>>()).ok_or_else(fault)?;
            let child_maximum=maximum.saturating_sub(u64::try_from(effect.performed_work().saturating_sub(before)).unwrap_or(u64::MAX)).min(effect.remaining_work_units()?);
            (views,Receipt{invocation:identity,views:receipt,paid,child_maximum})
        };
        let paid=key.paid;let projection_bytes=paid.copied_bytes;let child_body=body.saturating_sub(projection_bytes);
        let draft=self.draft.as_mut().ok_or_else(fault)?;
        let mut scope=reply.scope_mapped(&mut self.receipt,key,move |answer|{
            match answer{
                Ok(step)=>Ok(RetainedCloneStep::Progress(paid.saturating_add(step.progress()))),
                Err(error)=>{let p=paid.saturating_add(error.retained_progress());Err(error.with_retained_progress(p))}
            }
        })?;
        let mut drive=|turn:&mut RetainedAllocationEffect<'_>|->Result<(),ValueError>{
            let done=draft.advance_into(selection.selected().ok_or_else(fault)?,views,proof,child_body,key.child_maximum,turn,scope.borrow()?,recover)
                .map_err(|e|carry(e,paid))?;drop(done);Ok(())
        };
        if recover{drive(effect)?;}else{let mut grant=effect.grant();grant.maximum_copy_bytes=grant.maximum_copy_bytes.saturating_sub(projection_bytes);drive(&mut effect.nested_within(grant,key.child_maximum))?;}
        Ok(scope.forwarded())
    }
    /// ⏳ Reports whether source-free close has begun.
    pub fn close_started(&self)->bool{self.closing}
    /// 📏 Quotes fixed close-start custody.
    pub fn begin_close_quote(&self)->RetirementDemand{if self.closing{RetirementDemand::default()}else{fixed(size_of::<bool>())}}
    /// ⛽ Quotes close-start Work.
    pub fn begin_close_work_demand(&self)->u64{u64::from(!self.closing)}
    /// 🛑 Begins source-free inverse retirement once its original action has settled.
    pub fn begin_close_paid(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
        if self.pending()||self.issuer.is_some_and(|i|effect.work_source_turn().map(|t|t.issuer())!=Some(i)){return RetainedWorkOutcome{result:Err(fault()),work:0};}
        semio_framework_value::retained_clone::start_retained_close(&mut self.closing,effect)
    }
    /// 📏 Quotes the next native child or fixed owner retirement.
    pub fn close_quote(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{
        if !self.closing||self.pending(){return Err(fault());}
        if let Some(draft)=self.draft.as_ref(){return if !self.draft_closing{Ok((fixed(2*size_of::<bool>()),2))}else if !draft.terminal_is_empty(){draft.close_quote(body)}else{Ok((fixed(size_of::<Option<StoreReplacementInverseDraft<M>>>()),1))};}
        if self.issuer.is_some()||self.proof.is_some()||self.delivered{return Ok((metadata(),1));}
        Ok((RetirementDemand::default(),0))
    }
    /// 👶 Reports whether the selected native child needs its original Birth loan.
    pub fn requires_original_birth(&self)->bool{self.draft_closing&&self.draft.as_ref().is_some_and(|d|!d.terminal_is_empty()&&d.requires_original_birth())}
    /// 🪢 Reports whether the selected native child needs its original close control.
    pub fn requires_original_control(&self)->bool{self.draft_closing&&self.draft.as_ref().is_some_and(|d|!d.terminal_is_empty()&&d.requires_original_control())}
    /// 👶 Advances the selected original Birth retirement.
    pub fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        self.draft.as_mut().map_or_else(||RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(fault().into()),work:0}),|d|d.close_original_birth_step(original,grant))
    }
    /// ♻️ Returns the exact child and wrapper custody in their original order.
    pub fn close_into<'reply>(&mut self,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'reply>,recover:bool)->Result<Done<'reply>,ValueError>{
        if !self.closing||self.pending()||self.issuer.is_some_and(|i|effect.work_source_turn().map(|t|t.issuer())!=Some(i)){return Err(fault());}
        if let Some(draft)=self.draft.as_mut(){
            if !self.draft_closing{
                if recover||original.is_some(){return Err(fault());}
                let demand=fixed(2*size_of::<bool>());if effect.remaining_work_units()?<2||!retained_clone_grant_admits(effect.grant(),demand){return Ok(reply.complete(Ok(pending())));}
                if !effect.performed(1)?{return Err(fault());}let mark=progress(fixed(size_of::<bool>()));
                let turn=draft.begin_close_paid(effect);let result=turn.result.map_err(|e|carry(e,mark)).and_then(|p|mark.checked_add(p));
                if turn.work!=0&&result.is_ok(){self.draft_closing=true;}
                return Ok(reply.complete(result.map(RetainedCloneStep::Progress).map_err(Into::into)));
            }
            if !draft.terminal_is_empty(){return draft.close_into(original,body,effect,reply.progress(),recover);}
        }
        if recover||original.is_some(){return Err(fault());}
        let(d,w)=self.close_quote(body)?;if w==0{return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))));}
        if effect.remaining_work_units()?<w||!retained_clone_grant_admits(effect.grant(),d){return Ok(reply.complete(Ok(pending())));}
        if !effect.performed(1)?{return Err(fault());}
        if self.draft.is_some(){self.draft=None;}else{self.issuer=None;self.proof=None;self.delivered=false;}
        Ok(reply.complete(Ok(RetainedCloneStep::Progress(progress(d)))))
    }
    /// ✅ Reports return of all native inverse and wrapper custody.
    pub fn terminal_is_empty(&self)->bool{self.closing&&!self.pending()&&self.draft.is_none()&&self.issuer.is_none()&&self.proof.is_none()&&!self.delivered}
}
fn metadata()->RetirementDemand{fixed(size_of::<Option<OriginalSourceTurnIssuerIdentity>>()+size_of::<Option<usize>>()+size_of::<bool>())}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}}
fn pending()->RetainedCloneStep{RetainedCloneStep::Progress(Default::default())}
fn add(a:(RetirementDemand,u64),b:(RetirementDemand,u64))->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand{copy_bytes:a.0.copy_bytes.checked_add(b.0.copy_bytes).ok_or_else(fault)?,capacity_bytes:a.0.capacity_bytes.checked_add(b.0.capacity_bytes).ok_or_else(fault)?,release_bytes:a.0.release_bytes.checked_add(b.0.release_bytes).ok_or_else(fault)?,depth:a.0.depth.max(b.0.depth),..Default::default()},a.1.checked_add(b.1).ok_or_else(fault)?))}
fn carry(e:ValueError,p:RetainedCloneProgress)->ValueError{{ let retained = p.saturating_add(e.retained_progress()); e.with_retained_progress(retained) }}
fn fault()->ValueError{ValueError::invariant("Store replacement inverse action, proof or custody changed")}
