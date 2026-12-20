//! 🧵 Shared original candidate capture and receiving metadata.
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use super::*;
use semio_framework_value::{RetainedCloneStep,RetainedWorkPoll,native_decoding::NativeDecodeControl};use semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl;
use semio_s_artifact_stdio_xlsx_base_worksheet_edit::{candidate_frontier::WorksheetCapturePrefixStage,capture_receiver::{WorksheetCaptureMetadata,WorksheetCaptureReceiveStage},capture_metadata::{WorksheetMetadataCancelStage,WorksheetMetadataDrive,WorksheetMetadataDriveStage,WorksheetMetadataDriveStatus,WorksheetMetadataDriveStep,WorksheetMetadataPostStage,WorksheetMetadataRejectionDrive,WorksheetMetadataRejectionStage}};
use semio_framework_replication_retained::retained as protocol;
type RetainedReply<'a,T> = Reply<'a,T>;
type RetainedDone<'a,T> = Done<'a,T>;

/// 🚦 Selects the exact admitted candidate preflight child.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CandidatePreflightStage { CapturePrefix,CaptureDrain,Receive(WorksheetCaptureReceiveStage),CaptureRejection,Indexed }


/// 👁 Immutable view over the shared capture metadata cohort.
pub struct WorkbookCandidateView<'a>{pub(super) owner:&'a WorkbookPhysicalCommit,pub(super) metadata:&'a WorksheetMetadataDrive,pub(super) rejection:&'a WorksheetMetadataRejectionDrive}
/// 🧵 Mutable view over the same cohort and workbook candidate.
pub struct WorkbookCandidateDrive<'a>{pub(super) owner:&'a mut WorkbookPhysicalCommit,pub(super) metadata:&'a mut WorksheetMetadataDrive,pub(super) rejection:&'a mut WorksheetMetadataRejectionDrive}

impl WorkbookPhysicalCommit {
    /// 👁 Borrows the existing shared metadata owners for exact quotes.
    pub fn candidate_view<'a>(&'a self,metadata:&'a WorksheetMetadataDrive,rejection:&'a WorksheetMetadataRejectionDrive)->WorkbookCandidateView<'a>{WorkbookCandidateView{owner:self,metadata,rejection}}
    /// 🧵 Borrows the existing shared metadata owners for one driven turn.
    pub fn candidate_drive<'a>(&'a mut self,metadata:&'a mut WorksheetMetadataDrive,rejection:&'a mut WorksheetMetadataRejectionDrive)->WorkbookCandidateDrive<'a>{WorkbookCandidateDrive{owner:self,metadata,rejection}}
}

impl WorkbookCandidateView<'_> {
fn verify_diff<D>(&self,diff:RetainedCloneRef<'_,D>)->Result<(),ValueError>{
        if self.owner.source_stage!=3||!self.owner.proof.as_ref().is_some_and(|proof|proof.matches_diff_for_quote(diff)){return Err(changed())}Ok(())
    }

fn candidate_parts_ref(&self)->Option<(&WorksheetCommitSources,&WorksheetCandidateFrontier)> {
        if self.owner.source_stage!=3{return None}Some((self.owner.sources.as_ref()?,&self.owner.candidate))
    }

pub fn capture_preflight_quote<D>(&self,diff:RetainedCloneRef<'_,D>,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        self.verify_diff(diff)?;
        let(sources,candidate)=self.candidate_parts_ref().ok_or_else(changed)?;
        candidate.capture_preparation_quote(sources,body,maximum)
    }

fn capture_metadata_quote<D>(&self,diff:RetainedCloneRef<'_,D>)->Result<(WorksheetCaptureMetadata,RetirementDemand,u64),ValueError>{
        self.verify_diff(diff)?;
        let operation=if let Some(operation)=self.metadata.selected_operation(){
            operation
        }else{
            let(_,candidate)=self.candidate_parts_ref().ok_or_else(changed)?;
            let WorksheetCaptureReceiveStage::Metadata(operation)=candidate.capture_receiver().receive_stage()? else{return Err(changed())};
            operation
        };
        let(demand,work)=if let Some(quote)=self.metadata.failure_transfer_quote()?{
            quote
        }else if self.metadata.stage()?==WorksheetMetadataDriveStage::Complete{
            (WorksheetMetadataDrive::finish_demand(),1)
        }else{
            self.metadata.demand()?
        };
        Ok((operation,demand,work))
    }

