//! 🧷 Drives the indexed worksheet commit through private swap staging and its original Post.
use super::*;
use semio_framework_value::RetainedWorkPoll;

#[derive(Clone,Copy)]
enum PhysicalCommit { Indexed, SealIndexed, RetireIndexed, StageSwap, ApplySwap, PostIssued }

impl WorksheetCandidateFrontier {
    fn physical_commit(&self)->Result<PhysicalCommit,ValueError>{
        use PhysicalCommit::*;
        if let Some(swap)=self.swap.as_ref(){
            return Ok(if swap.post_is_unissued(){ApplySwap}else{PostIssued});
        }
        let insertion=self.insertion.as_ref().ok_or_else(fault)?;
        Ok(if insertion.commit_pending()||!insertion.commit_complete(){Indexed}
        else if !insertion.retirement_started(){SealIndexed}
        else if !insertion.edit_retired(){RetireIndexed}
        else{StageSwap})
    }

    /// 📏 Quotes the current indexed, retirement, or physical swap action.
    pub fn physical_commit_quote(&self,sources:&WorksheetCommitSources,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        use PhysicalCommit::*;
        match self.physical_commit()?{
            Indexed=>Ok((self.commit_demand(sources,body,maximum)?,self.commit_work(sources,body,maximum)?)),
            SealIndexed=>Ok((Self::insertion_begin_close_demand(),2)),
            RetireIndexed=>self.insertion_retirement_demands(body)?.ok_or_else(fault),
            StageSwap=>Ok((Self::swap_birth_demand(),Self::swap_birth_work())),
            ApplySwap=>self.swap_application_demand(true),
            PostIssued=>Err(fault()),
        }
    }

    /// 📬 Quotes the separate acknowledgement before the physical swap is invoked.
    pub fn commit_post_demand(&self)->Option<(RetirementDemand,u64)>{
        matches!(self.physical_commit(),Ok(PhysicalCommit::ApplySwap)).then(||(WorksheetSwapTransaction::settle_demand(),2))
    }

    /// 🪪 Reports original birth and loan requirements of the selected native child.
    pub fn physical_commit_control(&self)->Result<(bool,bool),ValueError>{
        match self.physical_commit()?{
            PhysicalCommit::Indexed=>Ok((self.commit_requires_original_birth(),self.commit_requires_original_control())),
            PhysicalCommit::RetireIndexed=>self.insertion.as_ref().ok_or_else(fault)?.retirement_control(),
            _=>Ok((false,false)),
        }
    }

    /// 👶 Advances original controller birth while the selected indexed owner is still resident.
    pub fn physical_commit_original_birth(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        match self.physical_commit(){
            Ok(PhysicalCommit::Indexed) if self.commit_requires_original_birth()=>return self.commit_original_birth_step(original,grant),
            Ok(PhysicalCommit::RetireIndexed)=>{
                if let Some(insertion)=self.insertion.as_mut(){return insertion.retirement_original_birth(original,grant);}
            }
            _=>{}
        }
        RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(fault().into()),work:0})
    }

    /// ⏭️ Advances one original commit action, leaving acknowledgement separate from the exchange.
    pub fn advance_physical_commit_into<'r,S:WorksheetChildrenStorage>(
        &mut self,sources:&WorksheetCommitSources,original:RetainedCloneRef<'_,S>,post:&mut S,
        body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool,
        close:Option<&mut OriginalRetirementCloseLoan<'_>>,
    )->Result<Done<'r>,ValueError>{
        use PhysicalCommit::*;
        let stage=self.physical_commit()?;
        if !recover{
            let (demand,work)=self.physical_commit_quote(sources,body,maximum)?;
            let (birth,control)=self.physical_commit_control()?;
            if birth||control&&close.is_none(){return Err(fault());}
            if work>maximum||effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){
                return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));
            }
        }
        match stage{
            Indexed=>return self.commit_into(sources,body,maximum,effect,reply.progress(),recover,close),
            RetireIndexed=>return self.insertion_retirement(sources,effect)?.ok_or_else(fault)?
                .close_into(body,effect,reply.progress(),recover,close),
            _ if recover=>return Err(fault()),
            _=>{}
        }
        let turn=match stage{
            SealIndexed=>self.insertion_begin_close(sources,effect),
            StageSwap=>self.stage_swap(sources,original,post,effect),
            ApplySwap=>self.set_swap_applied(sources,true,original,post,effect),
            Indexed|RetireIndexed|PostIssued=>return Err(fault()),
        };
        let result=turn.result.and_then(|progress|match progress{
            Some(progress) if matches!(stage,ApplySwap)=>{
                if !self.commit_post_pending(){return Err(fault().with_retained_progress(progress));}
                Ok(RetainedCloneStep::Complete(progress))
            }
            progress=>Ok(RetainedCloneStep::Progress(progress.unwrap_or_default())),
        });
        Ok(reply.complete(result.map_err(Into::into)))
    }
}
