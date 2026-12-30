use semio_framework_value::{retained_clone::RetainedCloneSource, retirement::{RetireOwned, controlled::ControlledRetirement}};
use semio_framework_value_testing_admission::{self as admission, RetainedWorkPoll};
pub use admission::{EffectBank as Bank, denials as denied};

pub fn observe<R>(run: impl FnOnce() -> R) -> (R, (usize, usize)) {
    let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(run);
    assert!(!heap.overflowed);
    (result, (heap.requested_bytes, heap.released_bytes))
}

pub fn source<T: RetireOwned + Sync + 'static>(value: T, bank: &mut Bank) -> RetainedCloneSource<T> {
    let grant = bank.loan(1, 4096);
    match admission::admit_owned(bank, value, (), grant).result {
        Ok((source, _)) => source,
        Err(_) => panic!("DSL source admission failed"),
    }
}

pub fn close<T: RetireOwned>(value: T, bank: &mut Bank) {
    let mut owner = ControlledRetirement::new(value).map_err(|(error, _)| error).unwrap();
    for _ in 0..10000 {
        if owner.terminal_is_empty() { return; }
        let demand = owner.next_demand(4096).unwrap();
        let work = owner.next_computational_work(4096).unwrap().max(1);
        let grant = bank.loan(1, demand.copy_bytes);
        assert_eq!(grant.maximum_copy_bytes, demand.copy_bytes);
        let ((poll, _), heap) = observe(|| admission::session_driven::<semio_framework_value::OriginalRetirementFailure>(
            bank, grant, work, |effect, reply, recover| {
                if recover { owner.recover_step_into(4096, effect, reply) }
                else { owner.step_into(4096, effect, reply) }
            }
        ));
        if let RetainedWorkPoll::Complete(turn) = poll {
            bank.post(turn.result.unwrap().progress(), grant, heap);
        }
    }
    panic!("DSL fixture did not close under its original bound")
}
