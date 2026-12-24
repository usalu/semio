use semio_framework::kernel::ActorUiPatchReceipt;
use crate::PendingPatchAuthority;
use semio_ui_contract::{UiPatch, self as ui_contract};

#[doc(hidden)]
pub fn receipt(row: &serde_json::Value) -> ActorUiPatchReceipt {
    ActorUiPatchReceipt {
        lifetime: semio_framework::kernel::ActorInstanceLifetime { activation_generation: row["activation"].as_u64().unwrap(), instance_id: row["instance"].as_u64().unwrap() as u32, guest_lifetime: row["guest"].as_u64().unwrap() },
        patch_sequence: row["sequence"].as_u64().unwrap(),
    }
}

#[doc(hidden)]
pub fn patch(row: &serde_json::Value) -> UiPatch {
    UiPatch { surface: ui_contract::SurfaceId::try_from(row["surface"].as_str().unwrap()).unwrap(), base_revision: ui_contract::UiRevision(0), revision: ui_contract::UiRevision(row["revision"].as_u64().unwrap()), ops: Default::default() }
}

/// 📤️ One turn's publication. It is ONE call: a patch that reached the turn handback leaves the guest
/// on the same turn that put it there (`📓️reactor-reconcile-spin-2026-09-14.md` §3), so a second call
/// here would be a second host round trip in production.
#[doc(hidden)]
pub fn take(pending: &mut PendingPatchAuthority) -> UiPatch {
    pending.take_one(65536).unwrap().unwrap()
}

#[doc(hidden)]
pub fn close(pending: &mut PendingPatchAuthority) {
    for _ in 0..1024 {
        if pending.close_instance_step(7, 1, 4096).unwrap().complete {
            return;
        }
    }
    panic!("bounded exact pending patch close");
}

#[test]
fn reactor_issued_patch_ack_and_rejection_match_neutral_exact_tuple() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🩹️receipt.json")).unwrap();
    for rejection in [false, true] {
        for row in fixture["cases"].as_array().unwrap() {
            let mut pending = PendingPatchAuthority::new();
            pending.push_external(patch(&fixture["issued"])).unwrap();
            let patch = take(&mut pending);
            let issued = receipt(&fixture["issued"]);
            pending.stage_emission(issued, std::iter::once(&patch)).unwrap();
            if row["committed"].as_bool().unwrap() {
                pending.commit_emission();
            }
            if !row["pending"].as_bool().unwrap() {
                assert!(pending.apply_issued_ack(issued, &patch.surface.0, patch.revision.0, 65536, |_| panic!("external patch has no reconciler")).unwrap());
            }
            if !row["live"].as_bool().unwrap() {
                let key = crate::instance_lifetime::NativeCloseKey::fixture(7, 1);
                pending.reserve_close_instance(key).unwrap();
                pending.activate_close_instance(key).unwrap();
            }
            let ack = receipt(&row["ack"]);
            let surface = row["ack"]["surface"].as_str().unwrap();
            let revision = row["ack"]["revision"].as_u64().unwrap();
            let accepted = if rejection {
                pending.apply_issued_rejection(ack, surface, revision, |_| panic!("external patch has no reconciler"))
            } else {
                pending.apply_issued_ack(ack, surface, revision, 65536, |_| panic!("external patch has no reconciler")).unwrap()
            };
            assert_eq!(accepted, row["accepted"].as_bool().unwrap(), "{}", row["id"]);
            if !row["committed"].as_bool().unwrap() {
                pending.hand_back_turn(patch).unwrap();
            }
            close(&mut pending);
        }
    }
}

#[test]
fn reactor_issued_parallel_patch_slots_and_duplicate_ack_remain_independent() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🩹️receipt.json")).unwrap();
    let mut pending = PendingPatchAuthority::new();
    let first = receipt(&fixture["issued"]);
    let second = ActorUiPatchReceipt { patch_sequence: first.patch_sequence + 1, ..first };
    for receipt in [first, second] {
        pending.push_external(patch(&fixture["issued"])).unwrap();
        let patch = take(&mut pending);
        pending.stage_emission(receipt, std::iter::once(&patch)).unwrap();
        pending.commit_emission();
    }
    assert_eq!(pending.slots.iter().flatten().filter(|slot| slot.issued.is_some()).count(), 2);
    assert!(pending.apply_issued_ack(second, "7:window", 2, 65536, |_| unreachable!()).unwrap());
    assert!(!pending.apply_issued_ack(second, "7:window", 2, 65536, |_| unreachable!()).unwrap());
    assert_eq!(pending.slots.iter().flatten().filter(|slot| slot.issued.is_some()).count(), 1);
    assert!(pending.apply_issued_rejection(first, "7:window", 2, |_| unreachable!()));
    close(&mut pending);
}

