use crate::{ClockStride,InstantDeadline,logical_now_us};
use std::sync::atomic::{AtomicU64, Ordering};

static FAKE_NOW_US: AtomicU64 = AtomicU64::new(0);
static FAKE_READS: AtomicU64 = AtomicU64::new(0);
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn fake_now_us() -> Option<u64> {
    FAKE_READS.fetch_add(1, Ordering::SeqCst);
    Some(FAKE_NOW_US.load(Ordering::SeqCst))
}

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🪜️clock-stride-law.json")).expect("clock-stride law fixture")
}

/// 🏃️ Runs units of `unit_cost_us` in one step that began at `start_us` until the step's clock
/// reports the deadline; answers (real reads, overshoot past the deadline in µs).
fn run_window(stride: &mut ClockStride, start_us: u64, window_us: u64, unit_cost_us: u64) -> (u64, u64) {
    FAKE_NOW_US.store(start_us, Ordering::SeqCst);
    FAKE_READS.store(0, Ordering::SeqCst);
    let deadline_us = start_us + window_us;
    stride.begin(Some(start_us));
    loop {
        FAKE_NOW_US.fetch_add(unit_cost_us, Ordering::SeqCst);
        if stride.read(fake_now_us).is_none_or(|now_us| now_us >= deadline_us) {
            return (FAKE_READS.load(Ordering::SeqCst), FAKE_NOW_US.load(Ordering::SeqCst) - deadline_us);
        }
    }
}

#[test]
fn a_clock_stride_reads_about_once_per_interval_and_bounds_its_overshoot() {
    let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let law = law();
    assert_eq!(ClockStride::TARGET_READ_INTERVAL_US, law["targetReadIntervalUs"].as_u64().unwrap());
    assert_eq!(u64::from(ClockStride::MAXIMUM_STRIDE), law["maximumStride"].as_u64().unwrap());
    for case in law["cases"].as_array().unwrap() {
        let mut stride = ClockStride::new();
        let (reads, overshoot) = run_window(&mut stride, 1_000_000, case["windowUs"].as_u64().unwrap(), case["unitCostUs"].as_u64().unwrap());
        assert!(reads <= case["maxReads"].as_u64().unwrap(), "{}: {reads} reads", case["name"]);
        assert!(overshoot <= case["maxOvershootUs"].as_u64().unwrap(), "{}: {overshoot} µs past the deadline", case["name"]);
    }
}

#[test]
fn a_new_step_starts_at_its_drivers_reading_and_keeps_the_calibrated_stride() {
    let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let law = law();
    let mut stride = ClockStride::new();
    let mut start_us = 5_000_000;
    let _ = run_window(&mut stride, start_us, 2_000, 2);
    for _ in 0..law["newStep"]["windows"].as_u64().unwrap() {
        start_us += 1_000_000;
        let before = stride.stride();
        FAKE_NOW_US.store(start_us + 7, Ordering::SeqCst);
        FAKE_READS.store(0, Ordering::SeqCst);
        stride.begin(Some(start_us));
        assert_eq!(stride.latest_us(), Some(start_us), "the step's first reading is its driver's entry reading");
        assert_eq!(stride.stride(), before, "a new step keeps the calibrated stride");
        if before > 1 {
            assert_eq!(stride.read(fake_now_us), Some(start_us));
            assert_eq!(FAKE_READS.load(Ordering::SeqCst), law["newStep"]["readsForTheFirstCall"].as_u64().unwrap(), "the first in-step call costs no read of its own");
        }
        let _ = run_window(&mut stride, start_us, 2_000, 2);
    }
}

/// 🧮️ The logical clock advances exactly one microsecond per read and belongs to its thread: a law driven by it measures
/// clock reads, never the wall time a descheduled thread loses.
#[test]
fn the_logical_clock_advances_one_microsecond_per_read_per_thread() {
    let first = logical_now_us().expect("logical clock reads");
    assert_eq!(logical_now_us(), Some(first + 1));
    assert_eq!(logical_now_us(), Some(first + 2));
    let other = std::thread::spawn(|| (logical_now_us(), logical_now_us())).join().expect("logical clock thread");
    assert_eq!(other, (Some(1), Some(2)));
    assert_eq!(logical_now_us(), Some(first + 3));
}

