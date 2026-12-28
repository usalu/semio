//! 🔁️ Live and close cleanup turns, stall verdicts, destroy and the live maintenance steps.

use semio_plugin_decl_app::ArtifactApp;
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicU8, Ordering};
use semio_framework::{Fault, FaultFrom};
use semio_framework_value::{FromValue, ToValue};
use semio_plugin_reactor_lifecycle::life_instance_registry::{PLUGIN_RUNTIME_INSTANCE_SLOTS, PluginRuntime, RuntimeCloseWorkerState};
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
use semio_plugin_plugin_program::PluginProgram;
use semio_plugin_reactor_lifecycle::life_cleanup_vocabulary::{RUNTIME_CLEANUP_UNMEASURED_US, RUNTIME_MAINTENANCE_ZERO_PROGRESS_LIMIT, RuntimeCleanupFault, RuntimeClosePriorOutcome, RuntimeCloseStatus, RuntimeMaintenanceStatus, runtime_live_prior_outcome_status, runtime_cleanup_fault, runtime_cleanup_fault_with_reading};
use crate::inst_opening::{runtime_cleanup_step_budget_now_us,RUNTIME_CLOSE_INNER_GRANT_US, RUNTIME_CLOSE_STALL_CREDIT_US, RUNTIME_CLOSE_ZERO_PROGRESS_LIMIT};
use semio_framework_value::retained_clone::{RetainedCloneProgress, RetainedCloneStep};
use semio_plugin_reactor_lifecycle::life_app_cell::{RuntimeAppCell, RuntimeInstanceRefusal};
use semio_plugin_reactor_lifecycle::life_cleanup_pumps::{RuntimeMaintenanceReading, runtime_maintenance_reading, RuntimeCloseCleanupJob, RuntimeCloseCleanupPump, RuntimeLiveCleanupJob, RuntimeLiveCleanupPump, plugin_begin_instance_close, runtime_close_phase, runtime_drain_maintenance_source, runtime_close_owned_app_source};
use semio_plugin_reactor_app::app_runtime_helpers::{debug_runtime_line, plugin_internal_fault};
use std::mem::size_of_val;
/// 🏷️ Names one cleanup reading for the fault message, so a stall says what the ladder last answered.
pub fn runtime_cleanup_reading_label(progress: Option<PluginLifecycleStep>) -> String {
    match progress {
        Some(PluginLifecycleStep::Blocked { reason }) => format!("blocked: {reason}"),
        Some(PluginLifecycleStep::AwaitingInput { reason }) => format!("awaiting-input: {reason}"),
        Some(PluginLifecycleStep::Progress(receipt)) if receipt == RetainedCloneProgress::default() => String::from("zero-progress receipt"),
        Some(_) => String::from("progress"),
        None => String::from("no reading"),
    }
}
/// 🩺️ Bounded primary detail from the worker outcome, retained for the eventual cleanup refusal.
pub fn runtime_live_cleanup_fault_reading(detail: Option<&[u8]>) -> String {
    match detail {
        Some(bytes) if !bytes.is_empty() => format!("prior outcome faulted: {}{}", String::from_utf8_lossy(&bytes[..bytes.len().min(256)]), if bytes.len() > 256 { "…" } else { "" }),
        _ => String::from("prior outcome faulted: detail unavailable"),
    }
}
fn runtime_live_cleanup_observe_reading(reading: &mut String, faulted: bool, progress: Option<PluginLifecycleStep>) {
    if !faulted { *reading = runtime_cleanup_reading_label(progress); }
}
fn runtime_live_outcome_failed(view: &semio_framework_job::JobOutcomeView<'_>) -> bool {
    matches!(view, semio_framework_job::JobOutcomeView::Fault { .. } | semio_framework_job::JobOutcomeView::Cancelled { .. })
}
/// ⏱️ The wall time a stall run has lasted, for the fault message only: no verdict ever reads it. The first fruitless reading stamps `stall_since_us`; a missing clock measures `0`.
fn measured_stall_us(stall_since_us: &AtomicU64, now_us: Option<u64>) -> u64 {
    let Some(now_us) = now_us else { return 0 };
    let since_us = match stall_since_us.compare_exchange(0, now_us.max(1), Ordering::SeqCst, Ordering::SeqCst) {
        Ok(_) => now_us.max(1),
        Err(previous) => previous,
    };
    now_us.saturating_sub(since_us)
}
/// ⏱️ Reporting reference of the live stall run in wall time (the turn ceiling times the pressure bursts that fit into the zero-progress count). Never a verdict input: the bound is the count of consecutive funded fruitless turns.
pub const RUNTIME_LIVE_STALL_CREDIT_US: u64 = RUNTIME_CLOSE_STALL_CREDIT_US * (RUNTIME_MAINTENANCE_ZERO_PROGRESS_LIMIT as u64 / LIVE_CLEANUP_PRESSURE_STEPS_PER_TURN as u64);
/// 🧮️ The live pump's structural verdict on ONE maintenance reading, decided by progress witnesses only like [`runtime_close_stall_verdict`]: `RUNTIME_MAINTENANCE_ZERO_PROGRESS_LIMIT` consecutive funded fruitless turns with no progress receipt and no advance of the instance epoch. The wall clock only measures the quoted credit.
///
/// 🩻️ Only a [`RuntimeMaintenanceReading::Fruitless`] reading buys debt: a starved reading (`contended`) buys none and does not clear, and a waiting reading (`Blocked`, `AwaitingInput`) clears like the close verdict's external wait. The caller marks the repeat pumps of one reactor turn starved, so the count is per turn.
///
/// 🐛️ Before 2026-09-16 the count was unprotected against echoes: an ingress-free reactor turn repeats the live pump up to `LIVE_CLEANUP_PRESSURE_STEPS_PER_TURN` times while a funded document archive is runnable, so 256 fruitless readings fit into a handful of microsecond-long turns and a booting natural-file import faulted with `plugin.internal.zero-progress` reporting `elapsed 0us`. The repeat pumps of one turn now read as starved, so the count is per turn, and a time credit that a loaded machine satisfies by itself is gone (2026-11-28): an expired clock yields and retries, only the progress witness faults.
#[doc(hidden)]
pub fn runtime_live_cleanup_nonterminal_status(contended: bool, progress: Option<PluginLifecycleStep>, stalled_steps: &AtomicU32, stall_since_us: &AtomicU64, now_us: Option<u64>, instance_epoch: u64, seen_epoch: &AtomicU64) -> (RuntimeMaintenanceStatus, u64) {
    let clear = || {
        stalled_steps.store(0, Ordering::SeqCst);
        stall_since_us.store(0, Ordering::SeqCst);
    };
    if seen_epoch.swap(instance_epoch, Ordering::SeqCst) != instance_epoch {
        clear();
        return (RuntimeMaintenanceStatus::Ready, 0);
    }
    match runtime_maintenance_reading(contended, progress) {
        RuntimeMaintenanceReading::Starved => return (RuntimeMaintenanceStatus::Ready, 0),
        RuntimeMaintenanceReading::Waiting | RuntimeMaintenanceReading::Progress => {
            clear();
            return (RuntimeMaintenanceStatus::Ready, 0);
        }
        RuntimeMaintenanceReading::Fruitless => {}
    }
    let stalled = stalled_steps.fetch_add(1, Ordering::SeqCst).saturating_add(1);
    let credit_us = measured_stall_us(stall_since_us, now_us);
    if stalled >= RUNTIME_MAINTENANCE_ZERO_PROGRESS_LIMIT {
        (RuntimeMaintenanceStatus::Fault(RuntimeCleanupFault::ZeroProgress), credit_us)
    } else {
        (RuntimeMaintenanceStatus::Ready, credit_us)
    }
}
/// ⏱️ Publishes one maintenance turn: the measured wall cost is recorded next to the status so
/// the decode site can name the overrun in microseconds, and a clock failure or a ceiling
/// overrun outranks whatever the pump itself concluded.
fn runtime_live_cleanup_publish_turn<PA: PluginApp>(cell: &RuntimeAppCell<PA>, status: RuntimeMaintenanceStatus, elapsed: Result<u64, RuntimeCleanupFault>) {
    let verdict = match elapsed {
        Err(cause) => RuntimeMaintenanceStatus::Fault(cause),
        Ok(elapsed_us) if semio_framework_trace::interactive_step_contract_violated(elapsed_us) => {
            if semio_framework_trace::runtime_diagnostics_enabled() {
                eprintln!("[TRACE] cooperative maintenance callback overran the interactive ceiling for instance {} (elapsed {elapsed_us}us) — recorded, not fatal: the callback clock measures wall time including descheduling and the pumped foreign job step; the job-level step contract quarantines slow steps", cell.id);
            }
            status
        }
        Ok(_) => status,
    };
    let quoted_us = if verdict == RuntimeMaintenanceStatus::Fault(RuntimeCleanupFault::ZeroProgress) { cell.maintenance_stall_credit_spent_us.load(Ordering::SeqCst) } else { elapsed.unwrap_or(RUNTIME_CLEANUP_UNMEASURED_US) };
    cell.maintenance_fault_us.store(quoted_us, Ordering::SeqCst);
    cell.maintenance_status.store(verdict.repr(), Ordering::SeqCst);
}
/// 🎡️ The caller events one maintenance step costs its live pump: step, publish, acknowledge, resume and retire.
pub const RUNTIME_LIVE_CLEANUP_PUMP_CYCLE_EVENTS: usize = 5;
/// 🧺️ The most pump cycles one turn takes; the turn's time slice ends it first.
pub const RUNTIME_LIVE_CLEANUP_PUMP_CYCLES_PER_TURN: usize = LIVE_CLEANUP_PRESSURE_STEPS_PER_TURN;
/// 🚦️ Whether the live pump takes its caller event number `event` in this turn. A turn always takes the first, then completes one cycle while the pump stays ready and the turn can still pay, so one maintenance step does not cost [`RUNTIME_LIVE_CLEANUP_PUMP_CYCLE_EVENTS`] host turns. A `further` cycle needs a step that moved items, an open session and an open time slice.
#[doc(hidden)]
pub fn runtime_live_cleanup_cycle_open(event: usize, ready: bool, cancelled: bool, yielding: bool, items: usize, depth: usize, further: bool) -> bool {
    event == 0 || ready && !cancelled && !yielding && items > 0 && depth > 0 && (event < RUNTIME_LIVE_CLEANUP_PUMP_CYCLE_EVENTS || further && event < RUNTIME_LIVE_CLEANUP_PUMP_CYCLE_EVENTS * RUNTIME_LIVE_CLEANUP_PUMP_CYCLES_PER_TURN)
}
fn runtime_live_cleanup_pump_cycle<PA: PluginApp + 'static>(cell: &std::sync::Arc<RuntimeAppCell<PA>>, generation: semio_framework_job::Generation, pump: &mut RuntimeLiveCleanupPump<PA>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<RuntimeMaintenanceStatus, semio_framework_job::OriginalTurnFailure> {
    let mut status = RuntimeMaintenanceStatus::Ready;
    let mut event = 0;
    let started = cx.now_us();
    let slice = runtime_cleanup_step_budget_now_us(cx);
    pump.moved = false;
    while runtime_live_cleanup_cycle_open(event, status == RuntimeMaintenanceStatus::Ready, cx.is_cancelled(), cx.should_yield(), cx.retained_grant().maximum_items, cx.retained_grant().maximum_depth, pump.moved && !pump.terminal && started.zip(cx.now_us()).is_some_and(|(start, now)| now.saturating_sub(start) < slice)) {
        status = runtime_live_cleanup_pump_one(cell, generation, pump, cx)?;
        event += 1;
    }
    Ok(status)
}
/// 🧹️ Whether a live pump owes a caller event: a maintenance job is in flight, or the app holds a maintenance frontier.
#[doc(hidden)]
pub fn runtime_live_cleanup_pump_owes(in_flight: bool, app_settled: bool) -> bool {
    in_flight || !app_settled
}
/// 🧺️ Whether repeating the live pump inside one turn can free what a waiting command needs: the app holds a frontier and one of its units quotes work. A frontier that quotes none is the command's own foreground state, which no repeat retires.
#[doc(hidden)]
pub fn runtime_live_cleanup_work_queued(app_settled: bool, unit_quotes_work: bool) -> bool {
    !app_settled && unit_quotes_work
}
/// 💤️ An idle pump costs its turn nothing: no job session is born for an app with nothing to retire.
fn runtime_live_cleanup_idle<PA: PluginApp + 'static>(cell: &RuntimeAppCell<PA>, pump: &RuntimeLiveCleanupPump<PA>) -> bool {
    let in_flight = pump.session.is_some() || pump.rejected.is_some() || pump.outcome_pending || pump.resume_pending || pump.terminal;
    !runtime_live_cleanup_pump_owes(in_flight, cell.instance.try_lock().is_ok_and(|instance| instance.app.maintenance_terminal_is_empty()))
}
fn run_runtime_live_cleanup_turn<PA:PluginApp+'static>(cell:&std::sync::Arc<RuntimeAppCell<PA>>,generation:semio_framework_job::Generation,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
    if cx.retirement_should_yield(){return Ok(())}
    let mut clock_source=cx.clock_source();let clock=runtime_callback_clock_begin(&mut clock_source);
    let status=cx.with_original_native_weak_parent(cell,|cx|match cell.maintenance_pump.try_lock(){Ok(mut pump) if runtime_live_cleanup_idle(cell,&pump)=>{pump.moved=false;cell.maintenance_pressure.store(false,Ordering::Relaxed);cell.maintenance_starved.store(false,Ordering::SeqCst);cell.deferred_retirement.set_waiting(false);Ok(RuntimeMaintenanceStatus::Ready)}Ok(mut pump)=>runtime_live_cleanup_pump_cycle(cell,generation,&mut pump,cx),Err(_)=>Ok(RuntimeMaintenanceStatus::Ready)})?;
    let elapsed=clock.and_then(|clock|runtime_callback_clock_elapsed(&mut clock_source,clock));
    runtime_live_cleanup_publish_turn(cell,status,elapsed);Ok(())
}
fn runtime_live_cleanup_pump_one<PA: PluginApp + 'static>(cell: &std::sync::Arc<RuntimeAppCell<PA>>, generation: semio_framework_job::Generation, pump: &mut RuntimeLiveCleanupPump<PA>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<RuntimeMaintenanceStatus,semio_framework_job::OriginalTurnFailure> {
    if pump.rejected.as_ref().is_some_and(|source|source.terminal_is_empty()){semio_plugin_ownership::reserved_job_session::RefusedWorkerSource::retire_empty(&mut pump.rejected,cx)?;return Ok(RuntimeMaintenanceStatus::Ready)}
    if pump.terminal||cx.is_cancelled(){if let Some(source)=pump.rejected.as_mut(){source.close_step(cx)?;return Ok(RuntimeMaintenanceStatus::Ready)}}

    if cx.is_cancelled()||cx.deadline_exceeded(){
        let step=runtime_drain_maintenance_source(cell,cx)?;
        if !matches!(step,PluginLifecycleStep::Complete(progress) if progress==RetainedCloneProgress::default()){return Ok(RuntimeMaintenanceStatus::Ready)}
    }
    if cx.deadline_exceeded(){cx.note_silent_gate("pump:deadline",None);let _=pump.close_step(cx)?;return Ok(RuntimeMaintenanceStatus::Ready)}
    let grant=cx.retained_grant();
    if pump.closing {let _=pump.close_step(cx)?;return Ok(RuntimeMaintenanceStatus::Fault(RuntimeCleanupFault::AlreadyClosing));}
    if let Some(rejected)=pump.rejected.as_mut().filter(|pending|!pending.admission_pending()||cx.is_cancelled()){
        if rejected.terminal_is_empty(){if grant.maximum_copy_bytes<size_of_val(rejected){return Ok(RuntimeMaintenanceStatus::Ready);}drop(pump.rejected.take());return Ok(RuntimeMaintenanceStatus::Fault(RuntimeCleanupFault::AdmissionRejected));}
        rejected.close_step(cx)?;return Ok(RuntimeMaintenanceStatus::Ready)
    }
    if pump.outcome_pending{
        let Some(session)=pump.session.as_mut()else{return Ok(RuntimeMaintenanceStatus::Fault(RuntimeCleanupFault::MissingSession))};
        if !session.acknowledge_outcome(cx)?{return Ok(RuntimeMaintenanceStatus::Ready);}
        pump.outcome_pending=false;
        let Some(job) = session.checked_out_job_mut() else { return Ok(RuntimeMaintenanceStatus::Fault(RuntimeCleanupFault::CheckedOutJob)) };
        let (progress, contended) = (job.progress.take(), std::mem::take(&mut job.contended));
        if let Ok(mut reading) = cell.maintenance_last_reading.lock() { runtime_live_cleanup_observe_reading(&mut reading, pump.faulted, progress); }
        let (status, credit_us) = runtime_live_cleanup_nonterminal_status(contended || cell.maintenance_repeat.load(Ordering::SeqCst), progress, &cell.maintenance_stalled_steps, &cell.maintenance_stall_since_us, semio_framework_job::default_now_us(), cell.instance_progress_epoch.load(Ordering::SeqCst), &cell.maintenance_seen_progress_epoch);
        pump.pending_status = status;
        pump.moved = matches!(progress, Some(PluginLifecycleStep::Progress(receipt)) if receipt.copied_items != 0);
        cell.maintenance_starved.store(runtime_maintenance_reading(contended, progress) == RuntimeMaintenanceReading::Starved, Ordering::SeqCst);
        if matches!(status, RuntimeMaintenanceStatus::Fault(_)) {
            cell.maintenance_stall_credit_spent_us.store(credit_us, Ordering::SeqCst);
        }
        #[cfg(any(test, feature = "artifact-app-testing"))]
        if matches!(progress, Some(semio_plugin_ownership::bounded_ownership::PluginLifecycleStep::AwaitingInput { .. })) {
            cell.maintenance_probe_input_waits.fetch_add(1, Ordering::SeqCst);
        }
        pump.resume_pending=true;
        return Ok(RuntimeMaintenanceStatus::Ready);
    }
    if pump.resume_pending{
        pump.resume_pending=false;
        if pump.terminal{if let Some(session)=pump.session.as_mut(){session.begin_close();}return Ok(RuntimeMaintenanceStatus::Ready);}
        return Ok(if pump.session.as_mut().is_some_and(|session|session.resume().is_err()){RuntimeMaintenanceStatus::Fault(RuntimeCleanupFault::Resume)}else{pump.pending_status});
    }
    if pump.terminal{
        let Some(session)=pump.session.as_mut()else{pump.terminal=false;return Ok(pump.pending_status);};
        if session.terminal_is_empty(){if grant.maximum_copy_bytes<size_of_val(session){return Ok(RuntimeMaintenanceStatus::Ready);}drop(pump.session.take());pump.terminal=false;let faulted=std::mem::take(&mut pump.faulted);return Ok(runtime_live_prior_outcome_status(faulted,&cell.maintenance_prior_outcomes,pump.pending_status));}
        session.close_step(cx)?;return Ok(RuntimeMaintenanceStatus::Ready)
    }
    if pump.session.is_none()&&pump.rejected.is_none(){let grant=cx.retained_grant();if cx.should_yield()||cx.is_cancelled()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(RuntimeMaintenanceStatus::Ready)}cx.consume_retained(RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);pump.rejected=Some(semio_plugin_ownership::reserved_job_session::RefusedWorkerSource::pending(RuntimeLiveCleanupJob { instance_id: cell.id, generation, cell: Some(std::sync::Arc::downgrade(cell)), progress: None, contended: false, publication: semio_plugin_job::reserved_job_outcomes::CleanupPublication::new(), closing: false },(cx.operation(),cx.generation())));}
    if let Some(pending)=pump.rejected.as_mut(){
        let config=semio_framework_job_worker_authority::BatchDriveConfig{retained:cx.retained_grant(),site:"plugin_runtime_live_cleanup",stage:semio_framework_job::InteractiveStage::InteractiveStep,fuel_per_step:cx.fuel_remaining(),step_budget_us:runtime_cleanup_step_budget_now_us(cx)};
        pending.admit_pending_batch(config,&mut pump.session,cx)?;
        return Ok(RuntimeMaintenanceStatus::Ready);
    }
    let Some(session) = pump.session.as_mut() else { return Ok(RuntimeMaintenanceStatus::Fault(RuntimeCleanupFault::MissingSession)) };
    match session.step_on_original_caller(cx) {
        Ok(semio_framework_job_worker::WorkerJobPoll::Outcome | semio_framework_job_worker::WorkerJobPoll::Terminal) => {}
        Ok(_) => return Ok(RuntimeMaintenanceStatus::Ready),
        Err(failure) => return Err(failure),
    }
    if !session.checkout_outcome() {
        return Ok(RuntimeMaintenanceStatus::Fault(RuntimeCleanupFault::Checkout));
    }
    if !session.take_checked_out_retained_step_receipt().is_some_and(|(issued, progress)| progress.fits(issued)) { return Ok(RuntimeMaintenanceStatus::Fault(RuntimeCleanupFault::TakeOutcome)); }
    if let Some(continuation) = session.checked_out_continuation() {
        let cause = continuation.callback.or(continuation.qualification).or(continuation.receipt_qualification);
        debug_cleanup_continuation("live", cell.id, cause);
        if let Ok(mut reading) = cell.maintenance_last_reading.lock() { *reading = format!("prior outcome ended: {}", cause.map_or("no cause", |failure| failure.primary.message())); }
        pump.terminal = true;
        pump.faulted = true;
        return Ok(RuntimeMaintenanceStatus::Ready);
    }
    let (terminal, faulted) = match session.checked_out_outcome() {
        Ok(Some(view)) => {
            if let semio_framework_job::JobOutcomeView::Fault { detail, .. } = &view {
                if let Ok(mut reading) = cell.maintenance_last_reading.lock() { *reading = runtime_live_cleanup_fault_reading(detail.single_page()); }
            }
            if matches!(&view, semio_framework_job::JobOutcomeView::Cancelled { .. }) {
                if let Ok(mut reading) = cell.maintenance_last_reading.lock() { *reading = String::from("prior outcome cancelled"); }
            }
            (view.is_terminal(), runtime_live_outcome_failed(&view))
        },
        Ok(None) => (false, false),
        Err(_) => return Ok(RuntimeMaintenanceStatus::Fault(RuntimeCleanupFault::TakeOutcome)),
    };
    pump.terminal = terminal;
    pump.faulted = faulted;
    pump.outcome_pending = true;
    Ok(RuntimeMaintenanceStatus::Ready)
}

