//! 🔒️ Registry state lock laws: fail-closed admission under contention, and the standard mutex oracle for contention and poison, on the fixed lock itself.
use crate::*;

#[test]
fn snapshot_read_lease_contention_returns_the_exact_untouched_owner() {
    let registry = SnapshotReadRegistryHandle::new();
    let owner = Arc::new(String::from("contention-owner"));
    let guard = registry.state.try_lock().expect("hold exact registry contention fixture");
    let rejected = match registry.try_issue(owner.clone()) {
        Ok(_) => panic!("nonblocking admission rejects while the fixed registry is contended"),
        Err(rejected) => rejected,
    };
    assert!(Arc::ptr_eq(&owner, &rejected));
    assert_eq!(Arc::strong_count(&owner), 2, "contention creates no hidden owner clone");
    drop(guard);
    let lease = registry.try_issue(rejected.clone()).expect("the same owner retries after contention");
    let read = ErasedSnapshotRead::new(rejected, lease);
    drop(match read.into_typed::<String>(&registry) {
        Ok(owner) => owner,
        Err(_) => panic!("retried exact owner handback succeeds"),
    });
    assert!(registry.terminal_is_empty());
}

#[test]
fn artifact_store_resident_registry_lock_matches_standard_contention_and_poison_oracle() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🛍️products/💻️os/🔨️modules/🏪️store/♻️retirement/📦️backing/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let oracle = std::sync::Mutex::new(());
    let registry = SnapshotReadLeaseRegistry::new();
    let standard = oracle.try_lock().unwrap();
    let actual = registry.state.try_lock().unwrap();
    assert_eq!(fixture["registryLockStates"][0], "available");
    assert!(matches!(oracle.try_lock(), Err(std::sync::TryLockError::WouldBlock)));
    assert!(matches!(registry.state.try_lock(), Err(std::sync::TryLockError::WouldBlock)));
    assert_eq!(fixture["registryLockStates"][1], "busy");
    drop((standard, actual));
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _guard = oracle.try_lock().unwrap();
        panic!("standard registry poison witness");
    })).is_err());
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _guard = registry.state.try_lock().unwrap();
        panic!("actual registry poison witness");
    })).is_err());
    assert!(matches!(oracle.try_lock(), Err(std::sync::TryLockError::Poisoned(_))));
    assert!(matches!(registry.state.try_lock(), Err(std::sync::TryLockError::Poisoned(_))));
    assert_eq!(fixture["registryLockStates"][2], "poisoned");
}

#[test]
fn erased_snapshot_read_refuses_a_swapped_owner_type_and_restores_the_exact_original() {
    let registry = SnapshotReadRegistryHandle::new();
    let owner = Arc::new(41i32);
    let lease = registry.try_issue(owner.clone()).expect("exact lease");
    let mut read = ErasedSnapshotRead::new(owner, lease);
    assert_eq!(read.get::<i32>().copied(), Some(41));
    let swapped: Option<Arc<dyn std::any::Any + Send + Sync>> = Some(Arc::new(17u8));
    let original = std::mem::replace(&mut read.owner, swapped);
    assert!(read.get::<i32>().is_none());
    assert_eq!(read.get::<u8>().copied(), Some(17));
    read.owner = original;
    assert_eq!(read.get::<i32>().copied(), Some(41));
    drop(match read.into_typed::<i32>(&registry) {
        Ok(owner) => owner,
        Err(_) => panic!("restored exact owner retires"),
    });
    assert!(registry.terminal_is_empty());
}

#[test]
fn original_snapshot_issuer_preserves_typed_refusal_and_exact_owner_without_heap_effects(){
 let registry=SnapshotReadRegistryHandle::new();let owner=Arc::new(String::from("native-original"));
 let guard=registry.state.try_lock().unwrap();
 let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||registry.try_issue_original(owner.clone()));
 let(reason,original)=result.err().expect("same original registry is held");assert!(matches!(reason,SnapshotReadLeaseRefusal::Busy));assert!(Arc::ptr_eq(&owner,&original));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));drop(original);drop(guard);
 registry.state.try_lock().unwrap().next_generation=(1u64<<63)-1;
 let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||registry.try_issue_original(owner.clone()));
 let(reason,original)=result.err().expect("same original generation is exhausted");assert!(matches!(reason,SnapshotReadLeaseRefusal::Admission(_)));assert!(Arc::ptr_eq(&owner,&original));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(registry.terminal_is_empty());
}