pub(super) fn capture_rejection_selected(&self)->bool{
        self.rejection.original_retry_selected(&self.metadata)
            ||!self.rejection.terminal_is_empty()
            ||self.metadata.stage().is_ok_and(|stage|stage==WorksheetMetadataDriveStage::Post(WorksheetMetadataPostStage::OriginalRefused))
    }

fn capture_rejection_quote<D>(&self,diff:RetainedCloneRef<'_,D>)->Result<(RetirementDemand,u64),ValueError>{
        self.verify_diff(diff)?;
        self.capture_rejection_frontier()
    }

fn capture_rejection_frontier(&self)->Result<(RetirementDemand,u64),ValueError>{
        if !self.capture_rejection_selected(){return Err(changed());}
        if self.rejection.stage()==WorksheetMetadataRejectionStage::Complete{
            Ok((WorksheetMetadataRejectionDrive::finish_demand(),1))
        }else{
            self.rejection.demand(&self.metadata)
        }
    }

pub fn indexed_preflight_quote<D>(&self,diff:RetainedCloneRef<'_,D>)->Result<(RetirementDemand,u64),ValueError>{
        self.verify_diff(diff)?;
        if !self.metadata.terminal_is_empty()||self.capture_rejection_selected(){return Err(changed())}
        self.owner.candidate.indexed_preparation_quote()
    }

pub fn candidate_preflight_quote<D>(&self,diff:RetainedCloneRef<'_,D>,body:usize,maximum:u64)->Result<(CandidatePreflightStage,RetirementDemand,u64),ValueError>{
        use CandidatePreflightStage::*;
        let(_,candidate)=self.candidate_parts_ref().ok_or_else(changed)?;
        if self.capture_rejection_selected(){
            let(demand,work)=self.capture_rejection_quote(diff)?;
            return Ok((CaptureRejection,demand,work));
        }
        if candidate.capture_drain_selected()?{
            let(demand,work)=candidate.capture_drain_quote(body)?;
            return Ok((CaptureDrain,demand,work));
        }
        if candidate.capture_is_accepted(){
            let(demand,work)=self.indexed_preflight_quote(diff)?;
            return Ok((Indexed,demand,work));
        }
        if matches!(candidate.capture_prefix_stage(),WorksheetCapturePrefixStage::ReceiverActive){
            self.verify_diff(diff)?;
            if self.metadata.selected_operation().is_some(){
                let(operation,demand,work)=self.capture_metadata_quote(diff)?;
                return Ok((Receive(WorksheetCaptureReceiveStage::Metadata(operation)),demand,work));
            }
            let(stage,demand,work)=candidate.capture_receiver().receive_quote()?;
            if matches!(stage,WorksheetCaptureReceiveStage::Metadata(_)){
                let(operation,demand,work)=self.capture_metadata_quote(diff)?;
                return Ok((Receive(WorksheetCaptureReceiveStage::Metadata(operation)),demand,work));
            }
            return Ok((Receive(stage),demand,work));
        }
        let(demand,work)=self.capture_preflight_quote(diff,body,maximum)?;
        Ok((CapturePrefix,demand,work))
    }

/// 📦 Quotes the selected candidate preflight receipt items.
pub fn candidate_preflight_item_demand<D>(&self,diff:RetainedCloneRef<'_,D>,body:usize,maximum:u64)->Result<usize,ValueError>{
 let(stage,_,work)=self.candidate_preflight_quote(diff,body,maximum)?;
 if work==0||work>maximum{return Ok(0)}
 if matches!(stage,CandidatePreflightStage::Indexed){self.owner.candidate.indexed_preparation_item_demand()}else{Ok(1)}
}

pub fn candidate_control_demand<D>(&self,diff:RetainedCloneRef<'_,D>,body:usize,maximum:u64)->Result<Option<(RetirementDemand,u64)>,ValueError>{
        let(stage,demand,work)=self.candidate_preflight_quote(diff,body,maximum)?;
        use WorksheetCaptureReceiveStage::{Acknowledgement,Metadata,Semantic};
        Ok(match stage{
            CandidatePreflightStage::Receive(Semantic|Acknowledgement)=>Some((demand,work)),
            CandidatePreflightStage::Receive(Metadata(_)) if self.metadata.control_selected()?=>Some((demand,work)),
            CandidatePreflightStage::CaptureRejection if self.rejection.control_selected(&self.metadata)?=>Some((demand,work)),
            CandidatePreflightStage::CaptureDrain if self.owner.candidate.capture_drain_control()?.0=>Some((demand,work)),
            _=>None,
        })
    }

