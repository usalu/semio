//! 🧪️ The shared content fixtures; their digests come from `@noble/hashes` and their image sizes from sharp.

use super::probe::probe_content_image;
use super::*;
use semio_framework_hash::hash;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn noise(seed: u32, length: usize) -> Vec<u8> {
    let mut state = seed;
    (0..length).map(|_| {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 24) as u8
    }).collect()
}

fn base64(text: &str) -> Vec<u8> {
    let (mut bits, mut held, mut bytes) = (0u32, 0, Vec::new());
    for digit in text.bytes().filter(|byte| *byte != b'=') {
        let value = match digit { b'A'..=b'Z' => digit - b'A', b'a'..=b'z' => digit - b'a' + 26, b'0'..=b'9' => digit - b'0' + 52, b'+' => 62, _ => 63 };
        bits = (bits << 6) | u32::from(value);
        held += 6;
        if held >= 8 {
            held -= 8;
            bytes.push((bits >> held) as u8);
        }
    }
    bytes
}

fn parse(value: &serde_json::Value) -> Result<ContentReference, ContentFault> {
    ContentReference::parse(value["digest"].as_str().unwrap(), value["byteSize"].as_u64().unwrap(), value["mediaType"].as_str().unwrap())
}

#[test]
fn references_are_admitted_like_the_schema_admits_them() {
    for row in fixture()["references"].as_array().unwrap() {
        if row["value"].as_object().unwrap().len() != 3 {
            continue;
        }
        assert_eq!(parse(&row["value"]).err().map(ContentFault::code), row["fault"].as_str(), "{}", row["name"]);
    }
}

#[test]
fn a_file_travels_in_verified_chunks_and_resumes() {
    for file in fixture()["files"].as_array().unwrap() {
        let reference = parse(&file["reference"]).unwrap();
        let bytes = noise(file["seed"].as_u64().unwrap() as u32, reference.byte_size as usize);
        assert_eq!(*hash(&bytes).as_bytes(), reference.digest);
        let (mut author, mut peer) = (MemoryContentStore::default(), MemoryContentStore::default());
        for (ordinal, chunk) in bytes.chunks(CONTENT_CHUNK_BYTES).enumerate() {
            author.put_chunk(reference, ordinal, chunk, *hash(chunk).as_bytes(), 0).unwrap();
        }
        assert_eq!(transfer_chunk(&MemoryContentStore::default(), &mut peer, reference, 0), Ok(None));
        while transfer_chunk(&author, &mut peer, reference, 0).unwrap() != Some(0) {}
        assert_eq!(peer.read(reference).unwrap().unwrap(), bytes, "{}", file["name"]);
        assert_eq!(peer.take_arrived(), [reference.digest]);
    }
}

#[test]
fn a_damaged_file_is_dropped_whole() {
    let bytes = noise(9, 10);
    let wrong = ContentReference { digest: [0; 32], byte_size: 10, media_type: ContentMediaType::Png };
    let mut store = MemoryContentStore::default();
    assert_eq!(store.put_chunk(wrong, 0, &bytes, *hash(&bytes).as_bytes(), 0), Err(ContentFault::Damaged));
    assert_eq!(store.missing(wrong).unwrap(), [0]);
}

#[test]
fn content_stays_while_named_and_goes_after_the_grace_period() {
    let bytes = noise(1, 10);
    let reference = ContentReference { digest: *hash(&bytes).as_bytes(), byte_size: 10, media_type: ContentMediaType::Png };
    let mut store = MemoryContentStore::default();
    store.put_chunk(reference, 0, &bytes, reference.digest, 0).unwrap();
    store.keep("document", &[reference], 0);
    assert!(store.collect(CONTENT_UNREFERENCED_GRACE_MS).is_empty());
    store.keep("document", &[], CONTENT_UNREFERENCED_GRACE_MS);
    assert!(store.collect(CONTENT_UNREFERENCED_GRACE_MS).is_empty());
    assert_eq!(store.collect(2 * CONTENT_UNREFERENCED_GRACE_MS), [reference.digest]);
}

#[test]
fn image_headers_give_the_upright_size() {
    for row in fixture()["images"].as_array().unwrap() {
        let found = probe_content_image(&base64(row["base64"].as_str().unwrap()));
        match row["fault"].as_str() {
            Some(fault) => assert_eq!(found.map_err(ContentFault::code), Err(fault), "{}", row["name"]),
            None => {
                let size = found.unwrap();
                assert_eq!((size.media_type.name(), u64::from(size.width), u64::from(size.height)), (row["size"]["mediaType"].as_str().unwrap(), row["size"]["width"].as_u64().unwrap(), row["size"]["height"].as_u64().unwrap()), "{}", row["name"]);
            }
        }
    }
}
