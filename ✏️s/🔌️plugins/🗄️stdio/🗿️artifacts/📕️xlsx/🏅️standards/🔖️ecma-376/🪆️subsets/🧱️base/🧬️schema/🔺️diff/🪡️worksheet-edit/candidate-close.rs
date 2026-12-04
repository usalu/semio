//! ♻️ Returns private worksheet candidates through their exact original retirement owners.
use super::*;
use super::super::capture_receiver::WorksheetCaptureCloseStage;
use semio_framework_value::{OriginalRetirementFailure,RetainedWorkPoll,native_decoding::NativeReceivingEffectOutcome};
use semio_s_artifact_stdio_xml::schema::diff::retained_children_clone::RetainedXmlChildrenClose;

#[derive(Clone,Copy)]
enum CandidateClose {
    Swap, Held, Returned, Retirement, SealInsertion, RetireInsertion, ReturnIndexed, ReleaseInsertion,
    CaptureFailure, Receiver, CaptureBegin, CaptureCursor, CaptureAlias, CaptureOutput, CaptureOwner,
    ReturnAllocation, Slot, CloseAlias, ReleaseAlias, Acceptance, Source, Complete,
}

impl WorksheetCandidateFrontier {
    fn candidate_close(&self)->Result<CandidateClose,ValueError>{
        self.selected_candidate_close(false)
    }

    fn selected_candidate_close(&self,capture_drain:bool)->Result<CandidateClose,ValueError>{
        use CandidateClose::*;
        if let Some(route)=self.capture_flight.route(){
            if !capture_drain{return Err(fault());}
            return match route{
                DRAIN_BEGIN=>Ok(CaptureBegin),
                DRAIN_CURSOR=>Ok(CaptureCursor),
                DRAIN_ALIAS=>Ok(CaptureAlias),
                _=>Err(fault()),
            };
        }
        if capture_drain&&!self.capture_drain_selected()?{return Err(fault());}
        Ok(match self.close_stage(){
            WorksheetCandidateCloseStage::Swap if self.commit_post_pending()=>return Err(fault()),
            WorksheetCandidateCloseStage::Swap=>Swap,
            WorksheetCandidateCloseStage::Held=>Held,
            WorksheetCandidateCloseStage::Returned=>Returned,
            WorksheetCandidateCloseStage::Retirement=>Retirement,
            WorksheetCandidateCloseStage::Insertion=>{
                let owner=self.insertion.as_ref().ok_or_else(fault)?;
                if owner.terminal_is_empty(){ReleaseInsertion}
                else if !owner.retirement_started(){SealInsertion}
                else if !owner.edit_retired(){RetireInsertion}
                else{ReturnIndexed}
            }
            WorksheetCandidateCloseStage::Capture=>match self.capture.as_ref().ok_or_else(fault)?.close_stage(){
                RetainedXmlChildrenClose::Begin=>CaptureBegin,
                RetainedXmlChildrenClose::Cursor=>CaptureCursor,
                RetainedXmlChildrenClose::Source=>CaptureAlias,
                RetainedXmlChildrenClose::Output=>CaptureOutput,
                RetainedXmlChildrenClose::Owner=>CaptureOwner,
            },
            WorksheetCandidateCloseStage::Allocation=>ReturnAllocation,
            WorksheetCandidateCloseStage::Slot=>Slot,
            WorksheetCandidateCloseStage::Alias=>{
                if self.alias.as_ref().ok_or_else(fault)?.terminal_is_empty(){ReleaseAlias}else{CloseAlias}
            }
            WorksheetCandidateCloseStage::Acceptance=>Acceptance,
            WorksheetCandidateCloseStage::Source=>Source,
            WorksheetCandidateCloseStage::Complete=>Complete,
            WorksheetCandidateCloseStage::Receiver=>Receiver,
            WorksheetCandidateCloseStage::CaptureFailure=>CaptureFailure,
        })
    }

    /// 🧭 Selects capture cursor and source retirement while preserving its captured output.
    pub fn capture_drain_selected(&self)->Result<bool,ValueError>{
        if self.capture_drain_pending(){return Ok(true);}
        if !self.capture_accepted||!self.receiver.terminal_is_empty()||self.insertion.is_some(){return Ok(false);}
        let capture=self.capture.as_ref().ok_or_else(fault)?;
        match capture.close_stage(){
            RetainedXmlChildrenClose::Begin|RetainedXmlChildrenClose::Cursor|RetainedXmlChildrenClose::Source=>Ok(true),
            RetainedXmlChildrenClose::Output if capture.handback_ready()=>Ok(false),
            _=>Err(fault()),
        }
    }