pub fn pending_candidate_close_demand(&self)->Option<RetirementDemand>{
        use WorksheetMetadataCancelStage::{Control,Local};
        if self.metadata.failure_transfer_quote().ok().flatten().is_some(){return None}
        let selected=if self.capture_rejection_selected(){
            self.capture_rejection_frontier().ok().map(|(demand,_)|demand)
        }else{
            match self.metadata.cancel_recovery_stage().ok()?{
                Local=>self.metadata.cancel_recovery_quote().ok().flatten().map(|(demand,_)|demand),
                Control=>self.metadata.cancel_recovery_native_demand().ok().flatten(),
                _=>self.candidate_parts_ref()?.1.capture_receiver().pending_close_native_demand(),
            }
        };
        selected.map(|demand|RetirementDemand{depth:demand.depth.max(1),..demand})
    }
}

impl WorkbookCandidateDrive<'_> {
    pub(super) fn view(&self)->WorkbookCandidateView<'_>{WorkbookCandidateView{owner:self.owner,metadata:self.metadata,rejection:self.rejection}}
fn require_diff<D>(&self,diff:RetainedCloneRef<'_,D>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{
        if self.owner.source_stage!=3||!self.owner.proof.as_ref().is_some_and(|proof|proof.matches_diff(diff,effect)){return Err(changed())}Ok(())
    }

pub fn capture_preflight_into<'r,D>(&mut self,diff:RetainedCloneRef<'_,D>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:RetainedReply<'r,RetainedDiffPreflightAdvance>,recover:bool)->Result<RetainedDone<'r,RetainedDiffPreflightAdvance>,ValueError>{
        self.require_diff(diff,effect)?;
        let(sources,candidate)=self.owner.candidate_parts().ok_or_else(changed)?;
        candidate.capture_preparation_into(sources,body,maximum,effect,reply,recover)
    }

pub(super) fn transfer_capture_metadata_failure(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let selected=self.owner.sources.as_ref().ok_or_else(changed).and_then(|sources|self.owner.candidate.capture_refusal_parts(sources,effect));
        match selected{
            Ok((receiver,destination))=>self.metadata.transfer_failure(receiver,destination,effect),
            Err(error)=>RetainedWorkOutcome{result:Err(error),work:0},
        }
    }

pub fn capture_receiver_metadata<D>(
        &mut self,diff:RetainedCloneRef<'_,D>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,
        receiving:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>,
    )->Result<WorksheetMetadataDriveStep,ValueError>{
        self.require_diff(diff,effect)?;
        let(operation,demand,work)=self.view().capture_metadata_quote(diff)?;
        if body<demand.copy_bytes||work>maximum||effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){
            return Ok(WorksheetMetadataDriveStep{status:WorksheetMetadataDriveStatus::Denied,local_work:0,native_work:0,progress:Default::default()});
        }
        if self.metadata.control_selected()?{return Err(ValueError::invariant("worksheet metadata requires its own native preflight turn"));}
        if self.metadata.stage()?==WorksheetMetadataDriveStage::Complete{
            let completion=self.metadata.finish(effect);
            let progress=completion.result?.ok_or_else(changed)?;
            return Ok(WorksheetMetadataDriveStep{status:WorksheetMetadataDriveStatus::Complete,local_work:completion.work,native_work:0,progress});
        }
        self.metadata.advance(operation,self.owner.candidate.capture_receiver_mut(),receiving,maximum,effect)
    }

fn advance_capture_rejection<D>(
        &mut self,diff:RetainedCloneRef<'_,D>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,
        receiving:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>,
    )->Result<WorksheetMetadataDriveStep,ValueError>{
        self.require_diff(diff,effect)?;
        let(demand,work)=self.view().capture_rejection_quote(diff)?;
        if body<demand.copy_bytes||work>maximum||effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){
            return Ok(WorksheetMetadataDriveStep{status:WorksheetMetadataDriveStatus::Denied,local_work:0,native_work:0,progress:Default::default()});
        }
        if self.rejection.control_selected(&self.metadata)?{return Err(ValueError::invariant("worksheet rejection requires its own native preflight turn"));}
        if self.rejection.stage()==WorksheetMetadataRejectionStage::Complete{
            let turn=self.rejection.finish(effect);
            let progress=turn.result?.ok_or_else(changed)?;
            return Ok(WorksheetMetadataDriveStep{status:WorksheetMetadataDriveStatus::Complete,local_work:turn.work,native_work:0,progress});
        }
        let sources=self.owner.sources.as_ref().ok_or_else(changed)?;
        let(receiver,destination)=self.owner.candidate.capture_refusal_parts(sources,effect)?;
        self.rejection.advance(self.metadata,receiver,destination,receiving,maximum,effect)
    }

