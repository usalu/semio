use super::*;
use crate::requests::RequestRegistry;
use semio_framework::{MediaClass, MediaForm};
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant};

const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
const TURNS: usize = 64;

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn noise(seed: u32, length: usize) -> Vec<u8> {
    let mut state = seed;
    (0..length)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 24) as u8
        })
        .collect()
}

fn media_type() -> MediaType {
    MediaType { class: MediaClass::Data, form: MediaForm::Value }
}

fn settle_and_close(transfer: &mut BlobTransfer, host: &Host, caller: &mut OriginalJobFixtureCaller, expected: &[u8]) {
    let settled = (0..TURNS).any(|_| caller.turn(GRANT, |cx| transfer.settle(cx)).unwrap());
    assert!(settled);
    assert_eq!(transfer.reply().unwrap().unwrap(), expected);
    let idle = (0..TURNS).any(|_| caller.turn(GRANT, |cx| transfer.close(host, cx)).unwrap());
    assert!(idle);
}

/// 🧩️ Each blob is written, then loaded back, through the effects a guest host answers.
#[test]
fn a_blob_is_written_and_loaded_back_under_the_callers_grant() {
    let registry = RequestRegistry::new();
    let host = Host::new(registry.for_instance(7));
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(901), Generation(1), GRANT, semio_framework_job::logical_now_us, u64::MAX, 100_000);
    for blob in law()["blobs"].as_array().unwrap() {
        let content = noise(blob["seed"].as_u64().unwrap() as u32, blob["length"].as_u64().unwrap() as usize);
        let address = blob["address"].as_str().unwrap().to_string();
        let mut transfer = BlobTransfer::default();
        let mut bytes = Some(content.clone());
        assert!(caller.turn(GRANT, |cx| transfer.send(&host, BlobOrder::Write { media_type: media_type(), bytes: &mut bytes }, cx)).unwrap());
        assert!(transfer.waiting() && bytes.is_none());
        let effects = registry.drain();
        let [Effect::BlobWrite { req, bytes: sent, .. }] = effects.as_slice() else { panic!("one blob write") };
        assert_eq!(sent, &content);
        registry.resolve(*req, Ok(address.clone().into_bytes()));
        settle_and_close(&mut transfer, &host, &mut caller, address.as_bytes());

        let mut hash = Some(address.clone());
        assert!(caller.turn(GRANT, |cx| transfer.send(&host, BlobOrder::Load { hash: &mut hash }, cx)).unwrap());
        let effects = registry.drain();
        let [Effect::BlobLoad { req, hash: asked }] = effects.as_slice() else { panic!("one blob load") };
        assert_eq!(asked, &address);
        registry.resolve(*req, Ok(content.clone()));
        settle_and_close(&mut transfer, &host, &mut caller, &content);
    }
    caller.retire(GRANT);
}

/// 🛑️ A cancelled transfer gives its request up without the host's answer; a late answer changes nothing.
#[test]
fn a_cancelled_transfer_closes_without_the_hosts_answer() {
    let registry = RequestRegistry::new();
    let host = Host::new(registry.for_instance(8));
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(902), Generation(1), GRANT, semio_framework_job::logical_now_us, u64::MAX, 100_000);
    for queued in [true, false] {
        let mut transfer = BlobTransfer::default();
        let mut bytes = Some(noise(1, 1024));
        assert!(caller.turn(GRANT, |cx| transfer.send(&host, BlobOrder::Write { media_type: media_type(), bytes: &mut bytes }, cx)).unwrap());
        let sent = (!queued).then(|| registry.drain());
        assert!((0..TURNS).any(|_| caller.turn(GRANT, |cx| transfer.close(&host, cx)).unwrap()));
        assert!(registry.drain().is_empty(), "a queued effect is withdrawn");
        if let Some([Effect::BlobWrite { req, .. }]) = sent.as_deref() {
            assert_eq!(registry.instance_of(*req), None);
            registry.resolve(*req, Ok(vec![b'a'; 64]));
            assert_eq!(registry.instance_of(*req), None);
        }
    }
    caller.retire(GRANT);
}

