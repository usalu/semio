//! 🧪️ The original hosted turn keeps custody of its exact Store lease until retirement.

use crate::NormEvaluationRead;
use semio_os_kernel::os_store::snapshot_read::SnapshotRead;
use semio_plugin::retained_command::ArtifactCommandSnapshotRead;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;
use semio_os_kernel::os_store::SnapshotReadRegistryHandle;
use semio_plugin::AppOperationContext;
use semio_framework_action_bus::OriginalToolSourceBinding;
use std::{cell::RefCell, sync::Arc};

#[test]
fn evaluation_read_preserves_the_original_store_lease() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("store-read.json")).unwrap();
    let generation = fixture["generation"].as_u64().unwrap();
    let revision = [fixture["revisionByte"].as_u64().unwrap() as u8; 32];
    let stock = RetainedCloneGrant {
        maximum_items: 4096,
        maximum_copy_bytes: 1 << 20,
        maximum_capacity_bytes: 1 << 24,
        maximum_release_bytes: 1 << 20,
        maximum_depth: 4096,
    };
    let cuts = fixture["cancelAfterTurns"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap());
    for cut in cuts.chain([256]) {
        let registry = SnapshotReadRegistryHandle::new();
        assert!(registry.publish_authority(generation, revision));
        let root = Arc::new(fixture["document"].as_str().unwrap().to_owned());
        let lease = registry.try_issue(root.clone()).unwrap();
        let original = SnapshotRead::new_captured(root.clone(), lease, generation, revision);
        let (_, slot, issuance) = original.lease_identity().unwrap();
        let holder = RefCell::new(Some(original));
        let caller_operation = OperationId(fixture["callerOperation"].as_u64().unwrap());
        let caller_generation = Generation(fixture["callerGeneration"].as_u64().unwrap());
        let mut caller = OriginalJobFixtureCaller::admit(caller_operation, caller_generation, stock, || Some(0), u64::MAX, 1_000_000);
        let binding = caller.turn(stock, |cx| Ok(OriginalToolSourceBinding::borrow(cx))).unwrap();
        let operation = AppOperationContext {
            app_instance_id: 1,
            parent_document_id: String::new(),
            operation_id: fixture["businessOperation"].as_u64().unwrap(),
            generation,
            canonical_base_revision: revision,
            retained: stock,
            authoring_seed: String::new(),
        };
        let input = ArtifactCommandSnapshotRead { original: Some(&holder), operation: &operation, source: Some(binding) };
        let mut work = NormEvaluationRead::default();
        let mut foreign = OriginalJobFixtureCaller::admit(caller_operation, caller_generation, stock, || Some(0), u64::MAX, 1_000_000);
        assert_eq!(foreign.turn(stock, |cx| work.advance(&input, &root, cx)).is_err(), fixture["foreignCallerRefused"].as_bool().unwrap());
        foreign.retire(stock);
        let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock };
        assert!(!caller.turn(denied, |cx| work.advance(&input, &root, cx)).unwrap());
        assert_eq!(holder.borrow().is_some(), fixture["deniedPreservesOwner"].as_bool().unwrap());
        let copy = root.as_ref().clone();
        assert_eq!(caller.turn(stock, |cx| work.advance(&input, &copy, cx)).is_err(), fixture["wrongSnapshotRefused"].as_bool().unwrap());

        let mut ready = false;
        for _ in 0..cut {
            if caller.turn(stock, |cx| work.advance(&input, &root, cx)).unwrap() {
                ready = true;
                break;
            }
        }
        if cut == 256 {
            assert!(ready);
            let source = work.source(generation, revision).unwrap();
            assert_eq!(std::ptr::eq(source.try_borrow().unwrap().get(), root.as_ref()), fixture["currentSourceSamePointer"].as_bool().unwrap());
            assert!(registry.publish_authority(generation + 1, revision));
            assert_eq!(work.source(generation, revision).is_err(), fixture["supersededReadRefused"].as_bool().unwrap());
        }
        caller.cancel().cancel_now();
        for _ in 0..256 {
            if work.terminal_is_empty() { break; }
            caller.retirement_turn(stock, |cx| work.close_step(cx)).unwrap();
        }
        assert!(work.terminal_is_empty());
        if let Some(read) = holder.into_inner() { assert!(read.return_to_registry()); }
        if let Ok(returned) = registry.try_take(slot, issuance) {
            assert!(Arc::ptr_eq(&root, &returned.downcast::<String>().unwrap()));
        }
        assert_eq!(registry.terminal_is_empty() && Arc::strong_count(&root) == 1, fixture["closeReturnsLease"].as_bool().unwrap());
        caller.retire(stock);
    }
}
