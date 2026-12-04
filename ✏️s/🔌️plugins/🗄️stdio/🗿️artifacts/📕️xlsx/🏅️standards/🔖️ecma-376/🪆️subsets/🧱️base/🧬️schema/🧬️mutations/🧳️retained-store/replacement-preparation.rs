//! ✍️ Retained Store preparation for a selected whole-cell replacement.
use crate::{ReplacementDecision,ReplacementInverseDrive,ReplacementRevisionDrive};
use semio_framework_replication_mutation::Mutation;
use semio_framework_replication_retained::retained::{Done,Flight,Reply,RetainedMutationCloseContext,RetainedMutationDecision,RetainedMutationPreparation,conclude,polled};
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,RetirementPollExit,ValueError,retained_clone::{RetainedCloneRef,retained_clone_grant_admits}};
use semio_framework_value_factory::vector::FactoryVectorRetirement;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff,snapshot::{XlsxCellValue,XlsxSnapshot}};
use semio_s_artifact_stdio_xlsx_base_retained_inverse::{SetCellReplacementSource,ReplacementInverseRow};
use std::mem::{ManuallyDrop,size_of};
type Draft<'a,M>=RetainedCloneRef<'a,M>;
type Source<'a>=RetainedCloneRef<'a,XlsxSnapshot>;
type Patch<'a>=RetainedCloneRef<'a,XlsxDiff>;
type Close<'a,M>=RetainedMutationCloseContext<'a,M>;
/// 🧳 Owns the admitted decision, exact inverse, revision frames and untransferred rows.
pub struct RetainedReplacement<M:Mutation<XlsxSnapshot,Diff=XlsxDiff>+SetCellReplacementSource+ReplacementInverseRow<XlsxCellValue>+semio_framework_value::retirement::RetireOwned+Send+Sync+'static>{
    decision:ReplacementDecision,revision:ReplacementRevisionDrive,inverse:ReplacementInverseDrive<M>,
    rows:ManuallyDrop<Option<Vec<M>>>,rows_close:Option<FactoryVectorRetirement<M>>,flight:Flight,empty_done:bool,closing:bool,
}
impl<M:Mutation<XlsxSnapshot,Diff=XlsxDiff>+SetCellReplacementSource+ReplacementInverseRow<XlsxCellValue>+semio_framework_value::retirement::RetireOwned+Send+Sync+'static> RetainedReplacement<M>{
    fn inverse_quote(&self,draft:Draft<'_,M>,source:Source<'_>,diff:Patch<'_>,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        if self.closing||self.rows.is_some()||self.empty_done{return Err(fault());}
        let selection=self.decision.selection().ok_or_else(fault)?;
        if self.decision.unchanged(){return Ok((fixed(size_of::<Option<Vec<M>>>()+size_of::<bool>()),1));}
        let binding=self.decision.publication().ok_or_else(fault)?;
        if let Some(proof)=self.revision.proof(){self.inverse.quote(selection,source,draft,binding,diff,proof,body,maximum)}
        else{self.revision.quote(selection,source,draft,binding,diff,body,maximum)}
    }
    fn close_quote(&self,context:Close<'_,M>,body:usize)->Result<(RetirementDemand,u64),ValueError>{
        if !self.closing{return Err(fault());}
        if let Some(owner)=self.rows_close.as_ref(){return if owner.terminal_is_empty(){Ok((fixed(size_of::<Option<FactoryVectorRetirement<M>>>()),1))}else{Ok((owner.demands(context.mutations,body)?,owner.close_work_demand(context.mutations,body)?))};}
        if self.rows.is_some(){return Ok((FactoryVectorRetirement::<M>::constructor_demand(),1));}
        if !self.inverse.close_started(){return Ok((self.inverse.begin_close_quote(),self.inverse.begin_close_work_demand()));}
        if !self.inverse.terminal_is_empty(){return self.inverse.close_quote(body);}
        if !self.revision.close_started(){return Ok((self.revision.begin_close_quote(),self.revision.begin_close_work_demand()));}
        if !self.revision.terminal_is_empty(){return self.revision.close_quote();}
        if self.empty_done{return Ok((fixed(size_of::<bool>()),1));}
        if !self.decision.close_started(){return Ok((self.decision.begin_close_quote(),self.decision.begin_close_work_demand()));}
        if !self.decision.terminal_is_empty(){return self.decision.close_quote(body);}
        Ok((RetirementDemand::default(),0))
    }
    fn pending(&self)->bool{self.decision.pending()||self.inverse.pending()}
}
impl<M:Mutation<XlsxSnapshot,Diff=XlsxDiff>+SetCellReplacementSource+ReplacementInverseRow<XlsxCellValue>+semio_framework_value::retirement::RetireOwned+Send+Sync+'static> RetainedMutationPreparation<XlsxSnapshot,M> for RetainedReplacement<M>{
    fn new()->Self{Self{decision:Default::default(),revision:Default::default(),inverse:Default::default(),rows:ManuallyDrop::new(None),rows_close:None,flight:Default::default(),empty_done:false,closing:false}}
    fn birth_work()->Result<u64,ValueError>{Ok(1)}
    fn decision_demand(&self,draft:Draft<'_,M>,source:Source<'_>,body:usize,maximum:u64)->Result<RetirementDemand,ValueError>{Ok(self.decision.quote(draft,source,body,maximum)?.0)}
    fn decision_work_demand(&self,draft:Draft<'_,M>,source:Source<'_>,body:usize,maximum:u64)->Result<u64,ValueError>{let w=self.decision.quote(draft,source,body,maximum)?.1;Ok(if w<=maximum{w}else{0})}
    fn decide_reply<'r>(&mut self,draft:Draft<'_,M>,source:Source<'_>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
        if self.closing{return Err(fault());}self.decision.advance_into(draft,source,body,maximum,effect,reply,recover)
    }
    fn take_decision(&mut self)->RetainedMutationDecision<XlsxDiff>{self.decision.take_decision()}
    fn inverse_demand(&self,draft:Draft<'_,M>,source:Source<'_>,diff:Patch<'_>,body:usize,maximum:u64)->Result<RetirementDemand,ValueError>{Ok(self.inverse_quote(draft,source,diff,body,maximum)?.0)}
    fn inverse_work_demand(&self,draft:Draft<'_,M>,source:Source<'_>,diff:Patch<'_>,body:usize,maximum:u64)->Result<u64,ValueError>{let w=self.inverse_quote(draft,source,diff,body,maximum)?.1;Ok(if w<=maximum{w}else{0})}
    fn inverse_reply<'r>(&mut self,draft:Draft<'_,M>,source:Source<'_>,diff:Patch<'_>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
        if self.closing{return Err(fault());}
        let selection=self.decision.selection().ok_or_else(fault)?;
        if self.decision.unchanged(){
            if recover||self.empty_done||self.rows.is_some(){return Err(fault());}
            selection.check_sources(draft,source,effect)?;
            let(d,w)=self.inverse_quote(draft,source,diff,body,maximum)?;
            if w>maximum||!funded(effect,d,w)?{return Ok(reply.complete(Ok(pending())));}
            if diff.get().opc.is_some()||diff.get().xml_parts.is_some(){return Err(fault());}
            if !effect.performed(1)?{return Err(fault());}
            *self.rows=Some(Vec::new());self.empty_done=true;
            return Ok(reply.complete(Ok(RetainedCloneStep::Complete(progress(d)))));
        }
        let binding=self.decision.publication().ok_or_else(fault)?;
        if let Some(proof)=self.revision.proof(){
            return self.inverse.advance_into(selection,source,draft,binding,diff,proof,&mut self.rows,body,maximum,effect,reply,recover);
        }
        if recover{return Err(fault());}
        let turn=self.revision.advance(selection,source,draft,binding,diff,body,maximum,effect);
        Ok(reply.complete(turn.result.map(|step|RetainedCloneStep::Progress(step.progress())).map_err(Into::into)))
    }
    fn take_inverse(&mut self)->Vec<M>{self.rows.take().expect("published replacement inverse")}
    fn begin_close(&mut self){assert!(!self.pending());self.closing=true;}
    fn close_started(&self)->bool{self.closing}
    fn begin_close_demand(&self)->RetirementDemand{if self.closing{RetirementDemand::default()}else{fixed(size_of::<bool>())}}
    fn begin_close_work_demand(&self)->u64{u64::from(!self.closing)}
    fn begin_close_paid(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
        if self.pending(){return RetainedWorkOutcome{result:Err(fault()),work:0};}
        if let Err(error)=self.decision.check_issuer(effect){return RetainedWorkOutcome{result:Err(error),work:0};}
        semio_framework_value::retained_clone::start_retained_close(&mut self.closing,effect)
    }
    fn close_demand(&self,context:Close<'_,M>,body:usize)->Result<RetirementDemand,ValueError>{Ok(self.close_quote(context,body)?.0)}
    fn close_work_demand(&self,context:Close<'_,M>,body:usize)->Result<u64,ValueError>{Ok(self.close_quote(context,body)?.1)}
    fn requires_original_birth(&self)->bool{
        if let Some(rows)=self.rows_close.as_ref(){return rows.requires_original_birth();}
        if self.rows.is_some(){return false;}
        if self.inverse.close_started()&&!self.inverse.terminal_is_empty(){return self.inverse.requires_original_birth();}
        if !self.inverse.terminal_is_empty()||!self.revision.terminal_is_empty(){return false;}
        self.decision.close_started()&&!self.decision.terminal_is_empty()&&self.decision.requires_original_birth()
    }
    fn requires_original_control(&self)->bool{
        if let Some(rows)=self.rows_close.as_ref(){return rows.requires_original_control();}
        if self.rows.is_some(){return false;}
        if self.inverse.close_started()&&!self.inverse.terminal_is_empty(){return self.inverse.requires_original_control();}
        if !self.inverse.terminal_is_empty()||!self.revision.terminal_is_empty(){return false;}
        self.decision.close_started()&&!self.decision.terminal_is_empty()&&self.decision.requires_original_control()
    }
    fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        if let Some(rows)=self.rows_close.as_mut().filter(|r|r.requires_original_birth()){return rows.close_original_birth_step(original,grant);}
        if self.inverse.requires_original_birth(){return self.inverse.close_original_birth_step(original,grant);}
        if self.decision.requires_original_birth(){return self.decision.close_original_birth_step(original,grant);}
        RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(fault().into()),work:0})
    }
    fn close_reply<'r>(&mut self,context:Close<'_,M>,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
        if !self.closing{return Err(fault());}self.decision.check_issuer(effect)?;
        if let Some(owner)=self.rows_close.as_mut().filter(|r|!r.terminal_is_empty()){
            if !recover&&original.is_some()!=owner.requires_original_control(){return Err(fault());}
            let before=effect.performed_work();let mut work=0;
            let result=(||->Result<RetainedCloneStep,RetirementPollExit>{let p=polled(&mut self.flight,effect,recover,1,body,&mut work,|effect|match original{Some(loan)=>owner.close_original_step(loan,body,effect),None=>owner.close_step(context.mutations,body,effect)})??.progress();Ok(RetainedCloneStep::Progress(p))})();
            return conclude(effect,before,result,work,|s|s.progress(),reply);
        }
        if self.rows_close.is_none()&&self.rows.is_none(){
            if self.inverse.close_started()&&!self.inverse.terminal_is_empty(){return self.inverse.close_into(original,body,effect,reply.progress(),recover);}
            if self.inverse.terminal_is_empty()&&self.revision.terminal_is_empty()&&self.decision.close_started()&&!self.decision.terminal_is_empty(){return self.decision.close_into(original,body,effect,reply.progress(),recover);}
        }
        if recover||original.is_some(){return Err(fault());}
        let(d,w)=self.close_quote(context,body)?;if w==0{return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))));}
        if !funded(effect,d,w)?{return Ok(reply.complete(Ok(pending())));}
        let result=if self.rows_close.is_some(){if !effect.performed(1)?{return Err(fault());}self.rows_close=None;Ok(RetainedCloneStep::Progress(progress(d)))}
        else if self.rows.is_some(){match FactoryVectorRetirement::admit(&mut self.rows,&mut self.rows_close,effect){RetainedWorkPoll::Complete(turn)=>turn.result,RetainedWorkPoll::Pending{..}=>return Err(fault())}}
        else if !self.inverse.close_started(){self.inverse.begin_close_paid(effect).result.map(RetainedCloneStep::Progress)}
        else if !self.revision.close_started(){self.revision.begin_close_paid(effect).result.map(RetainedCloneStep::Progress)}
        else if !self.revision.terminal_is_empty(){self.revision.close(effect).result}
        else if self.empty_done{if !effect.performed(1)?{return Err(fault());}self.empty_done=false;Ok(RetainedCloneStep::Progress(progress(d)))}
        else if !self.decision.close_started(){self.decision.begin_close_paid(effect).result.map(RetainedCloneStep::Progress)}
        else{Ok(RetainedCloneStep::Complete(Default::default()))};
        Ok(reply.complete(result.map(|s|RetainedCloneStep::Progress(s.progress())).map_err(Into::into)))
    }
    fn terminal_is_empty(&self)->bool{self.closing&&self.rows.is_none()&&self.rows_close.is_none()&&self.inverse.terminal_is_empty()&&self.revision.terminal_is_empty()&&self.decision.terminal_is_empty()&&!self.empty_done&&self.flight.idle()}
}
impl<M:Mutation<XlsxSnapshot,Diff=XlsxDiff>+SetCellReplacementSource+ReplacementInverseRow<XlsxCellValue>+semio_framework_value::retirement::RetireOwned+Send+Sync+'static> Drop for RetainedReplacement<M>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"replacement Store owner requires paid retirement");}}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()}}
fn pending()->RetainedCloneStep{RetainedCloneStep::Progress(Default::default())}
fn funded(effect:&RetainedAllocationEffect<'_>,d:RetirementDemand,w:u64)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(effect.grant(),d)&&effect.remaining_work_units()?>=w)}
fn fault()->ValueError{ValueError::invariant("Store retained replacement source, phase or custody changed")}
