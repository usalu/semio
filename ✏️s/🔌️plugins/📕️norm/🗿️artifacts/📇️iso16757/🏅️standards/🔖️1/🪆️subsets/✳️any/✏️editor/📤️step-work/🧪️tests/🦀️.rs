//! 🪣️ The mounted queue aliases remain in their lane while STEP funds its original queue.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;

#[test]
fn shared_mount_queue_cannot_stand_in_for_the_step_producer_queue() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("queue-cases.json")).unwrap();
    let stock = RetainedCloneGrant { maximum_items: 256, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    for (index, case) in cases.as_array().unwrap().iter().enumerate() {
        let maximum = case["maximumBytes"].as_u64().unwrap() as usize;
        assert_eq!(maximum, MAXIMUM_BYTES);
        let mounted = ArtifactOutputChunks::new(maximum);
        let aliases: Vec<_> = (1..case["mountedOwners"].as_u64().unwrap()).map(|_| mounted.clone()).collect();
        assert!(mounted.drained_close_demands().is_none());

        let owner = ArtifactOutputChunks::original_birth_demands(maximum).unwrap();
        let quota = if case["capacityGrant"] == "exact" { owner.capacity_bytes } else { 0 };
        let grant = RetainedCloneGrant { maximum_capacity_bytes: quota, ..stock };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(10390 + index as u64), Generation(1), stock, || Some(0), u64::MAX, 1_000_000);
        let mut work = GeometryStepWork::new();
        let admitted = caller.turn(grant, |cx| work.prepare_output_queue(cx)).unwrap();
        assert_eq!(admitted, case["producerOwnsQueue"].as_bool().unwrap());
        assert_eq!(work.queue.original().unwrap().chunks.as_ref().and_then(ArtifactOutputChunks::drained_close_demands).is_some(), admitted);
        assert!(aliases.iter().all(|alias| alias.bytes() == 0 && !alias.is_sealed()));
        assert_eq!(mounted.bytes(), 0);

        work.begin_close();
        for _ in 0..1024 {
            if work.terminal_is_empty() { break; }
            caller.turn(stock, |cx| work.close_step(cx)).unwrap();
        }
        assert!(work.terminal_is_empty());
        caller.retire(stock);
    }
}