#[test]
fn snapshot_registry_backing_reports_the_actual_selected_work(){
 let law:serde_json::Value=serde_json::from_str(include_str!("⛽️work/fixture.json")).unwrap();let mut registry=SnapshotReadLeaseRegistry::new();let denied=RetainedCloneGrant{maximum_items:0,maximum_release_bytes:1<<20,maximum_depth:1,..Default::default()};
 assert_eq!(registry.owned_backing_work_demand().unwrap(),law["release"].as_u64().unwrap());let turn=crate::presence_test_retirement::turn(denied,64,|effect|registry.close_owned_backing_step(effect));assert_eq!(turn.work,u128::from(law["denied"].as_u64().unwrap()));assert_eq!(turn.result.unwrap().progress(),Default::default());
 let mut fuel=(SNAPSHOT_READ_LEASE_CAPACITY/SNAPSHOT_READ_SLOT_PAGE+SNAPSHOT_READ_LEASE_CAPACITY/SNAPSHOT_READ_GENERATION_PAGE) as u64;while registry.owned_backing_work_demand().unwrap()!=0{let demand=registry.owned_backing_demands().unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth,..Default::default()};let turn=crate::presence_test_retirement::turn(grant,64,|effect|registry.close_owned_backing_step(effect));assert_eq!(turn.work,u128::from(law["release"].as_u64().unwrap()));fuel=fuel.checked_sub(u64::try_from(turn.work).unwrap()).unwrap();let progress=turn.result.unwrap().progress();assert!(progress.fits(grant));}
 assert_eq!(fuel,0);assert_eq!(registry.owned_backing_work_demand().unwrap(),law["empty"].as_u64().unwrap());
}

#[test]
fn owned_retirement_birth_funds_the_original_header_before_moving_it() {
    use crate::presence_test_retirement::{finish_box, with_effect};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["ownedRetirementBirth"].as_array().unwrap() {
        let mut pending = Some(41u32);
        let mut active = None;
        let demand = artifact_retirement_owned_birth_demands(&pending).unwrap();
        let defining = semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(pending.as_ref().unwrap()).unwrap();
        assert_eq!(demand.copy_bytes, defining.copy_bytes);
        let grant = RetainedCloneGrant {
            maximum_items: 1,
            maximum_copy_bytes: demand.copy_bytes.checked_add_signed(row["copyDelta"].as_i64().unwrap() as isize).unwrap(),
            maximum_capacity_bytes: demand.capacity_bytes,
            maximum_depth: demand.depth,
            ..Default::default()
        };
        let mut actual = None;
        let turn = with_effect(grant, 1, &mut actual, |effect| artifact_retirement_admit_owned(&mut pending, &mut active, effect));
        let progress = turn.result.unwrap().progress();
        let moved = row["moved"].as_bool().unwrap();
        assert_eq!(active.is_some(), moved);
        assert_eq!(actual, moved.then_some(demand.capacity_bytes));
        assert_eq!(pending, if moved { None } else { Some(41) });
        assert_eq!(progress.copied_bytes, if moved { demand.copy_bytes } else { 0 });
        if moved {
            assert!(finish_box(&mut active) >= demand.capacity_bytes);
            assert!(active.is_none());
        }
    }
}