    pub(super) fn capture_drain_route(&self)->Result<u8,ValueError>{
        match self.selected_candidate_close(true)?{
            CandidateClose::CaptureBegin=>Ok(DRAIN_BEGIN),
            CandidateClose::CaptureCursor=>Ok(DRAIN_CURSOR),
            CandidateClose::CaptureAlias=>Ok(DRAIN_ALIAS),
            _=>Err(fault()),
        }
    }

    /// 📏 Quotes the selected capture-only retirement without consuming output.
    pub fn capture_drain_quote(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{
        self.candidate_close_quote_for(self.selected_candidate_close(true)?,body)
    }

    /// 🪪 Selects any original birth or control required by the capture retirement.
    pub fn capture_drain_control(&self)->Result<(bool,bool),ValueError>{
        let stage=self.selected_candidate_close(true)?;
        if let Some(loaned)=self.capture_flight.loaned(){return Ok((false,loaned));}
        self.candidate_close_control_for(stage)
    }

    /// 👶 Advances the selected original capture retirement birth.
    pub fn capture_drain_birth(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        if !matches!(self.capture_drain_selected(),Ok(true)){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(fault().into()),work:0});}
        self.close_candidate_birth(original,grant)
    }

    /// ⏭️ Retires or recovers one selected capture cursor or source turn.
    pub fn capture_drain_into<'r>(&mut self,sources:&WorksheetCommitSources,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
        let stage=self.selected_candidate_close(true)?;
        self.close_candidate_for(stage,sources,original,body,maximum,effect,reply,recover)
    }

    /// 📏 Quotes the selected private payload, alias, or indexed owner close.
    pub fn candidate_close_quote(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{
        self.candidate_close_quote_for(self.candidate_close()?,body)
    }

    fn candidate_close_quote_for(&self,stage:CandidateClose,body:usize)->Result<(RetirementDemand,u64),ValueError>{
        use CandidateClose::*;
        Ok(match stage{
            Swap=>(Self::swap_handback_demand(),3),
            Held=>(
                self.retirement.next_owner_demands::<Vec<XmlNode>>(true,&None,body)?,
                self.retirement.next_owner_work::<Vec<XmlNode>>(true,&None,body)?,
            ),
            Returned=>(
                self.retirement.next_owner_demands::<Box<Option<Vec<XmlNode>>>>(true,&None,body)?,
                self.retirement.next_owner_work::<Box<Option<Vec<XmlNode>>>>(true,&None,body)?,
            ),
            Retirement=>(
                self.retirement.next_owner_demands::<Vec<XmlNode>>(false,&None,body)?,
                self.retirement.next_owner_work::<Vec<XmlNode>>(false,&None,body)?,
            ),
            SealInsertion=>(Self::insertion_begin_close_demand(),2),
            RetireInsertion=>self.insertion_retirement_demands(body)?.ok_or_else(fault)?,
            ReturnIndexed=>(Self::insertion_candidate_handback_demand(),2),
            ReleaseInsertion=>(Self::insertion_release_demand(),1),
            CaptureFailure=>(
                self.retirement.next_owner_demands::<NativeReceivingEffectOutcome<ValueError>>(true,&None,body)?,
                self.retirement.next_owner_work::<NativeReceivingEffectOutcome<ValueError>>(true,&None,body)?,
            ),
            Receiver=>{let(_,demand,work)=self.receiver.close_quote()?;(demand,work)},
            CaptureBegin=>self.capture.as_ref().ok_or_else(fault)?.begin_close_demand()?,
            CaptureCursor=>{
                let capture=self.capture.as_ref().ok_or_else(fault)?;
                if capture.requires_original_control(){capture.close_original_demand(body)?}else{capture.close_demand(body)?}
            }
            CaptureAlias=>{
                let alias=self.capture.as_ref().and_then(RetainedXmlChildrenClone::source_retirement_ref).ok_or_else(fault)?;
                (alias.close_demand(body)?,alias.close_work_demand(body)?)
            }
            CaptureOutput=>(
                self.retirement.next_owner_demands::<Vec<XmlNode>>(true,&None,body)?,
                self.retirement.next_owner_work::<Vec<XmlNode>>(true,&None,body)?,
            ),
            CaptureOwner=>(RetainedXmlChildrenClone::release_demand(),1),
            ReturnAllocation=>(Self::allocation_handback_demand(),2),
            Slot=>(self.slot.close_demand(),self.slot.close_work_demand()),
            CloseAlias=>{
                let alias=self.alias.as_ref().ok_or_else(fault)?;
                (alias.close_demand(body)?,alias.close_work_demand(body)?)
            }
            ReleaseAlias=>(Self::alias_birth_demand(),1),
            Acceptance=>(Self::clear_capture_acceptance_demand(),1),
            Source=>(Self::source_demand(),2),
            Complete=>(RetirementDemand::default(),0),
        })
    }

    /// 🪪 Reports the actual selected original birth or loan requirement.
    pub fn candidate_close_control(&self)->Result<(bool,bool),ValueError>{
        self.candidate_close_control_for(self.candidate_close()?)
    }

    fn candidate_close_control_for(&self,stage:CandidateClose)->Result<(bool,bool),ValueError>{
        Ok(match stage{
            CandidateClose::Retirement=>(self.retirement.requires_original_birth(),self.retirement.requires_original_control()),
            CandidateClose::RetireInsertion=>return self.insertion.as_ref().ok_or_else(fault)?.retirement_control(),
            CandidateClose::CaptureCursor=>{
                let capture=self.capture.as_ref().ok_or_else(fault)?;
                (capture.requires_original_birth(),capture.requires_original_control())
            }
            CandidateClose::CaptureAlias=>{
                let alias=self.capture.as_ref().and_then(RetainedXmlChildrenClone::source_retirement_ref).ok_or_else(fault)?;
                (alias.requires_original_birth(),alias.requires_original_control())
            }
            CandidateClose::CloseAlias=>{
                let alias=self.alias.as_ref().ok_or_else(fault)?;
                (alias.requires_original_birth(),alias.requires_original_control())
            }
            _=>(false,false),
        })
    }

    /// 👶 Advances original birth through the same selected retained child.
    pub fn close_candidate_birth(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
        match self.candidate_close(){
            Ok(CandidateClose::Retirement) if self.retirement.requires_original_birth()=>
                return self.retirement.step_original_birth(original,grant),
            Ok(CandidateClose::RetireInsertion)=>{
                if let Some(owner)=self.insertion.as_mut(){return owner.retirement_original_birth(original,grant);}
            }
            Ok(CandidateClose::CaptureCursor)=>{
                if let Some(capture)=self.capture.as_mut(){
                    if capture.requires_original_birth(){return capture.close_original_birth_step(original,grant);}
                }
            }
            Ok(CandidateClose::CaptureAlias)=>{
                if let Some(alias)=self.capture.as_mut().and_then(RetainedXmlChildrenClone::source_retirement){
                    if alias.requires_original_birth(){return alias.close_original_birth_step(original,grant);}
                }
            }
            Ok(CandidateClose::CloseAlias)=>{
                if let Some(alias)=self.alias.as_mut(){
                    if alias.requires_original_birth(){return alias.close_original_birth_step(original,grant);}
                }
            }
            _=>{}
        }
        RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(fault().into()),work:0})
    }

    /// ⏭️ Drives one paid retirement action or recovers its pending original reply.
    pub fn close_candidate_into<'r>(
        &mut self,sources:&WorksheetCommitSources,original:Option<&mut OriginalRetirementCloseLoan<'_>>,
        body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool,
    )->Result<Done<'r>,ValueError>{
        let stage=self.candidate_close()?;
        self.close_candidate_for(stage,sources,original,body,maximum,effect,reply,recover)
    }

    fn close_candidate_for<'r>(
         &mut self,stage:CandidateClose,sources:&WorksheetCommitSources,original:Option<&mut OriginalRetirementCloseLoan<'_>>,
         body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool,
    )->Result<Done<'r>,ValueError>{
        use CandidateClose::*;
        if matches!(stage,Complete)&&!recover{return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))));}
        sources.borrow(effect)?;
        if !recover {
            let (demand,work)=self.candidate_close_quote_for(stage,body)?;
            let (birth,control)=self.candidate_close_control_for(stage)?;
            if birth||control&&original.is_none(){return Err(fault());}
            if (!matches!(stage,CaptureBegin|CaptureFailure|Retirement|ReleaseInsertion)&&body<demand.copy_bytes)||work>maximum||effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){
                return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));
            }
        }
        match stage{
            Retirement=>return match (self.retirement.requires_original_control(),original,recover) {
                (true,Some(loan),false)=>self.retirement.step_original_into(loan,body,effect,reply.progress()),
                (true,Some(loan),true)=>self.retirement.recover_step_original_into(loan,body,effect,reply.progress()),
                (true,None,_)=>Err(fault()),
                (false,_,false)=>self.retirement.step_into(body,effect,reply.progress()),
                (false,_,true)=>self.retirement.recover_step_into(body,effect,reply.progress()),
            },
            RetireInsertion=>return self.insertion_retirement(sources,effect)?.ok_or_else(fault)?
                .close_into(body,effect,reply.progress(),recover,original),
            CaptureBegin=>return self.capture.as_mut().ok_or_else(fault)?.begin_close_into(effect,reply.progress(),recover),
            CaptureCursor=>{
                let capture=self.capture.as_mut().ok_or_else(fault)?;
                let control=if recover{original.is_some()}else{capture.requires_original_control()};
                return if control{
                    capture.close_original_into(original.ok_or_else(fault)?,body,effect,reply.progress(),recover)
                }else{capture.close_into(body,effect,reply.progress(),recover)};
            }
            CaptureAlias=>{
                let alias=self.capture.as_mut().and_then(RetainedXmlChildrenClone::source_retirement).ok_or_else(fault)?;
                return close_candidate_alias(alias,original,body,effect,reply,recover);
            }
            CloseAlias=>{
                let alias=self.alias.as_mut().ok_or_else(fault)?;
                return close_candidate_alias(alias,original,body,effect,reply,recover);
            }
            _ if recover=>return Err(fault()),
            _=>{}
        }
        let result=match stage{
            Swap=>self.handback_swap_for_close(effect).result,
            Held=>self.retirement.begin_granted(&mut self.held,effect).result.map(|step|step.map(|step|step.progress())),
            Returned=>self.retirement.begin_granted(&mut self.returned,effect).result.map(|step|step.map(|step|step.progress())),
            SealInsertion=>self.insertion_begin_close(sources,effect).result,
            ReturnIndexed=>{
                let (parent,_)=sources.borrow(effect)?;
                self.insertion.as_mut().ok_or_else(fault)?.handback_candidate(parent,&mut self.returned,effect).result
            }
            ReleaseInsertion=>self.release_insertion(sources,effect).result,
            CaptureFailure=>self.retirement.begin_granted(&mut self.capture_failure,effect).result.map(|step|step.map(|step|step.progress())),
            Receiver=>{
                if self.receiver.close_quote()?.0==WorksheetCaptureCloseStage::Handback{
                    self.handback_capture_receiver(sources,effect).result
                }else{self.receiver.close_local(sources,effect).result}
            },
            CaptureOutput=>self.capture.as_mut().ok_or_else(fault)?.retire_output(&mut self.retirement,effect).result.map(|step|step.map(|step|step.progress())),
            CaptureOwner=>RetainedXmlChildrenClone::release(&mut self.capture,effect).result,
            ReturnAllocation=>WorksheetCandidateAllocation::handback(&mut self.allocation,&mut self.returned,effect).result,
            Slot=>self.slot.close(effect).result.map(|step|Some(step.progress())),
            ReleaseAlias=>self.release_alias(sources,effect).result,
            Acceptance=>self.clear_capture_acceptance(sources,effect).result,
            Source=>self.retire_source(effect).result,
            Retirement|RetireInsertion|CaptureBegin|CaptureCursor|CaptureAlias|CloseAlias|Complete=>return Err(fault()),
        };
        Ok(reply.complete(result.map(|progress|if self.terminal_is_empty(){
            RetainedCloneStep::Complete(progress.unwrap_or_default())
        }else{RetainedCloneStep::Progress(progress.unwrap_or_default())}).map_err(OriginalRetirementFailure::from)))
    }
}

fn close_candidate_alias<'r>(
    alias:&mut RetainedOwnedProjectionAdmission<Vec<XmlNode>>,original:Option<&mut OriginalRetirementCloseLoan<'_>>,
    body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool,
)->Result<Done<'r>,ValueError>{
    match (alias.requires_original_control(),original,recover){
        (true,Some(loan),false)=>alias.close_original_into(loan,body,effect,reply.progress()),
        (true,Some(loan),true)=>alias.recover_close_original_into(loan,body,effect,reply.progress()),
        (true,None,_)=>Err(fault()),
        (false,_,false)=>alias.close_into(body,effect,reply.progress()),
        (false,_,true)=>alias.recover_close_into(body,effect,reply.progress()),
    }
}
