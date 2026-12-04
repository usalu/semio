//! ♻️ Bounded original-work retirement of a cold component fixture envelope.
use semio_framework_value_control_contract::{AuthoringWallet, RetainedWorkPoll};
use semio_framework_value_retirement::ErasedSnapshotRetirement;
use semio_framework_value_retained_clone::RetainedCloneGrant;

pub fn close_envelope(mut retirement: Box<dyn ErasedSnapshotRetirement>, body: usize) {
    for _ in 0..100_000 {
        if retirement.terminal_is_empty() { return; }
        let demand = retirement.next_demand(body).expect("envelope retirement demand");
        let maximum = retirement.next_computational_work(body).expect("envelope retirement work").max(4096);
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes.max(body), maximum_capacity_bytes: demand.capacity_bytes.max(1_048_576), maximum_release_bytes: demand.release_bytes.max(1_048_576), maximum_depth: demand.depth.max(64) };
        let poll = AuthoringWallet::new(grant, u128::from(maximum)).run(grant, maximum, |effect| retirement.close_step(body, effect)).expect("envelope retirement wallet").expect("envelope retirement work quote").output;
        match poll { RetainedWorkPoll::Complete(turn) => { turn.result.expect("envelope retirement close"); }, RetainedWorkPoll::Pending { .. } => panic!("envelope retirement close stayed pending") }
    }
    assert!(retirement.terminal_is_empty(), "envelope retires within bounded grants");
}
