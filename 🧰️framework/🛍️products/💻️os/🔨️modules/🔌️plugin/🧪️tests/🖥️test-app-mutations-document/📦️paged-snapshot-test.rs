//! 📦️ The shared fixture's typed paged snapshot receiver admits, denies and closes under its original owner.
use super::*;
use semio_framework_test_original_snapshot_owners::{original_grant, with_decoding};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedWorkPoll};
use store::os_store::serialization::{ArtifactStoreSnapshot, PagedSnapshotAction};

#[test]
fn fixture_pack_paged_receiving_obeys_its_law() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️paged-snapshot.json")).unwrap();
    let snapshot = TestSnapshot { count: law["count"].as_i64().unwrap() as i32, label: law["label"].as_str().unwrap().repeat(law["repetitions"].as_u64().unwrap() as usize), slot: Vec::new() };
    let bytes = snapshot.encode_pack();
    let source = semio_framework_value::paged::PagedBytes::<{isize::MAX as usize}>::try_from_slice(&bytes).unwrap();
    with_decoding(|owner| {
        let grant = original_grant();
        let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant };
        let denied = owner.native().with_effect(denied, 1, |native, effect| TestSnapshot::admit_paged_snapshot(&source, store::PackLimits::default(), native, effect)).unwrap().unwrap();
        assert_eq!(denied.work, 0); assert!(denied.result.unwrap().is_none());
        let turn = owner.native().with_effect(grant, 1, |native, effect| TestSnapshot::admit_paged_snapshot(&source, store::PackLimits::default(), native, effect)).unwrap().unwrap();
        let (mut receiver, progress) = turn.result.unwrap().unwrap(); owner.record_progress(progress).unwrap();
        for _ in 0..100_000 {
            if receiver.is_ready() { break; }
            let poll = match receiver.select_advance(&source, 4096, 1 << 20).unwrap() {
                PagedSnapshotAction::Local { work } => owner.native().with_effect(grant, work, |native, effect| receiver.step_local(&source, native, 4096, effect)).unwrap().unwrap(),
                PagedSnapshotAction::Nested { work, .. } => receiver.step_nested(&source, owner.native(), 4096, work, grant),
            };
            if let RetainedWorkPoll::Complete(turn) = poll { owner.record_progress(turn.result.unwrap()).unwrap(); }
        }
        assert!(receiver.is_ready());
        let mut output = None; owner.record_progress(receiver.take_into(&mut output, grant).unwrap()).unwrap();
        assert_eq!(output.as_ref(), Some(&snapshot));
        for _ in 0..100_000 {
            if receiver.terminal_is_empty() { break; }
            let poll = owner.native().with_effect(grant, 1 << 20, |_, effect| receiver.close_step(effect)).unwrap().unwrap();
            if let RetainedWorkPoll::Complete(turn) = poll { owner.record_progress(turn.result.unwrap().progress()).unwrap(); }
        }
        assert!(receiver.terminal_is_empty());
        let released_bytes = std::mem::size_of_val(receiver.as_ref());
        let progress = owner.native().with_effect(grant, 1, |_, effect| { assert!(effect.performed(1).unwrap()); drop(receiver); RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() } }).unwrap().unwrap();
        owner.record_progress(progress).unwrap();
    });
}
