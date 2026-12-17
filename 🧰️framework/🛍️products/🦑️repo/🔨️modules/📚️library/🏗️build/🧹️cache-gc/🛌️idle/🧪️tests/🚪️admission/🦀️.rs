use super::*;

#[test]
fn below_the_reserve_the_collector_is_queued_with_a_priority_and_above_it_it_is_immediate() {
    assert_eq!(admission_plan(true), Plan::Queued { priority: "interactive".to_string() });
    assert_eq!(admission_plan(false), Plan::Immediate);
    assert_eq!(skipped_exit_code(), 75);
}
