//! ⏱️ Language-neutral deadline vectors and the actual driver entry boundary.

use super::*;
use super::testing::Fixture;

//#region 🧪️DriverProbe
thread_local! { static CLOCK: std::cell::Cell<Option<Option<u64>>> = const { std::cell::Cell::new(None) }; }

/// 🕰️ The fixture clock is installed process-wide by [`install_microsecond_clock`], so an UNBOUND
/// thread must still read a real monotonic source — otherwise one test's fixture reading silently
/// becomes every other test's platform clock, and the tests that measure real precision or real
/// elapsed time have no subject left to measure.
fn platform_now_us() -> Option<u64> {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    u64::try_from(START.get_or_init(std::time::Instant::now).elapsed().as_micros()).ok()
}

fn now() -> Option<u64> { CLOCK.with(std::cell::Cell::get).unwrap_or_else(platform_now_us) }

/// 🔗️ Binds this thread's fixture reading, including a deliberately absent one.
fn bind_clock(reading: Option<u64>) { CLOCK.with(|clock| clock.set(Some(reading))); }

/// ✂️ Returns this thread to the real platform clock.
fn unbind_clock() { CLOCK.with(|clock| clock.set(None)); }

struct EntryProbe { entered: usize, closing: bool }

impl InteractiveJob for EntryProbe {
    fn step<'a>(&'a mut self,cx:&mut StepContext<'_>,_:&mut OriginalJobReturnClaim<'_>)->InteractiveJobStep<'a>{
        fn body<'b>(this:&'b mut EntryProbe,cx:&mut StepContext<'_>)->Result<Option<JobOutcomeBorrow<'b>>,OriginalTurnFailure>{
        this.entered += 1;
        JobOutcomeBorrow::admit_yield(cx).map_err(OriginalTurnFailure::from)
    }
        InteractiveJobStep::from_callback(body(self,cx))
    }
    fn borrow_outcome<'a>(&'a self,descriptor:&'a JobOutcomeDescriptor)->Result<JobOutcomeView<'a>,ValueError>{match descriptor.kind(){JobOutcomeKind::Yield=>descriptor.yielded(),JobOutcomeKind::Cancelled=>descriptor.cancelled(),_=>Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"fixture requires original yielded descriptor"))}}

    fn begin_close(&mut self) { self.closing = true; }
    fn close_step(&mut self,_:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{Ok(InteractiveJobCloseStep::Complete{progress:Default::default()})}
    fn terminal_is_empty(&self) -> bool { self.closing }
}

//#endregion 🧪️DriverProbe

//#region 🚧️DeadlineAdmission
#[test]
fn retained_worker_enters_its_job_once_per_admitted_original_turn_and_never_without_original_authority() {
    for (grant, expected_entries) in [(TEST_RETAINED_POLICY, 1), (RetainedCloneGrant { maximum_items: 0, ..TEST_RETAINED_POLICY }, 0), (RetainedCloneGrant { maximum_depth: 0, ..TEST_RETAINED_POLICY }, 0)] {
        bind_clock(Some(1_000));
        let params = BatchJobParams { operation: allocate_operation_id(), generation: Generation(1), cancel: root_cancel_token(), config: BatchDriveConfig { retained:TEST_RETAINED_POLICY, site: "microsecond-worker", stage: InteractiveStage::InteractiveStep, fuel_per_step: 1, step_budget_us: 500 }, now_us: now };
        let mut authority=Fixture::admit(EntryProbe{entered:0,closing:false},params);
        let terminal=authority.turns(grant,64);
        let entered=authority.owner.job().entered;
        authority.close();
        assert!(!terminal);
        assert_eq!(entered, expected_entries);
    }
}

/// 🎲️ A real 500 µs grant is spent by wall time, and a loaded host may deschedule this thread for
/// longer than that between reading the grant's start and the first step — an honest overrun that
/// admits no step. Fresh attempts separate that from a clock or budget defect, which fails them all.
const REAL_CLOCK_ATTEMPTS: usize = 64;

