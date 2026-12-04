//! 🧮 Original-source polling of one retained worksheet revision.
use super::{OriginalWorksheetRead,future_birth::WorksheetFutureCandidate};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxSnapshot,vocabulary::revision::RevisionPollTurn};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::WorksheetAddressCursor;
use std::{future::Future,mem::{ManuallyDrop,size_of},pin::Pin,sync::{Arc,Mutex},task::{Context,Poll,Waker}};

/// 📦 Returns the same cursor, original Store read and turn control.
pub type WorksheetRevisionOutput=(Box<WorksheetAddressCursor>,OriginalWorksheetRead,Arc<Mutex<RevisionPollTurn>>,Result<(),&'static str>);
/// 🧷 Holds the exact cursor and read inside the separately funded pinned allocation.
pub type WorksheetRevisionFuture=Pin<Box<dyn Future<Output=WorksheetRevisionOutput>+Send>>;

/// 🧵 Runs the live cursor method without cloning the Store read or turn control.
pub async fn run(cursor:Box<WorksheetAddressCursor>,source:OriginalWorksheetRead,control:Arc<Mutex<RevisionPollTurn>>)->WorksheetRevisionOutput{
    let(cursor,source,result)=source.run_revision(cursor,control.as_ref()).await;
    (cursor,source,control,result)
}

/// 🔐 Binds the future to one original physical caller and snapshot owner.
#[derive(Clone,Copy)]
pub struct WorksheetRevisionAuthority{binding:OriginalSourceBinding,generation:u64,revision:[u8;32],owner:usize,lease:(usize,u16,u64)}
impl WorksheetRevisionAuthority{
    /// 📏 Quotes the original binding and single destination slot.
    pub fn demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// 🎟️ Admits the issuer, current snapshot and original physical source in one turn.
    pub fn receive(source:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some(){return Err(ValueError::invariant("worksheet revision authority slot occupied").into());}
        if !source.matches_turn(cx)||!source.matches(generation,revision,owner){return Err(ValueError::invariant("worksheet revision source changed").into());}
        let lease=source.lease().ok_or_else(||ValueError::invariant("worksheet revision lease absent"))?;
        let demand=Self::demand();
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false);}
        let grant=cx.retained_grant();let binding=OriginalSourceBinding::borrow(cx);
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            *output=Some(Self{binding,generation,revision,owner:Arc::as_ptr(owner) as usize,lease});
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        Ok(output.is_some())
    }
    fn matches(&self,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->bool{
        self.binding.matches(cx)&&self.generation==generation&&self.revision==revision&&self.owner==Arc::as_ptr(owner) as usize
    }
    /// 🔎 Pays one scheduling check for either untouched worksheet or shared-string revision.
    pub fn pending(&self,cursor:&WorksheetAddressCursor,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,output:&mut Option<bool>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.matches(generation,revision,owner,cx){return Err(ValueError::invariant("worksheet revision scheduling source changed").into());}
        if output.is_some(){return Err(ValueError::invariant("worksheet revision scheduling slot occupied").into());}
        let demand=RetirementDemand{copy_bytes:size_of::<Option<bool>>(),depth:1,..Default::default()};
        if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0||!cx.retained_work_can_enter(demand){return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            let pending=cursor.retained_revision_pending(owner).map_err(ValueError::invariant)?;
            *output=Some(pending);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        Ok(output.is_some())
    }
    /// 🪪 Returns the exact issuing lease captured before future construction.
    pub fn lease(&self)->(usize,u16,u64){self.lease}
}

/// 🚦 Distinguishes waiting, paid work, closing and returned custody.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetRevisionStep{Waiting,Progress,CloseRequired,Complete}

/// 🧾 Keeps actual effects visible if original settlement rejects a poll.
#[derive(Clone,Copy)]
pub struct WorksheetRevisionReceipt{
    pub work:usize,pub copied:usize,pub reserved:usize,pub released:usize,
    pub allocation:Option<usize>,pub next:RetirementDemand,pub next_returning:bool,pub ready:bool,
}

/// 🎛️ Owns one pinned worker and posts each mailbox receipt to its initiating source.
pub struct WorksheetRevisionDriver{
    future:ManuallyDrop<WorksheetRevisionFuture>,
    control:ManuallyDrop<Arc<Mutex<RevisionPollTurn>>>,
    authority:WorksheetRevisionAuthority,
    layout:std::alloc::Layout,
    cursor:usize,
    pending:RetirementDemand,returning:bool,closing:bool,done:bool,published:bool,taken:bool,
    armed:bool,arming:bool,settled:bool,resident:ManuallyDrop<Option<WorksheetRevisionOutput>>,
    unsettled:Option<WorksheetRevisionReceipt>,
}
impl Drop for WorksheetRevisionDriver{
    fn drop(&mut self){assert!(std::thread::panicking()||self.taken&&self.resident.is_none(),"worksheet revision driver requires controlled completion");}
}
impl WorksheetRevisionDriver{
    /// 🌱 Takes a previously paid pinned future, control alias and authority.
    pub(crate) fn from_admitted(future:WorksheetRevisionFuture,layout:std::alloc::Layout,cursor:usize,control_identity:usize,lease:(usize,u16,u64),binding:OriginalSourceBinding,control:Arc<Mutex<RevisionPollTurn>>,authority:WorksheetRevisionAuthority)->Result<Self,(ValueError,WorksheetRevisionFuture,Arc<Mutex<RevisionPollTurn>>,WorksheetRevisionAuthority)>{
        if cursor==0||lease!=authority.lease||binding!=authority.binding||Arc::as_ptr(&control) as usize!=control_identity||std::alloc::Layout::for_value(future.as_ref().get_ref())!=layout{return Err((ValueError::invariant("worksheet future layout changed"),future,control,authority));}
        Ok(Self{future:ManuallyDrop::new(future),control:ManuallyDrop::new(control),authority,layout,cursor,pending:RetirementDemand{depth:1,..Default::default()},returning:false,closing:false,done:false,published:false,taken:false,armed:false,arming:false,settled:true,resident:ManuallyDrop::new(None),unsettled:None})
    }
    /// 📏 Quotes the sealed future and authority transfer into the driver.
    pub fn receive_demand()->RetirementDemand{
        let copy=size_of::<Option<WorksheetFutureCandidate>>()+size_of::<Option<WorksheetRevisionFuture>>()+size_of::<Option<Arc<Mutex<RevisionPollTurn>>>>()+size_of::<Option<WorksheetRevisionAuthority>>()+size_of::<Option<Self>>()+size_of::<bool>();
        RetirementDemand{copy_bytes:copy,depth:1,..Default::default()}
    }
    /// 🎟️ Moves the sealed future, exact control alias and authority into a paid driver slot.
    pub fn receive(candidate:&mut Option<WorksheetFutureCandidate>,control:&mut Option<Arc<Mutex<RevisionPollTurn>>>,authority:&mut Option<WorksheetRevisionAuthority>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        Self::transfer(candidate,control,authority,output,cx,false)
    }
    /// ♻️ Receives the sealed owners on their original retirement source for closing.
    pub fn receive_for_close(candidate:&mut Option<WorksheetFutureCandidate>,control:&mut Option<Arc<Mutex<RevisionPollTurn>>>,authority:&mut Option<WorksheetRevisionAuthority>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        Self::transfer(candidate,control,authority,output,cx,true)
    }
    fn transfer(candidate:&mut Option<WorksheetFutureCandidate>,control:&mut Option<Arc<Mutex<RevisionPollTurn>>>,authority:&mut Option<WorksheetRevisionAuthority>,output:&mut Option<Self>,cx:&mut StepContext<'_>,closing:bool)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if closing&&!cx.original_retirement_active(){return Err(ValueError::invariant("worksheet revision handoff needs original retirement").into());}
        if output.is_some(){return Err(ValueError::invariant("worksheet revision driver slot occupied").into());}
        let candidate_ref=candidate.as_ref().ok_or_else(||ValueError::invariant("worksheet future candidate absent"))?;
        let future=candidate_ref.future.as_ref().ok_or_else(||ValueError::invariant("worksheet future already transferred"))?;
        let control_ref=control.as_ref().ok_or_else(||ValueError::invariant("worksheet control alias absent"))?;
        let authority_ref=authority.as_ref().ok_or_else(||ValueError::invariant("worksheet revision authority absent"))?;
        if !authority_ref.binding.matches(cx)||candidate_ref.binding!=authority_ref.binding||candidate_ref.lease!=authority_ref.lease||
            candidate_ref.cursor==0||candidate_ref.control!=Arc::as_ptr(control_ref) as usize||std::alloc::Layout::for_value(future.as_ref().get_ref())!=candidate_ref.layout{
            return Err(ValueError::invariant("worksheet revision candidate source changed").into());
        }
        let demand=Self::receive_demand();let copy=demand.copy_bytes;
        if if closing{cx.retirement_should_yield()}else{cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()==0}{return Ok(false);}
        if closing{if !cx.admit_work_step(demand)?{return Ok(false);}}else if !cx.retained_work_can_enter(demand){return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            let input=candidate.as_mut().expect("checked future candidate");
            let future=input.future.take().expect("checked future");
            let alias=control.take().expect("checked control");
            let bound=authority.take().expect("checked authority");
            match Self::from_admitted(future,input.layout,input.cursor,input.control,input.lease,input.binding,alias,bound){
                Ok(mut driver)=>{driver.settled=false;*output=Some(driver);drop(candidate.take());}
                Err((error,future,alias,bound))=>{*input.future=Some(future);*control=Some(alias);*authority=Some(bound);return Err(error);}
            }
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()}))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        if let Some(driver)=output.as_mut(){driver.settled=true;}
        Ok(output.is_some())
    }
    /// 🛑 Reports whether the paid original-source close has begun.
    pub fn is_closing(&self)->bool{self.closing}
    /// 🧾 Borrows an effect receipt that must be recovered before another poll.
    pub fn unsettled_receipt(&self)->Option<&WorksheetRevisionReceipt>{self.unsettled.as_ref()}
    fn transport_copy()->usize{
        2*size_of::<Option<WorksheetRevisionReceipt>>()+size_of::<RetirementDemand>()+8*size_of::<bool>()+10*size_of::<usize>()
    }
    fn outer_copy()->usize{size_of::<Option<WorksheetRevisionOutput>>()+size_of::<Box<WorksheetAddressCursor>>()+size_of::<Arc<Mutex<RevisionPollTurn>>>()}
    fn result_copy()->usize{2*size_of::<Option<WorksheetRevisionOutput>>()+2*size_of::<bool>()}
    /// 📏 Quotes the next one-item metadata arm, inner poll or resident-result publication.
    pub fn demand(&self)->Result<RetirementDemand,ValueError>{
        if self.done&&!self.published{return Ok(RetirementDemand{copy_bytes:Self::result_copy(),depth:1,..Default::default()});}
        if self.armed{return Ok(self.pending);}
        let outer=if self.returning{Self::outer_copy()}else{0};
        Ok(RetirementDemand{copy_bytes:Self::transport_copy().checked_add(outer).ok_or_else(||ValueError::invariant("worksheet revision demand overflow"))?,depth:1,..Default::default()})
    }
    /// 🛑 Pays the closing flag without discarding pending copy or release demands.
    pub fn begin_close(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.authority.binding.matches(cx)||!cx.original_retirement_active(){return Err(ValueError::invariant("worksheet revision close source changed").into());}
        if !self.settled||self.unsettled.is_some()||self.arming{return Err(ValueError::invariant("worksheet revision receipt requires recovery").into());}
        if self.closing{return Ok(true);}
        let demand=RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()};
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            self.closing=true;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        Ok(self.closing)
    }
    /// ⏭️ Advances one paid metadata arm, inner poll, or resident-result publication.
    pub fn step(&mut self,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,output:&mut Option<WorksheetRevisionOutput>,cx:&mut StepContext<'_>)->Result<WorksheetRevisionStep,OriginalTurnFailure>{
        self.step_with_authority(Some((generation,revision,owner)),output,cx)
    }
    /// ♻️ Polls the paid closing future using its retained original authority alone.
    pub fn close_step(&mut self,output:&mut Option<WorksheetRevisionOutput>,cx:&mut StepContext<'_>)->Result<WorksheetRevisionStep,OriginalTurnFailure>{
        if !self.closing||!cx.original_retirement_active(){return Err(ValueError::invariant("worksheet revision close needs original retirement").into());}
        self.step_with_authority(None,output,cx)
    }
    fn step_with_authority(&mut self,source:Option<(u64,[u8;32],&Arc<XlsxSnapshot>)>,output:&mut Option<WorksheetRevisionOutput>,cx:&mut StepContext<'_>)->Result<WorksheetRevisionStep,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.authority.binding.matches(cx){return Err(ValueError::invariant("worksheet revision original source changed").into());}
        if !self.settled||self.unsettled.is_some()||self.arming{return Err(ValueError::invariant("worksheet revision receipt requires recovery").into());}
        if self.published{return Ok(WorksheetRevisionStep::Complete);}
        if !self.closing&&(cx.is_cancelled()||!source.is_some_and(|(generation,revision,owner)|self.authority.matches(generation,revision,owner,cx))){return Ok(WorksheetRevisionStep::CloseRequired);}
        if output.is_some(){return Err(ValueError::invariant("worksheet revision output occupied").into());}
        if self.closing&&!cx.original_retirement_active(){return Err(ValueError::invariant("worksheet revision needs original retirement").into());}
        if if self.closing{cx.retirement_should_yield()}else{cx.should_yield()}{return Ok(WorksheetRevisionStep::Waiting);}
        let demand=self.demand()?;
        if !cx.admit_work_step(demand)?{return Ok(WorksheetRevisionStep::Waiting);}
        let grant=cx.retained_grant();
        if self.done{
            let (cursor,source,control,_)=self.resident.as_ref().ok_or_else(||ValueError::invariant("worksheet revision resident missing"))?;
            if std::ptr::from_ref(cursor.as_ref()) as usize!=self.cursor||source.lease()!=Some(self.authority.lease)||source.snapshot() as *const XlsxSnapshot as usize!=self.authority.owner||!Arc::ptr_eq(control,&self.control){
                return Err(ValueError::invariant("worksheet revision returned different owners").into());
            }
            let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
                if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
                *output=self.resident.take();self.arming=true;
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
            })? else{return Ok(WorksheetRevisionStep::Waiting);};
            receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
            if self.arming{self.arming=false;self.published=true;}
            return Ok(if self.published{WorksheetRevisionStep::Complete}else{WorksheetRevisionStep::Waiting});
        }
        if !self.armed{
            let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
                if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
                self.arming=true;
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
            })? else{return Ok(WorksheetRevisionStep::Waiting);};
            receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
            if self.arming{self.arming=false;self.armed=true;}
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
            let receipt=WorksheetRevisionReceipt{work:turn.work,copied:turn.copied,reserved:turn.reserved,released:turn.released,allocation,next,next_returning,ready};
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
    /// 📤 Transfers completed future and control owners on their original retirement turn.
    pub fn take_parts(&mut self,returned:&Option<WorksheetRevisionOutput>,output:&mut Option<WorksheetRevisionOwners>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.authority.binding.matches(cx)||!cx.original_retirement_active(){return Err(ValueError::invariant("worksheet revision owner return source changed").into());}
        if output.is_some(){return Err(ValueError::invariant("worksheet revision owners slot occupied").into());}
        if !self.done||!self.published||self.resident.is_some()||self.unsettled.is_some()||self.arming||returned.is_none()||self.taken{return Ok(false);}
        let (cursor,source,control,_)=returned.as_ref().expect("validated worksheet result");
        if std::ptr::from_ref(cursor.as_ref()) as usize!=self.cursor||source.lease()!=Some(self.authority.lease)||source.snapshot() as *const XlsxSnapshot as usize!=self.authority.owner||!Arc::ptr_eq(control,&self.control){
            return Err(ValueError::invariant("worksheet revision returned different owners").into());
        }
        let copy=size_of::<WorksheetRevisionFuture>()+size_of::<Arc<Mutex<RevisionPollTurn>>>()+size_of::<Option<WorksheetRevisionOwners>>()+size_of::<bool>();
        let demand=RetirementDemand{copy_bytes:copy,depth:1,..Default::default()};
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            let future=unsafe{ManuallyDrop::take(&mut self.future)};
            let control=unsafe{ManuallyDrop::take(&mut self.control)};
            *output=Some(WorksheetRevisionOwners{future:ManuallyDrop::new(Some(future)),control:ManuallyDrop::new(Some(control)),authority:self.authority,layout:self.layout,unsettled:None});
            self.taken=true;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()}))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        Ok(self.taken)
    }
}

