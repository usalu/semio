//! 🧪️ Actual owned-state retirement laws at production and single-byte grants.
use super::*;
use semio_framework_test_fixtures::fixture_path;
use crate::query::tests::admit_shared_root;

fn fixture() -> (serde_json::Value, serde_json::Value) {
    let cases = serde_json::from_str(&std::fs::read_to_string(fixture_path!("../../../../../../../🔨️modules/📡️replication/📡️wire/🏠️local-interaction/🧪️tests/🧫️fixtures/🏠️local-interaction/🔣️.json")).expect("fixture read at run time")).unwrap();
    let retirement = serde_json::from_str(include_str!("../../../../../../../../🔨️modules/📡️replication/📡️wire/🏠️local-interaction/🧪️tests/🧫️fixtures/♻️retirement/🔣️.json")).unwrap();
    (cases, retirement)
}

/// 🧾️ The receipt law of this package: requests match exactly and releases are never undercut; only standard map node backing, the framework's one documented unpriced allocation, may release more than the receipt.
fn receipt_covers_physical(physical:semio_framework_trace::HeapAllocationObservation,progress:RetainedCloneProgress)->bool{physical.requested_bytes==progress.retained_capacity_bytes&&physical.released_bytes>=progress.released_bytes}

fn turn(cursor:&mut dyn ErasedSnapshotRetirement,grant:RetainedCloneGrant)->(RetainedCloneStep,semio_framework_trace::HeapAllocationObservation){
    let(poll,physical)=semio_framework_value::testing::fx(grant,|effect|semio_framework_trace::observe_heap_allocations_on_this_thread(||{let body=effect.grant().maximum_copy_bytes;cursor.close_step(body,effect)}));
    (semio_framework_value::testing::settled(poll).result.unwrap(),physical)
}
/// 🧾️ A metadata move copies its entry scaffold whole, so the smallest copy grant retirement can run under is the largest scaffold; a one-byte copy grant refuses it with nothing moved (law `originalCopyOneAdmitsMetadataClose: false`).
const SCAFFOLD_BYTES: usize = size_of::<(String, DomainSelection)>();

fn close(cursor: &mut dyn ErasedSnapshotRetirement, bytes: usize) -> usize {
    let bytes = bytes.max(SCAFFOLD_BYTES);
    let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/📨️authority.json")).unwrap();let original:RetainedCloneGrant=serde_json::from_value(law["wholeOperationGrant"].clone()).unwrap();let mut recipient=crate::io::control::NativeSnapshotBodyWallet::new(original);
    let(step,physical)=turn(cursor,RetainedCloneGrant{maximum_items:0,..recipient.remaining_grant()});assert_eq!(step.progress(),Default::default());assert_eq!(serde_json::to_value([physical.requested_bytes,physical.released_bytes]).unwrap(),law["zeroItemPhysicalBytes"]);
    let(mut released,mut original_completed,mut physical_matches)=(0,false,true);
    for _ in 0..200_000 {
        let remaining=recipient.remaining_grant();let grant=RetainedCloneGrant{maximum_items:remaining.maximum_items.min(1),maximum_copy_bytes:remaining.maximum_copy_bytes.min(bytes),..remaining};
        let(step,physical)=turn(cursor,grant);let progress=step.progress();recipient.record_progress(progress).unwrap();physical_matches&=receipt_covers_physical(physical,progress);assert!(progress.copied_items<=1);assert!(progress.copied_bytes<=bytes);released+=progress.released_bytes;
        if matches!(step,RetainedCloneStep::Complete(_)){original_completed=true;break}if progress==Default::default(){break}
    }
    for _ in 0..200_000 {
        if cursor.terminal_is_empty(){break}let(step,physical)=turn(cursor,recipient.remaining_grant());let progress=step.progress();recipient.record_progress(progress).unwrap();physical_matches&=receipt_covers_physical(physical,progress);if matches!(step,RetainedCloneStep::Complete(_)){break}
    }
    assert!(cursor.terminal_is_empty(),"original retirement caller owner did not close");assert!(physical_matches,"retirement receipt differs from actual native allocator/release");assert!(original_completed,"original positive interaction retirement work byte limit {bytes} blocked");assert!(recipient.progress().fits(original));released
}

#[test]
fn local_interaction_retirement_matches_language_neutral_exact_bytes() {
    let (fixture, contract) = fixture();
    for grant in [1, 64, 4096] {
        for row in contract["cases"].as_array().unwrap() {
            let source = fixture["cases"].as_array().unwrap().iter().find(|case| case["id"] == row["sourceCase"]).unwrap();
            let mut value = source[row["sourceField"].as_str().unwrap()].clone();
            value["hover"] = serde_json::json!({});
            let state: InteractionState = serde_json::from_value(value).unwrap();
            let scaffold = size_of::<String>() * state.selection.values().map(|selection| selection.ids.capacity()).chain(state.hover.values().map(|hover| hover.ids.capacity())).sum::<usize>();
            let mut retirement = InteractionRetirement::owned(state);
            assert_eq!(close(&mut retirement, grant), row["expectedReleasedBytes"].as_u64().unwrap() as usize + scaffold, "the language-neutral payload bytes plus the id vector backings this representation releases");
        }
    }
}

#[test]
fn local_interaction_retirement_shared_alias_and_final_owner_are_distinct() {
    let mut state = InteractionState::default();
    state.active_granularity.insert("domain".into(), "粒度🌊".repeat(1024));
    let expected = "domain".len() + "粒度🌊".len() * 1024;
    let root = admit_shared_root(state);
    let mut shared = InteractionRetirement::shared(root.alias());
    assert_eq!(close(&mut shared, 1), 0);
    assert_eq!(root.aliases(), 1);
    let mut final_owner = InteractionRetirement::shared(root);
    assert_eq!(close(&mut final_owner, 1), expected + SharedOriginalStorage::<InteractionState>::allocation_bytes());
}

#[test]
fn local_interaction_retirement_releases_empty_reserved_allocations() {
    let mut state = InteractionState::default();
    state.selection.insert("x".into(), DomainSelection { granularity: String::with_capacity(16384), ids: Vec::with_capacity(8192), anchor_id: Some(String::with_capacity(8192)) });
    state.hover.insert("y".into(), DomainHover { channel: String::with_capacity(16384), ids: Vec::with_capacity(8192) });
    let mut retirement = InteractionRetirement::owned(state);
    assert_eq!(close(&mut retirement, 1), 2 + 2 * (16384 + 8192 * size_of::<String>()) + 8192);
    assert!(retirement.terminal_is_empty());
}

#[test]
fn local_interaction_retirement_live_drop_is_rejected() {
    assert!(std::panic::catch_unwind(|| {
        drop(InteractionRetirement::owned(InteractionState::default()));
    })
    .is_err());
}
