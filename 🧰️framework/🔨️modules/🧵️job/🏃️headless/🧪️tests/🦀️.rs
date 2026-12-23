//! 🧪️ Portable headless failure laws preserve the original source, causes and successful output through blocked teardown.
use super::*;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

struct FixtureJob {
    operation: Operation,
    id: u64,
    source: Option<(usize, semio_framework_job::OriginalSourceTurnIdentity)>,
    close_open: &'static AtomicBool,
    closes: &'static AtomicUsize,
    fail: bool,
}

impl FixtureJob {
    fn bind_source(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        assert_eq!(cx.operation(), self.operation.operation);
        assert_eq!(cx.generation(), self.operation.generation);
        let source = (cx.original_source_parent()?.source_identity()?, cx.original_source_turn_identity().expect("headless dispatch"));
        if let Some(original) = self.source { assert_eq!(source, original); }
        else {
            self.source = Some(source); cx.consume_fuel(1);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
        }
        Ok(())
    }
}

impl InteractiveJob for FixtureJob {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _claim: &mut semio_framework_job::OriginalJobReturnClaim) -> semio_framework_job::InteractiveJobStep<'a> {
        let result: Result<_, OriginalTurnFailure> = (|| {
            self.bind_source(cx)?;
            if self.fail { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "portable-headless-original-cause").into()); }
            Ok(semio_framework_job::JobOutcomeBorrow::admit_complete(cx, None, None)?)
        })();
        semio_framework_job::InteractiveJobStep::from_callback(result)
    }
    fn borrow_outcome<'a>(&'a self, descriptor: &'a semio_framework_job::JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        match descriptor.kind() {
            semio_framework_job::JobOutcomeKind::Complete => descriptor.complete(None, None),
            semio_framework_job::JobOutcomeKind::Cancelled => descriptor.cancelled(),
            _ => descriptor.yielded(),
        }
    }
    fn begin_close(&mut self) {}
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.source.is_none() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        assert_eq!(cx.operation(), self.operation.operation);
        assert_eq!(cx.generation(), self.operation.generation);
        assert_eq!(Some((cx.original_source_parent()?.source_identity()?, cx.original_source_turn_identity().expect("headless dispatch"))), self.source);
        if !self.close_open.load(Ordering::SeqCst) { return Ok(InteractiveJobCloseStep::Blocked); }
        semio_framework_job::close_original_granted_step(cx, |grant| {
            if grant.maximum_items == 0 || grant.maximum_depth == 0 { return RetainedWorkOutcome::<_, ValueError> { result: Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }), work: 0 }; }
            self.source = None;
            self.closes.fetch_add(1, Ordering::SeqCst);
            RetainedWorkOutcome { result: Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress { copied_items: 1, ..Default::default() } }), work: 1 }
        })
    }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn next_close_capacity_byte_demand(&self, _: usize) -> Result<usize, ValueError> { Ok(0) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(0) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(usize::from(self.source.is_some())) }
    fn terminal_is_empty(&self) -> bool { self.source.is_none() }
}