/// 📦 Preserves the completed future and control until their paid returns.
pub struct WorksheetRevisionOwners{
    future:ManuallyDrop<Option<WorksheetRevisionFuture>>,
    control:ManuallyDrop<Option<Arc<Mutex<RevisionPollTurn>>>>,
    authority:WorksheetRevisionAuthority,
    layout:std::alloc::Layout,
    unsettled:Option<RetainedCloneProgress>,
}
impl Drop for WorksheetRevisionOwners{
    fn drop(&mut self){assert!(std::thread::panicking()||self.future.is_none()&&self.control.is_none()&&self.unsettled.is_none(),"worksheet revision owners need controlled retirement");}
}
impl WorksheetRevisionOwners{
    /// 🧾 Borrows a close receipt awaiting original recovery.
    pub fn unsettled_receipt(&self)->Option<&RetainedCloneProgress>{self.unsettled.as_ref()}
    /// 📍 Reports whether the completed future has been released.
    pub fn future_is_empty(&self)->bool{self.future.is_none()}
    /// 📏 Quotes the exact completed future allocation and its original pointer slot.
    pub fn future_close_demand(&self)->RetirementDemand{
        RetirementDemand{copy_bytes:size_of::<Option<WorksheetRevisionFuture>>()+2*size_of::<Option<RetainedCloneProgress>>(),release_bytes:if self.future.is_some(){self.layout.size()}else{0},depth:1,..Default::default()}
    }
    /// ♻️ Releases only the exact completed future after all original owners have returned.
    pub fn close_future(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.authority.binding.matches(cx)||!cx.original_retirement_active(){return Err(ValueError::invariant("worksheet future close source changed").into());}
        if self.unsettled.is_some(){return Err(ValueError::invariant("worksheet future close receipt requires recovery").into());}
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
    /// 🪢 Returns the remaining control alias for its own shared-allocation retirement.
    pub fn take_control(&mut self,output:&mut Option<Arc<Mutex<RevisionPollTurn>>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.authority.binding.matches(cx)||!cx.original_retirement_active(){return Err(ValueError::invariant("worksheet control return source changed").into());}
        if self.unsettled.is_some(){return Err(ValueError::invariant("worksheet owner receipt requires recovery").into());}
        if self.future.is_some(){return Ok(false);}
        if output.is_some(){return Err(ValueError::invariant("worksheet control output occupied").into());}
        if self.control.is_none(){return Ok(true);}
        let copy=2*size_of::<Option<Arc<Mutex<RevisionPollTurn>>>>()+2*size_of::<Option<RetainedCloneProgress>>();
        let demand=RetirementDemand{copy_bytes:copy,depth:1,..Default::default()};
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|->Result<RetainedCloneStep,ValueError>{
            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
            *output=self.control.take();
            let progress=RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()};
            self.unsettled=Some(progress);Ok(RetainedCloneStep::Complete(progress))
        })? else{return Ok(false);};
        receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;self.unsettled=None;Ok(self.control.is_none())
    }
    /// ✅ Confirms both original owners have been handed back.
    pub fn is_empty(&self)->bool{self.future.is_none()&&self.control.is_none()&&self.unsettled.is_none()}
}
