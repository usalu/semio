//! 🧪️ Parent Pack and optional-owner history match the neutral fixture oracle.
use super::*;
use super::super::{decode_modelspace, modelspace_archive};
use pack::snapshot::ArtifactPack;
use semio_framework_artifact_reference::ArtifactDialect;
use semio_framework_job::{close_original_effect_step, Generation, OperationId};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};

fn clock() -> Option<u64> { Some(1) }

#[test]
fn parent_outputs_match_cold_oracle_and_close_cancelled_prefixes() {
    let value = semio_framework_pack_json::from_json_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let spatial = decode_modelspace(&value).unwrap();
    let parent = ArtifactRef { artifact_id: "cad-live".into(), dialect: ArtifactDialect { artifact_kind: "s.cad.cad".into(), standard: "1".into(), subset: "*".into() } };
    let owner = OwnerRef { parent: ArtifactRef { artifact_id: "upstream".into(), dialect: ArtifactDialect { artifact_kind: "s.test.root".into(), standard: "1".into(), subset: "*".into() } }, slot: "cad".into(), child_id: "cad-live".into() };
    let grant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 64 };
    for selected_owner in [None, Some(&owner)] {
        let cold = modelspace_archive(&spatial, &parent, selected_owner).unwrap();
        let snapshot = CadSnapshot::decode_pack(&cold.parent_pack).unwrap();
        for cutoff in [Some(0), Some(1), Some(20), None] {
            let mut caller = OriginalJobFixtureCaller::admit(OperationId(951), Generation(1), grant, clock, 100_000_000, 10_000_000); caller.retain_dispatch().unwrap(); let mut decoder = caller.receipted_decoder(grant);
            let mut archive = DocumentArchivePack::default();
            let mut stage = caller.turn_with_decoder(grant, &mut decoder, |cx| SpatialParentOutputPreparation::new(&snapshot, &parent, selected_owner, 16_777_216, cx)).unwrap();
            for at in 0..100_000 { if cutoff == Some(at) { break; } if caller.turn_with_decoder(grant, &mut decoder, |cx| stage.advance(&snapshot, &parent, selected_owner, &mut archive, cx)).unwrap() { break; } assert!(at < 99_999); }
            if cutoff.is_none() { assert_eq!(archive.parent_pack, cold.parent_pack); assert_eq!(archive.parent_spr, cold.parent_spr); }
            caller.cancel().cancel_now();
            for at in 0..100_000 { if caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| stage.close_step(cx)).unwrap() { break; } assert!(at < 99_999); }
            for bytes in [std::mem::take(&mut archive.parent_pack), std::mem::take(&mut archive.parent_spr)] {
                let mut close = ControlledRetirement::new(bytes).unwrap_or_else(|_| panic!("archive bytes must retire"));
                for at in 0..100_000 { if close.terminal_is_empty() { break; } let demand = close.next_demand(grant.maximum_copy_bytes).unwrap(); caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| { close_original_effect_step(cx, demand, |effect| -> RetainedWorkPoll<_, _> { close.step(effect.grant().maximum_copy_bytes, effect) })?; Ok(()) }).unwrap(); assert!(at < 99_999); }
            }
            caller.close_decoder(&mut decoder, grant); caller.retire(grant);
        }
    }
}
