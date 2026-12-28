//! 🧪️ Checks attachment location independently of unrelated binary reads.

use super::{embedded_attachment, GlbAttachmentLocator};
use serde_json::{Value, json};

const LAW: &str = include_str!("🔣️attachment-ranges.json");

fn chunk(bytes: &mut Vec<u8>, kind: &[u8; 4], payload: &[u8]) {
    bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    bytes.extend_from_slice(kind);
    bytes.extend_from_slice(payload);
}

fn glb(document: &Value, extra: usize, binary: &[u8], duplicate_bin: bool) -> (Vec<u8>, usize) {
    let mut metadata = serde_json::to_vec(document).unwrap();
    metadata.resize(metadata.len().next_multiple_of(4), b' ');
    let mut bytes = b"glTF\x02\0\0\0\0\0\0\0".to_vec();
    chunk(&mut bytes, b"JSON", &metadata);
    if extra != 0 { chunk(&mut bytes, b"skip", &vec![0; extra]); }
    let binary_at = bytes.len() + 8;
    chunk(&mut bytes, b"BIN\0", binary);
    if duplicate_bin { chunk(&mut bytes, b"BIN\0", binary); }
    let length = bytes.len() as u32;
    bytes[8..12].copy_from_slice(&length.to_le_bytes());
    (bytes, binary_at)
}

#[test]
fn locates_attachment_from_headers_and_json_only() {
    let law: Value = serde_json::from_str(LAW).unwrap();
    let name = law["name"].as_str().unwrap();
    let start = law["attachmentOffset"].as_u64().unwrap() as usize;
    let attachment: Vec<u8> = serde_json::from_value(law["attachment"].clone()).unwrap();
    let mut binary = vec![0; law["binaryLength"].as_u64().unwrap() as usize];
    binary[start..start + attachment.len()].copy_from_slice(&attachment);
    let mut metadata = json!({
        "asset": { "version": "2.0" },
        "extensionsUsed": [name],
        "extensions": { (name): { "bufferView": 0 } },
        "buffers": [{ "byteLength": binary.len() }],
        "bufferViews": [{ "buffer": 0, "byteOffset": start, "byteLength": attachment.len() }]
    });
    let extra = law["unknownChunkLength"].as_u64().unwrap() as usize;
    let (bytes, binary_at) = glb(&metadata, extra, &binary, false);
    let mut locator = GlbAttachmentLocator::new(bytes.len()).unwrap();
    let mut requested = Vec::new();
    while let Some(range) = locator.next_header() {
        requested.push(range.len());
        locator.accept_header(&bytes[range]).unwrap();
    }
    assert_eq!(requested, [
        law["headerReadBytes"].as_u64().unwrap() as usize,
        law["chunkHeaderReadBytes"].as_u64().unwrap() as usize,
        law["chunkHeaderReadBytes"].as_u64().unwrap() as usize,
        law["chunkHeaderReadBytes"].as_u64().unwrap() as usize,
    ]);
    let json = locator.metadata_range().unwrap();
    assert!(json.end < binary_at);
    let range = locator.locate(&bytes[json], name, attachment.len()).unwrap().unwrap();
    assert_eq!(range, binary_at + start..binary_at + start + attachment.len());
    assert_eq!(&bytes[range], attachment.as_slice());
    assert_eq!(embedded_attachment(&bytes, name, attachment.len()).unwrap(), Some(attachment.as_slice()));
    assert_eq!(embedded_attachment(&bytes, "absent", attachment.len()).unwrap(), None);
    assert!(embedded_attachment(&bytes, name, attachment.len() - 1).is_err());
    assert!(embedded_attachment(&bytes[..bytes.len() - 1], name, attachment.len()).is_err());
    let (duplicate, _) = glb(&metadata, extra, &binary, true);
    assert!(embedded_attachment(&duplicate, name, attachment.len()).is_err());
    metadata["bufferViews"][0]["byteOffset"] = json!(binary.len());
    let (outside, _) = glb(&metadata, extra, &binary, false);
    assert!(embedded_attachment(&outside, name, attachment.len()).is_err());
}
