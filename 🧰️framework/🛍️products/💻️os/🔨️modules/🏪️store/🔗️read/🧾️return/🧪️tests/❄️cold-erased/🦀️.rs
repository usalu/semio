//! ❄️ An uncontended original erased read retires cold: one return-and-forget item, no heap, and a sole registry keeps its ladder.
use semio_framework_trace::observe_heap_allocations_on_this_thread as observe;
use semio_framework_value::{
    factory::ArcRootRetirement,
    retained_clone::RetainedCloneGrant,
    retirement::RetireOwned,
    ArtifactOwnedValueRetirementFactory, RetirementDemand,
};
use semio_framework_value_clone_source_testing::drive::drive;
use semio_framework_value_factory::OwnedValueRetirementFactory;
use semio_framework_value_snapshot_read::{
    advance_returned_snapshot_read, artifact_retirement_box_close_step, artifact_retirement_box_demands,
    snapshot_registry_alias_close_step, snapshot_registry_alias_demands, snapshot_registry_alias_work_demand,
    ErasedSnapshotRead, SnapshotRead, SnapshotReadRegistryAliasRetirement, SnapshotReadRegistryHandle,
};
use std::sync::Arc;

const BODY: usize = 4096;
const LIMIT: u64 = 4096;

fn grant(demand: RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth }
}

fn finish_registry(registry: SnapshotReadRegistryHandle) {
    let issuer: Arc<dyn ArtifactOwnedValueRetirementFactory<Vec<u8>>> = Arc::new(OwnedValueRetirementFactory::<Vec<u8>>::default());
    let mut active = None;
    drive(grant(ArcRootRetirement::<Vec<u8>>::admission_demand()), 1, |effect| advance_returned_snapshot_read(&registry, &mut active, &issuer, effect)).result.unwrap();
    assert!(active.is_some(), "the cold return left exactly one returned original for the store pump");
    for _ in 0..LIMIT {
        let Some(owner) = active.as_ref() else { break };
        let demand = artifact_retirement_box_demands(owner, BODY).unwrap();
        let units = if owner.terminal_is_empty() { 1 } else { owner.next_computational_work(BODY).unwrap() };
        drive(grant(demand), units, |effect| artifact_retirement_box_close_step(&mut active, BODY, effect)).result.unwrap();
    }
    assert!(active.is_none());
    let mut alias = Some(SnapshotReadRegistryAliasRetirement::new(registry));
    for _ in 0..LIMIT {
        if alias.is_none() { break }
        let demand = snapshot_registry_alias_demands(&alias).unwrap();
        let units = snapshot_registry_alias_work_demand(&alias).unwrap();
        drive(grant(demand), units, |effect| snapshot_registry_alias_close_step(&mut alias, effect)).result.unwrap();
    }
    assert!(alias.is_none());
}

#[test]
fn cold_erased_read_returns_in_one_uncontended_step_and_refuses_a_sole_registry() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let law = &fixture["coldErased"];
    let quote = law["expectedQuote"].as_u64().unwrap() as usize;
    let heap = (law["expectedHeap"][0].as_u64().unwrap() as usize, law["expectedHeap"][1].as_u64().unwrap() as usize);
    let source = Arc::new(law["source"].as_str().unwrap().as_bytes().to_vec());
    for axis in law["refusals"].as_array().unwrap() {
        assert_eq!(axis, "sole-registry");
        let sole = SnapshotReadRegistryHandle::new();
        let lease = sole.try_issue(source.clone()).unwrap_or_else(|_| panic!("sole read admission"));
        let read = ErasedSnapshotRead::new(source.clone(), lease);
        drop(sole);
        assert_eq!(read.retirement_cold_bytes(), None);
        assert!(read.retirement_cold_release().err().is_some());
    }
    let registry = SnapshotReadRegistryHandle::new();
    let lease = registry.try_issue(source.clone()).unwrap_or_else(|_| panic!("cold erased read admission"));
    let read = ErasedSnapshotRead::new(source.clone(), lease);
    let strong = Arc::strong_count(&source);
    assert_eq!(read.retirement_cold_bytes(), Some(quote));
    let (released, allocation) = observe(|| read.retirement_cold_release().ok().expect("an uncontended original read returns cold"));
    assert_eq!(released, quote);
    assert_eq!((allocation.requested_bytes, allocation.released_bytes), heap);
    assert_eq!(Arc::strong_count(&source), strong - 1);
    assert_eq!(registry.returned_count() as u64, law["returnedCount"].as_u64().unwrap());
    finish_registry(registry);
    assert_eq!(Arc::strong_count(&source), 1);
}

#[test]
fn cold_typed_read_returns_exactly_like_the_erased_read() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let law = &fixture["coldErased"];
    let source = Arc::new(law["source"].as_str().unwrap().as_bytes().to_vec());
    let registry = SnapshotReadRegistryHandle::new();
    let lease = registry.try_issue(source.clone()).unwrap_or_else(|_| panic!("cold typed read admission"));
    let read = SnapshotRead::new(source.clone(), lease);
    assert_eq!(read.retirement_cold_bytes(), Some(law["expectedQuote"].as_u64().unwrap() as usize));
    let (released, allocation) = observe(|| read.retirement_cold_release().ok().expect("an uncontended typed read returns cold"));
    assert_eq!((released, allocation.requested_bytes, allocation.released_bytes), (0, 0, 0));
    assert_eq!(registry.returned_count() as u64, law["returnedCount"].as_u64().unwrap());
    finish_registry(registry);
    assert_eq!(Arc::strong_count(&source), 1);
}
