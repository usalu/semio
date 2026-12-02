//! 🧪️ Candidate direct BRep original-member opening diagnostic; wire into the BRep snapshot test target before running.
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};
use semio_os_kernel::os_store::{MemberOpenRequest, MemberSnapshotOpenOperation, MemberSnapshotOpenStep, OriginalRecordMemberSnapshotOpen};
use semio_os_store_owned_schema_decode::{OwnedSchemaDecodeCredits, OwnedSchemaDecodePage, OwnedSchemaDecodePages, OWNED_SCHEMA_DECODE_PAGE_BYTES};
use semio_s_artifact_stdio_semio_brep_snapshot::schema::snapshot::SemioBrepSnapshot;
use pack::snapshot::ArtifactPack;

#[test]
fn brep_original_pack_reaches_ready_under_mounted_grant() {
    let bytes = if let Some(path) = std::env::var_os("CAD_BREP_OBJ_FIXTURE") {
        let text = std::fs::read_to_string(path).unwrap();
        semio_s_artifact_cad_cad_io::import_obj_object(&text).unwrap().geometry.encode_pack()
    } else { std::fs::read(std::env::var_os("CAD_BREP_PACK_FIXTURE").expect("canonical BRep Pack path")).unwrap() };
    let expected = SemioBrepSnapshot::decode_pack(&bytes).unwrap();
    let mut frame = Vec::new();
    let mut length = bytes.len();
    loop {
        let next = (length & 127) as u8;
        length >>= 7;
        frame.push(next | if length == 0 { 0 } else { 128 });
        if length == 0 { break; }
    }
    frame.extend_from_slice(&bytes);
    frame.push(0);
    let mut pages = OwnedSchemaDecodePages::try_with_credits(OwnedSchemaDecodeCredits { maximum_pages: frame.len().div_ceil(OWNED_SCHEMA_DECODE_PAGE_BYTES), maximum_bytes: frame.len() }).unwrap();
    for page in frame.chunks(OWNED_SCHEMA_DECODE_PAGE_BYTES) { pages.admit_page(OwnedSchemaDecodePage::try_from_slice(page).unwrap()).unwrap(); }
    pages.seal().unwrap();
    let id = OperationId(91);
    let generation = Generation(7);
    let expected_ref = semio_framework_artifact_reference::ArtifactRef { artifact_id: "brep-original".into(), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "stdio.semio".into(), standard: "v1".into(), subset: "brep".into() } };
    let request = MemberOpenRequest::new(id, generation, 1000, expected_ref, None, pages, semio_os_spr::ActorId("author".into())).admit(1).unwrap_or_else(|_| panic!("original request"));
    let mut open = OriginalRecordMemberSnapshotOpen::<SemioBrepSnapshot>::begin(request).unwrap_or_else(|_| panic!("original BRep open"));
    let stock = RetainedCloneGrant { maximum_items: 1 << 40, maximum_copy_bytes: usize::MAX >> 1, maximum_capacity_bytes: 1 << 40, maximum_release_bytes: 1 << 40, maximum_depth: 4096 };
    let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
    let mut caller = OriginalJobFixtureCaller::admit(id, generation, stock, || Some(1), u64::MAX, 1 << 40);
    caller.retain_dispatch().unwrap();
    let mut decoder = caller.admitted_decoder();
    let mut ready = false;
    for _ in 0..32768 {
        let step = caller.turn_with_decoder(grant, &mut decoder, |cx| open.step(cx, grant)).unwrap();
        if matches!(step, MemberSnapshotOpenStep::Ready) { ready = true; break; }
    }
    assert!(ready, "BRep original member opening failed to reach Ready in 32768 turns");
    let (actual, mut request) = caller.turn(grant, |cx| open.take_ready(cx)).unwrap().unwrap();
    assert_eq!(actual.encode_pack(), expected.encode_pack());
    while !request.terminal_is_empty() { request.close_step(grant).unwrap(); }
    for _ in 0..100000 {
        if decoder.terminal_is_empty() { break; }
        caller.turn(grant, |cx| cx.with_original_retirement(|cx| { decoder.close_on_source(cx)?; Ok(()) })).unwrap();
    }
    assert!(decoder.terminal_is_empty());
    drop(open);
    let mut actual = semio_framework_value::retirement::controlled::ControlledRetirement::new(actual).unwrap_or_else(|_| panic!("snapshot retirement"));
    for _ in 0..100000 {
        if actual.terminal_is_empty() { break; }
        match caller.with_effect(grant, |effect| actual.step(grant.maximum_copy_bytes, effect)).unwrap_or_else(|_| panic!("snapshot close effect")) {
            RetainedWorkPoll::Complete(turn) => { turn.result.unwrap(); },
            RetainedWorkPoll::Pending { .. } => panic!("snapshot close pending"),
        }
    }
    assert!(actual.terminal_is_empty());
    caller.retire(grant);
}
