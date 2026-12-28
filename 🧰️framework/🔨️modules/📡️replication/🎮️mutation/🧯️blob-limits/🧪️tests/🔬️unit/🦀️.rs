use super::*;
use crate::byte_reference::{parse_address_text, ByteReference};
use crate::image_reference::ImageReference;

const FIXTURE: &str = include_str!("../../🧫️fixtures/🔣️.json");

fn charges(value: &serde_json::Value) -> Vec<(StoredReference, u64)> {
    value
        .as_array()
        .expect("charges")
        .iter()
        .map(|row| {
            let root = parse_address_text(row["root"].as_str().expect("root")).expect("address");
            let reference = match row["byteSize"].as_u64() {
                Some(byte_size) => StoredReference::Bytes(ByteReference { root, byte_size }),
                None => StoredReference::Image(ImageReference { root, width: row["width"].as_u64().expect("width") as u32, height: row["height"].as_u64().expect("height") as u32 }),
            };
            (reference, row["bytes"].as_u64().expect("bytes"))
        })
        .collect()
}

#[test]
fn admissions_follow_the_shared_table() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture");
    let limits = BlobLimits::default();
    assert_eq!(limits.blob_bytes, fixture["limits"]["blobBytes"].as_u64().expect("blob"));
    assert_eq!(limits.document_bytes, fixture["limits"]["documentBytes"].as_u64().expect("document"));
    assert_eq!(limits.unconfirmed_bytes, fixture["limits"]["unconfirmedBytes"].as_u64().expect("unconfirmed"));
    assert_eq!(u64::from(limits.transfers), fixture["limits"]["transfers"].as_u64().expect("transfers"));
    assert_eq!(limits.picture_pixels, fixture["limits"]["picturePixels"].as_u64().expect("pixels"));
    for row in fixture["admissions"].as_array().expect("admissions") {
        let refusal = blob_limit_refusal(limits, &charges(&row["held"]), row["unconfirmed"].as_u64().expect("unconfirmed"), &charges(&row["added"]));
        assert_eq!(refusal.map(BlobLimitRefusal::code), row["refusal"].as_str(), "{}", row["name"]);
    }
}
