use super::{TypedOperationGrant, TYPED_OPERATION_SLICE_MS};
#[test]
fn a_silent_typed_operation_run_is_bounded_by_the_scaled_slice_and_never_by_the_whole_turn() {
    let slice = TYPED_OPERATION_SLICE_MS * 1_000;
    assert_eq!(TypedOperationGrant::slice_deadline_us(Some(1_000), 5_000_000), 1_000 + 4_999_000 / 16);
    assert_eq!(TypedOperationGrant::slice_deadline_us(Some(1_000), 20_000), 1_000 + slice);
    assert_eq!(TypedOperationGrant::slice_deadline_us(Some(4_999_000), 5_000_000), 5_000_000);
    assert_eq!(TypedOperationGrant::slice_deadline_us(None, 5_000_000), 5_000_000);
    assert_eq!(TypedOperationGrant::slice_deadline_us(Some(u64::MAX), 7), 7);
}

thread_local! { static NOW_US: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; static READS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }
fn counted_now_us() -> Option<u64> { READS.with(|reads| reads.set(reads.get() + 1)); Some(NOW_US.with(std::cell::Cell::get)) }

fn drive(unit_cost_us: u64, units: u32, deadline_us: u64) -> (u64, u64, u32) {
    NOW_US.with(|now| now.set(1_000_000));
    READS.with(|reads| reads.set(0));
    let grant = TypedOperationGrant { units, max_frames: usize::MAX, max_effects: usize::MAX, deadline_us: Some(deadline_us), clock: counted_now_us };
    let mut stride = semio_framework_job::ClockStride::new().recalibrating();
    let mut driven = 0;
    while driven < grant.units {
        if driven > 0 && grant.expired(&mut stride) { break }
        NOW_US.with(|now| now.set(now.get() + unit_cost_us));
        driven += 1;
    }
    (READS.with(std::cell::Cell::get), NOW_US.with(std::cell::Cell::get), driven)
}

#[test]
fn a_full_typed_operation_turn_reads_the_clock_a_bounded_number_of_times() {
    let (reads, _, driven) = drive(40, super::TYPED_OPERATION_UNITS_PER_TURN, u64::MAX);
    assert_eq!(driven, super::TYPED_OPERATION_UNITS_PER_TURN);
    assert!(reads <= 255 / 4, "{reads} clock reads for 255 expiry checks");
}

#[test]
fn a_typed_operation_slice_reads_once_per_stride_and_overshoots_its_deadline_by_at_most_one_interval() {
    let unit_cost_us = 40;
    let deadline_us = 1_000_000 + 8_000;
    let (reads, stopped_at_us, driven) = drive(unit_cost_us, super::TYPED_OPERATION_UNITS_PER_TURN, deadline_us);
    assert!(driven < super::TYPED_OPERATION_UNITS_PER_TURN, "the slice deadline stops the turn");
    assert!(reads <= u64::from(driven) / 4, "{reads} clock reads for {driven} units");
    assert!(stopped_at_us >= deadline_us);
    assert!(stopped_at_us - deadline_us <= semio_framework_job::ClockStride::TARGET_READ_INTERVAL_US + unit_cost_us, "overshot by {} µs", stopped_at_us - deadline_us);
}

#[test]
fn a_typed_operation_slice_without_a_clock_is_expired() {
    fn lost() -> Option<u64> { None }
    let grant = TypedOperationGrant { units: 1, max_frames: 1, max_effects: 1, deadline_us: Some(1), clock: lost };
    assert!(grant.expired(&mut semio_framework_job::ClockStride::new()));
    assert!(!TypedOperationGrant { deadline_us: None, ..grant }.expired(&mut semio_framework_job::ClockStride::new()));
}
