use super::*;
use crate::byte_reference::{ByteReference, StoredReference};
use crate::image_reference::ImageReference;
use std::collections::HashMap;

const FIXTURE: &str = include_str!("../../🧫️fixtures/🔣️.json");

#[test]
fn the_ledger_follows_the_shared_scenario() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture");
    let limit = |name: &str| fixture["limits"][name].as_u64().expect("limit");
    let limits = BlobLimits { blob_bytes: limit("blobBytes"), document_bytes: limit("documentBytes"), unconfirmed_bytes: limit("unconfirmedBytes"), transfers: limit("transfers") as u32, picture_pixels: limit("picturePixels") };
    let ledger = Arc::new(BlobLedger::new(limits));
    let mut admitted = HashMap::new();
    for (index, step) in fixture["steps"].as_array().expect("steps").iter().enumerate() {
        let text = |name: &str| step[name].as_str().unwrap_or_default();
        let number = |name: &str| step[name].as_u64().unwrap_or_default();
        let address = |number: u64| [number as u8; 32];
        let file = StoredReference::Bytes(ByteReference { root: address(number("root")), byte_size: number("size") });
        let reference = step["width"].as_u64().map_or(file, |width| StoredReference::Image(ImageReference { root: address(number("root")), width: width as u32, height: number("height") as u32 }));
        let blobs: Vec<([u8; 32], u64)> = step["blobs"].as_array().map(|blobs| blobs.iter().map(|blob| (address(blob[0].as_u64().expect("blob")), blob[1].as_u64().expect("bytes"))).collect()).unwrap_or_default();
        match text("do") {
            "load" => ledger.load(text("document"), Vec::new()),
            "visible" => assert_eq!(ledger.visible(text("document"), text("participant"), &address(number("hash")), 1), step["expect"].as_bool().expect("expect"), "step {index}"),
            "reserve" => assert_eq!(ledger.reserve(text("participant"), address(number("hash")), number("bytes"), number("at")).err().map(BlobLimitRefusal::code), step["expect"].as_str(), "step {index}"),
            "admit" => match ledger.admit(text("document"), vec![(reference, blobs)]) {
                Ok(admission) => {
                    assert_eq!(step["expect"].as_str(), None, "step {index}");
                    admitted.insert(text("batch").to_owned(), admission);
                }
                Err(refusal) => assert_eq!(Some(refusal.code()), step["expect"].as_str(), "step {index}"),
            },
            "commit" => admitted.remove(text("batch")).expect("admitted").commit(),
            "abandon" => drop(admitted.remove(text("batch")).expect("admitted")),
            "named" => assert_eq!(ledger.named(text("document"), &reference), step["expect"].as_bool().expect("expect"), "step {index}"),
            "begin" => assert_eq!(ledger.begin_transfer(text("participant")), step["expect"].as_bool().expect("expect"), "step {index}"),
            "end" => ledger.end_transfer(text("participant")),
            other => panic!("unknown step {other}"),
        }
    }
}

#[test]
fn batches_admitted_at_once_never_pass_the_document_limit_together() {
    let ledger = Arc::new(BlobLedger::new(BlobLimits { document_bytes: 100, ..BlobLimits::default() }));
    let admissions: Vec<_> = std::thread::scope(|scope| {
        (0..32u8)
            .map(|number| {
                let ledger = Arc::clone(&ledger);
                scope.spawn(move || ledger.admit("s/one", vec![(StoredReference::Bytes(ByteReference { root: [number; 32], byte_size: 10 }), vec![([number; 32], 10)])]).ok())
            })
            .collect::<Vec<_>>()
            .into_iter()
            .filter_map(|thread| thread.join().expect("thread"))
            .collect()
    });
    assert_eq!(admissions.len(), 10);
}

#[test]
fn configuration_overrides_the_defaults_and_refuses_nonsense() {
    assert_eq!(BlobLimits::configured(None, None, None, None, None), Ok(BlobLimits::default()));
    assert_eq!(BlobLimits::configured(Some("5"), None, None, Some("2"), Some("9")), Ok(BlobLimits { blob_bytes: 5, transfers: 2, picture_pixels: 9, ..BlobLimits::default() }));
    assert_eq!(BlobLimits::configured(None, Some("0"), None, None, None), Err("document bytes"));
    assert_eq!(BlobLimits::configured(None, None, Some("many"), None, None), Err("unconfirmed bytes"));
}
