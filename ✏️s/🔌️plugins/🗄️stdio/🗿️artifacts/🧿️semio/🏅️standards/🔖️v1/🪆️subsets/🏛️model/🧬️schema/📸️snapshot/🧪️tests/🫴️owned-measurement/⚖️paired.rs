//! ⚖️ Compares complete Model Pack receiving under separate original Sources.
use super::schema::snapshot::*;
use pack::snapshot::ArtifactPack;
use semio_framework_job::{Generation, OperationId, OriginalJobDecodeOwner, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedWorkPoll};
use store::os_store::{MemberOpenRequest, MemberSnapshotOpenOperation, MemberSnapshotOpenStep, OriginalRecordMemberSnapshotOpen, OriginalSnapshotRecordReceiving};

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 20, maximum_depth: 4096 } }
fn since(end: RetainedCloneProgress, start: RetainedCloneProgress) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: end.copied_items - start.copied_items, copied_bytes: end.copied_bytes - start.copied_bytes, retained_capacity_bytes: end.retained_capacity_bytes - start.retained_capacity_bytes, released_bytes: end.released_bytes - start.released_bytes } }
fn caller() -> OriginalJobFixtureCaller {
    let stock = RetainedCloneGrant { maximum_items: 1 << 32, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 4096 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(91), Generation(7), stock, || Some(1), u64::MAX, 10_000_000);
    caller.retain_dispatch().unwrap(); caller
}
fn finish(mut caller: OriginalJobFixtureCaller, mut decoder: OriginalJobDecodeOwner, snapshot: SemioModelSnapshot) {
    let mut snapshot = semio_framework_value::retirement::controlled::ControlledRetirement::new(snapshot).unwrap_or_else(|_| panic!("snapshot retirement"));
    for _ in 0..100_000 {
        if snapshot.terminal_is_empty() { break; }
        match caller.with_effect(grant(), |effect| snapshot.step(grant().maximum_copy_bytes, effect)).unwrap_or_else(|_| panic!("snapshot close effect")) {
            RetainedWorkPoll::Complete(turn) => { turn.result.unwrap(); },
            RetainedWorkPoll::Pending { .. } => panic!("snapshot close pending"),
        }
    }
    assert!(snapshot.terminal_is_empty());
    caller.close_decoder(&mut decoder, grant());
    caller.retire(grant());
}
fn owned(source: &[u8], expected: &SemioModelSnapshot) -> (RetainedCloneProgress, u64) {
    type Receiver = OriginalSnapshotRecordReceiving<SemioModelSnapshot>;
    let mut caller = caller(); let mut decoder = caller.admitted_decoder(); let mut owner = None;
    let start_fuel = caller.fuel_remaining(); let start_receipt = caller.cumulative_receipt();
    caller.turn_with_decoder(grant(), &mut decoder, |cx| {
        let floor = semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Receiver>(), depth: 1, ..Default::default() };
        let mut scope = None; let mut receipt = RetainedCloneProgress::default();
        assert!(cx.with_native_receiving_work(&mut scope, floor, |native, offered, _| {
            let (receiver, progress) = Receiver::admit(source, "stdio.semio.model", store::PackLimits::default(), native, offered)?.expect("funded Model receiver");
            owner = Some(receiver); receipt = progress; Ok(())
        })?);
        let scope = scope.expect("receiving scope"); assert!(scope.source_refusal.is_none() && scope.call.is_ok());
        cx.consume_receiving_retained(cx.receiving_issued_grant().unwrap(), receipt)?; Ok(())
    }).unwrap();
    let mut owner = owner.unwrap();
    for _ in 0..100_000 {
        if owner.is_ready() { break; }
        let demand = owner.demands(source, grant().maximum_copy_bytes).unwrap();
        caller.turn_with_decoder(grant(), &mut decoder, |cx| {
            let mut scope = None; let mut receipt = RetainedCloneProgress::default();
            let Some((result, work)) = cx.with_original_effect(grant(), |cx, effect| cx.with_native_receiving_work(&mut scope, demand, |native, offered, _| {
                let turn = owner.step(source, native, grant().maximum_copy_bytes, &mut effect.nested(offered));
                receipt = turn.result.map_err(|_| semio_framework_value::ValueError::invariant("Model owned receiving refused"))?; Ok(())
            }))? else { panic!("original effect withheld") };
            assert!(result?); let scope = scope.expect("receiving scope"); assert!(scope.source_refusal.is_none() && scope.call.is_ok());
            cx.consume_receiving_retained(cx.receiving_issued_grant().unwrap(), receipt)?;
            cx.consume_fuel(u64::try_from(work).unwrap()); assert!(receipt.fits(grant())); Ok(())
        }).unwrap();
    }
    assert!(owner.is_ready(), "owned Model receiving did not converge");
    let mut output = None;
    caller.turn(grant(), |cx| { let p = owner.take_into(&mut output, grant())?; cx.consume_retained(p)?; Ok(()) }).unwrap();
    let snapshot = output.unwrap(); assert_eq!(&snapshot, expected); let receipt = since(caller.cumulative_receipt(), start_receipt); let work = start_fuel - caller.fuel_remaining();
    for _ in 0..100_000 { if owner.terminal_is_empty() { break; } let d = owner.close_demands(grant().maximum_copy_bytes).unwrap(); caller.turn_with_decoder(grant(), &mut decoder, |cx| cx.with_original_retirement(|cx| semio_framework_job::close_original_effect_step(cx, d, |effect| owner.close_poll(grant().maximum_copy_bytes, effect)))).unwrap(); }
    assert!(owner.terminal_is_empty()); finish(caller, decoder, snapshot); (receipt, work)
}
fn native(source: &[u8], expected: &SemioModelSnapshot) -> (RetainedCloneProgress, u64) {
    use store::os_store::owned_schema_decode::{OwnedSchemaDecodeCredits, OwnedSchemaDecodePage, OwnedSchemaDecodePages, OWNED_SCHEMA_DECODE_PAGE_BYTES};
    let mut frame = Vec::new(); let mut length = source.len(); loop { let b = (length & 127) as u8; length >>= 7; frame.push(b | if length == 0 { 0 } else { 128 }); if length == 0 { break; } } frame.extend_from_slice(source); frame.push(0);
    let mut pages = OwnedSchemaDecodePages::try_with_credits(OwnedSchemaDecodeCredits { maximum_pages: frame.len().div_ceil(OWNED_SCHEMA_DECODE_PAGE_BYTES), maximum_bytes: frame.len() }).unwrap();
    for page in frame.chunks(OWNED_SCHEMA_DECODE_PAGE_BYTES) { pages.admit_page(OwnedSchemaDecodePage::try_from_slice(page).unwrap()).unwrap(); } pages.seal().unwrap();
    let reference = semio_framework_artifact_reference::ArtifactRef { artifact_id: "model-measurement".into(), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "model".into() } };
    let request = MemberOpenRequest::new(OperationId(91), Generation(7), 1000, reference, None, pages, semio_os_spr::ActorId("author".into())).admit(1).unwrap_or_else(|_| panic!("original Model request"));
    let mut open = OriginalRecordMemberSnapshotOpen::<SemioModelSnapshot>::begin(request).unwrap_or_else(|_| panic!("original Model open"));
    let mut caller = caller(); let mut decoder = caller.admitted_decoder(); let start_fuel = caller.fuel_remaining(); let start_receipt = caller.cumulative_receipt(); let mut ready = false;
    for _ in 0..100_000 { if matches!(caller.turn_with_decoder(grant(), &mut decoder, |cx| open.step(cx, grant())).unwrap(), MemberSnapshotOpenStep::Ready) { ready = true; break; } }
    assert!(ready, "native Model receiving did not converge");
    let (snapshot, mut request) = caller.turn(grant(), |cx| open.take_ready(cx)).unwrap().unwrap(); assert_eq!(&snapshot, expected);
    let receipt = since(caller.cumulative_receipt(), start_receipt); let work = start_fuel - caller.fuel_remaining();
    while !request.terminal_is_empty() { request.close_step(grant()).unwrap(); }
    assert!(open.terminal_is_empty()); drop(open); finish(caller, decoder, snapshot); (receipt, work)
}

#[test]
fn complete_model_pack_has_equal_owned_and_native_receiving() {
    let expected = SemioModelSnapshot { spatial: vec![SpatialNode { id: "space".into(), kind: SpatialKind::Space, name: "Room".into(), parent_id: None, placement: Default::default() }], elements: vec![SemioModelElement { id: "wall".into(), class: ElementClass::Wall, placement: Default::default(), geometry: GeometryRef::None, spatial_id: Some("space".into()), psets: vec![PropertySet { name: "Properties".into(), properties: vec![Property { key: "label".into(), value: PsetValue::Text { value: "sample".into() } }] }] }], relations: vec![ModelRelation { id: "r".into(), kind: RelationKind::ContainedIn, from: "wall".into(), to: "space".into() }], ..Default::default() };
    let bytes = expected.encode_pack(); let (native_receipt, native_work) = native(&bytes, &expected);
    let (owned_receipt, owned_work) = owned(&bytes, &expected);
    eprintln!("[MODEL-RECEIVING] native={native_receipt:?} native_work={native_work} owned={owned_receipt:?} owned_work={owned_work}");
}
