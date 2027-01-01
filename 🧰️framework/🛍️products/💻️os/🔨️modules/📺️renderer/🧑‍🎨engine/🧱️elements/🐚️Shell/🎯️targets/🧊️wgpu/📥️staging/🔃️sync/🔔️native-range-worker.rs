//! 🔔️ Drives authorized range I/O on bounded renderer maintenance slots.
use super::{ShellNativeRangeAuthorization, ShellNativeRangeIo, ShellNativeRangeRevalidated, ShellNativeRangeRevalidation, ShellNativeRangeSources, ShellSyncChannel};
use semio_framework_actor::retained_context::OriginalActorContextError;
use semio_framework_async::{Lane, WorkerMaintenanceError, WorkerMaintenanceStep, WorkerMaintenanceTicket};
use semio_framework_job::{close_original_source_effect_step, default_now_us, Generation, OriginalTurnFailure};
use semio_framework_value::{RetainedCloneStep, ValueError};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value::retained_clone::RetainedCloneClose;
use semio_renderer_wgpu_host_base::{renderer_worker_pool, wake_host};
use semio_renderer_wgpu_host_plumbing::native_caller::{NativeFrameCaller, NativeFrameRootPolicyV1};
use semio_renderer_wgpu_host_plumbing::native_caller::range_pump::{NativeRangeFrameFault, NativeRangeFrameStep};
use std::sync::{Arc, Mutex, PoisonError, TryLockError};
use std::sync::atomic::{AtomicBool, Ordering};

const SLOTS: usize = 64;
static WORKERS: [Mutex<Option<Arc<Entry>>>; SLOTS] = [const { Mutex::new(None) }; SLOTS];

/// 🚦️ Reports a range worker's current state without borrowing its retained bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShellNativeRangeWorkerStatus {
    Admitting,
    Binding,
    Reading,
    Ready,
    Revalidating,
    ResponseResident,
    Closing,
    CleanupBlocked,
    Closed,
}

/// 🚧️ Refuses installation without consuming the caller or authorized I/O owner.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShellNativeRangeWorkerStart {
    Unbound,
    ClockUnavailable,
    Full,
    Scheduler(WorkerMaintenanceError),
}

struct Owner {
    authorization: Option<ShellNativeRangeAuthorization>,
    io: Option<ShellNativeRangeIo>,
    caller: NativeFrameCaller,
    admission_failure: Option<OriginalTurnFailure>,
    admission_retirement: RetainedCloneClose,
    cleanup_failure: Option<OriginalTurnFailure>,
    root_failure: Option<OriginalActorContextError>,
    response: ControlledRetirement<Vec<u8>>,
    status: ShellNativeRangeWorkerStatus,
    fault: Option<NativeRangeFrameFault>,
    reader_closed: bool,
}

struct Entry {
    ticket: WorkerMaintenanceTicket,
    scope: Arc<ShellNativeRangeSources>,
    stop: AtomicBool,
    owner: Mutex<Owner>,
}

/// 🎛️ Controls one resident native range. Dropping the handle requests paid cancellation.
pub struct ShellNativeRangeWorker { entry: Arc<Entry> }

fn fault(message: &'static str) -> NativeRangeFrameFault {
    NativeRangeFrameFault::Context(ValueError::invariant(message))
}

fn owner_turn(status: ShellNativeRangeWorkerStatus, stopping: bool) -> WorkerMaintenanceStep {
    use ShellNativeRangeWorkerStatus::*;
    if status == Closed { return WorkerMaintenanceStep::Retire; }
    if status != CleanupBlocked && (stopping || matches!(status, Admitting | Reading | Closing)) { WorkerMaintenanceStep::More } else { WorkerMaintenanceStep::Idle }
}

impl Owner {
    fn failed(&mut self, error: NativeRangeFrameFault) {
        if self.fault.is_none() { self.fault = Some(error); }
        if let Some(io) = self.io.as_mut() { io.begin_close(); }
        self.status = ShellNativeRangeWorkerStatus::Closing;
    }

