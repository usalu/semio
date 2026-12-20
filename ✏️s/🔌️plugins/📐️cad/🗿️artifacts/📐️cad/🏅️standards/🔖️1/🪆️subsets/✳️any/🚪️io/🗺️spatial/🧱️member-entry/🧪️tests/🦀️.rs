//! 🧪️ Every fixture member reaches the exact canonical archive ordinal.
use super::*;
use super::super::{decode_modelspace, modelspace_archive, SpatialBrepWire, SpatialModelWire};
use semio_framework_artifact_reference::ArtifactDialect;
use semio_framework_job::{Generation, OperationId};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};

fn clock() -> Option<u64> { Some(1) }

#[test]
fn member_entries_preserve_both_fixture_children_and_ordinals() {
    let value = semio_framework_pack_json::from_json_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let spatial = decode_modelspace(&value).unwrap();
    let parent = ArtifactRef { artifact_id: "cad-live".into(), dialect: ArtifactDialect { artifact_kind: "s.cad.cad".into(), standard: "1".into(), subset: "*".into() } };
    let cold = modelspace_archive(&spatial, &parent, None).unwrap();
    let wire = SpatialModelspaceWire { schema: "spatial.modelspace".into(), revision: 1, models: spatial.models.into_iter().map(|member| SpatialModelWire { id: member.pane.model_definition_id().into(), child_id: member.child_id, semio_model: member.model }).collect(), breps: spatial.breps.into_iter().map(|member| SpatialBrepWire { child_id: member.child_id, snapshot: member.snapshot }).collect() };
    let grant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(949), Generation(1), grant, clock, 100_000_000, 10_000_000); caller.retain_dispatch().unwrap(); let mut decoder = caller.receipted_decoder(grant);
    let mut archive = DocumentArchivePack::default(); archive.members = Vec::with_capacity(wire.models.len() + wire.breps.len());
    for ordinal in 0..wire.models.len() + wire.breps.len() {
        let mut stage = caller.turn_with_decoder(grant, &mut decoder, |cx| SpatialMemberEntryPreparation::new(&wire, ordinal, &parent, 16_777_216, cx)).unwrap();
        let short = RetainedCloneGrant { maximum_items: 0, ..grant }; assert!(!caller.turn_with_decoder(short, &mut decoder, |cx| stage.advance(&wire, &parent, &mut archive, cx)).unwrap());
        for at in 0..100_000 { if caller.turn_with_decoder(grant, &mut decoder, |cx| stage.advance(&wire, &parent, &mut archive, cx)).unwrap() { break; } assert!(at < 99_999); }
        assert!(caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| stage.close_step(cx)).unwrap());
    }
    assert_eq!(archive.members, cold.members);
    while let Some(value) = archive.members.pop() {
        let mut close = ControlledRetirement::new(value).unwrap_or_else(|_| panic!("archive child must retire"));
        for at in 0..100_000 { if close.terminal_is_empty() { break; } let demand = close.next_demand(grant.maximum_copy_bytes).unwrap(); caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| { close_original_effect_step(cx, demand, |effect| -> RetainedWorkPoll<_, _> { close.step(effect.grant().maximum_copy_bytes, effect) })?; Ok(()) }).unwrap(); assert!(at < 99_999); }
    }
    caller.close_decoder(&mut decoder, grant); caller.retire(grant);
}

#[test]
fn cancelled_member_prefixes_retire_every_staged_owner() {
    let value = semio_framework_pack_json::from_json_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let spatial = decode_modelspace(&value).unwrap();
    let parent = ArtifactRef { artifact_id: "cad-live".into(), dialect: ArtifactDialect { artifact_kind: "s.cad.cad".into(), standard: "1".into(), subset: "*".into() } };
    let wire = SpatialModelspaceWire { schema: "spatial.modelspace".into(), revision: 1, models: spatial.models.into_iter().map(|member| SpatialModelWire { id: member.pane.model_definition_id().into(), child_id: member.child_id, semio_model: member.model }).collect(), breps: spatial.breps.into_iter().map(|member| SpatialBrepWire { child_id: member.child_id, snapshot: member.snapshot }).collect() };
    let grant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 64 };
    for cutoff in [0, 1, 5, 20, 50, 100] {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(950), Generation(1), grant, clock, 100_000_000, 10_000_000); caller.retain_dispatch().unwrap(); let mut decoder = caller.receipted_decoder(grant);
        let mut archive = DocumentArchivePack::default(); archive.members = Vec::with_capacity(2);
        let mut stage = caller.turn_with_decoder(grant, &mut decoder, |cx| SpatialMemberEntryPreparation::new(&wire, 0, &parent, 16_777_216, cx)).unwrap();
        for _ in 0..cutoff { if caller.turn_with_decoder(grant, &mut decoder, |cx| stage.advance(&wire, &parent, &mut archive, cx)).unwrap() { break; } }
        caller.cancel().cancel_now();
        for at in 0..100_000 { if caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| stage.close_step(cx)).unwrap() { break; } assert!(at < 99_999); }
        while let Some(value) = archive.members.pop() {
            let mut close = ControlledRetirement::new(value).unwrap_or_else(|_| panic!("archive child must retire"));
            for at in 0..100_000 { if close.terminal_is_empty() { break; } let demand = close.next_demand(grant.maximum_copy_bytes).unwrap(); caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| { close_original_effect_step(cx, demand, |effect| -> RetainedWorkPoll<_, _> { close.step(effect.grant().maximum_copy_bytes, effect) })?; Ok(()) }).unwrap(); assert!(at < 99_999); }
        }
        caller.close_decoder(&mut decoder, grant); caller.retire(grant);
    }
}