#[test]
fn microsecond_platform_clock_and_real_half_ms_worker_progress() {
    unbind_clock();
    let start = default_now_us().unwrap();
    let mut submillisecond_sample = false;
    for _ in 0..10_000 {
        let current = default_now_us().unwrap();
        assert!(current >= start);
        submillisecond_sample |= current % 1_000 != 0;
        if submillisecond_sample { break; }
    }
    assert!(submillisecond_sample, "platform clock lost microsecond precision");
    let entered = (0..REAL_CLOCK_ATTEMPTS)
        .map(|_| {
            let params = BatchJobParams { operation: allocate_operation_id(), generation: Generation(1), cancel: root_cancel_token(), config: BatchDriveConfig { retained:TEST_RETAINED_POLICY, site: "microsecond-real-worker", stage: InteractiveStage::InteractiveStep, fuel_per_step: 1, step_budget_us: 500 }, now_us: default_now_us };
            let mut authority=Fixture::admit(EntryProbe{entered:0,closing:false},params);
            assert!(!authority.callback(TEST_RETAINED_POLICY));
            let entered=authority.owner.job().entered;authority.close();entered
        })
        .find(|entered| *entered != 0);
    assert_eq!(entered, Some(1), "a real 500 µs grant admits exactly one step whenever this thread is not descheduled past it");
}

//#endregion 🧵️RetainedWorker



//#region 📒️SustainedOverrun
/// 🐢️ Sleeps for real on its slow steps and reports the wall time it actually burned to the same
/// installed monotonic clock the watchdog reads, so "the thread was descheduled once" and "this step
/// never fits the ceiling" differ only in how many steps are slow — exactly as they do in production.
struct SlowProbe {
    remaining_slow_steps: usize,
    steps: usize,
    closing: bool,
}

impl InteractiveJob for SlowProbe {
    fn step<'a>(&'a mut self,cx:&mut StepContext<'_>,_:&mut OriginalJobReturnClaim<'_>)->InteractiveJobStep<'a>{
        fn body<'b>(this:&'b mut SlowProbe,cx:&mut StepContext<'_>)->Result<Option<JobOutcomeBorrow<'b>>,OriginalTurnFailure>{
        this.steps += 1;
        let slow = this.remaining_slow_steps > 0;
        if slow {
            this.remaining_slow_steps -= 1;
        }
        let started = std::time::Instant::now();
        if slow {
            std::thread::sleep(std::time::Duration::from_micros(semio_framework_trace::INTERACTIVE_STEP_CEILING_US + 2_000));
        }
        let elapsed_us = u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX);
        bind_clock(now().map(|value| value.saturating_add(elapsed_us)));
        JobOutcomeBorrow::admit_yield(cx).map_err(OriginalTurnFailure::from)
    }
        InteractiveJobStep::from_callback(body(self,cx))
    }
    fn borrow_outcome<'a>(&'a self,descriptor:&'a JobOutcomeDescriptor)->Result<JobOutcomeView<'a>,ValueError>{match descriptor.kind(){JobOutcomeKind::Yield=>descriptor.yielded(),JobOutcomeKind::Cancelled=>descriptor.cancelled(),_=>Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"fixture requires original yielded descriptor"))}}
    fn begin_close(&mut self) { self.closing = true; }
    fn close_step(&mut self,_:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{Ok(InteractiveJobCloseStep::Complete{progress:Default::default()})}
    fn terminal_is_empty(&self) -> bool { self.closing }
}

fn drive_slow_probe(slow_steps: usize, attempts: usize) -> (usize, Option<usize>, u32, u32, u64) {
    assert!(install_microsecond_clock(now).is_ok());
    bind_clock(Some(1_000));
    let params = BatchJobParams {
        operation: allocate_operation_id(),
        generation: Generation(1),
        cancel: root_cancel_token(),
        config: BatchDriveConfig { retained:TEST_RETAINED_POLICY, site: "sustained-overrun-probe", stage: InteractiveStage::InteractiveStep, fuel_per_step: 1, step_budget_us: INTERACTIVE_LANE_WALL_US },
        now_us: now,
    };
    let mut authority=Fixture::admit(SlowProbe{remaining_slow_steps:slow_steps,steps:0,closing:false},params);
    let mut quarantined_at = None;
    for attempt in 0..attempts {
        let terminal=authority.callback(TEST_RETAINED_POLICY);
        if authority.owner.original.fault_pending && quarantined_at.is_none(){quarantined_at=Some(attempt);}
        if terminal {if quarantined_at.is_none(){quarantined_at=Some(attempt);}break;}
        authority.acknowledge();
    }
    assert_eq!(matches!(authority.owner.outcome_descriptor(), Some(original) if original.kind()==JobOutcomeKind::Fault), quarantined_at.is_some());
    let ledger = *authority.owner.overrun_ledger();
    let steps=authority.owner.job().steps;authority.close();
    (steps, quarantined_at, ledger.consecutive_overruns(), ledger.total_overruns(), ledger.worst_elapsed_us())
}

