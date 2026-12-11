//! 📐 Stages an authenticated worksheet clone into its original indexed edit plan.
use super::*;

#[derive(Clone,Copy)]
enum IndexedPreparation { Slot, Insertion, Plan, Ready }

impl WorksheetCandidateFrontier {
    fn indexed_preparation(&self)->Result<IndexedPreparation,ValueError>{
        if !self.capture_accepted||!self.receiver.terminal_is_empty()||self.capture.is_none(){
            return Err(fault());
        }
        Ok(if let Some(owner)=self.insertion.as_ref(){
            if owner.preparation_is_ready(){IndexedPreparation::Ready}else{IndexedPreparation::Plan}
        }else if self.allocation.is_some(){IndexedPreparation::Insertion}
        else{IndexedPreparation::Slot})
    }

    /// ✅ Reports that the authenticated clone has a complete native indexed plan.
    pub fn indexed_preparation_ready(&self)->bool{
        matches!(self.indexed_preparation(),Ok(IndexedPreparation::Ready))
    }

    /// 📏 Quotes only the next authenticated candidate slot, insertion, or plan action.
    pub fn indexed_preparation_quote(&self)->Result<(RetirementDemand,u64),ValueError>{
        Ok(match self.indexed_preparation()?{
            IndexedPreparation::Slot=>(self.candidate_demand(),self.candidate_work()),
            IndexedPreparation::Insertion=>(Self::insertion_birth_demand(),Self::insertion_birth_work()),
            IndexedPreparation::Plan=>(self.prepare_demand()?,self.prepare_work()?),
            IndexedPreparation::Ready=>(RetirementDemand::default(),0),
        })
    }

    /// 📦 Quotes items for the selected indexed candidate action.
    pub fn indexed_preparation_item_demand(&self)->Result<usize,ValueError>{Ok(match self.indexed_preparation()?{IndexedPreparation::Insertion=>WorksheetIndexedEdit::birth_item_demand(),IndexedPreparation::Ready=>0,_=>1})}

    /// ⏭️ Drives one funded immutable preflight action against the resident source aliases.
    pub fn prepare_indexed_candidate(&mut self,sources:&WorksheetCommitSources,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
        let before=effect.performed_work();
        let result=(||{
            let phase=self.indexed_preparation()?;
            if matches!(phase,IndexedPreparation::Ready){
                sources.borrow(effect)?;
                return Ok(RetainedCloneStep::Complete(Default::default()));
            }
            let (demand,work)=self.indexed_preparation_quote()?;
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let progress=match phase{
                IndexedPreparation::Slot=>self.advance_candidate(sources,effect).result?.progress(),
                IndexedPreparation::Insertion=>self.begin_insertion(sources,effect).result?.unwrap_or_default(),
                IndexedPreparation::Plan=>match self.prepare_insertion(sources,effect).result?{
                    IndexedEditStep::Progress(progress)=>progress,
                    IndexedEditStep::Admitted(progress) if self.indexed_preparation_ready()=>return Ok(RetainedCloneStep::Complete(progress)),
                    IndexedEditStep::Admitted(progress)|IndexedEditStep::Refused(_,progress)=>return Err(fault().with_retained_progress(progress)),
                }
                IndexedPreparation::Ready=>return Err(fault()),
            };
            Ok(RetainedCloneStep::Progress(progress))
        })();
        RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