/// 🛑️ A stride grown on cheap units never delays cancellation and never hides a unit that declares large work: cancellation is the token's atomic (no clock read at all), and `consume_fuel` charges declared work against the stride so the next deadline check is a real read (2026-11-25: 4.5-20 s guest turns inside one non-preemptible step).
#[test]
fn a_calibrated_stride_neither_delays_cancellation_nor_hides_declared_work() {
    let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let law = law()["declaredWork"].clone();
    let token = crate::root_cancel_token();
    let mut sequence = 0;
    let mut progress = semio_framework_value::RetainedCloneProgress::default();
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 32768, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 128 };
    FAKE_NOW_US.store(1_000_000, Ordering::SeqCst);
    FAKE_READS.store(0, Ordering::SeqCst);
    let mut cx = crate::StepContext::new(crate::OperationId(1), crate::Generation(1), crate::StepBudget::new(u64::MAX / 2, 1_000_000 + 60_000_000, grant), token.clone(), fake_now_us, &mut sequence, &mut progress);
    for _ in 0..law["warmCalls"].as_u64().unwrap() {
        FAKE_NOW_US.fetch_add(law["unitCostUs"].as_u64().unwrap(), Ordering::SeqCst);
        assert!(!cx.should_yield());
    }
    assert!(FAKE_READS.load(Ordering::SeqCst) <= law["maxReadsWhileWarm"].as_u64().unwrap(), "the warm stride reads the clock only about once per interval");
    let reads = FAKE_READS.load(Ordering::SeqCst);
    token.cancel_now();
    assert!(cx.is_cancelled(), "cancellation is visible on the very next check, whatever the stride");
    assert_eq!(FAKE_READS.load(Ordering::SeqCst), reads, "and costs no clock read");
    cx.consume_fuel(u64::from(ClockStride::MAXIMUM_STRIDE));
    let _ = cx.should_yield();
    assert_eq!(FAKE_READS.load(Ordering::SeqCst) - reads, law["readsAfterOneLargeDeclaredUnit"].as_u64().unwrap(), "a unit declaring a whole stride of work forces the next deadline check to read the real clock");
}

/// 🪙️ A work loan's per-unit readiness check is the stride's own reading, never the raw clock import: a detached loan born from a calibrated stride reads about once per interval over its units and still notices a passed deadline within one stride of calls.
#[test]
fn a_detached_work_loan_reads_the_clock_once_per_stride_and_still_sees_its_deadline() {
    let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let law = law()["detachedLoan"].clone();
    let mut warm = ClockStride::new();
    let _ = run_window(&mut warm, 1_000_000, 2_000, 1);
    let mut loan = warm.recalibrating();
    FAKE_NOW_US.store(10_000_000, Ordering::SeqCst);
    FAKE_READS.store(0, Ordering::SeqCst);
    for _ in 0..law["calls"].as_u64().unwrap() {
        FAKE_NOW_US.fetch_add(law["unitCostUs"].as_u64().unwrap(), Ordering::SeqCst);
        assert!(loan.before_deadline(fake_now_us, u64::MAX));
    }
    assert!(FAKE_READS.load(Ordering::SeqCst) <= law["maxReads"].as_u64().unwrap(), "{} reads for {} units", FAKE_READS.load(Ordering::SeqCst), law["calls"]);
    let deadline_us = FAKE_NOW_US.load(Ordering::SeqCst) + 100;
    FAKE_NOW_US.store(deadline_us + 1, Ordering::SeqCst);
    let past = (0..=law["maxCallsPastDeadline"].as_u64().unwrap()).take_while(|_| loan.before_deadline(fake_now_us, deadline_us)).count() as u64;
    assert!(past <= law["maxCallsPastDeadline"].as_u64().unwrap(), "{past} calls ran past the deadline");
}