fn debug_cleanup_continuation(lane: &str, instance_id: u32, cause: Option<&semio_framework_job::OriginalTurnFailure>) {
    debug_runtime_line(format_args!("[TRACE] {lane} cleanup continuation for instance {instance_id}: {:?}", cause.map(|failure| &failure.primary)));
}
/// 🩺️ The structural accountant's verdict on ONE close-ladder step, priced in BOTH currencies it
/// claims to spend: consecutive fruitless steps AND the real microseconds they burned.
///
/// `progress` is what the ladder READ this step. `None` means the step recorded no reading at all —
/// it was cancelled, or it never reached the ladder — which is an absence of evidence, not evidence
/// of a stall, so it buys no stall debt; a cancelled or faulted outcome is terminal through
/// `RuntimeCleanupFault::PriorOutcome` instead. Only an observed `Pending { 0, 0 }` — the ladder
/// answered, and answered that it released nothing — is a stalled step.
///
/// The fault needs `RUNTIME_CLOSE_ZERO_PROGRESS_LIMIT` consecutive funded stalled turns and nothing
/// else: wall time never decides, so a loaded machine cannot turn latency into a fault. `stall_since_us`
/// carries the instant the run began (`0` = not stalling) and the returned reading is the measured
/// credit, quoted by the message only.
#[doc(hidden)]
pub fn runtime_close_stall_verdict(contended: bool, progress: Option<PluginLifecycleStep>, stalled_steps: &AtomicU8, stall_since_us: &AtomicU64, now_us: Option<u64>) -> (RuntimeCloseStatus, u64) {
    let clear = || {
        stalled_steps.swap(0, Ordering::SeqCst);
        stall_since_us.store(0, Ordering::SeqCst);
    };
    if contended {
        return (RuntimeCloseStatus::Ready, 0);
    }
    if matches!(progress, Some(PluginLifecycleStep::Blocked { .. } | PluginLifecycleStep::AwaitingInput { .. })) {
        clear();
        return (RuntimeCloseStatus::ExternalWait, 0);
    }
    if !matches!(progress,Some(PluginLifecycleStep::Progress(receipt)) if receipt==RetainedCloneProgress::default()) {
        clear();
        return (RuntimeCloseStatus::Ready, 0);
    }
    let stalled = stalled_steps.try_update(Ordering::SeqCst, Ordering::SeqCst, |seen| Some(seen.saturating_add(1))).unwrap_or(u8::MAX).saturating_add(1);
    let credit_us = measured_stall_us(stall_since_us, now_us);
    if stalled >= RUNTIME_CLOSE_ZERO_PROGRESS_LIMIT {
        (RuntimeCloseStatus::Fault(RuntimeCleanupFault::ZeroProgress), credit_us)
    } else {
        (RuntimeCloseStatus::Ready, credit_us)
    }
}
#[doc(hidden)]
pub fn run_runtime_close_turn_inner<PA: PluginApp + 'static>(state: &std::sync::Arc<RuntimeCloseWorkerState<PA>>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<Option<RuntimeCloseStatus>,semio_framework_job::OriginalTurnFailure> {
    if state.status.compare_exchange(RuntimeCloseStatus::Queued.repr(), RuntimeCloseStatus::Running.repr(), Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return Ok(None);
    }
    let retained = state.deadline_resume.load(Ordering::SeqCst);
    if retained != u8::MAX {
        return Ok(Some(RuntimeCloseStatus::from_repr(retained)));
    }
    #[cfg(test)]
    {
        state.callback_phase_started_us.store(semio_framework_job::default_now_us().unwrap_or(0), Ordering::SeqCst);
        for elapsed in &state.callback_phase_us {
            elapsed.store(0, Ordering::SeqCst);
        }
    }
    let status = match state.pump.try_lock() {
        Ok(mut pump) => {
            let status = cx.with_original_native_weak_parent(state,|cx|runtime_close_cleanup_pump_one(state,&mut pump,cx))?;
            runtime_close_phase(state, 20);
            drop(pump);
            runtime_close_phase(state, 21);
            status
        }
        Err(_) => RuntimeCloseStatus::Ready,
    };
    runtime_close_phase(state, 6);
    let candidate = if status == RuntimeCloseStatus::Complete { runtime_close_retire_cell(state) } else { status };
    runtime_close_phase(state, 7);
    Ok(Some(candidate))
}
#[doc(hidden)]
pub fn runtime_close_retire_cell<PA: PluginApp>(state: &RuntimeCloseWorkerState<PA>) -> RuntimeCloseStatus {
    let mut owner = match state.cell.try_lock() {
        Ok(owner) => owner,
        Err(std::sync::TryLockError::WouldBlock) => return RuntimeCloseStatus::Ready,
        Err(std::sync::TryLockError::Poisoned(_)) => return runtime_close_fault(state, RuntimeCleanupFault::OwnerPoisoned),
    };
    let Some(cell) = owner.as_ref() else { return RuntimeCloseStatus::Complete };
    {
        let instance = match cell.background_instance() {
            Ok(instance) => instance,
            Err(RuntimeInstanceRefusal::Contended) => return RuntimeCloseStatus::Ready,
            Err(RuntimeInstanceRefusal::Poisoned) => return runtime_close_fault(state, RuntimeCleanupFault::InstancePoisoned),
        };
        if !instance.app.close_terminal_is_empty()||!instance.surface_contexts.original_terminal_is_empty() {
            return runtime_close_fault(state, RuntimeCleanupFault::InstanceNotDrained);
        }
        let maintenance = match cell.maintenance_pump.try_lock() {
            Ok(maintenance) => maintenance,
            Err(std::sync::TryLockError::WouldBlock) => return RuntimeCloseStatus::Ready,
            Err(std::sync::TryLockError::Poisoned(_)) => return runtime_close_fault(state, RuntimeCleanupFault::MaintenancePoisoned),
        };
        if !maintenance.terminal_is_empty() {
            return runtime_close_fault(state, RuntimeCleanupFault::MaintenanceNotDrained);
        }
    }
    {
        let pages=match cell.result_pages.try_lock(){Ok(pages)=>pages,Err(std::sync::TryLockError::WouldBlock)=>return RuntimeCloseStatus::Ready,Err(std::sync::TryLockError::Poisoned(_))=>return runtime_close_fault(state,RuntimeCleanupFault::OwnerPoisoned)};
        if !pages.terminal_is_empty(){return runtime_close_fault(state,RuntimeCleanupFault::InstanceNotDrained)}
    }
    let detached = owner.take().expect("captured owner remains under the same guard");
    match std::sync::Arc::try_unwrap(detached) {
        Ok(cell) => {
            drop(cell);
            RuntimeCloseStatus::Complete
        }
        Err(detached) => {
            **owner = Some(detached);
            RuntimeCloseStatus::ExternalWait
        }
    }
}
#[doc(hidden)]
pub fn runtime_close_fault<PA: PluginApp>(state: &RuntimeCloseWorkerState<PA>, cause: RuntimeCleanupFault) -> RuntimeCloseStatus {
    #[cfg(test)]
    state.last_fault_origin.store(cause as u8, Ordering::SeqCst);
    #[cfg(not(test))]
    let _ = state;
    RuntimeCloseStatus::Fault(cause)
}
/// 🧭️ A preparation without an entered callback has no fresh close reading.
#[doc(hidden)]
pub fn runtime_close_reading(entered:bool,progress:Option<PluginLifecycleStep>,contended:bool)->(Option<PluginLifecycleStep>,bool){if entered{(progress,contended)}else{(None,true)}}
/// ⏸️ Preserve a no-progress prepared outcome for the next turn rather than polling it repeatedly.
#[doc(hidden)]
pub fn runtime_close_preparation_stalled(entered:bool,before:RetainedCloneProgress,after:RetainedCloneProgress,work_before:u128,work_after:u128)->bool{!entered&&before==after&&work_before==work_after}
#[doc(hidden)]
pub fn runtime_close_cleanup_pump_one<PA: PluginApp + 'static>(state: &std::sync::Arc<RuntimeCloseWorkerState<PA>>, pump: &mut RuntimeCloseCleanupPump<PA>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<RuntimeCloseStatus,semio_framework_job::OriginalTurnFailure> {
    if pump.rejected.as_ref().is_some_and(|source|source.terminal_is_empty()){semio_plugin_ownership::reserved_job_session::RefusedWorkerSource::retire_empty(&mut pump.rejected,cx)?;return Ok(RuntimeCloseStatus::Ready)}
    if pump.terminal||cx.is_cancelled(){if let Some(source)=pump.rejected.as_mut(){source.close_step(cx)?;return Ok(RuntimeCloseStatus::Ready)}}

    runtime_close_phase(state, 0);
    if cx.is_cancelled()||cx.deadline_exceeded(){
        let app=runtime_close_owned_app_source(state,cx)?;
        if !matches!(app,semio_framework_job::InteractiveJobCloseStep::Complete{progress} if progress==RetainedCloneProgress::default()){return Ok(RuntimeCloseStatus::Ready)}
        let worker=pump.close_step(cx)?;
        return Ok(if matches!(worker,semio_framework_job::InteractiveJobCloseStep::Complete{progress} if progress==RetainedCloneProgress::default()){RuntimeCloseStatus::Complete}else{RuntimeCloseStatus::Ready});
    }
    let grant=cx.retained_grant();
    if let Some(rejected)=pump.rejected.as_mut().filter(|pending|!pending.admission_pending()||cx.is_cancelled()){
        if rejected.terminal_is_empty(){if grant.maximum_copy_bytes<size_of_val(rejected){return Ok(RuntimeCloseStatus::Ready);}drop(pump.rejected.take());return Ok(runtime_close_fault(state,RuntimeCleanupFault::AdmissionRejected));}
        rejected.close_step(cx)?;return Ok(RuntimeCloseStatus::Ready);
    }
    if pump.outcome_pending{
        let Some(session)=pump.session.as_mut()else{return Ok(runtime_close_fault(state,RuntimeCleanupFault::MissingSession));};
        if !session.acknowledge_outcome(cx)?{return Ok(RuntimeCloseStatus::Ready);}
        pump.outcome_pending=false;
        let Some(job) = session.checked_out_job_mut() else { return Ok(runtime_close_fault(state, RuntimeCleanupFault::CheckedOutJob)) };
        let (progress,contended)=runtime_close_reading(pump.callback_entered,job.progress,job.contended);
        pump.complete = matches!(progress,Some(PluginLifecycleStep::Complete(_)));
        pump.blocked = matches!(progress, Some(PluginLifecycleStep::Blocked { .. }));
        let (status, credit_us) = runtime_close_stall_verdict(contended || cx.should_yield(), progress, &state.stalled_steps, &state.stall_since_us, semio_framework_job::default_now_us());
        pump.pending_status = status;
        if let Ok(mut reading) = state.last_reading.lock() { *reading = format!("{}{}", runtime_cleanup_reading_label(progress), if contended { " (starved)" } else { "" }); }
        if let Some(cause) = pump.pending_status.cause() {
            state.stall_credit_spent_us.store(credit_us, Ordering::SeqCst);
            runtime_close_fault(state, cause);
        }
        pump.resume_pending=true;
        return Ok(RuntimeCloseStatus::Ready);
    }
    if pump.resume_pending{
        pump.resume_pending=false;
        if pump.terminal{if let Some(session)=pump.session.as_mut(){session.begin_close();}return Ok(RuntimeCloseStatus::Ready);}
        return Ok(if pump.session.as_mut().is_some_and(|session|session.resume().is_err()){runtime_close_fault(state,RuntimeCleanupFault::Resume)}else{pump.pending_status});
    }
    if pump.terminal{
        let Some(session)=pump.session.as_mut()else{return Ok(runtime_close_fault(state,RuntimeCleanupFault::MissingSession));};
        if !session.terminal_is_empty(){session.close_step(cx)?;return Ok(RuntimeCloseStatus::Ready);}
        if grant.maximum_copy_bytes<size_of_val(session){return Ok(RuntimeCloseStatus::Ready);}
        drop(pump.session.take());pump.terminal=false;
        return Ok(if pump.faulted{runtime_close_fault(state,RuntimeCleanupFault::PriorOutcome)}else if pump.blocked{RuntimeCloseStatus::ExternalWait}else if pump.complete{RuntimeCloseStatus::Complete}else{pump.pending_status});
    }
    if pump.session.is_none()&&pump.rejected.is_none(){let grant=cx.retained_grant();if cx.should_yield()||cx.is_cancelled()||grant.maximum_items==0||grant.maximum_depth==0{return Ok(RuntimeCloseStatus::Ready)}cx.consume_retained(RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);pump.rejected=Some(semio_plugin_ownership::reserved_job_session::RefusedWorkerSource::pending(RuntimeCloseCleanupJob { state: Some(std::sync::Arc::downgrade(state)), instance_id: state.instance_id, progress: None, contended: false, publication: semio_plugin_job::reserved_job_outcomes::CleanupPublication::new(), closing: false },(cx.operation(),cx.generation())));}
    if let Some(pending)=pump.rejected.as_mut(){
        let config=semio_framework_job_worker_authority::BatchDriveConfig{retained:cx.retained_grant(),site:"plugin_runtime_close_cleanup",stage:semio_framework_job::InteractiveStage::InteractiveStep,fuel_per_step:cx.fuel_remaining(),step_budget_us:RUNTIME_CLOSE_INNER_GRANT_US};
        pending.admit_pending_batch(config,&mut pump.session,cx)?;
        return Ok(RuntimeCloseStatus::Ready);
    }
    let Some(session) = pump.session.as_mut() else { return Ok(runtime_close_fault(state, RuntimeCleanupFault::MissingSession)) };
    runtime_close_phase(state, 22);
    let before=cx.retained_progress();let work_before=cx.original_work_units_spent();
    let stepped = session.step_on_original_caller(cx);
    runtime_close_phase(state, 23);
    match stepped {
        Ok(semio_framework_job_worker::WorkerJobPoll::Outcome | semio_framework_job_worker::WorkerJobPoll::Terminal) => {}
        Ok(_) => {pump.pause_after_pump=runtime_close_preparation_stalled(false,before,cx.retained_progress(),work_before,cx.original_work_units_spent());return Ok(RuntimeCloseStatus::Ready)},
        Err(failure) => return Err(failure),
    }
    runtime_close_phase(state, 3);
    if !session.checkout_outcome() {
        return Ok(runtime_close_fault(state, RuntimeCleanupFault::Checkout));
    }
    if !session.take_checked_out_retained_step_receipt().is_some_and(|(issued, progress)| progress.fits(issued)) { return Ok(runtime_close_fault(state, RuntimeCleanupFault::TakeOutcome)); }
    pump.callback_entered=session.callback_verdict().is_some();
    pump.pause_after_pump=runtime_close_preparation_stalled(pump.callback_entered,before,cx.retained_progress(),work_before,cx.original_work_units_spent());
    if let Some(continuation) = session.checked_out_continuation() {
        let prior = RuntimeClosePriorOutcome::continuation(continuation.callback.is_some(), continuation.qualification.is_some(), continuation.receipt_qualification.is_some());
        state.prior_outcome.store(prior as u8, Ordering::SeqCst);
        let cause = continuation.callback.or(continuation.qualification).or(continuation.receipt_qualification);
        debug_cleanup_continuation("close", state.instance_id, cause);
        pump.terminal = true;
        pump.faulted = true;
        return Ok(RuntimeCloseStatus::Ready);
    }
    let (terminal, faulted) = match session.checked_out_outcome() {
        Ok(Some(view)) => {
            match &view {
                semio_framework_job::JobOutcomeView::Fault { .. } => state.prior_outcome.store(RuntimeClosePriorOutcome::WorkerFault as u8, Ordering::SeqCst),
                semio_framework_job::JobOutcomeView::Cancelled { .. } => state.prior_outcome.store(RuntimeClosePriorOutcome::Cancelled as u8, Ordering::SeqCst),
                _ => {}
            }
            #[cfg(test)]
            if let semio_framework_job::JobOutcomeView::Fault { detail, .. } = &view {
                if let Some(bytes) = detail.single_page() {
                    let mut last_fault = state.last_fault.lock().unwrap();
                    let count = bytes.len().min(last_fault.len());
                    last_fault[..count].copy_from_slice(&bytes[..count]);
                }
            }
            (view.is_terminal(), matches!(view, semio_framework_job::JobOutcomeView::Fault { .. } | semio_framework_job::JobOutcomeView::Cancelled { .. }))
        }
        Ok(None) => (false, false),
        Err(_) => return Ok(runtime_close_fault(state, RuntimeCleanupFault::TakeOutcome)),
    };
    runtime_close_phase(state, 4);
    pump.terminal = terminal;
    pump.faulted = faulted;
    pump.outcome_pending = true;
    Ok(RuntimeCloseStatus::Ready)
}
fn run_runtime_close_turn<PA:PluginApp+'static>(state:&std::sync::Arc<RuntimeCloseWorkerState<PA>>,cx:&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>{
    if cx.retirement_should_yield(){return Ok(())}
    state.status.store(RuntimeCloseStatus::Queued.repr(),Ordering::SeqCst);
    let mut clock=cx.clock_source();let measured=runtime_callback_clock_begin(&mut clock);
    let Some(status)=run_runtime_close_turn_inner(state,cx)?else{return Ok(())};
    match measured.and_then(|start|runtime_callback_clock_elapsed(&mut clock,start)){Ok(elapsed)=>runtime_close_publish_turn(state,status,elapsed),Err(cause)=>{state.last_callback_elapsed_us.store(u64::MAX,Ordering::SeqCst);state.status.store(runtime_close_fault(state,cause).repr(),Ordering::SeqCst);}}Ok(())
}
#[doc(hidden)]
pub fn runtime_callback_clock_begin(now_us: &mut impl FnMut() -> Option<u64>) -> Result<(u64, u64), RuntimeCleanupFault> {
    let start = now_us().ok_or(RuntimeCleanupFault::Clock)?;
    let preflight = now_us().ok_or(RuntimeCleanupFault::Clock)?;
    if preflight < start {
        return Err(RuntimeCleanupFault::ClockRegression);
    }
    Ok((start, preflight))
}
#[doc(hidden)]
pub fn runtime_callback_clock_elapsed(now_us: &mut impl FnMut() -> Option<u64>, (start, preflight): (u64, u64)) -> Result<u64, RuntimeCleanupFault> {
    let finished = now_us().ok_or(RuntimeCleanupFault::Clock)?;
    if finished < preflight {
        return Err(RuntimeCleanupFault::ClockRegression);
    }
    Ok(finished - start)
}