    fn read(&mut self, stop: &AtomicBool) {
        use ShellNativeRangeWorkerStatus::*;
        let Some(io) = self.io.as_mut() else { self.failed(fault("native range reading has no bound owner")); return; };
        match io.read_step(&mut self.caller, || !stop.load(Ordering::Acquire)) {
            Ok(NativeRangeFrameStep::Advanced) => {}
            Ok(NativeRangeFrameStep::Ready) => self.status = Ready,
            Ok(NativeRangeFrameStep::Cancelled) => self.status = Closing,
            Ok(NativeRangeFrameStep::Unavailable) => self.failed(fault("native range has no verified source")),
            Ok(NativeRangeFrameStep::WaitingForCredit) => self.failed(fault("native range original caller cannot fund its next read")),
            Ok(NativeRangeFrameStep::Closed) => self.failed(fault("native range reader closed before response")),
            Err(error) => self.failed(error),
        }
    }

    fn admit(&mut self) {
        match self.caller.admit_step() {
            Ok(call) => match call.result {
                Ok(admission) if admission.ready => self.status = ShellNativeRangeWorkerStatus::Binding,
                Ok(_) if call.work_units_spent == 0 && call.receipt_spent == Default::default() => {
                    self.failed(fault("native host Source admission made no funded progress"));
                }
                Ok(_) => {}
                Err(error) => {
                    self.admission_failure = Some(error);
                    self.failed(fault("native host Source admission failed"));
                }
            },
            Err(error) => self.failed(NativeRangeFrameFault::Context(error)),
        }
    }

    fn cleanup(&mut self) -> Result<bool, NativeRangeFrameFault> {
        if self.cleanup_failure.is_some() || self.root_failure.is_some() { return Ok(false); }
        if self.admission_failure.is_some() || !self.admission_retirement.is_empty() {
            let before = self.caller.fuel_remaining();
            match self.caller.retire_admission_failure_step(&mut self.admission_failure, &mut self.admission_retirement) {
                Ok(()) => return Ok(self.caller.fuel_remaining() != before
                    || self.admission_failure.is_none() && self.admission_retirement.is_empty()),
                Err(error) => {
                    self.cleanup_failure = Some(error);
                    return Err(fault("native host Source failed during admission retirement"));
                }
            }
        }
        if !self.response.terminal_is_empty() {
            let response = &mut self.response;
            let turn = self.caller.dispatch_cleanup_step(|cx| {
                let body = cx.retained_grant().maximum_copy_bytes;
                let demand = response.next_demand(body)?;
                if cx.fuel_remaining() < response.next_computational_work(body)? { return Ok(false); }
                let before = cx.original_work_units_spent();
                let close = close_original_source_effect_step(cx, demand, |effect| response.step(body, effect))?;
                Ok(cx.original_work_units_spent() != before || close.progress() != Default::default() || response.terminal_is_empty())
            }).map_err(NativeRangeFrameFault::Context)?;
            return turn.result.map_err(NativeRangeFrameFault::Dispatch);
        }
        if let Some(io) = self.io.as_mut().filter(|_| !self.reader_closed) {
            return match io.close_step(&mut self.caller)? {
                NativeRangeFrameStep::Closed => { self.reader_closed = true; Ok(true) }
                NativeRangeFrameStep::Advanced => Ok(true),
                NativeRangeFrameStep::WaitingForCredit => Ok(false),
                _ => Err(fault("native range reader reported work during cleanup")),
            };
        }
        if !self.caller.original_loans_are_returned() { return Ok(false); }
        let call = self.caller.close_step().map_err(NativeRangeFrameFault::Context)?;
        let step = match call.result {
            Ok(step) => step,
            Err(error) => {
                self.root_failure = Some(error);
                return Err(fault("native range caller retirement was refused"));
            }
        };
        if matches!(step, RetainedCloneStep::Complete(_)) && self.caller.terminal_is_empty() {
            self.authorization = None;
            self.status = ShellNativeRangeWorkerStatus::Closed;
            return Ok(true);
        }
        Ok(call.work_units_spent > 0 || step.progress() != Default::default())
    }

