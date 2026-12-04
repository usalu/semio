//! 🎛️ Paid polling and custody for an inserted worksheet revision.
use super::{InsertionRevisionOutput,InsertionRevisionTarget,RevisionPollTurn,XmlNode,birth::{InsertionFutureCandidate,InsertionRevisionFuture}};
use crate::revision::{WorksheetRevisionStep,WorksheetRevisionReceipt as InsertionRevisionReceipt};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use std::{mem::{ManuallyDrop,size_of},sync::{Arc,Mutex},task::{Context,Poll,Waker}};

#[derive(Clone,Copy)]
enum InsertionMetadata{Arm,Close,Publish}

/// 🧾️ Retains the paid poll receipt until its original Source settles it.
pub struct InsertionRevisionDriver{
    future:ManuallyDrop<InsertionRevisionFuture>,
    control:ManuallyDrop<Arc<Mutex<RevisionPollTurn>>>,
    authority:InsertionRevisionTarget,
    layout:std::alloc::Layout,
    node:usize,
    pending:RetirementDemand,returning:bool,closing:bool,done:bool,published:bool,taken:bool,
    armed:bool,arming:bool,settled:bool,resident:ManuallyDrop<Option<InsertionRevisionOutput>>,
    unsettled:Option<InsertionRevisionReceipt>,
    recovery:Option<RetainedCloneProgress>,
    metadata:Option<InsertionMetadata>,
}
impl Drop for InsertionRevisionDriver{
    fn drop(&mut self){assert!(std::thread::panicking()||self.taken&&self.resident.is_none()&&self.recovery.is_none()&&self.metadata.is_none(),"insertion revision driver requires controlled completion")}
}
impl InsertionRevisionDriver{
    fn matches_current(&self,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->bool {
        self.authority.settled&&self.authority.binding.matches(cx)&&self.authority.generation==generation&&self.authority.revision==revision&&self.authority.owner==Arc::as_ptr(owner) as usize
    }
    /// 📏️ Quotes the sealed future and control transfer into the driver.
    pub fn receive_demand()->RetirementDemand {
        RetirementDemand{copy_bytes:size_of::<Option<InsertionFutureCandidate>>()+size_of::<Option<InsertionRevisionFuture>>()+size_of::<Option<Arc<Mutex<RevisionPollTurn>>>>()+size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}
    }
    /// 📥️ Moves the exact candidate and prepaid shared control into the original driver slot.
    pub fn receive(candidate:&mut Option<InsertionFutureCandidate>,control:&mut Option<Arc<Mutex<RevisionPollTurn>>>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some(){return Err(ValueError::invariant("insertion revision driver slot occupied").into())}
        let input=candidate.as_ref().ok_or_else(||ValueError::invariant("insertion future candidate absent"))?;
        let future=input.future.as_ref().ok_or_else(||ValueError::invariant("insertion future already transferred"))?;
        let alias=control.as_ref().ok_or_else(||ValueError::invariant("insertion control alias absent"))?;
        if !input.target.settled||!input.target.binding.matches(cx)||input.node==0||input.control!=Arc::as_ptr(alias) as usize||std::alloc::Layout::for_value(future.as_ref().get_ref())!=input.layout{return Err(ValueError::invariant("insertion future candidate source changed").into())}
        let demand=Self::receive_demand();let closing=cx.original_retirement_active();
        if if closing{cx.retirement_should_yield()}else{cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0}{return Ok(false)}
        if closing{if !cx.admit_work_step(demand)?{return Ok(false)}}else if !cx.retained_work_can_enter(demand){return Ok(false)}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            let input=candidate.as_mut().expect("checked candidate");
            let future=input.future.take().expect("checked future");let control=control.take().expect("checked alias");
            *output=Some(Self{future:ManuallyDrop::new(future),control:ManuallyDrop::new(control),authority:input.target,layout:input.layout,node:input.node,pending:RetirementDemand{depth:1,..Default::default()},returning:false,closing:false,done:false,published:false,taken:false,armed:false,arming:false,settled:false,resident:ManuallyDrop::new(None),unsettled:None,recovery:None,metadata:None});
            drop(candidate.take());
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false)};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if let Some(driver)=output.as_mut(){driver.settled=true}Ok(output.is_some())
    }
    pub fn is_closing(&self)->bool{self.closing}
    /// 🧾 Reports an unacknowledged driver transfer or metadata effect.
    pub fn needs_metadata_recovery(&self)->bool{!self.settled||self.metadata.is_some()}
    pub fn result_pending(&self)->bool{self.done&&!self.published}
    pub fn unsettled_receipt(&self)->Option<&InsertionRevisionReceipt>{self.unsettled.as_ref()}
    pub fn recovery_receipt(&self)->Option<&RetainedCloneProgress>{self.recovery.as_ref()}
    fn transport_copy()->usize{size_of::<Option<InsertionMetadata>>()+2*size_of::<Option<InsertionRevisionReceipt>>()+size_of::<RetirementDemand>()+8*size_of::<bool>()+10*size_of::<usize>()}
    fn outer_copy()->usize{size_of::<Option<InsertionRevisionOutput>>()+size_of::<Box<Option<XmlNode>>>()+size_of::<Arc<Mutex<RevisionPollTurn>>>()}
    fn result_copy()->usize{size_of::<Option<InsertionMetadata>>()+2*size_of::<Option<InsertionRevisionOutput>>()+2*size_of::<bool>()}
    pub fn demand(&self)->Result<RetirementDemand,ValueError>{
        if self.done&&!self.published{return Ok(RetirementDemand{copy_bytes:Self::result_copy(),depth:1,..Default::default()});}
        if self.armed{return Ok(self.pending);}
        let outer=if self.returning{Self::outer_copy()}else{0};
        Ok(RetirementDemand{copy_bytes:Self::transport_copy().checked_add(outer).ok_or_else(||ValueError::invariant("worksheet revision demand overflow"))?,depth:1,..Default::default()})
    }
    /// 📏️ Quotes a fresh close-only acknowledgement of the already-posted poll.
    pub fn recovery_demand(&self)->RetirementDemand {
        if self.unsettled.is_none()&&self.recovery.is_none(){return RetirementDemand::default()}
        RetirementDemand{copy_bytes:2*size_of::<Option<InsertionRevisionReceipt>>()+2*size_of::<Option<RetainedCloneProgress>>()+size_of::<RetirementDemand>()+2*size_of::<bool>(),depth:1,..Default::default()}
    }
    /// ♻️ Installs the recorded next frontier without replaying the refused original poll.
    pub fn recover_poll_for_close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.settled||self.metadata.is_some(){return Err(ValueError::invariant("insertion metadata recovery is pending").into())}
        if self.unsettled.is_none()&&self.recovery.is_none(){return Ok(true)}
        if !self.authority.binding.matches(cx)||!cx.original_retirement_active(){return Err(ValueError::invariant("insertion poll recovery source changed").into())}
        if self.arming{return Err(ValueError::invariant("insertion poll did not record its completed receipt").into())}
        let demand=self.recovery_demand();
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            if let Some(receipt)=self.unsettled.take(){self.pending=receipt.next;self.returning=receipt.next_returning;}
            self.closing=true;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
            self.recovery=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        let step=receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if !matches!(step,RetainedCloneStep::Complete(_)){return Ok(false)}self.recovery=None;Ok(true)
    }
    /// 📏️ Quotes acknowledgement of a transferred driver or paid metadata action.
    pub fn metadata_recovery_demand()->RetirementDemand {
        RetirementDemand{copy_bytes:2*size_of::<Option<InsertionMetadata>>()+2*size_of::<Option<RetainedCloneProgress>>()+4*size_of::<bool>(),depth:1,..Default::default()}
    }
    /// ♻️ Returns a refused driver or arm/close/publication effect to close-only custody.
    pub fn recover_metadata_for_close(&mut self,returned:&Option<InsertionRevisionOutput>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.unsettled.is_some()||self.recovery.is_some(){return Err(ValueError::invariant("insertion poll recovery is pending").into())}
        if self.settled&&self.metadata.is_none(){return Ok(true)}
        if !self.authority.binding.matches(cx)||!cx.original_retirement_active(){return Err(ValueError::invariant("insertion metadata recovery source changed").into())}
        if matches!(self.metadata,Some(InsertionMetadata::Publish)){
            let (target,read,node,control,_)=&returned.as_ref().ok_or_else(||ValueError::invariant("insertion result handback missing"))?.parts;
            if *target!=self.authority||read.lease()!=Some(self.authority.lease)||read.snapshot() as *const XlsxSnapshot as usize!=self.authority.owner||std::ptr::from_ref(node.as_ref()) as usize!=self.node||!Arc::ptr_eq(control,&self.control){return Err(ValueError::invariant("insertion result handback changed").into())}
        }else if returned.is_some(){return Err(ValueError::invariant("unexpected insertion result handback").into())}
        let demand=Self::metadata_recovery_demand();
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            if matches!(self.metadata,Some(InsertionMetadata::Publish)){self.published=true;}
            self.metadata=None;self.arming=false;self.armed=false;self.closing=true;self.settled=true;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
            self.recovery=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        let step=receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if !matches!(step,RetainedCloneStep::Complete(_)){return Ok(false)}self.recovery=None;Ok(true)
    }
    /// 📏 Quotes the persistent closing flag and its pending receipt.
    pub fn begin_close_demand()->RetirementDemand{
        RetirementDemand{copy_bytes:2*size_of::<bool>()+size_of::<Option<InsertionMetadata>>(),depth:1,..Default::default()}
    }

    /// 🛑 Pays the closing flag without discarding pending copy or release demands.
    pub fn begin_close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.authority.binding.matches(cx)||!cx.original_retirement_active(){return Err(ValueError::invariant("worksheet revision close source changed").into());}
        if !self.settled||self.unsettled.is_some()||self.recovery.is_some()||self.metadata.is_some()||self.arming{return Err(ValueError::invariant("worksheet revision receipt requires recovery").into());}
        if self.closing{return Ok(true);}
        let demand=Self::begin_close_demand();
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            self.closing=true;self.arming=true;self.metadata=Some(InsertionMetadata::Close);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        self.arming=false;self.metadata=None;
        Ok(self.closing)
    }
    /// ⏭️ Advances one paid metadata arm, inner poll, or resident-result publication.
    pub fn step(&mut self,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,output:&mut Option<InsertionRevisionOutput>,cx:&mut StepContext<'_>)->Result<WorksheetRevisionStep,OriginalTurnFailure>{
        self.step_with_authority(Some((generation,revision,owner)),output,cx)
    }
    /// ♻️ Polls the paid closing future using its retained original authority alone.
    pub fn close_step(&mut self,output:&mut Option<InsertionRevisionOutput>,cx:&mut StepContext<'_>)->Result<WorksheetRevisionStep,OriginalTurnFailure>{
        if !self.closing||!cx.original_retirement_active(){return Err(ValueError::invariant("worksheet revision close needs original retirement").into());}
        self.step_with_authority(None,output,cx)
    }
    fn step_with_authority(&mut self,source:Option<(u64,[u8;32],&Arc<XlsxSnapshot>)>,output:&mut Option<InsertionRevisionOutput>,cx:&mut StepContext<'_>)->Result<WorksheetRevisionStep,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.authority.binding.matches(cx){return Err(ValueError::invariant("worksheet revision original source changed").into());}
        if !self.settled||self.unsettled.is_some()||self.recovery.is_some()||self.metadata.is_some()||self.arming{return Err(ValueError::invariant("worksheet revision receipt requires recovery").into());}
        if self.published{return Ok(WorksheetRevisionStep::Complete);}
        if !self.closing&&(cx.is_cancelled()||!source.is_some_and(|(generation,revision,owner)|self.matches_current(generation,revision,owner,cx))){return Ok(WorksheetRevisionStep::CloseRequired);}
        if output.is_some(){return Err(ValueError::invariant("worksheet revision output occupied").into());}
        if self.closing&&!cx.original_retirement_active(){return Err(ValueError::invariant("worksheet revision needs original retirement").into());}
        if if self.closing{cx.retirement_should_yield()}else{cx.should_yield()}{return Ok(WorksheetRevisionStep::Waiting);}
        let demand=self.demand()?;
        if !cx.admit_work_step(demand)?{return Ok(WorksheetRevisionStep::Waiting);}
        let grant=cx.retained_grant();
        if self.done{
            let (target,source,node,control,_)=&self.resident.as_ref().ok_or_else(||ValueError::invariant("insertion revision resident missing"))?.parts;
            if *target!=self.authority||std::ptr::from_ref(node.as_ref()) as usize!=self.node||source.lease()!=Some(self.authority.lease)||source.snapshot() as *const XlsxSnapshot as usize!=self.authority.owner||!Arc::ptr_eq(control,&self.control){
                return Err(ValueError::invariant("worksheet revision returned different owners").into());
            }
            let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
                if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
                *output=self.resident.take();self.arming=true;self.metadata=Some(InsertionMetadata::Publish);
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
            })? else{return Ok(WorksheetRevisionStep::Waiting);};
            receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
            if self.arming{self.arming=false;self.metadata=None;self.published=true;if let Some(value)=output.as_mut(){value.published=!self.closing;}}
            return Ok(if self.published{WorksheetRevisionStep::Complete}else{WorksheetRevisionStep::Waiting});
        }
        if !self.armed{
            let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
                if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
                self.arming=true;self.metadata=Some(InsertionMetadata::Arm);
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
            })? else{return Ok(WorksheetRevisionStep::Waiting);};
            receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
            if self.arming{self.arming=false;self.metadata=None;self.armed=true;}
            return Ok(if self.armed{WorksheetRevisionStep::Progress}else{WorksheetRevisionStep::Waiting});
        }
        let pending=self.pending;let returning=self.returning;
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if effect.actual().is_some(){return Err(ValueError::invariant("worksheet revision allocation marker occupied"));}
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            self.armed=false;
            {let mut turn=self.control.try_lock().map_err(|_|ValueError::invariant("worksheet revision control is lent"))?;
                turn.work=0;turn.copied=0;turn.reserved=0;turn.released=0;turn.copy_required=0;turn.capacity_required=0;turn.release_required=0;
                turn.funded=true;turn.cancel=self.closing;turn.copy_bytes=pending.copy_bytes;turn.capacity_bytes=pending.capacity_bytes;turn.release_bytes=pending.release_bytes;}
            self.arming=true;
            let mut context=Context::from_waker(Waker::noop());
            let ready=match self.future.as_mut().poll(&mut context){Poll::Ready(value)=>{*self.resident=Some(value);self.done=true;true},Poll::Pending=>false};
            let turn=self.control.try_lock().map_err(|_|ValueError::invariant("worksheet revision receipt is lent"))?;
            let allocation=turn.page_allocation;
            if let Some(actual)=allocation{*effect.actual()=Some(actual);}
            let next_returning=turn.return_copy_bytes!=0;
            let next=if next_returning{RetirementDemand{copy_bytes:turn.return_copy_bytes.max(turn.copy_required),capacity_bytes:turn.capacity_required,release_bytes:turn.release_required,depth:1}}
                else if turn.work==0{RetirementDemand{copy_bytes:turn.copy_required,capacity_bytes:turn.capacity_required,release_bytes:turn.release_required,depth:1}}
                else{RetirementDemand{depth:1,..Default::default()}};
            let receipt=InsertionRevisionReceipt{work:turn.work,copied:turn.copied,reserved:turn.reserved,released:turn.released,allocation,next,next_returning,ready};
            self.unsettled=Some(receipt);self.arming=false;
            let progress=RetainedCloneProgress{copied_items:usize::from(receipt.copied!=0||receipt.reserved!=0||receipt.released!=0),copied_bytes:receipt.copied,retained_capacity_bytes:receipt.reserved,released_bytes:receipt.released};
            if ready&&!returning{return Err(ValueError::invariant("worksheet revision returned before announcing output").with_retained_progress(progress));}
            if receipt.work>1||receipt.copied>pending.copy_bytes||receipt.reserved>pending.capacity_bytes||receipt.released>pending.release_bytes{return Err(ValueError::invariant("worksheet revision exceeded admitted poll").with_retained_progress(progress));}
            Ok(RetainedCloneStep::Progress(progress))
        })? else{return Ok(WorksheetRevisionStep::Waiting);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        let Some(receipt)=self.unsettled.take() else{return Ok(WorksheetRevisionStep::Waiting);};
        self.pending=receipt.next;self.returning=receipt.next_returning;
        Ok(if receipt.work==0{WorksheetRevisionStep::Waiting}else{WorksheetRevisionStep::Progress})
    }
    /// 📏 Quotes returning the exact completed future and control alias.
    pub fn take_parts_demand()->RetirementDemand{
        RetirementDemand{copy_bytes:size_of::<InsertionRevisionFuture>()+size_of::<Arc<Mutex<RevisionPollTurn>>>()+size_of::<Option<InsertionRevisionOwners>>()+2*size_of::<bool>()+size_of::<usize>(),depth:1,..Default::default()}
    }

    /// 📤 Transfers completed future and control owners on their original retirement turn.
    pub fn take_parts(&mut self,returned:&Option<InsertionRevisionOutput>,output:&mut Option<InsertionRevisionOwners>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.authority.binding.matches(cx)||!cx.original_retirement_active(){return Err(ValueError::invariant("worksheet revision owner return source changed").into());}
        if output.is_some(){return Err(ValueError::invariant("worksheet revision owners slot occupied").into());}
        if !self.done||!self.published||self.resident.is_some()||self.unsettled.is_some()||self.recovery.is_some()||self.metadata.is_some()||self.arming||returned.is_none()||self.taken{return Ok(false);}
        let (target,source,node,control,_)=&returned.as_ref().expect("validated insertion result").parts;
        if *target!=self.authority||std::ptr::from_ref(node.as_ref()) as usize!=self.node||source.lease()!=Some(self.authority.lease)||source.snapshot() as *const XlsxSnapshot as usize!=self.authority.owner||!Arc::ptr_eq(control,&self.control){
            return Err(ValueError::invariant("worksheet revision returned different owners").into());
        }
        let demand=Self::take_parts_demand();
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            let future=unsafe{ManuallyDrop::take(&mut self.future)};
            let control=unsafe{ManuallyDrop::take(&mut self.control)};
            let control_identity=Arc::as_ptr(&control) as usize;
            *output=Some(InsertionRevisionOwners{future:ManuallyDrop::new(Some(future)),control:ManuallyDrop::new(Some(control)),authority:self.authority,layout:self.layout,control_identity,unsettled:None,recovery:None,settled:false});
            self.taken=true;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        if let Some(owners)=output.as_mut(){owners.settled=true;}
        Ok(self.taken)
    }
}

