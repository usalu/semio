//! 🧵 Owned live worksheet revision and original-source turn accounting.
use semio_plugin::ArtifactApp;
use semio_plugin::retained_command::ArtifactCommandInputs;
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::RetainedCloneProgress;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxSnapshot,vocabulary::revision::RevisionPollTurn};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::WorksheetAddressCursor;
use super::phase14_adapter::Phase14Source;
use super::phase14_cut::CutSource;
use std::{future::Future,mem::size_of,pin::Pin,sync::{Arc,Mutex,Weak},task::{Context,Poll,Waker}};

/// 📦 Returns the very same worksheet cursor and Store source after the pinned revision.
pub type WorksheetRevisionOutput=(Box<WorksheetAddressCursor>,Phase14Source,Arc<Mutex<RevisionPollTurn>>,Result<(),&'static str>);
/// 🧷 Holds the cursor and read together without self-referential structs.
pub type WorksheetRevisionFuture=Pin<Box<dyn Future<Output=WorksheetRevisionOutput>+Send>>;

/// 🧵 Runs the live cursor method while retaining the original cursor and source.
pub async fn owned_worksheet_revision(
    cursor:Box<WorksheetAddressCursor>,source:Phase14Source,turns:Arc<Mutex<RevisionPollTurn>>
)->WorksheetRevisionOutput {
    let (cursor,source,result)=cursor.into_retained_revision(source,|source:&Phase14Source|source.snapshot(),turns.as_ref(),|source:&Phase14Source|source.current()).await;
    (cursor,source,turns,result)
}

/// 🔐 Rechecks the original command's source owner and immutable operation each turn.
pub struct WorksheetRevisionBinding {owner:Option<Weak<XlsxSnapshot>>,generation:u64,revision:[u8;32]}
impl WorksheetRevisionBinding {
    /// 🎫 Captures only a prepared and current source. Weak-owner transfer must be prepaid.
    fn from_prepared<A:ArtifactApp<Snapshot=XlsxSnapshot>>(source:&Phase14Source,input:&ArtifactCommandInputs<'_,A>)->Result<Self,ValueError>{
        if !source.matches(input){return Err(ValueError::invariant("worksheet revision source changed"));}
        let owner=input.snapshot_owner.ok_or_else(||ValueError::invariant("worksheet revision owner absent"))?;
        Ok(Self{owner:Some(Arc::downgrade(owner)),generation:input.operation.generation,revision:input.operation.canonical_base_revision})
    }
    /// 🎟️ Pays the weak-owner and binding slot transfer on the original source turn.
    pub fn capture_metered<A:ArtifactApp<Snapshot=XlsxSnapshot>>(source:&Phase14Source,input:&ArtifactCommandInputs<'_,A>,cx:&mut StepContext<'_>,output:&mut Option<Self>)->Result<bool,OriginalTurnFailure>{
        if output.is_some(){return Err(ValueError::invariant("worksheet revision binding slot occupied").into());}
        if !source.matches(input){return Err(ValueError::invariant("worksheet revision binding source changed").into());}
        let demand=RetirementDemand{copy_bytes:size_of::<Weak<XlsxSnapshot>>()+size_of::<Option<Self>>(),depth:1,..Default::default()};
        if !super::phase14_handoff::admit(cx,demand,false)?{return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{
            if !effect.performed(1)?{return Ok(false);}
            *output=Some(Self::from_prepared(source,input)?);Ok(true)
        })? else{return Ok(false);};
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));result.map_err(Into::into)
    }
    /// ♻️ Returns the exact weak alias while its actual source parent is held.
    pub fn close_weak(&mut self,owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.with_original_native_weak_parent(owner,|cx|cx.return_original_native_weak(&mut self.owner)).map(|result|result.is_some())
    }
    fn matches<A:ArtifactApp<Snapshot=XlsxSnapshot>>(&self,input:&ArtifactCommandInputs<'_,A>)->bool {
        self.generation==input.operation.generation&&self.revision==input.operation.canonical_base_revision&&
        self.owner.as_ref().is_some_and(|weak|std::ptr::eq(weak.as_ptr(),input.snapshot)&&input.snapshot_owner.is_some_and(|owner|std::ptr::eq(Arc::as_ptr(owner),weak.as_ptr())))
    }
}

/// 🚦 Distinguishes waiting, paid work, closing and returned ownership.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetRevisionStep {Waiting,Progress,CloseRequired,Complete}

/// 🧾 Keeps actual effects recoverable if settlement fails.
#[derive(Clone,Copy)]
pub struct WorksheetRevisionReceipt {pub work:usize,pub copied:usize,pub reserved:usize,pub released:usize,pub next:RetirementDemand,pub next_returning:bool,pub allocation:Option<usize>,pub ready:bool}

