//! 🧾️ The original hydration failure stays owned until its funded recipient receives it.
use semio_framework_artifact_reference::ArtifactRef;
use semio_framework_job::{Generation, OperationId};
use semio_framework_value::{ErasedSnapshotRetirement, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_os_store_document::persisted_document_hydration::{PersistedDocumentHydrationIdentity, PersistedDocumentHydrationTarget, RetainedPersistedDocumentHydration};

fn wide_grant() -> RetainedCloneGrant {
    let bytes = semio_os_store_owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES;
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: bytes, maximum_capacity_bytes: bytes, maximum_release_bytes: bytes, maximum_depth: 64 }
}

#[test]
fn hydration_failure_receipt_preserves_both_original_causes_until_funded() {
    type Snapshot = semio_os_store_testing_fixtures::DemoSnapshot;
    type Mutation = semio_os_store_testing_fixtures::demo::DemoMutation;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧾️document/📜️history/💧️hydration/🧪️tests/🧫️fixtures/📏️store-entry/🔣️.json")).unwrap();
    let pack: Vec<u8> = fixture["pack"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let expected = semio_framework_pack_json::from_json_str::<ArtifactRef>(&fixture["expected"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let operation = OperationId(811); let generation = Generation(1);
    let mut hydration = RetainedPersistedDocumentHydration::<Snapshot, Mutation>::from_decoded_pack(
        Snapshot::default(), pack, [7; 32], semio_os_spr::HistoryLog::default(), PersistedDocumentHydrationIdentity { id: expected.artifact_id, dialect: Some(expected.dialect) }, None, "demo/v1".into(),
        semio_os_store_testing_doubles::demo_closable_store_owners(), operation, generation, u64::MAX,
        PersistedDocumentHydrationTarget::Store { generation: 0 }, semio_os_spr::ActorId("failure-receipt".into()),
    );
    *hydration.original_failure = Some(ValueError::literal(ValueRefusalKind::InvalidValue, "producer cause").into());
    *hydration.original_context_failure = Some(ValueError::literal(ValueRefusalKind::InvalidValue, "context cause").into());
    let grant = wide_grant();
    let stock = RetainedCloneGrant { maximum_items: 1 << 30, maximum_copy_bytes: usize::MAX >> 2, maximum_capacity_bytes: usize::MAX >> 2, maximum_release_bytes: usize::MAX >> 2, maximum_depth: 4096 };
    let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(operation, generation, stock, || Some(1), u64::MAX, 1 << 32);
    caller.retain_dispatch().unwrap();
    let mut retired = None;
    let demand = hydration.original_failure_retirement_demands().unwrap().unwrap();
    let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
    caller.turn(grant, |cx| hydration.retire_original_failure_step(&mut retired, cx, denied)).unwrap();
    assert!(retired.is_none());
    assert_eq!(hydration.original_failure.as_ref().unwrap().primary.message(), "producer cause");
    assert_eq!(hydration.original_context_failure.as_ref().unwrap().primary.message(), "context cause");
    assert_eq!(hydration.original_failure_retirement_demands().unwrap(), Some(demand));
    for index in 0..2 {
        caller.turn(grant, |cx| hydration.retire_original_failure_step(&mut retired, cx, grant)).unwrap();
        assert!(retired.is_some());
        assert!(hydration.original_failure.is_none());
        if index == 0 { assert_eq!(hydration.original_context_failure.as_ref().unwrap().primary.message(), "context cause"); }
        for _ in 0..100_000 {
            if retired.is_none() { break; }
            caller.turn(grant, |cx| cx.with_original_retirement(|cx| {
                let demand = semio_os_store_read::artifact_retirement_box_demands(retired.as_ref().unwrap(), grant.maximum_copy_bytes)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| semio_os_store_read::artifact_retirement_box_close_step(&mut retired, effect.grant().maximum_copy_bytes, effect))?;
                Ok(())
            })).unwrap();
        }
        assert!(retired.is_none());
    }
    assert!(hydration.original_failure.is_none() && hydration.original_context_failure.is_none());
    let owners = hydration.owners.as_ref().unwrap();
    let snapshot = hydration.initial.as_ref().unwrap();
    let factory = owners.initial_snapshot_retirement.retire_owned_demands(snapshot).unwrap();
    let snapshot_demand = owners.initial_snapshot_retirement_demand(snapshot).unwrap();
    assert_eq!(snapshot_demand.copy_bytes, factory.copy_bytes);
    assert_eq!(snapshot_demand.capacity_bytes, factory.capacity_bytes);
    assert_eq!(snapshot_demand.depth, factory.depth + 1);
    assert!(snapshot_demand.copy_bytes > 0);
    let mut hydration = Some(hydration);
    let mut last_demand = None;
    for _ in 0..4096 {
        if hydration.is_none() { break; }
        let demand = semio_os_store_read::retirement_owner_demands(&hydration, grant.maximum_copy_bytes).unwrap();
        last_demand = Some(demand);
        caller.turn(grant, |cx| cx.with_original_retirement(|cx| {
            semio_framework_job::close_original_effect_step(cx, demand, |effect| semio_os_store_read::retirement_owner_close(&mut hydration, effect))?;
            Ok(())
        })).unwrap();
    }
    if let Some(owner) = hydration.as_ref() {
        panic!("hydration close stalled: quote={last_demand:?} receipt={:?} phase={:?} initial={} active={} pack={} history={} owners={} pending_edit={} envelope={} runtime={} fold={} terminal={}", caller.receipt(), owner.phase, owner.initial.is_some(), owner.active.is_some(), owner.pack.is_some(), owner.history.is_some(), owner.owners.is_some(), owner.pending_edit.is_some(), owner.envelope.is_some(), owner.runtime.is_some(), owner.fold.is_some(), owner.terminal_is_empty());
    }
    caller.retire(grant);
}