#[doc(hidden)]
pub fn runtime_close_publish_turn<PA: PluginApp>(state: &RuntimeCloseWorkerState<PA>, status: RuntimeCloseStatus, elapsed_us: u64) {
    state.last_callback_elapsed_us.store(elapsed_us, Ordering::SeqCst);
    let verdict = if !matches!(status, RuntimeCloseStatus::Fault(_)) && semio_framework_trace::interactive_step_contract_violated(elapsed_us) {
        #[cfg(test)]
        debug_runtime_line(format_args!("[TRACE] native close deadline instance={} generation={} candidate={status:?} elapsed_us={elapsed_us}", state.instance_id, state.generation.0));
        state.deadline_resume.store(status.repr(), Ordering::SeqCst);
        let _ = state.deadline_elapsed_us.compare_exchange(0, elapsed_us, Ordering::SeqCst, Ordering::SeqCst);
        RuntimeCloseStatus::DeadlineYield
    } else {
        state.deadline_resume.store(u8::MAX, Ordering::SeqCst);
        status
    };
    state.status.store(verdict.repr(), Ordering::SeqCst);
}
pub async fn plugin_destroy_app<PA: PluginApp + 'static>(runtime: &PluginRuntime<PA>, instance_id: u32) -> Result<(), Fault> {
    plugin_begin_instance_close(runtime, instance_id, None).map(|_| ())
}
/// 🧹️ Whether one reactor turn keeps pumping the oldest quarantined close: only while the ladder is still `Ready` and the last step was not a stalled one, because a stall is counted per funded turn and a second fruitless pump of the same turn would echo it.
pub fn runtime_close_pump_continues(status: RuntimeCloseStatus, stalled_steps: u8) -> bool {
    matches!(status, RuntimeCloseStatus::Ready) && stalled_steps == 0
}
/// 🧹️ Close pump steps one reactor turn may spend on the oldest quarantined close: one step releases a few owners, so a document-scaled instance must drain in slices proportional to its size and not one step per host round trip. Bounded by the retirement budget of the turn and ended by the first step that released nothing, because that step waits on the other close ladders of the turn and a zero-progress stall is counted per funded turn.
pub const RUNTIME_CLOSE_PUMPS_PER_TURN: usize = 256;
/// 🚪️ A faulted close is TERMINAL for this instance: the entry leaves quarantine with the
/// verdict, so the same dead lifetime cannot re-raise it on every later cursor pass (which,
/// now that the reactor turn survives a close fault, would be an unbounded fault storm).
/// `ZeroProgress` quotes the stall credit it actually spent; every other cause quotes the
/// turn cost it was measured against.
pub fn plugin_step_close_cleanup<PA: PluginApp + 'static>(runtime:&PluginRuntime<PA>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
    cx.with_original_retirement(|cx|{
    let quarantine=runtime.close_quarantine.try_borrow().map_err(|_|plugin_internal_fault("runtime close quarantine is busy"))?;
    let Some((index,instance_id,entry))=quarantine.next_entry_from(runtime.close_cleanup_cursor.get())else{return Ok(false)};
    let state=&entry.state;runtime.close_cleanup_cursor.set((index+1)%PLUGIN_RUNTIME_INSTANCE_SLOTS);
    match RuntimeCloseStatus::from_repr(state.status.load(Ordering::SeqCst)){
        RuntimeCloseStatus::Complete=>{drop(quarantine);let removed=runtime.close_quarantine.try_borrow_mut().map_err(|_|plugin_internal_fault("runtime close quarantine is busy"))?.take(instance_id);drop(removed);Ok(true)}
        RuntimeCloseStatus::Fault(cause)=>{
            let fault=state.close_fault(cause);
            drop(quarantine);
            let removed=runtime.close_quarantine.try_borrow_mut().map_err(|_|plugin_internal_fault("runtime close quarantine is busy"))?.take(instance_id);
            drop(removed);
            Err(fault.into())
        }
        _=>{let mut pumped=0usize;while pumped<RUNTIME_CLOSE_PUMPS_PER_TURN&&!cx.retirement_should_yield(){run_runtime_close_turn(state,cx)?;pumped+=1;let paused=state.pump.try_lock().is_ok_and(|mut pump|std::mem::take(&mut pump.pause_after_pump));if paused||!runtime_close_pump_continues(RuntimeCloseStatus::from_repr(state.status.load(Ordering::SeqCst)),state.stalled_steps.load(Ordering::SeqCst)){break}}Ok(pumped>0)}
    }
    })
}