/// 🎟️ Drives one owned cursor/source future under the original Store issuer.
pub struct WorksheetRevisionDriver {
    future:WorksheetRevisionFuture,layout:std::alloc::Layout,turns:Arc<Mutex<RevisionPollTurn>>,binding:WorksheetRevisionBinding,
    pending:RetirementDemand,returning:bool,closing:bool,done:bool,unsettled:Option<WorksheetRevisionReceipt>,
}
impl WorksheetRevisionDriver {
    /// 🌱 Takes a separately funded pinned future, control owner and source binding.
    pub fn from_prepared(future:WorksheetRevisionFuture,layout:std::alloc::Layout,turns:Arc<Mutex<RevisionPollTurn>>,binding:WorksheetRevisionBinding)->Result<Self,ValueError>{
        if std::alloc::Layout::for_value(future.as_ref().get_ref())!=layout{return Err(ValueError::invariant("worksheet future allocation layout differs"));}
        Ok(Self{future,layout,turns,binding,pending:RetirementDemand{depth:1,..Default::default()},returning:false,closing:false,done:false,unsettled:None})
    }
    pub fn unsettled_receipt(&self)->Option<&WorksheetRevisionReceipt>{self.unsettled.as_ref()}
    fn outer_copy()->usize{size_of::<Box<WorksheetAddressCursor>>()+size_of::<Option<WorksheetRevisionOutput>>()}
    /// 📏 Quotes the outer result only after the live future announces a return.
    pub fn work_demand(&self)->Result<RetirementDemand,ValueError>{
        let outer=if self.returning{Self::outer_copy()}else{0};
        Ok(RetirementDemand{copy_bytes:self.pending.copy_bytes.checked_add(outer).ok_or_else(||ValueError::invariant("worksheet revision quote overflow"))?,capacity_bytes:self.pending.capacity_bytes,release_bytes:self.pending.release_bytes,depth:1})
    }
    /// 🛑 Requests a paid close without discarding pending copy or return demands.
    pub fn begin_close(&mut self){self.closing=true;}
    /// ⏭️ Advances one admitted original-source poll and preserves same-turn ownership.
    pub fn step<A:ArtifactApp<Snapshot=XlsxSnapshot>>(&mut self,input:&ArtifactCommandInputs<'_,A>,cx:&mut StepContext<'_>,output:&mut Option<WorksheetRevisionOutput>)->Result<WorksheetRevisionStep,OriginalTurnFailure>{
        if self.unsettled.is_some(){return Err(ValueError::invariant("worksheet revision receipt requires recovery").into());}
        if self.done{return Ok(WorksheetRevisionStep::Complete);}
        if !self.closing && (cx.is_cancelled()||!self.binding.matches(input)){return Ok(WorksheetRevisionStep::CloseRequired);}
        if output.is_some(){return Err(ValueError::invariant("worksheet revision result slot occupied").into());}
        if self.closing&&!cx.original_retirement_active(){return Err(ValueError::invariant("worksheet revision close requires original retirement").into());}
        if if self.closing{cx.retirement_should_yield()}else{cx.should_yield()}{return Ok(WorksheetRevisionStep::Waiting);}
        let demand=self.work_demand()?;if !cx.admit_work_step(demand)?{return Ok(WorksheetRevisionStep::Waiting);}
        if cx.retained_grant().maximum_items<2 {
            if cx.original_source_total_grant().maximum_items<2{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"worksheet revision needs two retained items").into());}
            return Ok(WorksheetRevisionStep::Waiting);
        }
        let grant=cx.retained_grant();let pending=self.pending;let closing=self.closing;let returning=self.returning;
        let Some((effect_result,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{
            if !effect.performed(1)?{return Ok(false);}
            {let mut turn=self.turns.try_lock().map_err(|_|ValueError::invariant("worksheet revision turn already lent"))?;
                turn.work=0;turn.copied=0;turn.reserved=0;turn.released=0;turn.copy_required=0;turn.capacity_required=0;turn.release_required=0;
                turn.funded=true;turn.cancel=closing;turn.copy_bytes=pending.copy_bytes;turn.capacity_bytes=pending.capacity_bytes;turn.release_bytes=pending.release_bytes;}
            let mut context=Context::from_waker(Waker::noop());
            let ready=match self.future.as_mut().poll(&mut context){Poll::Ready(value)=>{*output=Some(value);self.done=true;true},Poll::Pending=>false};
            let turn=self.turns.try_lock().map_err(|_|ValueError::invariant("worksheet revision receipt already lent"))?;
            let allocation=turn.page_allocation;
            if let Some(actual)=allocation {
                if effect.actual().is_some(){return Err(ValueError::invariant("worksheet revision allocation marker occupied"));}
                *effect.actual()=Some(actual);
            }
            let next_returning=turn.return_copy_bytes!=0;
            let next=if next_returning {
                RetirementDemand{copy_bytes:turn.return_copy_bytes.max(turn.copy_required),capacity_bytes:turn.capacity_required,release_bytes:turn.release_required,depth:1}
            }else if turn.work==0{
                RetirementDemand{copy_bytes:turn.copy_required,capacity_bytes:turn.capacity_required,release_bytes:turn.release_required,depth:1}
            }else{RetirementDemand{depth:1,..Default::default()}};
            self.unsettled=Some(WorksheetRevisionReceipt{work:turn.work,copied:turn.copied,reserved:turn.reserved,released:turn.released,next,next_returning,allocation,ready});
            if ready&&!returning{return Err(ValueError::invariant("worksheet revision returned before announcing output"));}
            Ok(true)
        })? else {return Ok(WorksheetRevisionStep::Waiting);};
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
        if !effect_result?{return Ok(WorksheetRevisionStep::Waiting);}
        let receipt=self.unsettled.ok_or_else(||ValueError::invariant("worksheet revision receipt missing"))?;
        self.pending=receipt.next;self.returning=receipt.next_returning;
        if receipt.work>1||receipt.copied>pending.copy_bytes||receipt.reserved>pending.capacity_bytes||receipt.released>pending.release_bytes{return Err(ValueError::invariant("worksheet revision exceeded admitted poll").into());}
        let physical=usize::from(receipt.copied!=0||receipt.reserved!=0||receipt.released!=0);
        let progress=RetainedCloneProgress{copied_items:physical+usize::from(receipt.ready),copied_bytes:receipt.copied.checked_add(if receipt.ready{Self::outer_copy()}else{0}).ok_or_else(||ValueError::invariant("worksheet revision receipt overflow"))?,retained_capacity_bytes:receipt.reserved,released_bytes:receipt.released};
        if progress.copied_items!=0{cx.consume_retained(progress)?;}
        self.unsettled=None;
        Ok(if receipt.ready{WorksheetRevisionStep::Complete}else if receipt.work==0{WorksheetRevisionStep::Waiting}else{WorksheetRevisionStep::Progress})
    }
    /// 📦 Keeps the finished allocation sealed while its returned owners remain in the output slot.
    pub fn into_parts(self,returned:&Option<WorksheetRevisionOutput>)->Result<(CompletedWorksheetFuture,Arc<Mutex<RevisionPollTurn>>,WorksheetRevisionBinding),Self>{
        if !self.done||self.unsettled.is_some()||returned.is_none(){return Err(self);}
        Ok((CompletedWorksheetFuture{future:Some(self.future),layout:self.layout},self.turns,self.binding))
    }
}

