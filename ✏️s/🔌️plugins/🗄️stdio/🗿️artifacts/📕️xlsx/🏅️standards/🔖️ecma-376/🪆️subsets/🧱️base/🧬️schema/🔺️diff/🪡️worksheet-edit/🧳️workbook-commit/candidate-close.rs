//! ♻ Ordered native retirement of workbook physical candidates and aliases.
use super::*;
use semio_framework_value::{RetainedWorkPoll,retained_clone::RetainedOwnedProjectionAdmission};

/// 📏 One source-free close quote and its native original-controller requirements.
pub struct WorkbookNativeCloseQuote {
    pub demand:RetirementDemand,
    pub work:u64,
    pub original_birth:bool,
    pub original_control:bool,
}
impl WorkbookNativeCloseQuote {
    fn local(demand:RetirementDemand,work:u64)->Self { Self{demand,work,original_birth:false,original_control:false} }
    fn alias<T:Sync>(alias:&RetainedOwnedProjectionAdmission<T>,body:usize)->Result<Self,ValueError>{
        Ok(Self{demand:alias.close_demand(body)?,work:alias.close_work_demand(body)?,original_birth:alias.requires_original_birth(),original_control:alias.requires_original_control()})
    }
}

fn close_alias<'r,T:Sync>(alias:&mut RetainedOwnedProjectionAdmission<T>,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r,RetainedCloneStep>,recover:bool)->Result<Done<'r,RetainedCloneStep>,ValueError>{
    match (alias.requires_original_control(),original,recover){
        (true,Some(original),false)=>alias.close_original_into(original,body,effect,reply.progress()),
        (true,Some(original),true)=>alias.recover_close_original_into(original,body,effect,reply.progress()),
        (true,None,_)=>Err(changed()),
        (false,_,false)=>alias.close_into(body,effect,reply.progress()),
        (false,_,true)=>alias.recover_close_into(body,effect,reply.progress()),
    }
}


use super::candidate_preflight::{WorkbookCandidateDrive,WorkbookCandidateView};
impl WorkbookCandidateView<'_> {
    /// 🚦 Orders shared metadata before candidate and original aliases.
    pub fn close_selected(&self)->Option<WorkbookCloseStage>{
        if !self.owner.closing{return None}
        if self.capture_rejection_selected()||!self.owner.source.flight.idle(){return Some(WorkbookCloseStage::Pending)}
        if self.metadata.failure_transfer_quote().ok().flatten().is_some(){return Some(WorkbookCloseStage::MetadataFailure)}
        if !self.metadata.terminal_is_empty(){return Some(WorkbookCloseStage::Metadata)}
        self.owner.close_stage()
    }
pub fn close_native_quote(&self,body:usize)->Result<WorkbookNativeCloseQuote,ValueError>{
        use WorkbookCloseStage::*;
        match self.close_selected().ok_or_else(changed)? {
            MetadataFailure=>{let(demand,work)=self.metadata.failure_transfer_quote()?.ok_or_else(changed)?;Ok(WorkbookNativeCloseQuote::local(demand,work))},
            Metadata=>{let(demand,work)=self.metadata.cancel_unstarted_quote()?;Ok(WorkbookNativeCloseQuote::local(demand,work))},
            Candidate=>{let(demand,work)=self.owner.candidate.candidate_close_quote(body)?;let(original_birth,original_control)=self.owner.candidate.candidate_close_control()?;Ok(WorkbookNativeCloseQuote{demand,work,original_birth,original_control})},
            PostGate=>{let quote=self.owner.post_close_quote(body)?;Ok(WorkbookNativeCloseQuote{demand:quote.demand,work:quote.work,original_birth:quote.original_birth,original_control:quote.original_control})},
            SourcesRetirement=>WorkbookNativeCloseQuote::alias(self.owner.sources.as_ref().and_then(WorksheetCommitSources::retirement_alias).ok_or_else(changed)?,body),
            Document=>WorkbookNativeCloseQuote::alias(&self.owner.source.document,body),
            Complete=>Ok(WorkbookNativeCloseQuote::local(Default::default(),0)),
            Pending=>Err(changed()),
            _=>{let(demand,work)=self.owner.close_quote()?;Ok(WorkbookNativeCloseQuote::local(demand,work))},
        }
    }
}

impl WorkbookCandidateDrive<'_> {
pub fn close_native_birth(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        match self.view().close_selected(){
            Some(WorkbookCloseStage::Candidate)=>return self.owner.candidate.close_candidate_birth(original,grant),
            Some(WorkbookCloseStage::PostGate)=>return self.owner.post_close_birth(original,grant),
            Some(WorkbookCloseStage::SourcesRetirement)=>{
                if let Some(poll)=self.owner.sources.as_mut().and_then(|owner|owner.retirement_birth(original,grant)){return poll}
            },
            Some(WorkbookCloseStage::Document) if self.owner.source.document.requires_original_birth()=>return self.owner.source.document.close_original_birth_step(original,grant),
            _=>{},
        }
        RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(changed().into()),work:0})
    }

pub fn close_native_into<'r>(&mut self,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r,RetainedCloneStep>,recover:bool)->Result<Done<'r,RetainedCloneStep>,ValueError>{
        let stage=self.view().close_selected().ok_or_else(changed)?;
        if stage==WorkbookCloseStage::Complete&&!recover{return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}
        if let Some(witness)=self.owner.source.witness.as_ref(){if !witness.matches_issuer(effect)?{return Err(changed())}}
        if !recover {
            let quote=self.view().close_native_quote(body)?;
            if quote.original_birth{return Err(changed())}
            if (!matches!(stage,WorkbookCloseStage::Candidate|WorkbookCloseStage::MetadataFailure)&&body<quote.demand.copy_bytes)||maximum<quote.work||!retained_clone_grant_admits(effect.grant(),quote.demand){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
        }
        match stage {
            WorkbookCloseStage::PostGate=>self.owner.post_close_into(original,body,maximum,effect,reply.progress(),recover),
            WorkbookCloseStage::Candidate=>{
                let sources=self.owner.sources.as_ref().ok_or_else(changed)?;
                self.owner.candidate.close_candidate_into(sources,original,body,maximum,effect,reply.progress(),recover)
            },
            WorkbookCloseStage::SourcesRetirement=>{
                let alias=self.owner.sources.as_mut().ok_or_else(changed)?.retirement(effect)?.ok_or_else(changed)?;
                close_alias(alias,original,body,effect,reply,recover)
            },
            WorkbookCloseStage::Document=>close_alias(&mut self.owner.source.document,original,body,effect,reply,recover),
            _ if recover=>Err(changed()),
            WorkbookCloseStage::MetadataFailure=>{
                let turn=self.transfer_capture_metadata_failure(effect);
                Ok(reply.complete(turn.result.map(|progress|RetainedCloneStep::Progress(progress.unwrap_or_default())).map_err(Into::into)))
            },
            WorkbookCloseStage::Metadata=>{
                let turn=self.metadata.cancel_unstarted(self.owner.candidate.capture_receiver_mut(),effect);
                Ok(reply.complete(turn.result.map(|progress|RetainedCloneStep::Progress(progress.unwrap_or_default())).map_err(Into::into)))
            },
            WorkbookCloseStage::Pending|WorkbookCloseStage::Complete=>Err(changed()),
            _=>{
                let turn=self.owner.close_local(effect);
                Ok(reply.complete(turn.result.map(|progress|if self.owner.terminal_is_empty(){RetainedCloneStep::Complete(progress.unwrap_or_default())}else{RetainedCloneStep::Progress(progress.unwrap_or_default())}).map_err(Into::into)))
            },
        }
    }
}