pub(crate) fn deferred_live_cleanup_is_runnable(has_ingress: bool, starved: bool, pending: impl FnOnce() -> bool) -> bool {
    (has_ingress || !starved) && pending()
}

/// 🔔️ Requests an idle turn for deferred live retirement. Ingress can enqueue fresh work after the last maintenance reading.
pub fn plugin_deferred_live_cleanup_runnable<PA: PluginApp>(runtime: &PluginRuntime<PA>, has_ingress: bool) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    let instances = runtime.instances.try_borrow().map_err(|_| plugin_internal_fault("runtime instance authority is busy"))?;
    let guest_lifetimes = runtime.guest_lifetimes.try_borrow().map_err(|_| plugin_internal_fault("lifecycle authority is busy"))?;
    let mut cursor = 0;
    let mut runnable = false;
    while let Some((index, id, cell)) = instances.next_entry_from(cursor) {
        if index < cursor { break; }
        cursor = index + 1;
        if guest_lifetimes.get(id).is_some_and(|slot| !slot.cell.is_live()) { continue; }
        let starved = cell.maintenance_starved.load(Ordering::Relaxed);
        let pending = match cell.instance.try_lock() {
            Ok(instance) => cell.deferred_retirement.observe(instance.app.mounted_deferred_retirement_pending(id), has_ingress),
            Err(std::sync::TryLockError::WouldBlock) => cell.deferred_retirement.runnable(),
            Err(std::sync::TryLockError::Poisoned(_)) => return Err(plugin_internal_fault("deferred live cleanup authority is poisoned").into()),
        };
        runnable |= deferred_live_cleanup_is_runnable(has_ingress, starved, || pending);
    }
    Ok(runnable)
}