#[test]
fn closing_with_a_bounded_grant_withdraws_only_the_original_blob() {
    let law = law();
    let scenario = &law["queuedCancellation"];
    let blob = |key| &law["blobs"][scenario[key].as_u64().unwrap() as usize];
    let input = |key| {
        let row = blob(key);
        noise(row["seed"].as_u64().unwrap() as u32, row["length"].as_u64().unwrap() as usize)
    };
    let registry = RequestRegistry::new();
    let host = Host::new(registry.for_instance(8));
    let other_host = Host::new(registry.for_instance(9));
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(904), Generation(1), GRANT, semio_framework_job::logical_now_us, u64::MAX, 100_000);
    let mut other_caller = OriginalJobFixtureCaller::admit(OperationId(905), Generation(1), GRANT, semio_framework_job::logical_now_us, u64::MAX, 100_000);
    let (mut cancelled, mut surviving) = (BlobTransfer::default(), BlobTransfer::default());
    let cancelled_bytes = input("cancelledBlob");
    let surviving_bytes = input("survivingBlob");
    let mut cancelled_input = Some(cancelled_bytes);
    let mut surviving_input = Some(surviving_bytes.clone());
    assert!(caller.turn(GRANT, |cx| cancelled.send(&host, BlobOrder::Write { media_type: media_type(), bytes: &mut cancelled_input }, cx)).unwrap());
    assert!(other_caller.turn(GRANT, |cx| surviving.send(&other_host, BlobOrder::Write { media_type: media_type(), bytes: &mut surviving_input }, cx)).unwrap());

    assert!(caller.turn(GRANT, |cx| cancelled.close(&other_host, cx)).is_err());
    assert!(other_caller.turn(GRANT, |cx| cancelled.close(&host, cx)).is_err());
    assert!(other_caller.turn(GRANT, |cx| cancelled.settle(cx)).is_err());
    let foreign_host = Host::new(RequestRegistry::new().for_instance(8));
    assert!(caller.turn(GRANT, |cx| cancelled.close(&foreign_host, cx)).is_err());
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..GRANT };
    assert!(!caller.turn(denied, |cx| cancelled.close(&host, cx)).unwrap());
    assert!(cancelled.waiting());

    let one = RetainedCloneGrant { maximum_items: 1, ..GRANT };
    assert!(!caller.turn(one, |cx| cancelled.close(&host, cx)).unwrap());
    let effects = registry.drain();
    let [Effect::BlobWrite { req, bytes, .. }] = effects.as_slice() else { panic!("only the surviving blob is dispatched") };
    assert_eq!(bytes, &surviving_bytes);
    let address = blob("survivingBlob")["address"].as_str().unwrap();
    registry.resolve(*req, Ok(address.as_bytes().to_vec()));
    settle_and_close(&mut surviving, &other_host, &mut other_caller, address.as_bytes());

    let idle = (0..TURNS).any(|_| caller.turn(one, |cx| cancelled.close(&host, cx)).unwrap());
    assert!(idle);
    assert!(cancelled.reply().is_none() && registry.drain().is_empty());
    caller.retire(GRANT);
    other_caller.retire(GRANT);
}

#[test]
fn a_load_is_armed_once_per_revision_until_retried() {
    let mut demand = BlobDemand::default();
    for step in law()["latch"].as_array().unwrap() {
        match step["do"].as_str().unwrap() {
            "retry" => demand.retry(),
            _ => assert_eq!(demand.arm([step["revision"].as_u64().unwrap() as u8; 32], step["missing"].as_bool().unwrap()), step["dispatch"].as_bool().unwrap()),
        }
    }
}

