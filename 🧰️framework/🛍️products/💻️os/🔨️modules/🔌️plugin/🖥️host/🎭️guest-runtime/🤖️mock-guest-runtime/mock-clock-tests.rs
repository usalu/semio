use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;

fn fixture_clock() -> Option<u64> { Some(37) }

#[test]
fn mock_clock_uses_the_actual_context_and_live_source_loan() {
    let law: serde_json::Value = serde_json::from_str(include_str!("mock-clock.json")).unwrap();
    let stock = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 4_000_000, maximum_capacity_bytes: 16_000_000, maximum_release_bytes: 16_000_000, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(941), Generation(1), stock, fixture_clock, u64::MAX, 1_000_000);
    let binding = caller.original_clock_binding();
    let wrong = binding.checked_add(law["wrongBindingDelta"].as_u64().unwrap()).unwrap();
    let mut instance = GuestInstance { actor: RuntimeActorId(1), state: GuestInstanceState::Mock(MockInstanceState::default()) };
    assert_eq!(instance.original_clock_observation(binding), None);
    caller.turn(stock, |cx| { instance.bind_original_clock(cx)?; Ok(()) }).unwrap();
    assert_eq!(instance.original_clock_observation(binding), law["clock"].as_u64());
    assert_eq!(instance.original_clock_observation(wrong), None);
    assert!(!instance.release_original_clock(wrong));
    assert!(instance.release_original_clock(binding));
    assert_eq!(instance.original_clock_observation(binding), None);
    let mut slot = None;
    caller.turn(stock, |cx| cx.original_source_parent()?.admit_loan(&mut slot, cx)).unwrap();
    let mut loan = slot.unwrap();
    let loan_binding = loan.original_clock_source().unwrap().0;
    instance.bind_original_clock_from_source(&loan).unwrap();
    assert_eq!(instance.original_clock_observation(loan_binding), law["clock"].as_u64());
    assert!(instance.release_original_clock(loan_binding));
    for _ in 0..128 {
        if loan.terminal_is_empty() { break; }
        caller.turn(stock, |cx| loan.close_step(cx.original_source_parent()?, cx).map(|_| ())).unwrap();
    }
    assert!(loan.terminal_is_empty());
    assert!(instance.bind_original_clock_from_source(&loan).is_err());
    assert_eq!(instance.original_clock_observation(loan_binding), None);
    drop(loan);
    caller.retire(stock);
}