/// 🌡️ Whether the instance the last [`plugin_step_live_cleanup`] stepped still reports
/// maintenance pressure — the reactor turn keeps stepping while this holds, bounded by
/// [`LIVE_CLEANUP_PRESSURE_STEPS_PER_TURN`] and its retirement deadline.
pub fn plugin_live_cleanup_under_pressure<PA: PluginApp + 'static>(runtime: &PluginRuntime<PA>) -> bool {
    runtime.live_cleanup_pressure.get()
}
/// 🔁️ Whether a turn steps the live pump again: only while the previous step moved retained stock, and then only for a waiting command or a pressured instance. A unit that quotes work it cannot do therefore costs a turn one step, never [`LIVE_CLEANUP_PRESSURE_STEPS_PER_TURN`].
#[doc(hidden)]
pub fn runtime_live_cleanup_repeats(moved: bool, command_waits: bool, under_pressure: bool) -> bool {
    moved && (command_waits || under_pressure)
}
/// 🚚️ Whether the live pump stepped last moved retained stock.
pub fn plugin_live_cleanup_moved<PA: PluginApp + 'static>(runtime: &PluginRuntime<PA>) -> bool {
    runtime.live_cleanup_moved.get()
}
/// 🍽️ Whether any live instance has maintenance work queued ([`runtime_live_cleanup_work_queued`]), so a turn whose retained command waits may repeat the pump step; a contended instance counts as holding work.
pub fn plugin_live_cleanup_has_work<PA: PluginApp>(runtime: &PluginRuntime<PA>) -> bool {
    let Ok(instances) = runtime.instances.try_borrow() else { return false };
    let mut cursor = 0;
    while let Some((index, _, cell)) = instances.next_entry_from(cursor) {
        if index < cursor { break; }
        cursor = index + 1;
        match cell.instance.try_lock() {
            Ok(instance) => {
                let app = &instance.app;
                if runtime_live_cleanup_work_queued(app.maintenance_terminal_is_empty(), app.maintenance_retirement_demands(usize::MAX, u64::MAX).map_or(true, |demand| demand != Default::default())) { return true }
            }
            Err(std::sync::TryLockError::WouldBlock) => return true,
            Err(std::sync::TryLockError::Poisoned(_)) => {}
        }
    }
    false
}
/// 🌡️ Maintenance steps one reactor turn may spend on pressured instances. A live commit cadence
/// displaces three or more owners per commit and at most one commit lands per turn, so this
/// burst drains faster than any cadence fills while the fair single step stays the idle cost.
pub const LIVE_CLEANUP_PRESSURE_STEPS_PER_TURN: usize = 32;
/// 🔁️ Marks whether the next [`plugin_step_live_cleanup`] is a repeat pump of the reactor turn that already pumped once, so its fruitless readings are echoes of the first pump and the stall is counted per turn.
pub fn plugin_mark_live_cleanup_repeat<PA: PluginApp + 'static>(runtime: &PluginRuntime<PA>, repeat: bool) {
    runtime.live_cleanup_repeat.set(repeat);
}
pub fn plugin_step_live_cleanup<PA: PluginApp + 'static>(runtime:&PluginRuntime<PA>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
    cx.with_original_retirement(|cx|{
    let instances=runtime.instances.try_borrow().map_err(|_|plugin_internal_fault("runtime instance authority is busy"))?;
    let Some((index,_,cell))=instances.next_entry_from(runtime.live_cleanup_cursor.get())else{runtime.live_cleanup_pressure.set(false);return Ok(false)};
    runtime.live_cleanup_cursor.set((index+1)%PLUGIN_RUNTIME_INSTANCE_SLOTS);let stepped=plugin_step_live_cleanup_cell(cell,runtime.live_cleanup_repeat.get(),cx);runtime.live_cleanup_pressure.set(cell.maintenance_pressure.load(Ordering::Relaxed)&&!cell.maintenance_starved.load(Ordering::Relaxed));runtime.live_cleanup_moved.set(cell.maintenance_pump.try_lock().is_ok_and(|pump|pump.moved));stepped
    })
}

