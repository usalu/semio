//! 🪪 Original Store authority and snapshot capture using a generated CC0 fixture.

use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step};
use semio_framework_value::{ArtifactOwnedValueRetirementFactory, ErasedSnapshotRetirement, FactoryAuthority, OwnedValueRetirementFactory, retained_clone::RetainedCloneGrant};
use semio_os_kernel::os_store::{SnapshotReadRegistryHandle, snapshot_read::{self, SnapshotRead, SnapshotReadRegistryAliasRetirement}};
use semio_s_artifact_norm_iso16757_editor::ifc_admission::{self, IfcCataloguePreflight, IfcPreflightStep};
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use std::sync::Arc;

fn now() -> Option<u64> { Some(1000) }
fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 134217728, maximum_capacity_bytes: 268435456, maximum_release_bytes: 536870912, maximum_depth: 4096 } }

#[test]
fn issued_snapshot_is_duplicated_captured_and_returned() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../📤️ifc-output/🧪️tests/🔣fixture.json")).unwrap();
    assert_eq!(fixture["license"], "CC0-1.0");
    let mut snapshot = Iso16757Snapshot::default();
    snapshot.catalogue.metadata.names.preferred.text = fixture["catalogueName"].as_str().unwrap().into();
    let root = Arc::new(snapshot);
    let registry = SnapshotReadRegistryHandle::new();
    let revision = [3; 32];
    assert!(registry.publish_authority(7, revision));
    let lease = registry.try_issue(Arc::clone(&root)).unwrap_or_else(|_| panic!("snapshot issue"));
    let mut source = Some(SnapshotRead::new(Arc::clone(&root), lease));
    let mut authority = None;
    let mut captured = None;
    let issuer: Arc<dyn ArtifactOwnedValueRetirementFactory<Iso16757Snapshot>> = Arc::new(OwnedValueRetirementFactory::<Iso16757Snapshot>::default());
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(16758), Generation(7), stock(), now, 1500, 65536);
    let denied = RetainedCloneGrant { maximum_items: 0, ..stock() };
    assert!(!caller.turn(denied, |cx| ifc_admission::duplicate_authority(source.as_ref().unwrap(), &mut authority, 7, revision, cx)).unwrap());
    assert!(authority.is_none() && source.is_some());
    assert!(caller.turn(stock(), |cx| ifc_admission::duplicate_authority(source.as_ref().unwrap(), &mut authority, 7, revision, cx)).unwrap());
    assert!(caller.turn(stock(), |cx| ifc_admission::capture_source(&mut source, authority.as_ref().unwrap(), &mut captured, &issuer, 7, revision, cx)).unwrap());
    assert!(source.is_none());
    let (mut prepared, mut job, mut authority_owner) = (None, None, None);
    let mut preflight = IfcCataloguePreflight::default();
    assert!(caller.turn(stock(), |cx| ifc_admission::prepare_job(&mut captured, authority.as_ref().unwrap(), &preflight, &mut prepared, 1024, 7, revision, cx)).is_err());
    assert_eq!(caller.turn(denied, |cx| preflight.step(authority.as_ref().unwrap(), 65536, 7, revision, cx)).unwrap(), IfcPreflightStep::Pending);
    assert_eq!(preflight.progress(), (0, 0));
    assert_eq!(caller.turn(stock(), |cx| preflight.step(authority.as_ref().unwrap(), 65536, 7, revision, cx)).unwrap(), IfcPreflightStep::Progress);
    assert!(caller.turn(stock(), |cx| ifc_admission::prepare_job(&mut captured, authority.as_ref().unwrap(), &preflight, &mut prepared, 1024, 7, revision, cx)).is_err());
    assert!(captured.is_some() && prepared.is_none());
    assert!(caller.turn(stock(), |cx| preflight.step(authority.as_ref().unwrap(), 65535, 7, revision, cx)).is_err());
    let ready = (0..65536).any(|_| caller.turn(stock(), |cx| preflight.step(authority.as_ref().unwrap(), 65536, 7, revision, cx)).unwrap() == IfcPreflightStep::Ready);
    assert!(ready);
    let counted = preflight.progress();
    assert_eq!(caller.turn(stock(), |cx| preflight.step(authority.as_ref().unwrap(), 65536, 7, revision, cx)).unwrap(), IfcPreflightStep::Ready);
    assert_eq!(preflight.progress(), counted);
    assert!(!caller.turn(denied, |cx| ifc_admission::prepare_job(&mut captured, authority.as_ref().unwrap(), &preflight, &mut prepared, 1024, 7, revision, cx)).unwrap());
    assert!(captured.is_some() && prepared.is_none());
    assert!(caller.turn(stock(), |cx| ifc_admission::prepare_job(&mut captured, authority.as_ref().unwrap(), &preflight, &mut prepared, 1024, 7, revision, cx)).unwrap());
    assert!(prepared.as_ref().unwrap().source().unwrap().authority_matches(authority.as_ref().unwrap(), 7, revision));
    assert!(caller.turn(stock(), |cx| ifc_admission::own_job(&mut prepared, &mut job, cx)).unwrap());
    assert!(caller.turn(stock(), |cx| ifc_admission::own_authority(&mut authority, &mut authority_owner, cx)).unwrap());
    let mut job = job.take().unwrap();
    job.begin_close();
    for _ in 0..65536 {
        if job.terminal_is_empty() { break; }
        let demand = job.close_demands(4096).unwrap();
        caller.turn(stock(), |cx| close_original_effect_step(cx, demand, |effect| job.close_step(4096, effect))).unwrap();
    }
    assert!(job.terminal_is_empty());
    let mut authority = authority_owner.take().unwrap();
    for _ in 0..65536 {
        if authority.terminal_is_empty() { break; }
        let demand = authority.close_demands(4096).unwrap();
        caller.turn(stock(), |cx| close_original_effect_step(cx, demand, |effect| authority.close_step(4096, &issuer, effect))).unwrap();
    }
    assert!(authority.terminal_is_empty());
    let mut active: Option<Box<dyn ErasedSnapshotRetirement>> = None;
    for _ in 0..65536 {
        if !registry.has_returned() && active.is_none() { break; }
        let demand = if let Some(owner) = active.as_ref() { snapshot_read::artifact_retirement_box_demands(owner, 4096).unwrap() } else { semio_framework_value::factory::ArcRootRetirement::<Iso16757Snapshot>::admission_demand() };
        caller.turn(stock(), |cx| close_original_effect_step(cx, demand, |effect| snapshot_read::advance_returned_snapshot_read(&registry, &mut active, &issuer, effect))).unwrap();
    }
    assert!(!registry.has_returned() && active.is_none());
    let mut registry = Some(SnapshotReadRegistryAliasRetirement::new(registry));
    for _ in 0..65536 {
        if registry.is_none() { break; }
        let demand = snapshot_read::snapshot_registry_alias_demands(&registry).unwrap();
        caller.turn(stock(), |cx| close_original_effect_step(cx, demand, |effect| snapshot_read::snapshot_registry_alias_close_step(&mut registry, effect))).unwrap();
    }
    assert!(registry.is_none());
    let mut issuer = FactoryAuthority::new(issuer);
    for _ in 0..65536 {
        if issuer.terminal_is_empty() { break; }
        let demand = issuer.demands(4096).unwrap();
        caller.turn(stock(), |cx| close_original_effect_step(cx, demand, |effect| issuer.step(4096, effect))).unwrap();
    }
    assert!(issuer.terminal_is_empty());
    caller.retire(stock());
}
