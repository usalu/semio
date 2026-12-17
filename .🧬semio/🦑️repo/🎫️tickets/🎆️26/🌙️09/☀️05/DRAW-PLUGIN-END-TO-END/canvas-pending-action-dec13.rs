use semio_framework_async::{Job, Lane, WorkerPool, WorkerSubmitErrorKind};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_job_park::{OriginalOwnedCallerReturn, OriginalOwnedCallerTurn};
use semio_framework_value::retirement::controlled::RetainedOwnerGate;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

type WorkerOutput = (CanvasSourceWorker, Result<(), OriginalTurnFailure>);
/// 📬 Keeps either the exact parked turn and frame or the complete original return.
pub enum CanvasActionSlot {
    Ready { turn: Option<OriginalOwnedCallerTurn>, frame: Option<CanvasSourceWorker> },
    Returned { result: Option<OriginalOwnedCallerReturn<WorkerOutput>>, step: Option<CanvasSourceWorkerStep> },
    Taken,
}
/// 🧺 Shares one persistent action seat with the worker.
pub struct CanvasActionShared {
    slot: RetainedOwnerGate<CanvasActionSlot>,
    cancel: AtomicBool,
    scheduled: AtomicBool,
    recovery_paid: AtomicBool,
}
/// 🚦 Reports one nonblocking action movement.
pub enum CanvasActionStep { Submitted, Busy, NoJob, Rejected(WorkerSubmitErrorKind), Ready, Returned, Taken }
/// 🎛️ Owns a rejected exact worker job until retry or cancellation recovery.
pub struct CanvasPendingAction { shared: Arc<CanvasActionShared>, job: Option<Job>, submit_paid: bool }
impl CanvasPendingAction {
    /// 🌱 Creates an unadmitted fixture candidate; heap and typed movements require an original paid owner before activation.
    pub fn cold(turn: OriginalOwnedCallerTurn, frame: CanvasSourceWorker) -> Self {
        let shared=Arc::new(CanvasActionShared { slot: RetainedOwnerGate::new(CanvasActionSlot::Ready { turn: Some(turn), frame: Some(frame) }), cancel: AtomicBool::new(false), scheduled: AtomicBool::new(false), recovery_paid: AtomicBool::new(false) });
        Self { shared, job: None, submit_paid: false }
    }
    /// 🛑 Requests cancellation without discarding the action or a late return.
    pub fn cancel(&self) { self.shared.cancel.store(true, Ordering::Release); }
    /// 🔧 Re-arms after a consumed job encountered a contended action slot.
    pub fn cold_arm(&mut self) -> bool {
        if self.job.is_some() || self.shared.scheduled.load(Ordering::Acquire) { return false }
        let shared=Arc::clone(&self.shared);
        self.job=Some(Box::new(move || { let _=shared.run_once(); })); true
    }
    /// 📏 Quotes the source slot, queue move and rejection owner of one job admission.
    pub fn submit_copy_bytes() -> Option<usize> {
        std::mem::size_of::<Option<Job>>().checked_mul(2)?.checked_add(std::mem::size_of::<Job>().checked_mul(2)?)?.checked_add(std::mem::size_of::<semio_framework_async::WorkerSubmitError>())
    }
    /// ▶️ Pays one admission before trying the pool; rejection retains its exact boxed job.
    pub fn reserve_submit(&mut self, cx: &mut StepContext<'_>) -> Result<CanvasActionStep, OriginalTurnFailure> {
        if self.job.is_none() { return Ok(CanvasActionStep::NoJob) }
        if self.submit_paid { return Ok(CanvasActionStep::Ready) }
        let bytes=Self::submit_copy_bytes().ok_or_else(|| semio_framework_value::ValueError::invariant("canvas job admission layout overflow"))?;
        let grant=cx.retained_grant();
        if cx.should_yield() || cx.fuel_remaining()==0 || grant.maximum_items==0 || grant.maximum_depth==0 || grant.maximum_copy_bytes<bytes { return Ok(CanvasActionStep::Busy) }
        cx.consume_retained(semio_framework_job::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?; cx.consume_fuel(1);
        self.submit_paid=true; Ok(CanvasActionStep::Ready)
    }
    /// ▶️ Submits the prepaid job after the parent releases its original source borrow.
    pub fn try_submit(&mut self, pool: &WorkerPool) -> CanvasActionStep {
        if !self.submit_paid { return CanvasActionStep::Busy }
        let Some(job)=self.job.take() else { return CanvasActionStep::NoJob };
        self.submit_paid=false;
        self.shared.scheduled.store(true, Ordering::Release);
        match pool.try_submit(Lane::Interactive,job) {
            Ok(()) => CanvasActionStep::Submitted,
            Err(error) => { self.shared.scheduled.store(false, Ordering::Release); let kind=error.kind(); self.job=Some(error.into_job()); CanvasActionStep::Rejected(kind) }
        }
    }
    /// 📏 Quotes the in-place transition of the parked owner into its cancelled return.
    pub fn recovery_copy_bytes() -> Option<usize> {
        std::mem::size_of::<CanvasActionSlot>().checked_mul(2)?.checked_add(std::mem::size_of::<OriginalOwnedCallerTurn>())?.checked_add(std::mem::size_of::<CanvasSourceWorker>())?.checked_add(std::mem::size_of::<OriginalOwnedCallerReturn<WorkerOutput>>())
    }
    /// ♻️ Pays and returns a cancelled rejected action without consuming its still-owned job.
    pub fn reserve_recovery(&self, cx: &mut StepContext<'_>) -> Result<CanvasActionStep, OriginalTurnFailure> {
        if !self.shared.cancel.load(Ordering::Acquire) || self.job.is_none() || self.shared.scheduled.load(Ordering::Acquire) { return Ok(CanvasActionStep::Busy) }
        if self.shared.recovery_paid.load(Ordering::Acquire) { return Ok(CanvasActionStep::Ready) }
        let bytes=Self::recovery_copy_bytes().ok_or_else(|| semio_framework_value::ValueError::invariant("canvas recovery layout overflow"))?;
        let grant=cx.retained_grant();
        if cx.retirement_should_yield() || cx.fuel_remaining()==0 || grant.maximum_items==0 || grant.maximum_depth==0 || grant.maximum_copy_bytes<bytes { return Ok(CanvasActionStep::Busy) }
        cx.consume_retained(semio_framework_job::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?; cx.consume_fuel(1);
        self.shared.recovery_paid.store(true, Ordering::Release); Ok(CanvasActionStep::Ready)
    }
    /// ♻️ Executes the prepaid cancellation after the parent has released its source borrow.
    pub fn try_recover_rejected(&self) -> CanvasActionStep {
        if !self.shared.recovery_paid.load(Ordering::Acquire) || !self.shared.cancel.load(Ordering::Acquire) || self.job.is_none() || self.shared.scheduled.load(Ordering::Acquire) { return CanvasActionStep::Busy }
        let _=self.shared.run_once();
        let step=self.inspect();
        if matches!(step, CanvasActionStep::Returned) { self.shared.recovery_paid.store(false, Ordering::Release); }
        step
    }
    /// 🔎 Observes the seat without waiting for a worker or moving its original owner.
    pub fn inspect(&self) -> CanvasActionStep {
        let Ok(slot)=self.shared.slot.try_lock() else { return CanvasActionStep::Busy };
        match &*slot { CanvasActionSlot::Ready { .. } => CanvasActionStep::Ready, CanvasActionSlot::Returned { .. } => CanvasActionStep::Returned, CanvasActionSlot::Taken => CanvasActionStep::Taken }
    }
    /// 📏 Quotes source and destination for both original return and worker outcome.
    pub fn return_copy_bytes() -> Option<usize> {
        std::mem::size_of::<Option<OriginalOwnedCallerReturn<WorkerOutput>>>().checked_mul(2)?.checked_add(std::mem::size_of::<Option<CanvasSourceWorkerStep>>().checked_mul(2)?)
    }
    /// 📤 Moves both originals only after exact layout and work admission.
    pub fn try_take(&self, destination: &mut Option<OriginalOwnedCallerReturn<WorkerOutput>>, step_out: &mut Option<CanvasSourceWorkerStep>, cx: &mut StepContext<'_>) -> Result<CanvasActionStep, OriginalTurnFailure> {
        let Ok(mut slot)=self.shared.slot.try_lock() else { return Ok(CanvasActionStep::Busy) };
        if destination.is_some() || step_out.is_some() { return Ok(CanvasActionStep::Busy) }
        match &mut *slot {
            CanvasActionSlot::Ready { .. } => Ok(CanvasActionStep::Ready),
            CanvasActionSlot::Taken => Ok(CanvasActionStep::Taken),
            CanvasActionSlot::Returned { result, step } => {
                let bytes=Self::return_copy_bytes().ok_or_else(|| semio_framework_value::ValueError::invariant("canvas action return layout overflow"))?;
                let grant=cx.retained_grant();
                if cx.retirement_should_yield() || cx.fuel_remaining()==0 || grant.maximum_items==0 || grant.maximum_depth==0 || grant.maximum_copy_bytes<bytes { return Ok(CanvasActionStep::Busy) }
                cx.consume_retained(semio_framework_job::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?; cx.consume_fuel(1);
                *destination=result.take(); *step_out=step.take(); *slot=CanvasActionSlot::Taken; Ok(CanvasActionStep::Returned)
            }
        }
    }
    #[cfg(test)] pub fn test_shared(&self) -> Arc<CanvasActionShared> { Arc::clone(&self.shared) }
    #[cfg(test)] pub fn is_scheduled(&self) -> bool { self.shared.scheduled.load(Ordering::Acquire) }
    #[cfg(test)] pub fn pending_job_address(&self) -> Option<usize> { self.job.as_ref().map(|job| (&**job as *const dyn FnOnce() as *const ()) as usize) }
}
impl CanvasActionShared {
    /// 📏 Quotes the original turn, frame and destination seed layouts.
    pub fn seed_copy_bytes()->Option<usize>{std::mem::size_of::<Option<OriginalOwnedCallerTurn>>().checked_add(std::mem::size_of::<Option<CanvasSourceWorker>>())?.checked_add(std::mem::size_of::<Self>())?.checked_add(std::mem::size_of::<Option<Self>>())}
    /// 🎫 Moves the exact turn and frame only after the seed representation is funded.
    pub fn try_seed(turn:&mut Option<OriginalOwnedCallerTurn>,frame:&mut Option<CanvasSourceWorker>,out:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if out.is_some(){return Err(semio_framework_value::ValueError::invariant("canvas seed destination occupied").into())}if turn.is_none()||frame.is_none(){return Err(semio_framework_value::ValueError::invariant("canvas seed originals missing").into())}let bytes=Self::seed_copy_bytes().ok_or_else(||semio_framework_value::ValueError::invariant("canvas seed layout overflow"))?;let grant=cx.retained_grant();if cx.should_yield()||cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(false)}cx.consume_retained(semio_framework_job::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);*out=Some(Self::seed(turn.take().expect("funded turn"),frame.take().expect("funded frame")));Ok(true)}
    /// 🌱 Retains the exact parked turn and frame before shared backing admission.
    pub fn seed(turn: OriginalOwnedCallerTurn, frame: CanvasSourceWorker) -> Self {
        Self { slot: RetainedOwnerGate::new(CanvasActionSlot::Ready { turn: Some(turn), frame: Some(frame) }), cancel: AtomicBool::new(false), scheduled: AtomicBool::new(false), recovery_paid: AtomicBool::new(false) }
    }
    /// 🛑 Requests the cancellation-only worker path.
    pub fn cancel_seed(&self) { self.cancel.store(true, Ordering::Release); }
    /// ▶️ Executes one in-place candidate turn after the original caller borrow is released.
    pub fn execute_seed(&self) -> bool { self.run_once() }
    /// 🎫 Marks one fixed-hook request before it can reach the worker.
    pub fn mark_scheduled(&self)->bool{self.scheduled.compare_exchange(false,true,Ordering::AcqRel,Ordering::Acquire).is_ok()}
    /// 🔓 Restores the request slot when admission does not occur.
    pub fn clear_scheduled(&self){self.scheduled.store(false,Ordering::Release)}
    /// 🔎 Prevents a caller source borrow while the fixed-hook worker may run.
    pub fn is_scheduled(&self)->bool{self.scheduled.load(Ordering::Acquire)}
    /// 🔎 Observes a return without borrowing the original source or changing the slot.
    pub fn inspect_seed(&self) -> CanvasActionStep { let Ok(slot)=self.slot.try_lock() else{return CanvasActionStep::Busy};match &*slot {CanvasActionSlot::Ready{..}=>CanvasActionStep::Ready,CanvasActionSlot::Returned{..}=>CanvasActionStep::Returned,CanvasActionSlot::Taken=>CanvasActionStep::Taken} }
    /// 📤 Transfers the complete result and outcome after the exact typed move is funded.
    pub fn take_seed(&self, destination: &mut Option<OriginalOwnedCallerReturn<WorkerOutput>>, step_out: &mut Option<CanvasSourceWorkerStep>, cx: &mut StepContext<'_>) -> Result<CanvasActionStep, OriginalTurnFailure> {
        let Ok(mut slot)=self.slot.try_lock() else { return Ok(CanvasActionStep::Busy) };
        if destination.is_some() || step_out.is_some() { return Ok(CanvasActionStep::Busy) }
        match &mut *slot {
            CanvasActionSlot::Ready { .. } => Ok(CanvasActionStep::Ready),
            CanvasActionSlot::Taken => Ok(CanvasActionStep::Taken),
            CanvasActionSlot::Returned { result, step } => {
                let bytes=CanvasPendingAction::return_copy_bytes().ok_or_else(|| semio_framework_value::ValueError::invariant("canvas action return layout overflow"))?;
                let grant=cx.retained_grant();
                if cx.retirement_should_yield() || cx.fuel_remaining()==0 || grant.maximum_items==0 || grant.maximum_depth==0 || grant.maximum_copy_bytes<bytes { return Ok(CanvasActionStep::Busy) }
                cx.consume_retained(semio_framework_job::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?; cx.consume_fuel(1);
                *destination=result.take(); *step_out=step.take(); *slot=CanvasActionSlot::Taken; Ok(CanvasActionStep::Returned)
            }
        }
    }

    #[cfg(test)] pub fn test_lock(&self) -> impl Drop + '_ { self.slot.try_lock().expect("test action idle") }
    fn run_once(&self) -> bool {
        let Ok(mut slot)=self.slot.try_lock() else { self.scheduled.store(false, Ordering::Release); return false };
        if let CanvasActionSlot::Ready { turn, frame } = &mut *slot {
            let (Some(turn),Some(frame))=(turn.take(),frame.take()) else { self.scheduled.store(false, Ordering::Release); return false };
            let cancelled=self.cancel.load(Ordering::Acquire);
            let mut step=None;
            let result=turn.execute_owned(frame,|frame: &mut CanvasSourceWorker,cx: &mut StepContext<'_>,_| {
                if cancelled || cx.is_cancelled() { return Ok(()) }
                let grant=cx.retained_grant();
                step=Some(frame.allocate_and_install(cx,grant)?);
                Ok(())
            });
            *slot=CanvasActionSlot::Returned { result: Some(result), step };
        }
        self.scheduled.store(false, Ordering::Release); true
    }
}