thread_local!{static REPORTED_LIVE_FAULTS:std::cell::RefCell<std::collections::BTreeSet<(u32,u8)>>=const{std::cell::RefCell::new(std::collections::BTreeSet::new())};}

/// 🩹️ A fault of the live lane ends the cleanup job it names and nothing else: it is taken once, the lane's debts are cleared
/// and the next turn starts a fresh job, so the cleanup of one operation never ends the guest and its unsaved work.
#[doc(hidden)]
pub fn runtime_live_cleanup_take_fault(status:&AtomicU8,prior_outcomes:&AtomicU32,stalled_steps:&AtomicU32,stall_since_us:&AtomicU64)->Option<RuntimeCleanupFault>{
    let RuntimeMaintenanceStatus::Fault(cause)=RuntimeMaintenanceStatus::from_repr(status.load(Ordering::SeqCst))else{return None};
    prior_outcomes.store(0,Ordering::SeqCst);
    stalled_steps.store(0,Ordering::SeqCst);
    stall_since_us.store(0,Ordering::SeqCst);
    status.store(RuntimeMaintenanceStatus::Ready.repr(),Ordering::SeqCst);
    Some(cause)
}

fn plugin_step_live_cleanup_cell<PA:PluginApp+'static>(cell:&std::sync::Arc<RuntimeAppCell<PA>>,repeat:bool,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
    if cx.retirement_should_yield(){return Ok(false)}
    if let Some(cause)=runtime_live_cleanup_take_fault(&cell.maintenance_status,&cell.maintenance_prior_outcomes,&cell.maintenance_stalled_steps,&cell.maintenance_stall_since_us){
        if REPORTED_LIVE_FAULTS.with_borrow_mut(|reported|reported.insert((cell.id,cause as u8))){
            let fault=runtime_cleanup_fault_with_reading("live",cause,cell.id,cell.maintenance_fault_us.load(Ordering::SeqCst),&cell.stall_reading());
            semio_plugin_abi::pure::log("error",&fault.message);
        }
    }
    cell.maintenance_repeat.store(repeat,Ordering::SeqCst);
    let generation=semio_framework_job::Generation(cell.maintenance_generation.load(Ordering::SeqCst));
    run_runtime_live_cleanup_turn(cell,generation,cx)?;Ok(true)
}

