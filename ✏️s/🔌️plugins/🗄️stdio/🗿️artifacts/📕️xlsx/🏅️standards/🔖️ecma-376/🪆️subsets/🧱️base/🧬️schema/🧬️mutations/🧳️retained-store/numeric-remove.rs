//! 🧽 Store-facing retained preparation for a numeric cell removal.

use semio_framework_replication_mutation::Mutation;
use semio_framework_replication_retained::retained::{Done, Flight, Reply, RetainedMutationCloseContext, RetainedMutationDecision, RetainedMutationPreparation, conclude, polled};
use semio_framework_value::{OriginalRetirementCloseLoan, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, RetirementPollExit, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneClose, RetainedCloneRef, retained_clone_grant_admits}};
use semio_framework_value_factory::vector::FactoryVectorRetirement;
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxCellVacancyAddress;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff, snapshot::{XlsxCellValue, XlsxSnapshot}};
use semio_s_artifact_stdio_xlsx_base_retained_remove::{NumericRemoveMutationSource, NumericRemovalSources, StoreNumericRemovalPreparation, StoreNumericRemovalPreparationStep};
use std::mem::{ManuallyDrop, size_of};
use super::revision_frames::RevisionFrames as Frames;

type Source<'a> = RetainedCloneRef<'a, XlsxSnapshot>;
type Draft<'a, M> = RetainedCloneRef<'a, M>;
type Patch<'a> = RetainedCloneRef<'a, XlsxDiff>;
type Close<'a, M> = RetainedMutationCloseContext<'a, M>;

/// 🪢 Selects the original RemoveCell leaf and builds its constant-work numeric inverse.
pub trait NumericRemovalMutation: Mutation<XlsxSnapshot, Diff = XlsxDiff> + Send + Sync + Sized + 'static {
    type Remove: NumericRemoveMutationSource;
    fn numeric_removal(&self) -> Option<&Self::Remove>;
    fn numeric_removal_inverse(address: XlsxCellVacancyAddress, value: XlsxCellValue) -> Self;
}

#[derive(Clone,Copy)]
struct Binding { mutation: (u64,usize,usize,usize), snapshot: (u64,usize,usize,usize), issuer: OriginalSourceTurnIssuerIdentity }

/// 🧽 Owns the exact removal decision, inverse and paid scratch until Store takes or retires them.
pub struct RetainedNumericRemove<M: NumericRemovalMutation> {
    preparation: Option<StoreNumericRemovalPreparation<M>>,
    binding: Option<Binding>,
    diff: ManuallyDrop<Option<XlsxDiff>>,
    rows: ManuallyDrop<Option<Vec<M>>>,
    diff_close: RetainedCloneClose,
    rows_close: Option<FactoryVectorRetirement<M>>,
    frames: Frames,
    flight: Flight,
    refused: bool,
    minimum: usize,
    closing: bool,
    preparation_closing: bool,
}