fn operation() -> Operation { Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), Generation(9), 17) }
#[test]
fn resident_caller_keeps_one_source_across_turns_and_closes_after_cancellation() {
    let mut caller=ResidentNativeCaller::new(operation(),||Some(1),site()).unwrap();
    for _ in 0..128 { if caller.admit_step().unwrap() { break; } }
    assert!(caller.is_ready());
    let first=caller.turn(|cx|Ok((cx.original_source_parent()?.source_identity()?,cx.original_source_turn_identity()))).unwrap();
    let second=caller.turn(|cx|Ok((cx.original_source_parent()?.source_identity()?,cx.original_source_turn_identity()))).unwrap();
    caller.cancel().unwrap();
    let cancelled=caller.turn(|cx|Ok(cx.is_cancelled())).unwrap();
    let mut closed=false;
    for _ in 0..4096 {
        caller.close_step().unwrap();
        if caller.terminal_is_empty() { closed=true;break; }
    }
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️lifecycle/🔣️.json")).unwrap();
    assert_eq!(serde_json::json!({"sameSource":first==second,"cancelled":cancelled,"closed":closed}),fixture["residentCaller"]);
}
#[test]
fn resident_caller_closes_an_interrupted_source_admission() {
    let mut caller=ResidentNativeCaller::new(operation(),||Some(1),site()).unwrap();
    assert!(!caller.admit_step().unwrap());
    caller.cancel().unwrap();
    for _ in 0..4096 {
        caller.close_step().unwrap();
        if caller.terminal_is_empty() { return; }
    }
    panic!("interrupted original Source admission did not retire");
}
#[test]
fn resident_caller_keeps_the_initiating_absolute_deadline() {
    assert!(ResidentNativeCaller::new_before(operation(),||Some(10),site(),10).is_err());
    let mut caller=ResidentNativeCaller::new_before(operation(),||Some(10),site(),1234).unwrap();
    for _ in 0..128 {if caller.admit_step().unwrap(){break;}}
    let deadline=caller.turn(|cx|Ok(cx.original_absolute_deadline_us())).unwrap();
    assert_eq!(deadline,1234);
    caller.cancel().unwrap();
    for _ in 0..4096 {if caller.close_step().unwrap(){return;}}
    panic!("deadline-bound Source did not retire");
}
#[test]
fn resident_caller_retires_after_its_business_deadline() {
    static NOW:AtomicU64=AtomicU64::new(1);
    fn now()->Option<u64>{Some(NOW.load(Ordering::SeqCst))}
    NOW.store(1,Ordering::SeqCst);
    let mut caller=ResidentNativeCaller::new_before(operation(),now,site(),1000).unwrap();
    for _ in 0..128 {if caller.admit_step().unwrap(){break;}}
    assert!(caller.is_ready());
    NOW.store(1001,Ordering::SeqCst);
    assert!(caller.turn(|_|Ok(())).is_err());
    caller.cancel().unwrap();
    for _ in 0..4096 {if caller.close_step().unwrap(){return;}}
    panic!("expired original Source did not retire");
}
#[test]
fn resident_caller_lends_and_retires_its_source_bound_decoder_after_expiry() {
    static NOW:AtomicU64=AtomicU64::new(1);
    fn now()->Option<u64>{Some(NOW.load(Ordering::SeqCst))}
    NOW.store(1,Ordering::SeqCst);
    let mut caller=ResidentNativeCaller::new_before(operation(),now,HeadlessSite{fuel_per_step:4096,..site()},1000).unwrap();
    for _ in 0..128 { if caller.admit_step().unwrap() { break; } }
    let mut decoder=semio_framework_job::OriginalJobDecodeOwner::empty();
    for _ in 0..4096 {
        if caller.turn(|cx|decoder.admit_step(cx)).unwrap() { break; }
    }
    assert!(decoder.source_loan_admitted());
    let mut received=false;
    for _ in 0..4096 {
        caller.turn_with_decoder(&mut decoder,|cx|{
            let mut outcome=None;
            let mut performed=false;
            if cx.with_native_receiving_work(&mut outcome,Default::default(),|native,grant,_|{
                if let Some(result)=native.with_effect(grant,1,|_,effect|effect.performed(1))? {performed=result?;}
                Ok(())
            })? {
                outcome.expect("native receiving outcome").into_result()?;
                if let Some(grant)=cx.receiving_issued_grant() {cx.consume_receiving_retained(grant,Default::default())?;}
                received=performed;
            }
            Ok(())
        }).unwrap();
        if received {break;}
    }
    assert!(received);
    let before=caller.turn_with_decoder(&mut decoder,|cx|Ok(cx.native_receiving_identity())).unwrap();
    assert!(before.is_some());
    NOW.store(1001,Ordering::SeqCst);
    assert!(caller.turn_with_decoder(&mut decoder,|_|Ok(())).is_err());
    caller.cancel().unwrap();
    let after=caller.retirement_turn_with_decoder(&mut decoder,|cx|Ok(cx.native_receiving_identity())).unwrap();
    assert_eq!(after,before);
    for _ in 0..4096 {if caller.close_decoder_step(&mut decoder).unwrap(){break;}}
    assert!(decoder.terminal_is_empty());
    for _ in 0..4096 {if caller.close_step().unwrap(){break;}}
    assert!(caller.terminal_is_empty());
}
fn site() -> HeadlessSite {
    HeadlessSite {
        site: "job.headless.lifecycle", label: "headless-law", stage: InteractiveStage::InteractiveStep,
        fuel_per_step: 64, step_budget_us: 100_000,
        retained_stock: RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 16 << 20, maximum_capacity_bytes: 16 << 20, maximum_release_bytes: 16 << 20, maximum_depth: 128 },
        lifetime_fuel: 1_000_000, lifetime_budget_us: 1_000_000,
    }
}
fn expected(id: &str) -> serde_json::Value {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️lifecycle/🔣️.json")).unwrap();
    fixture["cases"].as_array().unwrap().iter().find(|case| case["id"] == id).unwrap()["expected"].clone()
}
fn settle<J: InteractiveJob + Send + 'static, R>(failure: &mut HeadlessFailure<J, R>) -> (RetainedCloneProgress, u64) {
    let mut total = RetainedCloneProgress::default();
    let mut work = 0;
    for _ in 0..4096 {
        let (progress, used) = match failure.close_step() {
            HeadlessCloseStep::Progress { progress, work } | HeadlessCloseStep::Complete { progress, work } => (progress, work),
            other => panic!("original finite teardown stalled: {other:?}"),
        };
        assert!(progress.fits(HEADLESS_GRANT));
        if progress != RetainedCloneProgress::default() { assert!(used > 0); }
        total = total.checked_add(progress).unwrap(); work += used;
        if failure.terminal_is_empty() { return (total, work); }
    }
    panic!("original teardown exceeded the portable bound");
}