#[cfg(test)]
mod pump_cycle_laws {
    use super::*;
    use semio_framework_value::serde_json;

    #[test]
    fn one_turn_completes_its_pump_cycles_while_it_can_pay() {
        let law: serde_json::Value = serde_json::from_str(include_str!("pump-cycle-cases.json")).unwrap();
        assert_eq!(law["cycle"].as_array().unwrap().len(), RUNTIME_LIVE_CLEANUP_PUMP_CYCLE_EVENTS);
        let count = |value: &serde_json::Value| value.as_u64().unwrap() as usize;
        assert_eq!(count(&law["cyclesPerTurn"]), RUNTIME_LIVE_CLEANUP_PUMP_CYCLES_PER_TURN);
        for row in law["gate"].as_array().unwrap() {
            let flag = |name: &str| row[name].as_bool().unwrap();
            assert_eq!(runtime_live_cleanup_cycle_open(count(&row["event"]), flag("ready"), flag("cancelled"), flag("yielding"), count(&row["items"]), count(&row["depth"]), flag("further")), flag("open"), "{}", row["id"]);
        }
    }
}

#[cfg(test)]
mod pump_cycle_load_laws {
    use super::*;
    use semio_framework_value::serde_json;

    /// ⚖️ LAW: a document load costs at most the fixture's turns, because a turn completes the pump cycle it starts instead of taking one caller event.
    #[test]
    fn a_load_takes_no_more_turns_than_its_pump_cycles_need() {
        let law: serde_json::Value = serde_json::from_str(include_str!("pump-cycle-load-cases.json")).unwrap();
        for row in law["rows"].as_array().unwrap() {
            let number = |name: &str| row[name].as_u64().unwrap();
            let (mut position, mut done, mut turns) = (0, 0, 0_u64);
            while done < number("units") {
                turns += 1;
                let (mut event, mut elapsed, mut moved) = (0, 0, false);
                while done < number("units") && runtime_live_cleanup_cycle_open(event, true, false, false, 64, 8, moved && elapsed < number("sliceUs")) {
                    let step = position == 2;
                    elapsed += number(if step { "stepUs" } else { "eventUs" });
                    done += if step { number("unitsPerStep") } else { 0 };
                    moved |= position == 3;
                    position = (position + 1) % RUNTIME_LIVE_CLEANUP_PUMP_CYCLE_EVENTS;
                    event += 1;
                }
            }
            assert!(turns <= number("turns"), "{}: {turns} turns", row["id"]);
        }
    }
}