fn recover_capture_rejection(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->Result<RetainedCloneProgress,ValueError>{
        let(demand,work)=self.view().capture_rejection_frontier()?;
        if self.rejection.control_selected(&self.metadata)?{
            return Ok(self.rejection.advance_control_retirement(self.metadata,self.owner.candidate.capture_receiver_mut(),control)?.progress);
        }
        let turn=control.with_original_effect_retirement_reported(demand,work,|control,effect|->Result<RetainedCloneProgress,ValueError>{
            if self.rejection.stage()==WorksheetMetadataRejectionStage::Complete{
                return Ok(self.rejection.finish(effect).result?.unwrap_or_default());
            }
            let sources=self.owner.sources.as_ref().ok_or_else(changed)?;
            let(receiver,destination)=self.owner.candidate.capture_refusal_parts(sources,effect)?;
            let step=self.rejection.advance_retirement(self.metadata,receiver,destination,control,work,effect)?;
            if step.status==WorksheetMetadataDriveStatus::Refused{return Err(changed().with_retained_progress(step.progress));}
            Ok(step.progress)
        })?;
        match turn{Some((result,_))=>result,None=>Ok(Default::default())}
    }

pub fn capture_receiver_control<D>(
        &mut self,diff:RetainedCloneRef<'_,D>,
        receiving:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>,
    )->Result<semio_framework_value::native_decoding::NativeReceivingEffectState,ValueError>{
        self.view().verify_diff(diff)?;
        if !self.metadata.terminal_is_empty()||self.view().capture_rejection_selected(){return Err(changed());}
        let(sources,candidate)=self.owner.candidate_parts().ok_or_else(changed)?;
        candidate.capture_receiver_mut().advance_receiving(sources,receiving)
    }

pub fn capture_receiver_local<D>(&mut self,diff:RetainedCloneRef<'_,D>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();
        let result=(||{
            self.require_diff(diff,effect)?;
            if !self.metadata.terminal_is_empty()||self.view().capture_rejection_selected(){return Err(changed());}
            let(sources,candidate)=self.owner.candidate_parts().ok_or_else(changed)?;
            let(stage,demand,work)=candidate.capture_receiver().receive_quote()?;
            if body<demand.copy_bytes||work>maximum||effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){
                return Ok(None);
            }
            if stage==WorksheetCaptureReceiveStage::Handback{
                candidate.handback_capture_receiver(sources,effect).result
            }else{
                candidate.capture_receiver_mut().advance_local(sources,effect).result
            }
        })();
        RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }

pub fn indexed_preflight_into<'r,D>(&mut self,diff:RetainedCloneRef<'_,D>,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:RetainedReply<'r,RetainedDiffPreflightAdvance>)->Result<RetainedDone<'r,RetainedDiffPreflightAdvance>,ValueError>{
        self.require_diff(diff,effect)?;
        let(demand,work)=self.view().indexed_preflight_quote(diff)?;
        if work>maximum||effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand){return Ok(reply.complete(Ok(RetainedDiffPreflightAdvance::Progress(Default::default()))))}
        let turn=self.owner.candidate.prepare_indexed_candidate(self.owner.sources.as_ref().ok_or_else(changed)?,effect);
        Ok(reply.complete(turn.result.map(|step|match step{
            RetainedCloneStep::Complete(progress)=>RetainedDiffPreflightAdvance::Progress(progress),
            RetainedCloneStep::Progress(progress)=>RetainedDiffPreflightAdvance::Progress(progress),
        }).map_err(Into::into)))
    }