/// ♻️ Releases only the exact completed future allocation recorded at birth.
pub struct CompletedWorksheetFuture{future:Option<WorksheetRevisionFuture>,layout:std::alloc::Layout}
impl Drop for CompletedWorksheetFuture{
    fn drop(&mut self){assert!(std::thread::panicking()||self.future.is_none(),"completed worksheet future requires controlled retirement");}
}
impl CompletedWorksheetFuture{
    /// 📏 Quotes the original allocator extent and the option-owner transfer.
    pub fn close_demand(&self)->RetirementDemand{
        RetirementDemand{copy_bytes:size_of::<Option<WorksheetRevisionFuture>>(),release_bytes:if self.future.is_some(){self.layout.size()}else{0},depth:1,..Default::default()}
    }
    /// 🎟️ Drops the completed producer only after its original retirement grant is charged.
    pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let Some(future)=self.future.as_ref() else{return Ok(true);};
        if std::alloc::Layout::for_value(future.as_ref().get_ref())!=self.layout{return Err(ValueError::invariant("completed worksheet future layout changed").into());}
        if !cx.original_retirement_active(){return Err(ValueError::invariant("worksheet future close needs original retirement").into());}
        let demand=self.close_demand();
        if cx.retirement_should_yield()||!cx.admit_work_step(demand)?{return Ok(false);}
        cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()})?;
        let grant=cx.retained_grant();
        let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{
            if !effect.performed(1)?{return Ok(false);}
            drop(self.future.take());
            Ok(true)
        })? else{return Ok(false);};
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
        result.map_err(Into::into)
    }
}