#[test]
fn rejected_failures_are_already_closed_and_convert_without_ownership() {
    let failure = HeadlessFailure::<FixtureJob>::rejected("portable-rejection".into());
    assert_eq!(serde_json::json!({"closed":failure.terminal_is_empty(),"jobReturned":false,"outputKept":false,"causeKept":failure.original_failure().is_some()}), expected("rejected"));
    assert_eq!(failure.into_message().unwrap(), "portable-rejection");
    let failure = HeadlessFailure::<FixtureJob>::rejected("portable-rejection".into());
    assert_eq!(failure.into_result().unwrap(), Err("portable-rejection".into()));
}

#[test]
fn refused_finite_source_preserves_the_exact_unadmitted_job() {
    static OPEN: AtomicBool = AtomicBool::new(false);
    static CLOSES: AtomicUsize = AtomicUsize::new(0);
    let operation = operation();
    let job = FixtureJob { operation, id: 73, source: None, close_open: &OPEN, closes: &CLOSES, fail: false };
    let site = HeadlessSite { retained_stock: RetainedCloneGrant { maximum_items: 0, ..site().retained_stock }, ..site() };
    let failure = run_headless(job, operation, || Some(0), site, |_, _| Ok(())).unwrap_err();
    assert!(!failure.terminal_is_empty());
    let (job, message) = failure.into_unadmitted_job().unwrap();
    assert_eq!(serde_json::json!({"closed":false,"jobReturned":job.id==73,"outputKept":false,"causeKept":false}), expected("admission"));
    assert!(message.contains("source"));
    assert!(job.source.is_none()); assert!(job.terminal_is_empty());
    assert_eq!(CLOSES.load(Ordering::SeqCst), 0);
}