pub fn candidate_preflight_into<'r,D>(
        &mut self,diff:RetainedCloneRef<'_,D>,body:usize,maximum:u64,
        effect:&mut RetainedAllocationEffect<'_>,receiving:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>,
        reply:RetainedReply<'r,RetainedDiffPreflightAdvance>,recover:bool,
    )->Result<RetainedDone<'r,RetainedDiffPreflightAdvance>,ValueError>{
        use WorksheetCaptureReceiveStage::{Acknowledgement,Metadata,Semantic,TransferSemanticFailure};
        use CandidatePreflightStage::{CaptureDrain,CapturePrefix,CaptureRejection,Indexed,Receive};
        if self.owner.closing&&!recover{return Err(changed())}
        let stage=if recover&&self.owner.candidate.capture_drain_pending(){
            CaptureDrain
        }else if recover&&self.owner.candidate.capture_prefix_pending(){
            CapturePrefix
        }else{
            let(stage,demand,work)=self.view().candidate_preflight_quote(diff,body,maximum)?;
            let incremental=match stage{
                CaptureDrain|Indexed|Receive(TransferSemanticFailure)=>false,
                Receive(Metadata(_))=>self.metadata.failure_transfer_quote()?.is_none(),
                _=>true,
            };
            if !recover&&((incremental&&body<demand.copy_bytes)||work>maximum||effect.remaining_work_units()?<work||!retained_clone_grant_admits(effect.grant(),demand)){
                return Ok(reply.complete(Ok(RetainedDiffPreflightAdvance::Progress(Default::default()))));
            }
            stage
        };
        let before=effect.performed_work();
        let native_before=receiving.actual_work();
        let (progress,native_work,pending)=match stage{
            CapturePrefix=>return self.capture_preflight_into(diff,body,maximum,effect,reply,recover),
            CaptureDrain=>{
                self.require_diff(diff,effect)?;
                let(sources,candidate)=self.owner.candidate_parts().ok_or_else(changed)?;
                let(birth,control)=candidate.capture_drain_control()?;
                if birth{return Err(changed())}
                return if control{
                    receiving.with_retirement::<_,ValueError>(effect.grant(),|retirement|retirement.with_original_close(|loan|
                        candidate.capture_drain_preflight_into(sources,Some(loan),body,maximum,effect,reply,recover)))
                }else{candidate.capture_drain_preflight_into(sources,None,body,maximum,effect,reply,recover)};
            }
            Indexed if !recover=>return self.indexed_preflight_into(diff,maximum,effect,reply),
            Indexed=>return Err(changed()),
            CaptureRejection=>{
                let turn=self.advance_capture_rejection(diff,body,maximum,effect,receiving);
                let native_work=turn.as_ref().map_or_else(|_|receiving.actual_work().saturating_sub(native_before),|turn|turn.native_work);
                let work=(effect.performed_work()-before).checked_add(native_work)
                    .ok_or_else(||ValueError::invariant("XLSX rejected preflight Work overflow"))?;
                let status=turn.as_ref().ok().map(|turn|turn.status);
                let result=turn.and_then(|turn|{
                    if turn.status==WorksheetMetadataDriveStatus::Refused{
                        Err(changed().with_retained_progress(turn.progress))
                    }else{
                        Ok(RetainedCloneStep::Progress(turn.progress))
                    }
                }).map_err(Into::into);
                let result=protocol::settle(effect,before,result,work).result;
                return Ok(match result{
                    Ok(_) if status==Some(WorksheetMetadataDriveStatus::Pending)=>reply.pending(),
                    Ok(step) if status==Some(WorksheetMetadataDriveStatus::Complete)=>reply.complete(Ok(RetainedDiffPreflightAdvance::Ready(step.progress(),false))),
                    result=>reply.complete(result.map(|step|RetainedDiffPreflightAdvance::Progress(step.progress()))),
                });
            }
            Receive(Metadata(_)) if self.metadata.failure_transfer_quote()?.is_some()=>{
                self.require_diff(diff,effect)?;
                let turn=self.transfer_capture_metadata_failure(effect);
                return Ok(reply.complete(turn.result.map(|progress|match progress{
                    Some(progress)=>RetainedDiffPreflightAdvance::Ready(progress,false),
                    None=>RetainedDiffPreflightAdvance::Progress(Default::default()),
                }).map_err(Into::into)));
            }
            Receive(Metadata(_))=>match self.capture_receiver_metadata(diff,body,maximum,effect,receiving){
                Ok(turn)=>{
                    use WorksheetMetadataDriveStatus::*;
                    let progress=if turn.status==Refused{Err(changed())}else{Ok(turn.progress)};
                    (progress,turn.native_work,turn.status==Pending)
                }
                Err(error)=>(Err(error),receiving.actual_work().saturating_sub(native_before),false),
            },
            Receive(Semantic|Acknowledgement)=>return Err(ValueError::invariant("worksheet capture requires its own native preflight turn")),
            Receive(TransferSemanticFailure) if !recover=>{
                self.require_diff(diff,effect)?;
                let turn=self.owner.candidate.retain_capture_failure(effect);
                return Ok(reply.complete(turn.result.map(|step|match step{
                    RetainedCloneStep::Progress(progress)=>RetainedDiffPreflightAdvance::Progress(progress),
                    RetainedCloneStep::Complete(progress)=>RetainedDiffPreflightAdvance::Ready(progress,false),
                }).map_err(Into::into)));
            }
            Receive(TransferSemanticFailure)=>return Err(changed()),

            Receive(_) if !recover=>{
                let turn=self.capture_receiver_local(diff,body,maximum,effect);
                (turn.result.map(|value|value.unwrap_or_default()),0,false)
            }
            Receive(_)=>return Err(changed()),
        };
        let work=(effect.performed_work()-before).checked_add(native_work)
            .ok_or_else(||ValueError::invariant("XLSX preflight Work overflow"))?;
        let result=protocol::settle(effect,before,progress.map(RetainedCloneStep::Progress).map_err(Into::into),work).result;
        Ok(match result{
            Ok(_) if pending=>reply.pending(),
            result=>reply.complete(result.map(|step|RetainedDiffPreflightAdvance::Progress(step.progress()))),
        })
    }