/// 🧾️ A handed-back patch is one the host was NEVER handed, so no receipt may be staged against it
/// until a later turn takes it out again — and when that turn does, it re-borrows the SAME slot.
#[test]
fn reactor_uncommitted_patch_handback_preserves_exact_slot_and_retry() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🩹️receipt.json")).unwrap();
    let mut pending = PendingPatchAuthority::new();
    pending.push_external(patch(&fixture["issued"])).unwrap();
    let patch = take(&mut pending);
    let sequence: Vec<u64> = pending.borrowed_sequences().collect();
    let old = receipt(&fixture["issued"]);
    pending.stage_emission(old, std::iter::once(&patch)).unwrap();
    assert!(!pending.apply_issued_ack(old, "7:window", 2, 65536, |_| unreachable!()).unwrap());
    pending.hand_back_turn(patch).unwrap();
    assert_eq!(pending.borrowed_sequences().count(), 0);
    let patch = pending.take_one(65536).unwrap().unwrap();
    assert_eq!(pending.borrowed_sequences().collect::<Vec<_>>(), sequence);
    let current = ActorUiPatchReceipt { patch_sequence: old.patch_sequence + 1, ..old };
    pending.stage_emission(current, std::iter::once(&patch)).unwrap();
    pending.commit_emission();
    assert!(!pending.apply_issued_ack(old, "7:window", 2, 65536, |_| unreachable!()).unwrap());
    assert!(pending.apply_issued_ack(current, "7:window", 2, 65536, |_| unreachable!()).unwrap());
    close(&mut pending);
}

#[test]
fn reactor_acknowledged_patch_slots_retire_without_instance_close() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🩹️receipt.json")).unwrap();
    let mut pending = PendingPatchAuthority::new();
    for rejection in [false, true] {
        for sequence in 1..=fixture["retirementCycles"].as_u64().unwrap() {
            let receipt = ActorUiPatchReceipt { patch_sequence: sequence, ..receipt(&fixture["issued"]) };
            pending.push_external(patch(&fixture["issued"])).unwrap();
            let patch = take(&mut pending);
            pending.stage_emission(receipt, std::iter::once(&patch)).unwrap();
            pending.commit_emission();
            if rejection {
                assert!(pending.apply_issued_rejection(receipt, "7:window", 2, |_| unreachable!()));
            } else {
                assert!(pending.apply_issued_ack(receipt, "7:window", 2, 65536, |_| unreachable!()).unwrap());
            }
            for turn in 0..1024 {
                if pending.close_step(1, 4096).unwrap() {
                    break;
                }
                assert!(turn < 1023);
            }
            assert!(pending.slots.iter().all(Option::is_none));
            assert!(pending.closing_instances.iter().all(Option::is_none));
            assert!(pending.has_capacity());
            assert!(!pending.has_unpublished());
        }
    }
}

#[test]
fn pending_debug_state_matches_neutral_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🩹️debug-state.json")).unwrap();
    let receipt_fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🩹️receipt.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut pending = PendingPatchAuthority::new();
        for (index, row) in case["slots"].as_array().unwrap().iter().enumerate() {
            pending.push_external(patch(&receipt_fixture["issued"])).unwrap();
            let slot = pending.slots[index].as_mut().unwrap();
            slot.emitted = row["emitted"].as_bool().unwrap();
            slot.acknowledged = row["acknowledged"].as_bool().unwrap();
            slot.rejection_requested = row["rejection"].as_bool().unwrap();
            if let Some(issued) = row["issued"].as_str() {
                let patch = patch(&receipt_fixture["issued"]);
                slot.issued = Some(crate::IssuedPatchAck { receipt: receipt(&receipt_fixture["issued"]), surface: patch.surface, revision: patch.revision.0, committed: issued == "committed" });
            }
        }
        assert_eq!(pending.debug_state(), case["expected"].as_str().unwrap(), "{}", case["id"]);
        close(&mut pending);
    }
}