#[test]
fn current_byte_range_request_uses_exact_operation_and_abandons_queued_effect() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../🧵️instance/🔌️plugin-app-impl/🧪️current-byte-range.json")).unwrap();
    let row = &law["request"];
    let operation = row["operation"].as_str().unwrap().parse().unwrap();
    let generation = row["generation"].as_str().unwrap().parse().unwrap();
    let revision: [u8; 32] = row["revision"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect::<Vec<_>>().try_into().unwrap();
    let offset = row["offset"].as_str().unwrap().parse().unwrap();
    let length = row["length"].as_u64().unwrap() as u32;
    let url = row["url"].as_str().unwrap();
    let registry = RequestRegistry::new(); let host = Host::new(registry.for_instance(7));
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(901), Generation(1), GRANT, semio_framework_job::logical_now_us, u64::MAX, 100_000);
    for queued in [true, false] {
        let mut transfer = BlobTransfer::default();
        let mut request = Some(CurrentByteRangeRequest { operation, generation, revision, url: url.into(), offset, length });
        assert!(caller.turn(GRANT, |cx| transfer.send(&host, BlobOrder::CurrentRange { request: &mut request }, cx)).unwrap());
        assert!(request.is_none() && transfer.waiting());
        let sent = (!queued).then(|| registry.drain());
        if let Some([Effect::CurrentByteRange { req, operation: actual_operation, generation: actual_generation, revision: actual_revision, url: actual_url, offset: actual_offset, length: actual_length }]) = sent.as_deref() {
            assert_eq!((*actual_operation, *actual_generation, *actual_revision, actual_url.as_str(), *actual_offset, *actual_length), (operation, generation, revision, url, offset, length));
            registry.resolve(*req, Ok(vec![9; length as usize]));
            settle_and_close(&mut transfer, &host, &mut caller, &vec![9; length as usize]);
        } else {
            assert!(queued);
            assert!((0..TURNS).any(|_| caller.turn(GRANT, |cx| transfer.close(&host, cx)).unwrap()));
            assert!(registry.drain().is_empty());
        }
    }
    caller.retire(GRANT);
}

#[test]
fn linked_snapshot_reply_stays_with_its_source_until_taken() {
    let law = law();
    let fixture = &law["linkedMediaPack"];
    let address = fixture["address"].as_str().unwrap();
    let expected: Vec<u8> = fixture["bytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let registry = RequestRegistry::new();
    let host = Host::new(registry.for_instance(7));
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(941), Generation(1), GRANT, semio_framework_job::logical_now_us, u64::MAX, 100_000);
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(942), Generation(1), GRANT, semio_framework_job::logical_now_us, u64::MAX, 100_000);
    let mut transfer = BlobTransfer::default();
    let mut input = Some(address.to_owned());
    assert!(caller.turn(GRANT, |cx| transfer.send(&host, BlobOrder::Link { address: &mut input }, cx)).unwrap());
    assert!(input.is_none());
    let effects = registry.drain();
    let [Effect::LinkResolve { req, link }] = effects.as_slice() else { panic!("one linked read") };
    assert_eq!(link, address);
    registry.resolve(*req, Ok(expected.clone()));
    assert!((0..TURNS).any(|_| caller.turn(GRANT, |cx| transfer.settle(cx)).unwrap()));
    assert!(foreign.turn(GRANT, |cx| transfer.take_reply(cx)).is_err());
    assert_eq!(caller.turn(GRANT, |cx| transfer.take_reply(cx)).unwrap().unwrap().unwrap(), expected);
    assert!(transfer.is_idle());
    let mut queued = Some(address.to_owned());
    assert!(caller.turn(GRANT, |cx| transfer.send(&host, BlobOrder::Link { address: &mut queued }, cx)).unwrap());
    assert!((0..TURNS).any(|_| caller.turn(GRANT, |cx| transfer.close(&host, cx)).unwrap()));
    assert!(registry.drain().is_empty());
    foreign.retire(GRANT);
    caller.retire(GRANT);
}