#[derive(Debug)]
struct KeptOutput { value: u64, drops: &'static AtomicUsize }
impl Drop for KeptOutput { fn drop(&mut self) { self.drops.fetch_add(1, Ordering::SeqCst); } }

#[test]
fn blocked_close_preserves_success_until_the_same_original_source_resumes() {
    static OPEN: AtomicBool = AtomicBool::new(false);
    static CLOSES: AtomicUsize = AtomicUsize::new(0);
    static DROPS: AtomicUsize = AtomicUsize::new(0);
    let operation = operation();
    let job = FixtureJob { operation, id: 73, source: None, close_open: &OPEN, closes: &CLOSES, fail: false };
    let failure = run_headless(job, operation, || Some(0), site(), |job, _| Ok(KeptOutput { value: job.id, drops: &DROPS })).unwrap_err();
    assert_eq!(serde_json::json!({"closed":failure.terminal_is_empty(),"jobReturned":false,"outputKept":failure.output.is_some(),"causeKept":failure.original_failure().is_some()}), expected("blocked-output"));
    assert_eq!(DROPS.load(Ordering::SeqCst), 0);
    let mut failure = failure.into_result().unwrap_err();
    assert!(matches!(failure.close_step(), HeadlessCloseStep::Blocked));
    let caller = failure.state.as_ref().unwrap().caller.as_ref().unwrap();
    let before = caller.receipt(); let fuel = caller.fuel_remaining();
    OPEN.store(true, Ordering::SeqCst);
    let (closed, work) = settle(&mut failure);
    assert!(work > 0 && work <= fuel);
    assert_eq!(before.retained_capacity_bytes + closed.retained_capacity_bytes, before.released_bytes + closed.released_bytes);
    let output = failure.into_result().unwrap().unwrap();
    assert_eq!(output.value, 73); assert_eq!(DROPS.load(Ordering::SeqCst), 0);
    assert_eq!(CLOSES.load(Ordering::SeqCst), 1);
    drop(output); assert_eq!(DROPS.load(Ordering::SeqCst), 1);
}

#[test]
fn original_callback_causes_remain_borrowable_until_explicit_retirement() {
    static OPEN: AtomicBool = AtomicBool::new(false);
    static CLOSES: AtomicUsize = AtomicUsize::new(0);
    let operation = operation();
    let job = FixtureJob { operation, id: 89, source: None, close_open: &OPEN, closes: &CLOSES, fail: true };
    let mut failure = run_headless(job, operation, || Some(0), site(), |_, _| Ok(())).unwrap_err();
    assert_eq!(serde_json::json!({"closed":failure.terminal_is_empty(),"jobReturned":false,"outputKept":failure.output.is_some(),"causeKept":failure.original_failure().is_some()}), expected("original-cause"));
    assert!(format!("{:?}", failure.original_failure().unwrap()).contains("portable-headless-original-cause"));
    assert!(failure.original_continuation().is_some());
    OPEN.store(true, Ordering::SeqCst);
    let (_, work) = settle(&mut failure); assert!(work > 0);
    assert!(failure.original_failure().is_none());
    assert!(failure.into_result().unwrap().is_err());
    assert_eq!(CLOSES.load(Ordering::SeqCst), 1);
}

#[path = "🧭️supervision/🦀️.rs"]
mod supervision;

#[test]
fn a_step_fuel_below_the_return_birth_is_refused_before_admission() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️step-fuel/🔣️.json")).unwrap();
    let birth: u64 = fixture["tableBirthStages"].as_array().unwrap().iter().map(|stage| stage.as_u64().unwrap()).sum();
    assert_eq!(semio_framework_job::original_return_table_birth_quote().unwrap().fuel, birth);
    for case in fixture["cases"].as_array().unwrap() {
        let site = HeadlessSite { fuel_per_step: case["stepFuel"].as_u64().unwrap(), ..site() };
        let refusal = ResidentNativeCaller::new(operation(), || Some(0), site).err();
        assert_eq!(serde_json::json!(refusal), case["refusal"], "{case}");
    }
}