    fn tick(&mut self, stop: &AtomicBool) -> WorkerMaintenanceStep {
        use ShellNativeRangeWorkerStatus::*;
        let stopping = stop.load(Ordering::Acquire);
        if stopping && !matches!(self.status, Closing | Closed) {
            if let Some(io) = self.io.as_mut() { io.begin_close(); }
            self.status = Closing;
        }
        if self.status == Admitting {
            self.admit();
        } else if self.status == Reading {
            self.read(stop);
        } else if self.status == Closing {
            match self.cleanup() {
                Ok(true) => {}
                Ok(false) => self.status = CleanupBlocked,
                Err(error) => {
                    if self.fault.is_none() { self.fault = Some(error); }
                    self.status = CleanupBlocked;
                }
            }
        }
        owner_turn(self.status, stopping)
    }
}

fn lookup(slot: usize) -> Result<Option<Arc<Entry>>, WorkerMaintenanceStep> {
    let Some(slot) = WORKERS.get(slot) else { return Ok(None); };
    match slot.try_lock() {
        Ok(entry) => Ok(entry.as_ref().map(Arc::clone)),
        Err(TryLockError::WouldBlock) => Err(WorkerMaintenanceStep::More),
        Err(TryLockError::Poisoned(entry)) => Ok(entry.into_inner().as_ref().map(Arc::clone)),
    }
}

fn run_turn(context: [u64; 2]) -> WorkerMaintenanceStep {
    let index = context[0] as usize;
    let entry = match lookup(index) {
        Ok(Some(entry)) => entry,
        Ok(None) => return WorkerMaintenanceStep::Retire,
        Err(step) => return step,
    };
    let (step, changed) = {
        let mut owner = match entry.owner.try_lock() {
            Ok(owner) => owner,
            Err(TryLockError::WouldBlock) => return WorkerMaintenanceStep::More,
            Err(TryLockError::Poisoned(owner)) => owner.into_inner(),
        };
        let before = owner.status;
        let step = owner.tick(&entry.stop);
        (step, owner.status != before)
    };
    if step == WorkerMaintenanceStep::Retire {
        let mut slot = WORKERS[index].lock().unwrap_or_else(PoisonError::into_inner);
        if slot.as_ref().is_some_and(|registered| Arc::ptr_eq(registered, &entry)) { slot.take(); }
    }
    if changed { wake_host(); }
    step
}

impl ShellNativeRangeWorker {
    /// 🚀 Registers a genuine positive lease and admits a separate local host caller on the I/O lane.
    pub fn launch(
        mut authorization: ShellNativeRangeAuthorization, channel: &ShellSyncChannel,
    ) -> Result<Self, (ShellNativeRangeWorkerStart, ShellNativeRangeAuthorization)> {
        if authorization.range_for_host_binding(channel).is_none() {
            return Err((ShellNativeRangeWorkerStart::Unbound, authorization));
        }
        let Some((index, mut slot)) = WORKERS.iter().enumerate()
            .filter_map(|(index, slot)| slot.try_lock().ok().map(|slot| (index, slot)))
            .find(|(_, slot)| slot.is_none()) else {
                return Err((ShellNativeRangeWorkerStart::Full, authorization));
            };
        let caller = match NativeFrameCaller::new(
            semio_framework_trace::allocate_operation_id(), Generation(1), default_now_us, NativeFrameRootPolicyV1::initiating_event(),
        ) {
            Ok(caller) => caller,
            Err(_) => return Err((ShellNativeRangeWorkerStart::ClockUnavailable, authorization)),
        };
        let pool = renderer_worker_pool();
        let ticket = match pool.install_maintenance_hook(Lane::Io, run_turn, [index as u64, 0]) {
            Ok(ticket) => ticket,
            Err(error) => return Err((ShellNativeRangeWorkerStart::Scheduler(error), authorization)),
        };
        let scope = authorization.shared_sources();
        let owner = Owner {
            authorization: Some(authorization), io: None, caller, admission_failure: None,
            admission_retirement: RetainedCloneClose::default(), cleanup_failure: None, root_failure: None,
            response: ControlledRetirement::empty(), status: ShellNativeRangeWorkerStatus::Admitting,
            fault: None, reader_closed: false,
        };
        let entry = Arc::new(Entry { ticket, scope, stop: AtomicBool::new(false), owner: Mutex::new(owner) });
        *slot = Some(Arc::clone(&entry));
        if let Err(error) = pool.request_maintenance(ticket) {
            slot.take();
            let _ = pool.remove_maintenance_hook(ticket);
            let owner = Arc::try_unwrap(entry).ok().expect("unstarted range worker is exclusive").owner.into_inner()
                .unwrap_or_else(PoisonError::into_inner);
            return Err((ShellNativeRangeWorkerStart::Scheduler(error), owner.authorization.expect("unstarted range holds authorization")));
        }
        Ok(Self { entry })
    }