/// ⚖️ Transient contention and capacity preserve retry; terminal issuer states refuse without losing the exact owner.
#[test]
fn snapshot_read_admission_distinguishes_retryable_and_terminal_states() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("admission-cases.json")).unwrap();
    for row in fixture["lease"].as_array().unwrap() {
        let registry = SnapshotReadRegistryHandle::new();
        let owner = Arc::new(73u64);
        let state = row["state"].as_str().unwrap();
        let guard = if state == "busy" { Some(registry.state.try_lock().unwrap()) } else {
            let mut held = registry.state.try_lock().unwrap();
            match state {
                "full" => held.free_len = 0,
                "generation-exhausted" => held.next_generation = (1u64 << 63) - 1,
                "released" => { held.slots.release_page(); },
                _ => panic!("unknown lease case"),
            }
            None
        };
        let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| registry.try_issue_original(owner.clone()));
        let (reason, original) = result.err().expect("the fixture must refuse admission");
        assert_eq!(reason.into_value_error().kind.as_str(), row["kind"].as_str().unwrap(), "{state}");
        assert!(Arc::ptr_eq(&owner, &original), "{state}: exact owner retained");
        assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0), "{state}: refusal allocates nothing");
        drop((original, guard));
        if state == "full" { registry.state.try_lock().unwrap().free_len = SNAPSHOT_READ_LEASE_CAPACITY; }
    }
    for row in fixture["authority"].as_array().unwrap() {
        let registry = SnapshotReadRegistryHandle::new();
        let state = row["state"].as_str().unwrap();
        let sequence = match state { "busy" => 1, "revoked" => u64::MAX, "exhausted" => u64::MAX - 1, _ => panic!("unknown authority case") };
        registry.authority_sequence.store(sequence, std::sync::atomic::Ordering::Release);
        let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| registry.try_publish_authority(4, [17; 32]));
        assert_eq!(result.unwrap_err().into_value_error().kind.as_str(), row["kind"].as_str().unwrap(), "{state}");
        assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0), "{state}: refusal allocates nothing");
        assert_eq!(registry.authority_sequence.load(std::sync::atomic::Ordering::Acquire), sequence);
        if state == "busy" { registry.authority_sequence.store(0, std::sync::atomic::Ordering::Release); assert!(registry.try_publish_authority(4, [17; 32]).is_ok()); assert!(registry.authority_matches(4, [17; 32])); }
    }
}

#[test]
fn typed_snapshot_read_optional_borrow_tracks_its_original_alias() {
    let registry = SnapshotReadRegistryHandle::new();
    let owner = Arc::new(41u32);
    let lease = registry.try_issue(owner.clone()).unwrap();
    let mut read = SnapshotRead::new(owner, lease);
    assert_eq!(read.try_get().copied(), Some(41));
    let original = read.owner.take();
    assert_eq!(read.try_get(), None);
    read.owner = original;
    assert_eq!(read.try_get().copied(), Some(41));
    drop(read.into_erased().into_typed::<u32>(&registry).ok().unwrap());
    assert!(registry.terminal_is_empty());
}

#[test]
fn issuer_ownership_rejects_foreign_lease_with_same_root_and_authority() {
    use crate::presence_test_retirement::{settled, with_effect, CLOSE_GRANT};
    let registry = SnapshotReadRegistryHandle::new();
    let foreign = SnapshotReadRegistryHandle::new();
    assert!(registry.publish_authority(7, [9; 32]));
    assert!(foreign.publish_authority(7, [9; 32]));
    let mut issuer = SnapshotReadLeaseRegistryOwner::from_original(registry.clone());
    let mut other = SnapshotReadLeaseRegistryOwner::from_original(foreign.clone());
    let root = Arc::new(41u32);
    let lease = registry.try_issue(root.clone()).unwrap();
    let read = SnapshotRead::new(root, lease);
    assert!(issuer.owns_read(&read));
    assert!(!other.owns_read(&read));
    drop(read.into_erased().into_typed::<u32>(&registry).ok().unwrap());
    drop(registry);
    drop(foreign);
    for _ in 0..4096 {
        with_effect(CLOSE_GRANT, 1 << 20, &mut None, |effect| settled(issuer.close_custody_step(effect))).result.unwrap();
        with_effect(CLOSE_GRANT, 1 << 20, &mut None, |effect| settled(other.close_custody_step(effect))).result.unwrap();
        if issuer.closed() && other.closed() { break; }
    }
    assert!(issuer.closed() && other.closed());
}