/// 📦 Preserves the completed future and control until their paid returns.
pub struct InsertionRevisionOwners{
    future:ManuallyDrop<Option<InsertionRevisionFuture>>,
    control:ManuallyDrop<Option<Arc<Mutex<RevisionPollTurn>>>>,
    authority:InsertionRevisionTarget,
    layout:std::alloc::Layout,
    control_identity:usize,
    unsettled:Option<RetainedCloneProgress>,
    recovery:Option<RetainedCloneProgress>,
    settled:bool,
}
impl Drop for InsertionRevisionOwners{
    fn drop(&mut self){assert!(std::thread::panicking()||self.future.is_none()&&self.control.is_none()&&self.unsettled.is_none()&&self.recovery.is_none(),"worksheet revision owners need controlled retirement");}
}
impl InsertionRevisionOwners{
    /// 🧾 Borrows a close receipt awaiting original recovery.
    pub fn unsettled_receipt(&self)->Option<&RetainedCloneProgress>{self.unsettled.as_ref()}
    /// 📍 Reports whether the completed future has been released.
    pub fn future_is_empty(&self)->bool{self.future.is_none()}
    /// 📏 Quotes the exact completed future allocation and its original pointer slot.
    pub fn future_close_demand(&self)->RetirementDemand{
        RetirementDemand{copy_bytes:size_of::<Option<InsertionRevisionFuture>>()+2*size_of::<Option<RetainedCloneProgress>>(),release_bytes:if self.future.is_some(){self.layout.size()}else{0},depth:1,..Default::default()}
    }
    /// 📏️ Quotes a fresh acknowledgement of an already-recorded owner handoff.
    pub fn recovery_demand(&self)->RetirementDemand{
        if self.settled&&self.unsettled.is_none()&&self.recovery.is_none(){return RetirementDemand::default()}
        RetirementDemand{copy_bytes:3*size_of::<Option<RetainedCloneProgress>>()+size_of::<bool>(),depth:1,..Default::default()}
    }
    /// ♻️ Reconciles owner retirement without replaying the refused release or transfer.
    pub fn recover_for_close(&mut self,returned_control:&Option<Arc<Mutex<RevisionPollTurn>>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.settled&&self.unsettled.is_none()&&self.recovery.is_none(){return Ok(true)}
        if !self.authority.binding.matches(cx)||!cx.original_retirement_active(){return Err(ValueError::invariant("insertion owner recovery source changed").into())}
        if self.control.is_none()&&!returned_control.as_ref().is_some_and(|control|Arc::as_ptr(control) as usize==self.control_identity){return Err(ValueError::invariant("insertion control handback changed").into())}
        let demand=self.recovery_demand();
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false)}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
            self.settled=true;self.unsettled=None;
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
            self.recovery=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false)};
        let step=receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;if !matches!(step,RetainedCloneStep::Complete(_)){return Ok(false)}self.recovery=None;Ok(true)
    }
    /// ♻️ Releases only the exact completed future after all original owners have returned.
    pub fn close_future(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.authority.binding.matches(cx)||!cx.original_retirement_active(){return Err(ValueError::invariant("worksheet future close source changed").into());}
        if !self.settled||self.unsettled.is_some()||self.recovery.is_some(){return Err(ValueError::invariant("worksheet future close receipt requires recovery").into());}
        let Some(future)=self.future.as_ref() else{return Ok(true);};
        if std::alloc::Layout::for_value(future.as_ref().get_ref())!=self.layout{return Err(ValueError::invariant("worksheet completed future layout changed").into());}
        let demand=self.future_close_demand();
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            drop(self.future.take());
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()};
            self.unsettled=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.unsettled=None;Ok(self.future.is_none())
    }
    /// 📏 Quotes moving the retained control alias and acknowledging its receipt.
    pub fn take_control_demand()->RetirementDemand{
        RetirementDemand{copy_bytes:2*size_of::<Option<Arc<Mutex<RevisionPollTurn>>>>()+2*size_of::<Option<RetainedCloneProgress>>(),depth:1,..Default::default()}
    }

    /// 🪢 Returns the remaining control alias for its own shared-allocation retirement.
    pub fn take_control(&mut self,output:&mut Option<Arc<Mutex<RevisionPollTurn>>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.authority.binding.matches(cx)||!cx.original_retirement_active(){return Err(ValueError::invariant("worksheet control return source changed").into());}
        if !self.settled||self.unsettled.is_some()||self.recovery.is_some(){return Err(ValueError::invariant("worksheet owner receipt requires recovery").into());}
        if self.future.is_some(){return Ok(false);}
        if output.is_some(){return Err(ValueError::invariant("worksheet control output occupied").into());}
        if self.control.is_none(){return Ok(true);}
        let demand=Self::take_control_demand();
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            *output=self.control.take();
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
            self.unsettled=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.unsettled=None;Ok(self.control.is_none())
    }
    /// ✅ Confirms both original owners have been handed back.
    pub fn is_empty(&self)->bool{self.future.is_none()&&self.control.is_none()&&self.unsettled.is_none()&&self.recovery.is_none()}
}
