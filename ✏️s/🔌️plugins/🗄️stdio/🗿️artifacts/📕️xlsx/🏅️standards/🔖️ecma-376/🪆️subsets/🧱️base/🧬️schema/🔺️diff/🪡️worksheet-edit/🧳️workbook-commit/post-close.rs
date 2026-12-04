//! ♻ Source-free Post gate cancellation and exact native equality close.
use super::*;
use semio_framework_value::RetainedWorkPoll;
use super::post_gate::WorkbookPostGateStage;

/// 📏 One Post-close quote and its exact original-controller requirements.
pub struct WorkbookPostCloseQuote { pub demand:RetirementDemand,pub work:u64,pub original_birth:bool,pub original_control:bool }

impl WorkbookPhysicalCommit {
    /// 📏 Quotes the next Post gate cancellation turn without reading original sources.
    pub fn post_close_quote(&self,body:usize)->Result<WorkbookPostCloseQuote,ValueError>{
        if self.close_stage()!=Some(WorkbookCloseStage::PostGate){return Err(changed())}
        let local=|demand,work|WorkbookPostCloseQuote{demand,work,original_birth:false,original_control:false};
        if !self.post_gate.is_closing(){return Ok(local(post_gate::WorkbookPostGate::begin_close_quote(),1))}
        Ok(match self.post_gate.stage(){
            WorkbookPostGateStage::Pending=>return Err(changed()),
            WorkbookPostGateStage::ProjectionClose=>{let(demand,work)=self.post_gate.projection_close_quote().ok_or_else(changed)?;local(demand,work)},
            WorkbookPostGateStage::Seal|WorkbookPostGateStage::Close=>{
                let(demand,work)=self.post_gate.equality_close_quote(body)?;let(original_birth,original_control)=self.post_gate.equality_close_control();
                WorkbookPostCloseQuote{demand,work,original_birth,original_control}
            },
            WorkbookPostGateStage::Finish=>local(post_gate::WorkbookPostGate::finish_equality_quote(),1),
            WorkbookPostGateStage::PathClose=>local(post_gate::WorkbookPostGate::finish_quote(),2),
            WorkbookPostGateStage::Closed=>local(Default::default(),0),
            _=>return Err(changed()),
        })
    }

    /// 👶 Advances the exact native equality retirement birth.
    pub fn post_close_birth(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        self.post_gate.equality_close_birth(original,grant).unwrap_or_else(||RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(changed().into()),work:0}))
    }

    /// ♻ Closes or recovers one selected Post child, retaining outer ownership.
    pub fn post_close_into<'r>(&mut self,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r,RetainedCloneStep>,recover:bool)->Result<Done<'r,RetainedCloneStep>,ValueError>{
        if self.close_stage()!=Some(WorkbookCloseStage::PostGate){return Err(changed())}
        if !recover {
            let quote=self.post_close_quote(body)?;
            if quote.original_birth||quote.original_control&&original.is_none(){return Err(changed())}
            if quote.work>maximum||effect.remaining_work_units()?<quote.work||!retained_clone_grant_admits(effect.grant(),quote.demand){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
        }
        if self.post_gate.is_closing()&&matches!(self.post_gate.stage(),WorkbookPostGateStage::Seal|WorkbookPostGateStage::Close){
            return self.post_gate.equality_close_into(original,body,effect,reply.progress(),recover)
        }
        if recover{return Err(changed())}
        let turn=if !self.post_gate.is_closing(){self.post_gate.begin_close(effect)}else{match self.post_gate.stage(){
            WorkbookPostGateStage::ProjectionClose=>self.post_gate.close_projection(effect),
            WorkbookPostGateStage::Finish=>self.post_gate.finish_equality(effect),
            WorkbookPostGateStage::PathClose=>self.post_gate.finish(effect),
            _=>return Err(changed()),
        }};
        Ok(reply.complete(turn.result.map(|progress|RetainedCloneStep::Progress(progress.unwrap_or_default())).map_err(Into::into)))
    }
}