#[test]
fn descheduled_step_over_the_ceiling_is_recorded_and_the_job_keeps_running() {
    let attempts = usize::try_from(semio_framework_trace::SUSTAINED_OVERRUN_QUARANTINE_STEPS).unwrap() + 2;
    let (steps, quarantined_at, consecutive, total, worst_us) = drive_slow_probe(1, attempts);
    assert_eq!(quarantined_at, None, "one over-ceiling wall reading is the machine, not the job");
    assert_eq!(steps, attempts, "every later step must still run");
    assert_eq!(consecutive, 0, "a step that fit the ceiling clears the run");
    assert_eq!(total, 1);
    assert!(worst_us >= semio_framework_trace::INTERACTIVE_STEP_CEILING_US, "the overrun really happened and was recorded");
}

#[test]
fn every_step_over_the_ceiling_is_quarantined_within_the_sustained_threshold() {
    let threshold = usize::try_from(semio_framework_trace::SUSTAINED_OVERRUN_QUARANTINE_STEPS).unwrap();
    let (steps, quarantined_at, consecutive, total, _) = drive_slow_probe(threshold + 4, threshold + 4);
    assert_eq!(quarantined_at, Some(threshold - 1), "a runaway step is stopped exactly at the threshold");
    assert_eq!(steps, threshold, "no step may run after the quarantine");
    assert_eq!(consecutive, u32::try_from(threshold).unwrap());
    assert_eq!(total, u32::try_from(threshold).unwrap());
}
//#endregion 📒️SustainedOverrun

//#region 🌐️PlatformClock
struct RetainedReceiptProbe{output:Vec<u8>,phase:u8,panic_after_birth:bool,closing:bool}
impl RetainedReceiptProbe{
 fn demand(&self)->semio_framework_value::RetirementDemand{semio_framework_value::RetirementDemand{copy_bytes:usize::from(self.phase==1)*23,capacity_bytes:usize::from(self.phase==0)*64,release_bytes:usize::from(self.phase==2)*self.output.capacity(),depth:3}}
}
impl InteractiveJob for RetainedReceiptProbe{
 fn step<'a>(&'a mut self,cx:&mut StepContext<'_>,_:&mut OriginalJobReturnClaim<'_>)->InteractiveJobStep<'a>{
        fn body<'b>(this:&'b mut RetainedReceiptProbe,cx:&mut StepContext<'_>)->Result<Option<JobOutcomeBorrow<'b>>,OriginalTurnFailure>{
  let grant=cx.retained_grant();let demand=this.demand();if grant.maximum_items==0||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes||grant.maximum_depth<demand.depth{return Ok(None);}
  let progress=match this.phase{0=>{this.output.try_reserve_exact(64).unwrap();RetainedCloneProgress{copied_items:1,retained_capacity_bytes:this.output.capacity(),..Default::default()}},1=>{this.output.extend_from_slice(b"original source payload");cx.consume_fuel(2);RetainedCloneProgress{copied_items:1,copied_bytes:23,..Default::default()}},2=>{let bytes=this.output.capacity();drop(std::mem::take(&mut this.output));RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()}},_=>return Ok(None)};
  cx.consume_retained(progress).unwrap();this.phase+=1;if this.panic_after_birth{panic!("actual receipt survives producer panic");}Ok(None)
 }
        InteractiveJobStep::from_callback(body(self,cx))
    }

 fn borrow_outcome<'a>(&'a self,descriptor:&'a JobOutcomeDescriptor)->Result<JobOutcomeView<'a>,ValueError>{match descriptor.kind(){JobOutcomeKind::Yield=>descriptor.yielded(),JobOutcomeKind::Cancelled=>descriptor.cancelled(),_=>Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"fixture requires original yielded descriptor"))}}
 fn begin_close(&mut self){self.closing=true;}
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{if self.output.capacity()==0{return Ok(InteractiveJobCloseStep::Complete{progress:Default::default()})}let demand=RetirementDemand{release_bytes:self.output.capacity(),depth:1,..Default::default()};close_original_retained_effect_step(cx,demand,|_|{drop(std::mem::take(&mut self.output));Ok::<_,ValueError>(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,released_bytes:demand.release_bytes,..Default::default()}))})}
 fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(0)}
 fn next_close_capacity_byte_demand(&self,_:usize)->Result<usize,ValueError>{Ok(0)}
 fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.output.capacity())}
 fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(1)}
 fn terminal_is_empty(&self)->bool{self.closing&&self.output.capacity()==0}
}

