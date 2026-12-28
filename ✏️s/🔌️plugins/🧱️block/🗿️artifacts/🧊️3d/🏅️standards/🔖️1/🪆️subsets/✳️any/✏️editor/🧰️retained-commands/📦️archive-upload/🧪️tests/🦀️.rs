use super::*;
use semio_framework::kernel::Effect;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_s_artifact_block_3d_io_write::serializers::artifacts::zip::v2_0::any::{archive_of, zip_bytes, ZIP_JSON_ENTRY};

const STOCK: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 1 << 22, maximum_copy_bytes: 64 << 20, maximum_capacity_bytes: 64 << 20,
    maximum_release_bytes: 64 << 20, maximum_depth: 512,
};

fn mounted_archive_caller(id: u64) -> OriginalJobFixtureCaller {
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(id), Generation(1), STOCK, || Some(0), u64::MAX, 1 << 24);
    caller.renew_each_turn(64 * 1024, 1 << 24);
    caller
}

fn start_archive(caller: &mut OriginalJobFixtureCaller, data: &str) -> ArchiveUpload {
    let mut owner = ArchiveUpload::default();
    let mut command = Block3dCommand::ImportSnapshot(import_snapshot::ImportSnapshot {
        name: "fixture.block3d.zip".into(), payload: data.to_owned(),
    });
    let grant = caller.within_stock(STOCK);
    assert!(caller.turn(grant, |cx| owner.receive(&mut command, cx)).unwrap());
    assert!(owner.is_active());
    owner
}

fn close_archive(caller: &mut OriginalJobFixtureCaller, owner: &mut ArchiveUpload) {
    for _ in 0..8192 {
        if owner.terminal_is_empty() { return; }
        let grant = caller.within_stock(STOCK);
        caller.retirement_turn(grant, |cx| owner.close_step(cx)).unwrap();
    }
    panic!("archive retained owning state after retirement");
}

#[test]
fn block3d_authored_zip_routes_through_retained_file_read_with_cancel_and_retry() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🚪️io/🧪️tests/🧫️fixtures/🗜️document-zip.json")).unwrap();
    let law = &fixture["mountedArchiveReading"];
    let current = Block3dSnapshot::default();
    let mut desired = current.clone();
    desired.meta.description = law["descriptionSample"].as_str().unwrap()
        .repeat(law["descriptionRepeat"].as_u64().unwrap() as usize);
    let cancel_after = law["cancelAfterBytes"].as_u64().unwrap() as usize;
    let archive = archive_of(&desired);
    let expanded = archive.entries.iter().find(|entry| entry.name == ZIP_JSON_ENTRY).unwrap().data.len();
    let bytes = zip_bytes(&desired).unwrap();
    let data = format!("data:application/zip;base64,{}", semio_framework_value::bytes::encode_base64(bytes.as_slice()));

    let mut caller = mounted_archive_caller(48309);
    let mut owner = start_archive(&mut caller, &data);
    let mut partial = None;
    for _ in 0..8192 {
        let grant = caller.within_stock(STOCK);
        let step = caller.turn(grant, |cx| owner.advance(&current, "en", cx)).unwrap();
        assert!(!matches!(step, ArchiveStep::Complete(_)));
        if let Some(json) = owner.json.as_ref().filter(|json| json.position() >= cancel_after) {
            assert!(matches!(step, ArchiveStep::Progress { stage: "zip-document", .. }));
            assert!(json.output.is_none());
            partial = Some(json.position());
            break;
        }
    }
    let partial = partial.expect("archive reached the retained JSON stage");
    assert!(partial >= cancel_after && partial < expanded);
    caller.cancel().cancel_now();
    let grant = caller.within_stock(STOCK);
    assert!(matches!(caller.bare_turn(grant, |cx| owner.advance(&current, "en", cx)).unwrap(), ArchiveStep::Pending { stage: "zip-document", .. }));
    assert_eq!(owner.json.as_ref().unwrap().position(), partial);
    let before_release = caller.cumulative_receipt().released_bytes;
    close_archive(&mut caller, &mut owner);
    assert!(caller.cumulative_receipt().released_bytes > before_release);
    caller.retire(STOCK);

    let mut retry = mounted_archive_caller(48310);
    let mut owner = start_archive(&mut retry, &data);
    let mut completed = None;
    for _ in 0..8192 {
        let grant = retry.within_stock(STOCK);
        if let ArchiveStep::Complete(result) = retry.turn(grant, |cx| owner.advance(&current, "en", cx)).unwrap() {
            completed = Some(result);
            break;
        }
    }
    let answer = completed.expect("retried archive reached publication");
    let [Effect::LoadDocument { pack, .. }] = answer.effects.as_slice() else {
        panic!("one exact document load expected");
    };
    let restored = <Block3dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(pack).unwrap();
    assert!(desired.same_document(&restored));
    close_archive(&mut retry, &mut owner);
    retry.retire(STOCK);
}
