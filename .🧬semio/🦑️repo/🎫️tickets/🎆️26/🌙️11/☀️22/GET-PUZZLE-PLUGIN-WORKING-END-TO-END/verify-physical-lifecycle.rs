//! 🧾 Verify that nested real lifecycle settlement keeps each raw release with the original caller.

use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, birth_ledger};
use semio_plugin_ownership::bounded_ownership::{PluginLifecycleStep, original_lifecycle_effect_step, original_lifecycle_step};

#[test]
fn lifecycle_release_keeps_its_physical_receipt() {
    let input = std::env::var_os("PUZZLE_EMISSION_LAW").unwrap();
    let law: serde_json::Value = serde_json::from_slice(&std::fs::read(input).unwrap()).unwrap();
    let eager = law["mountedHeader"]["unrelatedEagerBytes"].as_u64().unwrap() as usize;
    let grant = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(7316), Generation(1), grant, || Some(1), 100, 100000);
    let unrelated = std::hint::black_box(vec![0u8; eager]);
    birth_ledger::record_original_birth(unrelated.capacity());
    let outstanding = birth_ledger::original_birth_ledger();
    let allocation = std::hint::black_box(Box::new(1u64));
    let demand = RetirementDemand { release_bytes: size_of::<u64>(), depth: 1, ..Default::default() };
    let before = caller.cumulative_receipt();
    let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| {
        caller.retirement_turn(grant, |cx| {
            original_lifecycle_step(cx, grant, demand, |cx, grant| {
                let step = original_lifecycle_effect_step(cx, grant, demand, |_, effect| {
                    assert!(effect.performed(1)?);
                    drop(allocation);
                    Ok((PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..Default::default() }), false))
                })?;
                Ok((step, false))
            }).map_err(Into::into)
        })
    });
    assert_eq!((heap.requested_bytes, heap.released_bytes), (0, demand.release_bytes));
    assert_eq!(result.unwrap().progress().unwrap().released_bytes, heap.released_bytes);
    assert_eq!(caller.cumulative_receipt().released_bytes - before.released_bytes, heap.released_bytes);
    assert_eq!(birth_ledger::original_birth_ledger(), outstanding);
    drop(unrelated);
    assert_eq!(birth_ledger::settle_original_birth(eager), eager);
    caller.retire(grant);
}
