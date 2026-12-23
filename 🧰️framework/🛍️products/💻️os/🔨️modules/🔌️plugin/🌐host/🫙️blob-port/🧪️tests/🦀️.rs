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
fn a_load_is_armed_once_per_revision_until_retried() {
    let mut demand = BlobDemand::default();
    for step in law()["latch"].as_array().unwrap() {
        match step["do"].as_str().unwrap() {
            "retry" => demand.retry(),
            _ => assert_eq!(demand.arm([step["revision"].as_u64().unwrap() as u8; 32], step["missing"].as_bool().unwrap()), step["dispatch"].as_bool().unwrap()),
        }
    }
}