/// 🪆️ A work loan opened for ONE unit inside a live step answers from the step's own reading: a nested copy of a calibrated stride reads the clock only about once per interval over thousands of one-unit loans, where a recalibrating copy read once per loan (the per-unit host clock call of every heap-sort, assembly and mesh unit of a re-solve).
#[test]
fn a_loan_nested_in_a_live_step_owes_no_clock_read_of_its_own() {
    let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let law = law()["nestedLoan"].clone();
    let mut step = ClockStride::new();
    let _ = run_window(&mut step, 1_000_000, 2_000, 1);
    FAKE_NOW_US.store(20_000_000, Ordering::SeqCst);
    step.begin(Some(20_000_000));
    FAKE_READS.store(0, Ordering::SeqCst);
    let loans = law["loans"].as_u64().unwrap();
    for _ in 0..loans {
        FAKE_NOW_US.fetch_add(law["unitCostUs"].as_u64().unwrap(), Ordering::SeqCst);
        let mut nested = step.nested();
        for _ in 0..law["callsPerLoan"].as_u64().unwrap() {
            assert!(nested.before_deadline(fake_now_us, u64::MAX));
        }
        let _ = step.read(fake_now_us);
    }
    assert!(FAKE_READS.load(Ordering::SeqCst) <= law["maxReads"].as_u64().unwrap(), "{} reads for {loans} one-unit loans", FAKE_READS.load(Ordering::SeqCst));
    FAKE_READS.store(0, Ordering::SeqCst);
    for _ in 0..loans {
        let mut recalibrating = step.recalibrating();
        assert!(recalibrating.before_deadline(fake_now_us, u64::MAX));
    }
    assert_eq!(FAKE_READS.load(Ordering::SeqCst), loans * law["recalibratingReadsPerLoan"].as_u64().unwrap(), "a recalibrating loan reads once per loan");
}

/// 🔙️ A reading that steps back answers `None` once, then the stride rebases on the new clock instead of answering `None` for every later read.
#[test]
fn a_regressed_clock_reading_yields_once_and_then_recovers() {
    let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut stride = ClockStride::new();
    FAKE_NOW_US.store(9_000_000, Ordering::SeqCst);
    assert_eq!(stride.read(fake_now_us), Some(9_000_000));
    FAKE_NOW_US.store(5_000_000, Ordering::SeqCst);
    stride.begin(Some(5_000_000));
    assert_eq!(stride.read(fake_now_us), None, "the stepped-back reading is refused once");
    FAKE_NOW_US.store(5_000_100, Ordering::SeqCst);
    assert_eq!(stride.read(fake_now_us), Some(5_000_100), "the next reading rebases on the stepped-back clock");
}

/// 🧭️ An `Instant` deadline gate reads about once per interval, owes its first answer a real reading, overshoots by at most one interval plus a unit, and a clock-less gate is reached.
#[test]
fn an_instant_deadline_gate_reads_once_per_stride_and_bounds_its_overshoot() {
    let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let unit_cost_us = 8;
    let mut warm = ClockStride::new();
    let _ = run_window(&mut warm, 1_000_000, 4_000, unit_cost_us);
    FAKE_NOW_US.store(2_000_000, Ordering::SeqCst);
    FAKE_READS.store(0, Ordering::SeqCst);
    let deadline_us = 2_000_000 + 10_000;
    let mut gate = InstantDeadline::with_clock(deadline_us, warm, fake_now_us);
    let mut checks = 0u64;
    while { FAKE_NOW_US.fetch_add(unit_cost_us, Ordering::SeqCst); checks += 1; !gate.reached() } {}
    assert!(FAKE_READS.load(Ordering::SeqCst) * 8 <= checks, "{} reads for {checks} checks", FAKE_READS.load(Ordering::SeqCst));
    assert!(FAKE_NOW_US.load(Ordering::SeqCst) - deadline_us <= ClockStride::TARGET_READ_INTERVAL_US + unit_cost_us);
    FAKE_READS.store(0, Ordering::SeqCst);
    let mut next = InstantDeadline::with_clock(u64::MAX, gate.stride(), fake_now_us);
    assert!(!next.reached());
    assert_eq!(FAKE_READS.load(Ordering::SeqCst), 1, "a new gate never answers from a previous pass");
    assert!(InstantDeadline::with_clock(1, ClockStride::new(), || None).reached());
    let mut real = InstantDeadline::new(std::time::Instant::now() + std::time::Duration::from_secs(3_600), ClockStride::new());
    assert!(!real.reached());
    assert!(InstantDeadline::new(std::time::Instant::now() - std::time::Duration::from_millis(1), ClockStride::new()).reached());
}
