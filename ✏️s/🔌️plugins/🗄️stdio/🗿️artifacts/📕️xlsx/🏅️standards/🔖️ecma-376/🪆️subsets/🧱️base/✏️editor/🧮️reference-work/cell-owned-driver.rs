//! 🎛️ Paid original-source polling and retirement of the staged-cell revision.
use super::{OwnedRevisionAuthority,OwnedCellRevisionOutput,RevisionPollTurn,birth::{OwnedFutureCandidate,OwnedRevisionFuture}};
use semio_s_artifact_stdio_xlsx_base_worksheet_source::revision::{WorksheetRevisionStep,WorksheetRevisionReceipt};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalTurnFailure,StepContext};
use std::{mem::{ManuallyDrop,size_of},sync::{Arc,Mutex},task::{Context,Poll,Waker}};

type Control=Arc<Mutex<RevisionPollTurn>>;
#[derive(Clone,Copy)]enum Metadata{Arm,Close,Publish,FutureRelease,AliasReturn}

/// 🧷 Holds the paid future, one separately paid control alias and its original source.
pub struct OwnedRevisionDriver{
    future:ManuallyDrop<Option<OwnedRevisionFuture>>,control:ManuallyDrop<Option<Control>>,authority:OwnedRevisionAuthority,
    layout:std::alloc::Layout,control_identity:usize,pending:RetirementDemand,returning:bool,closing:bool,
    done:bool,published:bool,armed:bool,arming:bool,settled:bool,resident:ManuallyDrop<Option<OwnedCellRevisionOutput>>,
    unsettled:Option<WorksheetRevisionReceipt>,recovery:Option<RetainedCloneProgress>,metadata_recovery:Option<RetainedCloneProgress>,metadata:Option<Metadata>,
}
impl Drop for OwnedRevisionDriver{
    fn drop(&mut self){assert!(std::thread::panicking()||self.future.is_none()&&self.control.is_none()&&self.resident.is_none()&&self.unsettled.is_none()&&self.recovery.is_none()&&self.metadata_recovery.is_none()&&self.metadata.is_none(),"cell revision driver needs original retirement")}
}
impl OwnedRevisionDriver{
    /// 📏 Quotes movement of the exact candidate and its separately paid control alias.
    pub fn receive_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<OwnedFutureCandidate>>()+size_of::<Option<OwnedRevisionFuture>>()+size_of::<Option<Control>>()+size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}}
    /// 📥 Admits the sealed future and matching original control alias.
    pub fn receive(candidate:&mut Option<OwnedFutureCandidate>,alias:&mut Option<Control>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some(){return Err(ValueError::invariant("cell revision driver slot occupied").into())}
        let input=candidate.as_ref().ok_or_else(||ValueError::invariant("cell future candidate absent"))?;
        let future=input.future.as_ref().ok_or_else(||ValueError::invariant("cell future already moved"))?;
        let control=alias.as_ref().ok_or_else(||ValueError::invariant("cell revision control alias absent"))?;
        if !input.settled||input.control!=Arc::as_ptr(control) as usize||std::alloc::Layout::for_value(future.as_ref().get_ref())!=input.layout{return Err(ValueError::invariant("cell revision candidate changed").into())}
        if input.close_only{input.authority.retirement(cx)?;}else{input.authority.current(cx)?;}
        let demand=Self::receive_demand();let retiring=cx.original_retirement_active();
        if input.close_only&&!retiring{return Err(ValueError::invariant("cell future requires retirement").into())}
        if if retiring{cx.retirement_should_yield()||!cx.admit_work_step(demand)?}else{cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand)}{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            let input=candidate.as_mut().expect("candidate checked");let future=input.future.take().expect("future checked");let control=alias.take().expect("control checked");
            *output=Some(Self{future:ManuallyDrop::new(Some(future)),control:ManuallyDrop::new(Some(control)),authority:input.authority,layout:input.layout,control_identity:input.control,pending:RetirementDemand{depth:1,..Default::default()},returning:false,closing:input.close_only,done:false,published:false,armed:false,arming:false,settled:false,resident:ManuallyDrop::new(None),unsettled:None,recovery:None,metadata_recovery:None,metadata:None});
            drop(candidate.take());Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;if let Some(value)=output.as_mut(){value.settled=true}Ok(output.is_some())
    }
    fn matches_output(&self,value:&OwnedCellRevisionOutput)->bool{value.parents.as_ref().is_some_and(|parents|self.authority.matches(parents))&&value.control.as_ref().is_some_and(|control|Arc::as_ptr(control) as usize==self.control_identity)}
    fn source_for_close(&self,cx:&StepContext<'_>)->Result<(),ValueError>{self.authority.retirement(cx)?;Ok(())}
    pub fn is_closing(&self)->bool{self.closing}
    pub fn needs_metadata_recovery(&self)->bool{!self.settled||self.metadata.is_some()||self.metadata_recovery.is_some()}
    pub fn result_pending(&self)->bool{self.done&&!self.published}
    pub fn is_poll_armed(&self)->bool{self.armed}
    pub fn unsettled_receipt(&self)->Option<&WorksheetRevisionReceipt>{self.unsettled.as_ref()}
    /// 📏 Quotes metadata arming, one future poll, or the announced result handoff.
    pub fn demand(&self)->Result<RetirementDemand,ValueError>{
        if self.done&&!self.published{return Ok(RetirementDemand{copy_bytes:Self::result_copy(),depth:1,..Default::default()})}
        if self.armed{return Ok(self.pending)}
        let outer=if self.returning{size_of::<Option<OwnedCellRevisionOutput>>()}else{0};
        Ok(RetirementDemand{copy_bytes:Self::transport_copy().checked_add(outer).ok_or_else(||ValueError::invariant("cell revision quote overflow"))?,depth:1,..Default::default()})
    }
    fn transport_copy()->usize{size_of::<Option<Metadata>>()+2*size_of::<Option<WorksheetRevisionReceipt>>()+size_of::<RetirementDemand>()+8*size_of::<bool>()+6*size_of::<usize>()}
    fn result_copy()->usize{size_of::<Option<Metadata>>()+2*size_of::<Option<OwnedCellRevisionOutput>>()+2*size_of::<bool>()}
    /// 📏 Quotes a new acknowledgement of an already posted physical poll.
    pub fn recovery_demand(&self)->RetirementDemand{if self.unsettled.is_none()&&self.recovery.is_none(){return RetirementDemand::default()}RetirementDemand{copy_bytes:2*size_of::<Option<WorksheetRevisionReceipt>>()+2*size_of::<Option<RetainedCloneProgress>>()+size_of::<RetirementDemand>()+2*size_of::<bool>(),depth:1,..Default::default()}}
    /// ♻️ Installs the recorded frontier without replaying the refused poll.
    pub fn recover_poll_for_close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.source_for_close(cx)?;
        if !self.settled||self.metadata.is_some()||self.metadata_recovery.is_some(){return Err(ValueError::invariant("cell metadata recovery is pending").into())}
        if self.unsettled.is_none()&&self.recovery.is_none(){return Ok(true)}if self.arming{return Err(ValueError::invariant("cell poll did not record its receipt").into())}
        let demand=self.recovery_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            if let Some(receipt)=self.unsettled.take(){self.pending=receipt.next;self.returning=receipt.next_returning}self.closing=true;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};self.recovery=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        let step=receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;if !matches!(step,RetainedCloneStep::Complete(_)){return Ok(false)}self.recovery=None;Ok(true)
    }
    /// 📏 Quotes acknowledgement of a previously performed driver metadata action.
    pub fn metadata_recovery_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<Metadata>>()+2*size_of::<Option<RetainedCloneProgress>>()+5*size_of::<bool>(),depth:1,..Default::default()}}
    /// ♻️ Recovers a moved driver, result, freed future or returned alias for close only.
    pub fn recover_metadata_for_close(&mut self,returned:&Option<OwnedCellRevisionOutput>,alias:&Option<Control>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.source_for_close(cx)?;
        if self.unsettled.is_some()||self.recovery.is_some(){return Err(ValueError::invariant("cell poll recovery is pending").into())}
        if self.settled&&self.metadata.is_none()&&self.metadata_recovery.is_none(){return Ok(true)}
        if matches!(self.metadata,Some(Metadata::Publish))&&returned.as_ref().is_none_or(|value|!self.matches_output(value)){return Err(ValueError::invariant("cell revision result handback changed").into())}
        if matches!(self.metadata,Some(Metadata::AliasReturn))&&alias.as_ref().is_none_or(|value|Arc::as_ptr(value) as usize!=self.control_identity){return Err(ValueError::invariant("cell revision alias handback changed").into())}
        let demand=Self::metadata_recovery_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            if matches!(self.metadata,Some(Metadata::Publish)){self.published=true}
            self.arming=false;self.armed=false;self.closing=true;self.settled=true;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};self.metadata_recovery=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        let step=receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;if !matches!(step,RetainedCloneStep::Complete(_)){return Ok(false)}self.metadata_recovery=None;self.metadata=None;Ok(true)
    }
    /// 📏 Quotes the original close-only state transition.
    pub fn begin_close_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Metadata>>() + size_of::<bool>(), depth: 1, ..Default::default() }
    }

    /// 🔎 Reports whether the original future remains in this driver.
    pub fn has_future(&self) -> bool { self.future.is_some() }

    /// 🔎 Reports whether the exact polling control alias remains in this driver.
    pub fn has_control(&self) -> bool { self.control.is_some() }

    /// 🛑 Pays the original close-only state transition.
    pub fn begin_close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.source_for_close(cx)?;
        if !self.settled||self.unsettled.is_some()||self.recovery.is_some()||self.metadata_recovery.is_some()||self.metadata.is_some()||self.arming{return Err(ValueError::invariant("cell revision receipt requires recovery").into())}if self.closing{return Ok(true)}
        let demand=Self::begin_close_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.closing=true;self.metadata=Some(Metadata::Close);Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;self.metadata=None;Ok(self.closing)
    }
    /// ⏭️ Advances one original metadata, poll or publication turn.
    pub fn step(&mut self,output:&mut Option<OwnedCellRevisionOutput>,cx:&mut StepContext<'_>)->Result<WorksheetRevisionStep,OriginalTurnFailure>{self.step_inner(output,cx)}
    /// ♻️ Polls the same future after close has been admitted.
    pub fn close_step(&mut self,output:&mut Option<OwnedCellRevisionOutput>,cx:&mut StepContext<'_>)->Result<WorksheetRevisionStep,OriginalTurnFailure>{
        if !self.closing||!cx.original_retirement_active(){return Err(ValueError::invariant("cell revision close needs original retirement").into())}self.step_inner(output,cx)
    }
    fn step_inner(&mut self,output:&mut Option<OwnedCellRevisionOutput>,cx:&mut StepContext<'_>)->Result<WorksheetRevisionStep,OriginalTurnFailure>{
        use WorksheetRevisionStep as S;cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.authority.current(cx).is_err(){return Err(ValueError::invariant("cell revision original source changed").into())}
        if !self.settled||self.unsettled.is_some()||self.recovery.is_some()||self.metadata_recovery.is_some()||self.metadata.is_some()||self.arming{return Err(ValueError::invariant("cell revision receipt requires recovery").into())}
        if self.published{return Ok(S::Complete)}if !self.closing&&(cx.is_cancelled()||self.authority.current(cx).is_err()){return Ok(S::CloseRequired)}
        if output.is_some(){return Err(ValueError::invariant("cell revision result slot occupied").into())}
        if self.closing{self.source_for_close(cx)?;if cx.retirement_should_yield(){return Ok(S::Waiting)}}else if cx.should_yield(){return Ok(S::Waiting)}
        let demand=self.demand()?;if !cx.admit_work_step(demand)?{return Ok(S::Waiting)}
        if self.done{
            if self.resident.as_ref().is_none_or(|value|!self.matches_output(value)){return Err(ValueError::invariant("cell revision returned different owners").into())}
            let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
                if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=self.resident.take();self.arming=true;self.metadata=Some(Metadata::Publish);
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
            })? else{return Ok(S::Waiting)};
            receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;
            if self.arming{self.arming=false;self.metadata=None;self.published=true;if let Some(value)=output.as_mut(){value.published=!self.closing}}
            return Ok(if self.published{S::Complete}else{S::Waiting})
        }
        if !self.armed{
            let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.arming=true;self.metadata=Some(Metadata::Arm);Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(S::Waiting)};
            receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;if self.arming{self.arming=false;self.metadata=None;self.armed=true}return Ok(if self.armed{S::Progress}else{S::Waiting})
        }
        let pending=self.pending;let returning=self.returning;
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{
            if effect.actual().is_some(){return Err(ValueError::invariant("cell revision allocation marker occupied"))}
            let maximum_work = RevisionPollTurn::HASH_BYTES_PER_STEP;
            let copy = effect.grant().maximum_copy_bytes;
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            self.armed=false;
            {let mut turn=self.control.as_ref().expect("control retained").try_lock().map_err(|_|ValueError::invariant("cell revision control lent"))?;
                turn.work=0;turn.copied=0;turn.reserved=0;turn.released=0;turn.copy_required=0;turn.capacity_required=0;turn.release_required=0;
                turn.funded=true;turn.work_limit=maximum_work;turn.cancel=self.closing;turn.copy_bytes=copy;turn.capacity_bytes=pending.capacity_bytes;turn.release_bytes=pending.release_bytes;}
            self.arming=true;let mut context=Context::from_waker(Waker::noop());
            let ready=match self.future.as_mut().expect("future retained").as_mut().poll(&mut context){Poll::Ready(value)=>{*self.resident=Some(value);self.done=true;true},Poll::Pending=>false};
            let turn=self.control.as_ref().expect("control retained").try_lock().map_err(|_|ValueError::invariant("cell revision receipt lent"))?;
            let allocation=turn.page_allocation;if let Some(actual)=allocation{*effect.actual()=Some(actual)}
            let next_returning=turn.return_copy_bytes!=0;let next=if next_returning{RetirementDemand{copy_bytes:turn.return_copy_bytes.max(turn.copy_required),capacity_bytes:turn.capacity_required,release_bytes:turn.release_required,depth:1}}else if turn.work==0{RetirementDemand{copy_bytes:turn.copy_required,capacity_bytes:turn.capacity_required,release_bytes:turn.release_required,depth:1}}else{RetirementDemand{depth:1,..Default::default()}};
            let receipt=WorksheetRevisionReceipt{work:turn.work,copied:turn.copied,reserved:turn.reserved,released:turn.released,allocation,next,next_returning,ready};self.unsettled=Some(receipt);self.arming=false;
            let progress=RetainedCloneProgress{copied_items:usize::from(receipt.copied!=0||receipt.reserved!=0||receipt.released!=0),copied_bytes:receipt.copied,retained_capacity_bytes:receipt.reserved,released_bytes:receipt.released};
            if ready&&!returning{return Err(ValueError::invariant("cell revision returned without announcement").with_retained_progress(progress))}
            if receipt.work>maximum_work||receipt.copied>copy||receipt.reserved>pending.capacity_bytes||receipt.released>pending.release_bytes{return Err(ValueError::invariant("cell revision exceeded its admitted poll").with_retained_progress(progress))}
            Ok(RetainedCloneStep::Progress(progress))
        })? else{return Ok(S::Waiting)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;
        let Some(receipt)=self.unsettled.take() else{return Ok(S::Waiting)};self.pending=receipt.next;self.returning=receipt.next_returning;Ok(if receipt.work==0{S::Waiting}else{S::Progress})
    }
    /// 📏 Quotes release of the completed future's exact allocation.
    pub fn future_close_demand(&self)->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<OwnedRevisionFuture>>()+size_of::<Option<Metadata>>()+size_of::<bool>(),release_bytes:self.layout.size(),depth:1,..Default::default()}}
    /// ♻️ Releases the completed future only after the original result has returned.
    pub fn close_future(&mut self,returned:&Option<OwnedCellRevisionOutput>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.source_for_close(cx)?;
        if !self.settled||self.metadata.is_some()||self.metadata_recovery.is_some()||self.unsettled.is_some()||self.recovery.is_some(){return Err(ValueError::invariant("cell revision receipt requires recovery").into())}
        if !self.published||returned.as_ref().is_none_or(|value|!self.matches_output(value)){return Err(ValueError::invariant("cell revision result has not returned").into())}
        let Some(future)=self.future.as_ref() else{return Ok(true)};if std::alloc::Layout::for_value(future.as_ref().get_ref())!=self.layout{return Err(ValueError::invariant("cell future allocation layout changed").into())}
        let demand=self.future_close_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}drop(self.future.take());self.metadata=Some(Metadata::FutureRelease);Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;self.metadata=None;Ok(self.future.is_none())
    }
    /// 📏 Quotes returning the separately paid control alias.
    pub fn control_return_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<Control>>()+size_of::<Option<Metadata>>(),depth:1,..Default::default()}}
    /// 📤 Returns the exact alias after the completed future has retired.
    pub fn take_control(&mut self,output:&mut Option<Control>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;self.source_for_close(cx)?;
        if !self.settled||self.metadata.is_some()||self.metadata_recovery.is_some()||self.unsettled.is_some()||self.recovery.is_some()||self.future.is_some(){return Err(ValueError::invariant("cell revision future retirement incomplete").into())}
        if output.is_some(){return Err(ValueError::invariant("cell control output occupied").into())}if self.control.is_none(){return Ok(true)}
        let demand=Self::control_return_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}*output=self.control.take();self.metadata=Some(Metadata::AliasReturn);Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;self.metadata=None;Ok(self.control.is_none())
    }
    /// 📏 Quotes the final empty driver return.
    pub fn retirement_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// 🧹 Returns the empty driver on its original retirement source.
    pub fn retire(output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;let Some(value)=output.as_ref() else{return Ok(true)};value.source_for_close(cx)?;
        if value.future.is_some()||value.control.is_some()||value.resident.is_some()||value.unsettled.is_some()||value.recovery.is_some()||value.metadata_recovery.is_some()||value.metadata.is_some()||!value.settled{return Err(ValueError::invariant("cell revision driver retirement incomplete").into())}
        let demand=Self::retirement_demand();if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let Some((result,units))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|->Result<RetainedCloneStep,ValueError>{if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}drop(output.take());Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work:units})?;Ok(output.is_none())
    }
}
