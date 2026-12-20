//! 🧪️ The paid assembly preserves the cold archive's parent, member ordinal and exact identity.
use super::*;
use super::super::{decode_modelspace, modelspace_archive, SpatialBrepWire, SpatialModelWire};
use pack::snapshot::ArtifactPack;
use semio_framework_artifact_reference::ArtifactDialect;
use semio_framework_job::{Generation, OperationId};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedCloneGrant};

fn clock() -> Option<u64> { Some(1) }

#[test]
fn paid_spatial_assembly_reserves_exact_ordinals_and_transfers_the_canonical_parent() {
    let source = semio_framework_pack_json::from_json_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let spatial = decode_modelspace(&source).unwrap();
    let wire = SpatialModelspaceWire {
        schema: "spatial.modelspace".into(), revision: 1,
        models: spatial.models.iter().map(|member| SpatialModelWire { id: member.pane.model_definition_id().into(), child_id: member.child_id.clone(), semio_model: member.model.clone() }).collect(),
        breps: spatial.breps.iter().map(|member| SpatialBrepWire { child_id: member.child_id.clone(), snapshot: member.snapshot.clone() }).collect(),
    };
    let parent = ArtifactRef { artifact_id: "cad-live-parent".into(), dialect: ArtifactDialect { artifact_kind: "s.cad.cad".into(), standard: "1".into(), subset: "*".into() } };
    let canonical = modelspace_archive(&spatial, &parent, None).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 64 };
    let short = RetainedCloneGrant { maximum_items: 0, ..grant };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(947), Generation(1), grant, clock, 100_000_000, 10_000_000);
    caller.retain_dispatch().unwrap();
    let mut validation = caller.turn(grant, |cx| Ok(SpatialModelspaceValidation::new(&wire, cx))).unwrap();
    let mut assembly = caller.turn(grant, |cx| SpatialArchiveAssembly::new(&wire, &parent.artifact_id, cx)).unwrap();
    let mut id = Some(parent.artifact_id.clone());
    assert!(caller.turn(grant, |cx| assembly.admit(&wire, &validation, &parent.artifact_id, &mut id, cx)).is_err());
    for at in 0..1000 {
        if caller.turn(grant, |cx| validation.advance(&wire, cx)).unwrap() { break; }
        assert!(at < 999);
    }
    assert!(!caller.turn(short, |cx| assembly.admit(&wire, &validation, &parent.artifact_id, &mut id, cx)).unwrap());
    assert!(id.is_some());
    for at in 0..1000 {
        if caller.turn(grant, |cx| assembly.admit(&wire, &validation, &parent.artifact_id, &mut id, cx)).unwrap() { break; }
        assert!(at < 999);
    }
    assert!(id.is_none());
    assert_eq!(assembly.archive().unwrap().members.capacity(), canonical.members.len());
    let mut output = None;
    assert!(caller.turn(grant, |cx| assembly.take_archive(&wire, &validation, &mut output, cx)).is_err());
    for member in &canonical.members {
        let reference = &member.reference;
        let mut target = Some(ArtifactRef { artifact_id: reference.artifact_id.clone(), dialect: ArtifactDialect { artifact_kind: reference.artifact_kind.clone(), standard: reference.standard.clone(), subset: reference.subset.clone() } });
        let mut id = Some(member.owner.child_id.clone());
        for at in 0..1000 {
            if caller.turn(grant, |cx| assembly.append_snapshot_child(&wire, &mut target, &mut id, cx)).unwrap() { break; }
            assert!(at < 999);
        }
        assert!(target.is_none() && id.is_none());
        assembly.archive_mut().unwrap().members.push(member.clone());
    }
    let pack = assembly.snapshot().unwrap().encode_pack();
    assert_eq!(pack, canonical.parent_pack);
    assembly.archive_mut().unwrap().parent_pack = pack;
    assembly.archive_mut().unwrap().parent_spr = canonical.parent_spr.clone();
    assert!(!caller.turn(short, |cx| assembly.take_archive(&wire, &validation, &mut output, cx)).unwrap());
    assert!(caller.turn(grant, |cx| assembly.take_archive(&wire, &validation, &mut output, cx)).unwrap());
    let output = output.unwrap();
    assert_eq!(output, canonical);
    assert!(assembly.archive().is_none());
    let mut output_owner = ControlledRetirement::new(output).unwrap_or_else(|_| panic!("archive output has typed retirement"));
    for at in 0..1000 {
        if output_owner.terminal_is_empty() { break; }
        let demand = output_owner.next_demand(grant.maximum_copy_bytes).unwrap();
        caller.retirement_turn(grant, |cx| {
            close_original_effect_step(cx, demand, |effect| output_owner.step(effect.grant().maximum_copy_bytes, effect))?;
            Ok(())
        }).unwrap();
        assert!(at < 999);
    }
    caller.cancel().cancel_now();
    for at in 0..1000 {
        if caller.retirement_turn(grant, |cx| assembly.close_step(cx)).unwrap() { break; }
        assert!(at < 999);
    }
    for at in 0..1000 {
        if caller.retirement_turn(grant, |cx| validation.close_step(cx)).unwrap() { break; }
        assert!(at < 999);
    }
    caller.retire(grant);
}