    /// 🪪️ Checks the exact channel without contending for the reader's I/O lock.
    pub fn is_current(&self, channel: &ShellSyncChannel) -> bool { self.entry.scope.is_current(channel) }

    /// 🪢️ Binds the paid host Source on a live Shell frame before permitting worker file reads.
    pub fn try_bind(&self, channel: &ShellSyncChannel) -> Result<bool, NativeRangeFrameFault> {
        use ShellNativeRangeWorkerStatus::*;
        if self.entry.stop.load(Ordering::Acquire) { return Ok(false); }
        let Ok(mut owner) = self.entry.owner.try_lock() else { return Ok(false); };
        if owner.status != Binding { return Ok(false); }
        let authorization = owner.authorization.take().ok_or_else(|| fault("native range binding lost authorization"))?;
        match ShellNativeRangeIo::stage(authorization, channel, &owner.caller) {
            Ok(mut io) => {
                let bound = io.bind(&mut owner.caller, channel);
                owner.io = Some(io);
                match bound {
                    Ok(true) => {
                        owner.status = Reading;
                        drop(owner);
                        renderer_worker_pool().request_maintenance(self.entry.ticket)
                            .map_err(|_| fault("native range worker wake was refused"))?;
                        Ok(true)
                    }
                    Ok(false) => {
                        owner.failed(fault("native range host binding could not be funded"));
                        drop(owner);
                        let _ = self.cancel();
                        Err(fault("native range host binding could not be funded"))
                    }
                    Err(error) => {
                        owner.status = Closing;
                        drop(owner);
                        let _ = self.cancel();
                        Err(error)
                    }
                }
            }
            Err((error, authorization)) => {
                owner.authorization = Some(authorization);
                owner.status = Closing;
                drop(owner);
                let _ = self.cancel();
                Err(error)
            }
        }
    }

    /// 📊️ Checks status without making the Shell frame wait for native I/O.
    pub fn status(&self) -> Option<ShellNativeRangeWorkerStatus> {
        self.entry.owner.try_lock().ok().map(|owner| owner.status)
    }

    /// ⏱️ Observes the same finite original host deadline, including while publication is parked.
    pub fn deadline_elapsed(&self) -> Option<bool> {
        let owner = self.entry.owner.try_lock().ok()?;
        let caller = &owner.caller;
        Some(caller.observe_original_clock(caller.original_clock_binding()).is_none_or(|now| now >= caller.deadline_us()))
    }

    /// 🛑️ Schedules original paid retirement without cancelling or dropping a worker callback.
    pub fn cancel(&self) -> Result<(), WorkerMaintenanceError> {
        self.entry.stop.store(true, Ordering::Release);
        if self.status() == Some(ShellNativeRangeWorkerStatus::Closed) { return Ok(()); }
        match renderer_worker_pool().request_maintenance(self.entry.ticket) {
            Ok(_) => Ok(()),
            Err(_) if self.status() == Some(ShellNativeRangeWorkerStatus::Closed) => Ok(()),
            Err(error) => Err(error),
        }
    }