#[test]
fn original_worker_job_retains_actual_step_receipt_of_its_birth_turn(){
 bind_clock(Some(1000));let grant=RetainedCloneGrant{maximum_items:3,maximum_copy_bytes:23,maximum_capacity_bytes:64,maximum_release_bytes:65536,maximum_depth:3};let params=BatchJobParams{operation:OperationId(98144),generation:Generation(17),cancel:root_cancel_token(),config:BatchDriveConfig{retained:grant,site:"actual-retained-receipt",stage:InteractiveStage::InteractiveStep,fuel_per_step:7,step_budget_us:500},now_us:now};let mut authority=Fixture::admit(RetainedReceiptProbe{output:Vec::new(),phase:0,panic_after_birth:false,closing:false},params);for _ in 0..64{authority.turns(grant,1);if authority.owner.job().phase>=1{break}}assert_eq!(authority.owner.job().phase,1);assert_eq!(authority.owner.retained_step_progress().retained_capacity_bytes,64);let pointer=authority.owner.job().output.as_ptr();assert_eq!(authority.owner.job().output.capacity(),64);assert_eq!(authority.owner.job().output.as_ptr(),pointer);authority.close();
}

struct WideReceiptProbe{input:[u8;17],output:[u8;17],closing:bool}
impl InteractiveJob for WideReceiptProbe{
 fn step<'a>(&'a mut self,cx:&mut StepContext<'_>,_:&mut OriginalJobReturnClaim<'_>)->InteractiveJobStep<'a>{let grant=cx.retained_grant();if grant.maximum_items==0||grant.maximum_copy_bytes<17||grant.maximum_depth==0{return InteractiveJobStep::from_callback(Ok(None))}self.output.copy_from_slice(&self.input);cx.consume_fuel(1);InteractiveJobStep::from_callback(cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:17,..Default::default()}).map(|_|None).map_err(OriginalTurnFailure::from))}
 fn borrow_outcome<'a>(&'a self,descriptor:&'a JobOutcomeDescriptor)->Result<JobOutcomeView<'a>,ValueError>{descriptor.yielded()}
 fn begin_close(&mut self){self.closing=true;}
 fn close_step(&mut self,_:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{Ok(InteractiveJobCloseStep::Complete{progress:Default::default()})}
 fn terminal_is_empty(&self)->bool{self.closing}
}
#[test]
fn actual_worker_receipt_crosses_wasm_u32_lifetime_boundary(){
 let law:serde_json::Value=serde_json::from_str(include_str!("📊️wide-receipt.json")).unwrap();bind_clock(Some(1000));let params=BatchJobParams{operation:OperationId(81299),generation:Generation(9),cancel:root_cancel_token(),config:BatchDriveConfig{retained:TEST_RETAINED_POLICY,site:"wide-receipt",stage:InteractiveStage::InteractiveStep,fuel_per_step:1,step_budget_us:500},now_us:now};
 let mut fixture=Fixture::admit(WideReceiptProbe{input:[7;17],output:[0;17],closing:false},params);fixture.owner.original.retained_progress.copied_bytes=law["priorCopiedBytes"].as_u64().unwrap();
 fixture.caller.turn(TEST_RETAINED_POLICY,|cx|fixture.owner.step_on_original_caller(cx)).unwrap();assert!(fixture.owner.retained_step_receipt().is_some());assert!(fixture.owner.job_mut().is_err());let(issued,receipt)=fixture.owner.take_retained_step_receipt().expect("actual receipt");assert!(fixture.owner.take_retained_step_receipt().is_none());assert!(receipt.fits(issued));assert_eq!(receipt.copied_bytes as u64,law["turnCopiedBytes"].as_u64().unwrap());assert_eq!(fixture.owner.retained_progress().copied_bytes,law["expectedCopiedBytes"].as_u64().unwrap());assert_eq!(fixture.owner.job().output,[7;17]);fixture.close();unbind_clock();
}