#[cfg(test)]
mod fault_reading_laws {
    use super::*;
    use semio_framework_value::serde_json;

    #[test]
    fn ack_preserves_the_original_fault_reading() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("fault-reading-cases.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let detail = row["detail"].as_str().map(str::as_bytes);
            let mut reading = runtime_live_cleanup_fault_reading(detail);
            runtime_live_cleanup_observe_reading(&mut reading, row["faulted"].as_bool().unwrap(), Some(PluginLifecycleStep::AwaitingInput { reason: "custody" }));
            assert_eq!(reading, row["expected"].as_str().unwrap(), "{}", row["id"]);
        }
    }

    #[test]
    fn cancelled_outcome_classification_drives_prior_terminal_verdict() {
        use semio_framework_job::{Generation, JobOutcomeBorrow, OperationId, RetainedCloneGrant};
        use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
        let rows: serde_json::Value = serde_json::from_str(include_str!("outcome-cases.json")).unwrap();
        let stock = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
        for row in rows.as_array().unwrap() {
            let mut caller = OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), stock, || Some(1), u64::MAX, 1 << 20);
            let consecutive = AtomicU32::new(0);
            for (event, expected) in row["events"].as_array().unwrap().iter().zip(row["statuses"].as_array().unwrap()) {
                let failed = caller.turn(stock, |cx| {
                    let mut descriptor = match event.as_str().unwrap() {
                        "cancelled" => JobOutcomeBorrow::admit_cancelled(cx)?,
                        "complete" => JobOutcomeBorrow::admit_complete(cx, None, None)?,
                        _ => panic!("unknown outcome"),
                    }.expect("paid outcome admission").into_descriptor();
                    let failed = match event.as_str().unwrap() {
                        "cancelled" => runtime_live_outcome_failed(&descriptor.cancelled()?),
                        _ => runtime_live_outcome_failed(&descriptor.complete(None, None)?),
                    };
                    let step = descriptor.acknowledge(cx.retained_grant()).result?;
                    cx.consume_retained(step.progress())?;
                    Ok(failed)
                }).unwrap();
                let status = runtime_live_prior_outcome_status(failed, &consecutive, RuntimeMaintenanceStatus::Ready);
                assert_eq!(matches!(status, RuntimeMaintenanceStatus::Fault(RuntimeCleanupFault::PriorOutcome)), expected.as_str() == Some("fault"), "{}", row["id"]);
            }
            caller.retire(stock);
        }
    }
}

#[cfg(test)]
mod live_cleanup_scheduling_laws {
    use super::*;
    use semio_framework_value::serde_json;

    #[test]
    fn an_idle_pump_costs_nothing_and_a_waiting_command_repeats_only_over_queued_work() {
        let law: serde_json::Value = serde_json::from_str(include_str!("live-cleanup-scheduling-cases.json")).unwrap();
        for row in law["owes"].as_array().unwrap() {
            assert_eq!(runtime_live_cleanup_pump_owes(row["inFlight"].as_bool().unwrap(), row["appSettled"].as_bool().unwrap()), row["owes"].as_bool().unwrap(), "{}", row["id"]);
        }
        for row in law["steps"].as_array().unwrap() {
            let flag = |name: &str| row[name].as_bool().unwrap();
            assert_eq!(runtime_live_cleanup_repeats(flag("moved"), flag("commandWaits"), flag("underPressure")), flag("repeats"), "{}", row["id"]);
        }
        for row in law["repeats"].as_array().unwrap() {
            assert_eq!(runtime_live_cleanup_work_queued(row["appSettled"].as_bool().unwrap(), row["unitQuotesWork"].as_bool().unwrap()), row["queued"].as_bool().unwrap(), "{}", row["id"]);
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🩹️live-fault/🦀️.rs"]
mod live_fault_laws;