pub fn advance_candidate_control<D>(&mut self,diff:RetainedCloneRef<'_,D>,body:usize,maximum:u64,receiving:&mut semio_framework_value::native_decoding::NativeDecodeControl<'_>)->Result<(),ValueError>{
        use WorksheetCaptureReceiveStage::{Acknowledgement,Metadata,Semantic};
        self.view().verify_diff(diff)?;
        if !receiving.original_work_source_turn()?.is_some_and(|turn|self.owner.proof.as_ref().is_some_and(|proof|proof.issued_by(turn.issuer()))){return Err(changed());}
        let(stage,demand,_)=self.view().candidate_preflight_quote(diff,body,maximum)?;
        match stage{
            CandidatePreflightStage::CaptureDrain=>{
                if !self.owner.candidate.capture_drain_control()?.0{return Err(changed())}
                let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
                let poll=receiving.with_retirement::<_,ValueError>(grant,|retirement|retirement.with_original_close(|loan|Ok(self.owner.candidate.capture_drain_birth(loan,grant))))?;
                if let RetainedWorkPoll::Complete(turn)=poll{turn.result.map_err(|error|error.into_value_error())?;}
            }
            CandidatePreflightStage::Receive(Semantic|Acknowledgement)=>{self.capture_receiver_control(diff,receiving)?;}
            CandidatePreflightStage::Receive(Metadata(operation))=>{
                let turn=self.metadata.advance_control(operation,self.owner.candidate.capture_receiver_mut(),receiving)?;
                if turn.status==WorksheetMetadataDriveStatus::Refused{return Err(changed().with_retained_progress(turn.progress))}
            }
            CandidatePreflightStage::CaptureRejection=>{
                self.rejection.advance_control(self.metadata,self.owner.candidate.capture_receiver_mut(),receiving)?;
            }
            _=>return Err(changed()),
        }
        Ok(())
    }

pub fn recover_candidate_close(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->Result<RetainedCloneProgress,ValueError>{
        use WorksheetMetadataCancelStage::{Control,Local};
        if self.view().capture_rejection_selected(){return self.recover_capture_rejection(control);}
        match self.metadata.cancel_recovery_stage()?{
            Local=>{
                let(demand,work)=self.metadata.cancel_recovery_quote()?.ok_or_else(changed)?;
                let receiver=self.owner.candidate.capture_receiver_mut();
                let metadata=&mut *self.metadata;
                match control.with_original_effect_retirement_reported(demand,work,|control,effect|metadata.cancel_recovery_local_retirement(receiver,control,effect))?{
                    Some((turn,_))=>Ok(turn?.progress),
                    None=>Ok(Default::default()),
                }
            }
            Control=>Ok(self.metadata.cancel_recovery_retirement(self.owner.candidate.capture_receiver_mut(),control)?.progress),
            _=>{
                let sources=self.owner.sources.as_ref().ok_or_else(changed)?;let candidate=&mut self.owner.candidate;
                candidate.capture_receiver_mut().recover_close_native(sources,control)?;
                Ok(Default::default())
            }
        }
    }
}
