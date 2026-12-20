//! 🧪️ One spatial child keeps its canonical envelope, exact owner and roster ordinal.
use super::*;
use super::super::{decode_modelspace, member_envelope::SpatialMemberEnvelopePreparation, modelspace_archive};
use pack::snapshot::ArtifactPack;
use semio_framework_artifact_reference::ArtifactDialect;
use semio_framework_job::{close_original_effect_step, Generation, OperationId};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll, retirement::controlled::ControlledRetirement};
use semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot;

fn clock() -> Option<u64> { Some(1) }

#[test]
fn framed_child_appends_exact_cold_reference_after_short_grant() {
    let value = semio_framework_pack_json::from_json_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let spatial = decode_modelspace(&value).unwrap();
    let pack = SemioModelSnapshot::encode_pack(&spatial.models[0].model);
    let parent = ArtifactRef { artifact_id: "cad-live".into(), dialect: ArtifactDialect { artifact_kind: "s.cad.cad".into(), standard: "1".into(), subset: "*".into() } };
    let cold = modelspace_archive(&spatial, &parent, None).unwrap();
    let mut reference = Some(ArtifactRef { artifact_id: "shape-original".into(), dialect: ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "model".into() } });
    let mut owner = Some(OwnerRef { parent, slot: "shapeModel".into(), child_id: "shape-original".into() });
    let grant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(944), Generation(1), grant, clock, 100_000_000, 10_000_000);
    caller.retain_dispatch().unwrap();
    let mut decoder = caller.receipted_decoder(grant);
    let schema = "stdio.semio";
    let source = MemberGenesisEnvelopeSource { schema, expected: reference.as_ref().unwrap(), owner: owner.as_ref().unwrap(), initial_pack: pack.as_slice() };
    let mut envelope = caller.turn_with_decoder(grant, &mut decoder, |cx| SpatialMemberEnvelopePreparation::new(source, cx)).unwrap();
    let mut pages = None;
    for at in 0..100_000 { if caller.turn_with_decoder(grant, &mut decoder, |cx| envelope.advance(source, &mut pages, cx)).unwrap() { break; } assert!(at < 99_999); }
    let mut pages = pages.unwrap();
    let mut archive = DocumentArchivePack::default(); archive.members = Vec::with_capacity(2);
    let mut append = caller.turn_with_decoder(grant, &mut decoder, |cx| SpatialMemberAppendPreparation::new(&envelope, source, &pages, &archive, cx)).unwrap();
    let short = RetainedCloneGrant { maximum_items: 0, ..grant };
    assert!(!caller.turn_with_decoder(short, &mut decoder, |cx| append.advance(schema, &mut reference, &mut owner, pack.as_slice(), &pages, &mut archive, cx)).unwrap());
    assert!(archive.members.is_empty());
    let narrow = RetainedCloneGrant { maximum_copy_bytes: 256, ..grant };
    for at in 0..100_000 { let offered = if at % 2 == 0 { narrow } else { grant }; if caller.turn_with_decoder(offered, &mut decoder, |cx| append.advance(schema, &mut reference, &mut owner, pack.as_slice(), &pages, &mut archive, cx)).unwrap() { break; } assert!(at < 99_999); }
    assert_eq!(archive.members.len(), 1); assert_eq!(archive.members[0], cold.members[0]);
    assert!(reference.is_none() && owner.is_none());
    for at in 0..100_000 { if caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| envelope.close_step(cx)).unwrap() { break; } assert!(at < 99_999); }
    assert!(caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| append.close_step(cx)).unwrap());
    while let Some(bytes) = pages.close_page_bytes() {
        let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
        caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| { close_original_retained_step(cx, demand, |_| { pages.close_take_page(); RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })), work: 1 } })?; Ok(()) }).unwrap();
    }
    let demand = RetirementDemand { release_bytes: pages.allocation_byte_demand(), depth: 1, ..Default::default() };
    caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| { close_original_retained_step(cx, demand, |grant| { let result = pages.close_backing_step(grant); RetainedWorkOutcome { result, work: pages.last_backing_close_work() as u128 } })?; Ok(()) }).unwrap();
    let mut child = ControlledRetirement::new(archive.members.pop().unwrap()).unwrap_or_else(|_| panic!("archive child must retire"));
    for at in 0..100_000 { if child.terminal_is_empty() { break; } let demand = child.next_demand(grant.maximum_copy_bytes).unwrap(); caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| { close_original_effect_step(cx, demand, |effect| -> RetainedWorkPoll<_, _> { child.step(effect.grant().maximum_copy_bytes, effect) })?; Ok(()) }).unwrap(); assert!(at < 99_999); }
    assert!(child.terminal_is_empty()); caller.close_decoder(&mut decoder, grant); caller.retire(grant);
}
