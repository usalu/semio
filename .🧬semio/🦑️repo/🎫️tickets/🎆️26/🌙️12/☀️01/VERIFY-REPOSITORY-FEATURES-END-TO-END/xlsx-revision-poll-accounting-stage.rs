//! 🧮 StepContext-bound polling of the captured original revision future.
use super::{ArtifactApp,ArtifactCommandInputs,OriginalTurnFailure,RetainedCloneProgress,RetirementDemand,StepContext,ValueError,ValueRefusalKind,XlsxSnapshot,RevisionHashStream};
use super::typed::{RevisionTurnBinding,StoreRevisionSource};
use super::future::RevisionPollTurn;
use std::{future::Future,mem::size_of,pin::Pin,sync::{Arc,Mutex},task::{Context,Poll,Waker}};

/// 📦 A completed original source, exact path owner and revision outcome.
pub type RevisionOutput=(StoreRevisionSource,Arc<[usize]>,Result<RevisionHashStream,&'static str>);
/// 🧷 The future itself remains owned after completion until separately retired.
pub type RevisionFuture=Pin<Box<dyn Future<Output=RevisionOutput>+Send>>;

/// 🚦 Host observation separates scheduler waiting, real inner work and returned custody.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RevisionPollStep {Waiting,Progress,CloseRequired,Complete}

/// 🧾 Preserves observed poll effects until the original caller settles or recovers them.
#[derive(Clone,Copy)]
pub struct RevisionPollReceipt {pub work:usize,pub copied:usize,pub reserved:usize,pub released:usize,pub next:RetirementDemand,pub ready:bool}

/// 🎟️ Retains the exact previously reported physical demand without carrying a StepContext.
pub struct RevisionPollDriver {future:RevisionFuture,turns:Arc<Mutex<RevisionPollTurn>>,binding:RevisionTurnBinding,pending:RetirementDemand,closing:bool,done:bool,unsettled:Option<RevisionPollReceipt>}

impl RevisionPollDriver {
    /// 🌱 Takes pre-admitted future, private turn control and original read binding.
    pub fn from_prepared(future:RevisionFuture,turns:Arc<Mutex<RevisionPollTurn>>,binding:RevisionTurnBinding)->Self {
        Self{future,turns,binding,pending:RetirementDemand{depth:1,..Default::default()},closing:false,done:false,unsettled:None}
    }
    /// 🧾 Reports an observed poll awaiting original-source receipt recovery.
    pub fn has_unsettled_receipt(&self)->bool {self.unsettled.is_some()}
    /// 📋 Borrows the unresolved receipt without changing its original custody.
    pub fn unsettled_receipt(&self)->Option<&RevisionPollReceipt> {self.unsettled.as_ref()}
    /// 📏 Reserves room for immediate output even when the future returns before reporting a demand.
    pub fn work_demand(&self)->Result<RetirementDemand,ValueError> {
        Ok(RetirementDemand{copy_bytes:self.pending.copy_bytes.checked_add(size_of::<Option<RevisionOutput>>()).ok_or_else(||ValueError::invariant("revision output copy demand overflow"))?,capacity_bytes:self.pending.capacity_bytes,release_bytes:self.pending.release_bytes,depth:1})
    }
    /// 🛑 Requests cancellation; original custody remains inside the future until a funded close poll.
    pub fn begin_close(&mut self){self.closing=true;self.pending=RetirementDemand{depth:1,..Default::default()};}
    /// ⏭ Performs one original-source effect and settles same-turn output and physical receipts.
    pub fn step<A:ArtifactApp<Snapshot=XlsxSnapshot>>(&mut self,input:&ArtifactCommandInputs<'_,A>,cx:&mut StepContext<'_>,output:&mut Option<RevisionOutput>)->Result<RevisionPollStep,OriginalTurnFailure> {
        if self.unsettled.is_some(){return Err(ValueError::invariant("revision poll receipt requires recovery").into());}
        if self.done{return Ok(RevisionPollStep::Complete);}
        if !self.closing && (cx.is_cancelled() || !self.binding.matches(input)) {return Ok(RevisionPollStep::CloseRequired);}
        if output.is_some(){return Err(ValueError::invariant("revision output slot is occupied").into());}
        if self.closing && !cx.original_retirement_active(){return Err(ValueError::invariant("revision close requires original retirement").into());}
        if if self.closing {cx.retirement_should_yield()} else {cx.should_yield()} {return Ok(RevisionPollStep::Waiting);}
        let demand=self.work_demand()?;if !cx.admit_work_step(demand)? {return Ok(RevisionPollStep::Waiting);}
        if cx.retained_grant().maximum_items<2 {
            if cx.original_source_total_grant().maximum_items<2 {return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"revision poll requires two retained items").into());}
            return Ok(RevisionPollStep::Waiting);
        }
        let grant=cx.retained_grant();let pending=self.pending;let closing=self.closing;
        let Some((receipt,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{
            if !effect.performed(1)? {return Ok(false);}
            {
                let mut turn=self.turns.try_lock().map_err(|_|ValueError::invariant("revision turn is not exclusively owned"))?;
                turn.work=0;turn.copied=0;turn.reserved=0;turn.released=0;turn.copy_required=0;turn.capacity_required=0;turn.release_required=0;
                turn.funded=true;turn.cancel=closing;turn.copy_bytes=pending.copy_bytes;turn.capacity_bytes=pending.capacity_bytes;turn.release_bytes=pending.release_bytes;
            }
            let mut context=Context::from_waker(Waker::noop());
            let ready=match self.future.as_mut().poll(&mut context) {Poll::Ready(value)=>{*output=Some(value);self.done=true;true},Poll::Pending=>false};
            let turn=self.turns.try_lock().map_err(|_|ValueError::invariant("revision receipt is not exclusively owned"))?;
            let next=if turn.work==0 {RetirementDemand{copy_bytes:turn.copy_required,capacity_bytes:turn.capacity_required,release_bytes:turn.release_required,depth:1}} else {RetirementDemand{depth:1,..Default::default()}};
            self.unsettled=Some(RevisionPollReceipt{work:turn.work,copied:turn.copied,reserved:turn.reserved,released:turn.released,next,ready});Ok(true)
        })? else {return Ok(RevisionPollStep::Waiting);};
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
        if !receipt? {return Ok(RevisionPollStep::Waiting);}
        let RevisionPollReceipt{work,copied,reserved,released,next,ready}=self.unsettled.ok_or_else(||ValueError::invariant("revision poll receipt missing"))?;
        self.pending=next;
        if work>1 || copied>pending.copy_bytes || reserved>pending.capacity_bytes || released>pending.release_bytes {return Err(ValueError::invariant("revision future exceeded its admitted poll").into());}
        let physical=usize::from(copied!=0||reserved!=0||released!=0);let outer=usize::from(ready);
        let progress=RetainedCloneProgress{copied_items:physical+outer,copied_bytes:copied.checked_add(if ready {size_of::<Option<RevisionOutput>>()} else {0}).ok_or_else(||ValueError::invariant("revision receipt overflow"))?,retained_capacity_bytes:reserved,released_bytes:released};
        if progress.copied_items!=0 {cx.consume_retained(progress)?;}
        self.unsettled=None;
        if ready {return Ok(RevisionPollStep::Complete);}
        Ok(if work==0 {RevisionPollStep::Waiting} else {RevisionPollStep::Progress})
    }
    /// 📦 Returns completed, settled control owners for separately funded retirement.
    pub fn into_parts(self)->Result<(RevisionFuture,Arc<Mutex<RevisionPollTurn>>,RevisionTurnBinding),Self>{
        if !self.done || self.unsettled.is_some(){return Err(self);}
        Ok((self.future,self.turns,self.binding))
    }
}