impl<M: NumericRemovalMutation> RetainedNumericRemove<M> {
    fn quote_leaf() -> Result<(RetirementDemand,u64),ValueError> {
        Ok((RetainedCloneRef::<M>::projection_demand::<M::Remove>(), RetainedCloneRef::<M>::projection_work_demand(2)?))
    }
    fn leaf<'a>(draft: Draft<'a,M>, effect: &mut RetainedAllocationEffect<'_>) -> Result<(RetainedCloneRef<'a,M::Remove>,RetainedCloneProgress),ValueError> {
        let (_, work)=Self::quote_leaf()?; if !effect.performed(work)? { return Err(fault()); }
        let turn=draft.project_paid(0,2,work,effect.grant(),|source|RetainedWorkOutcome{result:source.numeric_removal().ok_or_else(fault),work:2});
        if turn.work!=u128::from(work) { return Err(turn.result.err().unwrap_or_else(fault)); } turn.result?.ok_or_else(fault)
    }
    fn decision_quote(&self,draft:Draft<'_,M>,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        if self.closing || self.refused {return Err(fault());}
        let leaf=draft.get().numeric_removal().ok_or_else(fault)?;
        let child=match self.preparation.as_ref(){
            None=>(StoreNumericRemovalPreparation::<M>::receive_demand(),1),
            Some(p) if p.selecting()=>p.selection_demand::<M::Remove>(quantum(maximum).max(self.minimum))?,
            Some(p) if p.deciding()=>add(StoreNumericRemovalPreparation::<M>::projection_demand::<M::Remove>()?,p.decision_quote_address(leaf.remove_cell_fields().0,quantum(maximum).min(128) as u64)?)?,
            _=>return Err(fault()),
        };
        add(Self::quote_leaf()?,add(child,(fixed(size_of::<bool>()+size_of::<usize>()+size_of::<Option<Binding>>()),1))?)
    }
    fn inverse_quote(&self,draft:Draft<'_,M>,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        if self.closing || self.diff.is_some(){return Err(fault());}
        if self.frames.pending(){return add(Self::quote_leaf()?,add(self.frames.quote()?,(fixed(size_of::<bool>()),1))?);}
        let p=self.preparation.as_ref().ok_or_else(fault)?;
        let leaf=draft.get().numeric_removal().ok_or_else(fault)?;
        let child=if p.diff_ready(){(fixed(size_of::<usize>()),1)}else if p.inverting(){add(StoreNumericRemovalPreparation::<M>::projection_demand::<M::Remove>()?,p.inverse_quote_address(leaf.remove_cell_fields().0,quantum(maximum).max(self.minimum))?)?}else{return Err(fault());};
        add(Self::quote_leaf()?,add(child,(fixed(size_of::<Option<usize>>()+size_of::<usize>()+size_of::<Option<OriginalSourceTurnIssuerIdentity>>()),1))?)
    }
    fn close_quote(&self,context:Close<'_,M>,body:usize)->Result<(RetirementDemand,u64),ValueError>{
        if !self.closing{return Err(fault());}
        if !self.diff_close.is_empty() || self.diff.is_some(){return Ok((self.diff_close.next_owner_demands::<XlsxDiff>(self.diff.is_some(),&None,body)?,self.diff_close.next_owner_work::<XlsxDiff>(self.diff.is_some(),&None,body)?));}
        if let Some(close)=self.rows_close.as_ref(){return if close.terminal_is_empty(){Ok((fixed(size_of::<Option<FactoryVectorRetirement<M>>>()),1))}else{Ok((close.demands(context.mutations,body)?,close.close_work_demand(context.mutations,body)?))};}
        if self.rows.is_some(){return Ok((FactoryVectorRetirement::<M>::constructor_demand(),1));}
        if !self.frames.empty(){return self.frames.close_quote();}
        if let Some(p)=self.preparation.as_ref(){return if !self.preparation_closing{Ok((fixed(size_of::<bool>()*2),1))}else if p.terminal_is_empty(){Ok((StoreNumericRemovalPreparation::<M>::receive_demand(),1))}else{Ok((p.close_demand()?,1))};}
        if self.binding.is_some(){return Ok((fixed(size_of::<Option<Binding>>()),1));}
        Ok((RetirementDemand::default(),0))
    }
    fn bind(&mut self,draft:Draft<'_,M>,source:Source<'_>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{
        let issuer=effect.work_source_turn().map(|turn|turn.issuer()).ok_or_else(fault)?;
        if let Some(binding)=self.binding { if binding.mutation!=draft.reference_identity()||binding.snapshot!=source.reference_identity()||binding.issuer!=issuer{return Err(fault());} }
        else{self.binding=Some(Binding{mutation:draft.reference_identity(),snapshot:source.reference_identity(),issuer});} Ok(())
    }
    fn check_binding(&self,draft:Draft<'_,M>,source:Source<'_>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{
        let binding=self.binding.ok_or_else(fault)?;
        if binding.mutation!=draft.reference_identity()||binding.snapshot!=source.reference_identity()||effect.work_source_turn().map(|turn|turn.issuer())!=Some(binding.issuer){return Err(fault());} Ok(())
    }
}

impl<M: NumericRemovalMutation> RetainedMutationPreparation<XlsxSnapshot,M> for RetainedNumericRemove<M>{
    fn new()->Self{Self{preparation:None,binding:None,diff:ManuallyDrop::new(None),rows:ManuallyDrop::new(None),diff_close:Default::default(),rows_close:None,frames:Default::default(),flight:Default::default(),refused:false,minimum:1,closing:false,preparation_closing:false}}
    fn birth_work()->Result<u64,ValueError>{Ok(1)}
    fn decision_demand(&self,draft:Draft<'_,M>,_:Source<'_>,_:usize,maximum:u64)->Result<RetirementDemand,ValueError>{Ok(self.decision_quote(draft,maximum)?.0)}
    fn decision_work_demand(&self,draft:Draft<'_,M>,_:Source<'_>,_:usize,maximum:u64)->Result<u64,ValueError>{let work=self.decision_quote(draft,maximum)?.1;Ok(if work<=maximum{work}else{0})}
    fn decide_reply<'r>(&mut self,draft:Draft<'_,M>,source:Source<'_>,_:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
        if recover{return Err(fault());}let(q,w)=self.decision_quote(draft,maximum)?;if w>maximum||!funded(effect,q,w)?{return Ok(reply.complete(Ok(pending())));}
        let result=(||{if !effect.performed(1)?{return Err(fault());}let base=progress(fixed(size_of::<bool>()+size_of::<usize>()+size_of::<Option<Binding>>()));self.bind(draft,source,effect).map_err(|e|combine(e,base))?;let(leaf,issued)=Self::leaf(draft,effect).map_err(|e|combine(e,base))?;let mut mark=base.checked_add(issued)?;
            let step=match self.preparation.as_mut(){
                None=>StoreNumericRemovalPreparation::receive(leaf,source,&mut self.preparation,effect).map(|s|StoreNumericRemovalPreparationStep::Progress(s.progress())),
                Some(p) if p.selecting()=>p.select(leaf,source,quantum(maximum).max(self.minimum),effect).result,
                Some(p) if p.deciding()=>{let(ds,projected)=p.project(leaf,source,effect).result.map_err(|e|combine(e,mark))?.ok_or_else(||fault().with_retained_progress(mark))?;mark=mark.checked_add(projected)?;p.decide(ds,&mut self.diff,quantum(maximum).min(128) as u64,effect).result},
                _=>Err(fault()),
            }.map_err(|e|combine(e,mark))?;
            let(receipt,complete)=match step{StoreNumericRemovalPreparationStep::Progress(p)=>(p,false),StoreNumericRemovalPreparationStep::NeedWork(p,n)=>{self.minimum=self.minimum.max(n);(p,false)},StoreNumericRemovalPreparationStep::DiffReady(p)=>(p,true),StoreNumericRemovalPreparationStep::Refused(p)=>{self.refused=true;(p,true)},_=>return Err(fault().with_retained_progress(mark))};
            let receipt=mark.checked_add(receipt)?;Ok(if complete{RetainedCloneStep::Complete(receipt)}else{RetainedCloneStep::Progress(receipt)})})();Ok(reply.complete(result.map_err(Into::into)))
    }
    fn take_decision(&mut self)->RetainedMutationDecision<XlsxDiff>{assert!(!self.closing);if self.refused{RetainedMutationDecision::Refused(Vec::new())}else{assert!(self.preparation.as_ref().is_some_and(|p|p.diff_ready()));RetainedMutationDecision::Admitted(self.diff.take().expect("published numeric removal"),Vec::new())}}
    fn inverse_demand(&self,draft:Draft<'_,M>,_:Source<'_>,_:Patch<'_>,_:usize,maximum:u64)->Result<RetirementDemand,ValueError>{Ok(self.inverse_quote(draft,maximum)?.0)}
    fn inverse_work_demand(&self,draft:Draft<'_,M>,_:Source<'_>,_:Patch<'_>,_:usize,maximum:u64)->Result<u64,ValueError>{let w=self.inverse_quote(draft,maximum)?.1;Ok(if w<=maximum{w}else{0})}
    fn inverse_reply<'r>(&mut self,draft:Draft<'_,M>,source:Source<'_>,diff:Patch<'_>,_:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
        if recover{return Err(fault());}let(q,w)=self.inverse_quote(draft,maximum)?;if w>maximum||!funded(effect,q,w)?{return Ok(reply.complete(Ok(pending())));}
        let result=(||{if self.frames.pending(){if !effect.performed(1)?{return Err(fault());}let base=progress(fixed(size_of::<bool>()));self.check_binding(draft,source,effect).map_err(|e|combine(e,base))?;let(_,issued)=Self::leaf(draft,effect).map_err(|e|combine(e,base))?;let mark=base.checked_add(issued)?;let step=self.frames.advance(effect).result.map_err(|e|combine(e,mark))?;return Ok(RetainedCloneStep::Progress(mark.checked_add(step.progress())?));}if !effect.performed(1)?{return Err(fault());}let base=progress(fixed(size_of::<Option<usize>>()+size_of::<usize>()+size_of::<Option<OriginalSourceTurnIssuerIdentity>>()));self.check_binding(draft,source,effect).map_err(|e|combine(e,base))?;let(leaf,issued)=Self::leaf(draft,effect).map_err(|e|combine(e,base))?;let mut mark=base.checked_add(issued)?;
            let p=self.preparation.as_mut().ok_or_else(fault)?;if p.diff_ready(){let step=p.admit_diff(effect).map_err(|e|combine(e,mark))?;return Ok(RetainedCloneStep::Progress(mark.checked_add(step.progress())?));}
            let(ds,projected)=p.project(leaf,source,effect).result.map_err(|e|combine(e,mark))?.ok_or_else(||fault().with_retained_progress(mark))?;mark=mark.checked_add(projected)?;
            let sources=NumericRemovalSources{mutation:ds.mutation,address:ds.address,root:ds.root,node:ds.node,diff};
            let turn=p.invert(sources,self.frames.slice()?,quantum(maximum).max(self.minimum),&mut self.rows,effect,M::numeric_removal_inverse).result.map_err(|e|combine(e,mark))?;
            let(receipt,complete)=match turn{StoreNumericRemovalPreparationStep::Progress(p)=>(p,false),StoreNumericRemovalPreparationStep::NeedWork(p,n)=>{self.minimum=self.minimum.max(n);(p,false)},StoreNumericRemovalPreparationStep::NeedFrames(p,n)=>{self.frames.request(n,effect).map_err(|e|combine(e,mark))?;(p,false)},StoreNumericRemovalPreparationStep::Ready(p)=>(p,true),_=>return Err(fault().with_retained_progress(mark))};
            let receipt=mark.checked_add(receipt)?;Ok(if complete{RetainedCloneStep::Complete(receipt)}else{RetainedCloneStep::Progress(receipt)})})();Ok(reply.complete(result.map_err(Into::into)))
    }
    fn take_inverse(&mut self)->Vec<M>{assert!(!self.closing&&self.preparation.as_ref().is_some_and(|p|p.inverse_ready()));self.rows.take().expect("published removal inverse")}
    fn begin_close(&mut self){self.closing=true;}
    fn close_started(&self)->bool{self.closing}
    fn begin_close_demand(&self)->RetirementDemand{if self.closing{RetirementDemand::default()}else{fixed(size_of::<bool>())}}
    fn begin_close_work_demand(&self)->u64{u64::from(!self.closing)}
    fn begin_close_paid(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{let before=effect.performed_work();let result=(||{let d=self.begin_close_demand();if self.closing||!funded(effect,d,1)?||!effect.performed(1)?{return Ok(Default::default());}let mark=progress(d);if self.binding.is_some_and(|binding|effect.work_source_turn().map(|turn|turn.issuer())!=Some(binding.issuer)){return Err(fault().with_retained_progress(mark));}self.begin_close();Ok(mark)})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
    fn close_demand(&self,context:Close<'_,M>,body:usize)->Result<RetirementDemand,ValueError>{Ok(self.close_quote(context,body)?.0)}
    fn close_work_demand(&self,context:Close<'_,M>,body:usize)->Result<u64,ValueError>{Ok(self.close_quote(context,body)?.1)}
    fn requires_original_birth(&self)->bool{self.diff_close.requires_original_birth()||self.rows_close.as_ref().is_some_and(FactoryVectorRetirement::requires_original_birth)}
    fn requires_original_control(&self)->bool{self.diff_close.requires_original_control()||self.rows_close.as_ref().is_some_and(FactoryVectorRetirement::requires_original_control)}
    fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        if self.diff_close.requires_original_birth(){self.diff_close.step_original_birth(original,grant)}else if let Some(owner)=self.rows_close.as_mut().filter(|o|o.requires_original_birth()){owner.close_original_birth_step(original,grant)}else{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(fault().into()),work:0})}
    }
    fn close_reply<'r>(&mut self,context:Close<'_,M>,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
        if !self.closing{return Err(fault());}
        if let Some(binding)=self.binding { if effect.work_source_turn().map(|turn|turn.issuer())!=Some(binding.issuer){return Err(fault());} }
        if !self.diff_close.is_empty(){if !recover && original.is_some()!=self.diff_close.requires_original_control(){return Err(fault());}return match(original,recover){(Some(loan),false)=>self.diff_close.step_original_into(loan,body,effect,reply.progress()),(Some(loan),true)=>self.diff_close.recover_step_original_into(loan,body,effect,reply.progress()),(None,false)=>self.diff_close.step_into(body,effect,reply.progress()),(None,true)=>self.diff_close.recover_step_into(body,effect,reply.progress())};}
        let before=effect.performed_work();let mut work=0;
        let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
            if let Some(owner)=self.rows_close.as_mut().filter(|o|!o.terminal_is_empty()){
                if !recover && original.is_some()!=owner.requires_original_control(){return Err(fault().into());}
                let progress=polled(&mut self.flight,effect,recover,1,body,&mut work,|effect|match original{Some(loan)=>owner.close_original_step(loan,body,effect),None=>owner.close_step(context.mutations,body,effect)})??.progress();return Ok(RetainedCloneStep::Progress(progress));
            }
            if recover||original.is_some(){return Err(fault().into());}let(demand,needed)=self.close_quote(context,body)?;if !funded(effect,demand,needed)?{return Ok(pending());}
            let step=if self.diff.is_some(){self.diff_close.begin_granted(&mut self.diff,effect).result?.unwrap_or_else(pending)}
            else if self.rows_close.is_some(){if !effect.performed(1)?{return Err(fault().into());}self.rows_close=None;RetainedCloneStep::Progress(progress(demand))}
            else if self.rows.is_some(){match FactoryVectorRetirement::admit(&mut self.rows,&mut self.rows_close,effect){RetainedWorkPoll::Complete(turn)=>turn.result?,RetainedWorkPoll::Pending{..}=>return Err(fault().into())}}
            else if !self.frames.empty(){self.frames.close(effect).result?}
            else if let Some(p)=self.preparation.as_mut(){if !self.preparation_closing{let step=p.begin_close(effect)?;let mut mark=step.progress();if matches!(step,RetainedCloneStep::Complete(_)){self.preparation_closing=true;mark.copied_bytes+=size_of::<bool>();}RetainedCloneStep::Progress(mark)}else if !p.terminal_is_empty(){RetainedCloneStep::Progress(p.close(effect).result?.progress())}else{RetainedCloneStep::Progress(StoreNumericRemovalPreparation::retire(&mut self.preparation,effect)?.progress())}}
            else if self.binding.is_some(){if !effect.performed(1)?{return Err(fault().into());}self.binding=None;RetainedCloneStep::Progress(progress(demand))}
            else{return Ok(RetainedCloneStep::Complete(Default::default()));};work=effect.performed_work()-before;Ok(RetainedCloneStep::Progress(step.progress()))
        })();conclude(effect,before,result,work,|s|s.progress(),reply)
    }
    fn terminal_is_empty(&self)->bool{self.closing&&self.diff.is_none()&&self.diff_close.is_empty()&&self.rows.is_none()&&self.rows_close.is_none()&&self.frames.empty()&&self.preparation.is_none()&&self.binding.is_none()&&self.flight.idle()}
}
impl<M:NumericRemovalMutation> Drop for RetainedNumericRemove<M>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"numeric removal Store owner requires paid retirement");}}

fn quantum(maximum:u64)->usize{usize::try_from(maximum.saturating_sub(48).min(1024)).unwrap_or(1024).max(1)}
fn add(a:(RetirementDemand,u64),b:(RetirementDemand,u64))->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand{copy_bytes:a.0.copy_bytes.checked_add(b.0.copy_bytes).ok_or_else(fault)?,capacity_bytes:a.0.capacity_bytes.checked_add(b.0.capacity_bytes).ok_or_else(fault)?,release_bytes:a.0.release_bytes.checked_add(b.0.release_bytes).ok_or_else(fault)?,depth:a.0.depth.max(b.0.depth),..Default::default()},a.1.checked_add(b.1).ok_or_else(fault)?))}
fn funded(effect:&RetainedAllocationEffect<'_>,d:RetirementDemand,w:u64)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(effect.grant(),d)&&effect.remaining_work_units()?>=w)}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()}}
fn combine(e:ValueError,p:RetainedCloneProgress)->ValueError{let total=p.saturating_add(e.retained_progress());e.with_retained_progress(total)}
fn pending()->RetainedCloneStep{RetainedCloneStep::Progress(Default::default())}
fn fault()->ValueError{ValueError::invariant("numeric removal Store preparation, original loan or output changed")}