    /// 🔁️ Moves only the lease into the second actor query from the current Shell channel.
    pub fn try_stage_revalidation(&self, channel: &ShellSyncChannel) -> Option<ShellNativeRangeRevalidation> {
        if self.entry.stop.load(Ordering::Acquire) { return None; }
        let mut owner = self.entry.owner.try_lock().ok()?;
        if owner.status != ShellNativeRangeWorkerStatus::Ready { return None; }
        let query = owner.io.as_mut()?.stage_revalidation(channel)?;
        owner.status = ShellNativeRangeWorkerStatus::Revalidating;
        Some(query)
    }

    /// ✅️ Confirms the query against a fresh borrow of the same still resident body.
    pub fn try_accept_revalidation(
        &self, query: ShellNativeRangeRevalidation, channel: &ShellSyncChannel,
    ) -> Result<ShellNativeRangeRevalidated, ShellNativeRangeRevalidation> {
        if self.entry.stop.load(Ordering::Acquire) { return Err(query); }
        let Ok(owner) = self.entry.owner.try_lock() else { return Err(query); };
        if owner.status != ShellNativeRangeWorkerStatus::Revalidating { return Err(query); }
        let Some(proof) = owner.io.as_ref().and_then(ShellNativeRangeIo::completed_body) else { return Err(query); };
        query.into_revalidated(&proof, channel)
    }

    /// 📦️ Redeems a validated body once into the worker's own resident response slot.
    pub fn try_redeem(
        &self, candidate: &mut ShellNativeRangeRevalidated, channel: &ShellSyncChannel,
    ) -> Result<Option<bool>, NativeRangeFrameFault> {
        use ShellNativeRangeWorkerStatus::*;
        if self.entry.stop.load(Ordering::Acquire) { return Ok(None); }
        let Ok(mut owner) = self.entry.owner.try_lock() else { return Ok(None); };
        if owner.status != Revalidating { return Ok(None); }
        let Owner { caller, io, response, .. } = &mut *owner;
        let Some(io) = io.as_mut() else { return Err(fault("native range response owner is absent")); };
        match io.redeem_into(caller, candidate, channel, response) {
            Ok(moved) => {
                if moved { owner.status = ResponseResident; }
                Ok(Some(moved))
            }
            Err(error) => {
                owner.status = Closing;
                drop(owner);
                let _ = self.cancel();
                Err(error)
            }
        }
    }

    /// 🧾️ Takes the worker's first recorded refusal or cleanup diagnostic.
    pub fn take_fault(&self) -> Option<NativeRangeFrameFault> {
        self.entry.owner.try_lock().ok()?.fault.take()
    }
}

impl Drop for ShellNativeRangeWorker {
    fn drop(&mut self) { let _ = self.cancel(); }
}

#[cfg(test)]
mod tests {
    #[test]
    fn maintenance_reschedules_only_bounded_progress_and_retires_terminal_owners() {
        use super::{owner_turn, ShellNativeRangeWorkerStatus, WorkerMaintenanceStep};
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️native-range-worker.json")).unwrap();
        for row in fixture.as_array().unwrap() {
            let status = match row["status"].as_str().unwrap() {
                "Admitting" => ShellNativeRangeWorkerStatus::Admitting,
                "Binding" => ShellNativeRangeWorkerStatus::Binding,
                "Reading" => ShellNativeRangeWorkerStatus::Reading,
                "Ready" => ShellNativeRangeWorkerStatus::Ready,
                "Revalidating" => ShellNativeRangeWorkerStatus::Revalidating,
                "ResponseResident" => ShellNativeRangeWorkerStatus::ResponseResident,
                "Closing" => ShellNativeRangeWorkerStatus::Closing,
                "CleanupBlocked" => ShellNativeRangeWorkerStatus::CleanupBlocked,
                "Closed" => ShellNativeRangeWorkerStatus::Closed,
                _ => panic!("unknown native range worker state"),
            };
            let step = owner_turn(status, row["stopping"].as_bool().unwrap());
            let expected = match row["action"].as_str().unwrap() {
                "more" => WorkerMaintenanceStep::More,
                "idle" => WorkerMaintenanceStep::Idle,
                "retire" => WorkerMaintenanceStep::Retire,
                _ => panic!("unknown native maintenance decision"),
            };
            assert_eq!(step, expected);
        }
    }
}
