//! 🧪️ The same attachment locator can pause before each authenticated range read.
use super::*;

#[test]
fn source_locator_resumes_exact_ranges_and_preserves_inline_results() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧰️framework/🔨️modules/🏗️mesh-engine/🚪️io/💾️binary/📥️glb-document/🧪️tests/🔣️attachment-ranges.json")).unwrap();
    let offset = law["attachmentOffset"].as_u64().unwrap() as usize;
    let extent = law["binaryLength"].as_u64().unwrap() as usize;
    let attachment: Vec<u8> = law["attachment"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let document = serde_json::json!({"asset":{"version":"2.0"},"extensionsUsed":["SEMIO_brep"],"extensions":{"SEMIO_brep":{"bufferView":0}},"buffers":[{"byteLength":extent}],"bufferViews":[{"buffer":0,"byteOffset":offset,"byteLength":attachment.len()}]});
    let mut json = serde_json::to_vec(&document).unwrap(); json.resize(json.len().next_multiple_of(4), b' ');
    let total = 28 + json.len() + extent;
    let mut bytes = b"glTF".to_vec();
    for value in [2, total as u32, json.len() as u32, 0x4e4f534a] { bytes.extend_from_slice(&value.to_le_bytes()); }
    bytes.extend_from_slice(&json);
    for value in [extent as u32, 0x004e4942] { bytes.extend_from_slice(&value.to_le_bytes()); }
    bytes.resize(total, 0); let start = 28 + json.len() + offset; bytes[start..start + attachment.len()].copy_from_slice(&attachment);
    let mut locator = SourceCarrierLocator::new(bytes.len()).unwrap();
    let mut requests = Vec::new();
    let result = loop {
        let range = locator.next_range().unwrap().unwrap();
        assert_eq!(locator.next_range().unwrap(), Some(range.clone()));
        assert!(range.len() <= 65_536); requests.push(range.clone());
        if let Some(result) = locator.accept(&bytes[range]).unwrap() { break result; }
    };
    assert_eq!(result, Some(start..start + attachment.len()));
    assert_eq!(source_carrier_range(bytes.len(), |range| Ok(bytes[range].to_vec())), Ok(result));
    assert_eq!(locator.next_range(), Ok(None)); assert!(locator.accept(&[]).is_err());
    assert_eq!(requests.len(), 4); assert_eq!(requests[0], 0..12);
    let mut short = SourceCarrierLocator::new(bytes.len()).unwrap(); assert_eq!(short.accept(&bytes[0..11]), Err(Refusal::Encoding));
    let mut malformed = bytes.clone(); malformed[0] = 0;
    assert_eq!(source_carrier_range(malformed.len(), |range| Ok(malformed[range].to_vec())), Err(Refusal::Encoding));
}

#[test]
fn large_original_carrier_is_located_without_reading_its_payload() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️large-carrier.json")).unwrap();
    let pack = include_bytes!("../../../../🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧪️tests/🧫️fixtures/🧊️mutate-semio-brep/🎒️.pack.semio");
    let claim = law["sourceId"].as_str().unwrap().as_bytes();
    let mut carrier = b"SBRP\x01\x01\x02".to_vec();
    carrier.extend_from_slice(&(claim.len() as u16).to_le_bytes());
    carrier.extend_from_slice(&(pack.len() as u32).to_le_bytes());
    carrier.extend_from_slice(claim);
    carrier.extend_from_slice(pack);
    assert_eq!(carrier.len(), law["carrierBytes"].as_u64().unwrap() as usize);
    assert!(pack.len() > 4096);

    let offset = law["attachmentOffset"].as_u64().unwrap() as usize;
    let extent = (offset + carrier.len() + 3) & !3;
    let metadata = serde_json::json!({"asset":{"version":"2.0"},"extensionsUsed":["SEMIO_brep"],"extensions":{"SEMIO_brep":{"bufferView":0}},"buffers":[{"byteLength":extent}],"bufferViews":[{"buffer":0,"byteOffset":offset,"byteLength":carrier.len()}]});
    let mut json = serde_json::to_vec(&metadata).unwrap();
    json.resize((json.len() + 3) & !3, b' ');
    let total = 28 + json.len() + extent;
    let mut glb = b"glTF".to_vec();
    for value in [2, total as u32, json.len() as u32, 0x4e4f534a] { glb.extend_from_slice(&value.to_le_bytes()); }
    glb.extend_from_slice(&json);
    for value in [extent as u32, 0x004e4942] { glb.extend_from_slice(&value.to_le_bytes()); }
    glb.resize(total, 0);
    let start = 28 + json.len() + offset;
    glb[start..start + carrier.len()].copy_from_slice(&carrier);
    let source = start..start + carrier.len();

    let mut requests = Vec::new();
    let range = source_carrier_range(glb.len(), |range| {
        assert!(range.len() <= 65_536);
        assert!(range.end <= source.start || range.start >= source.end);
        requests.push(range.clone());
        Ok(glb[range].to_vec())
    }).unwrap().unwrap();
    assert_eq!(range, source);
    assert_eq!(&glb[range], carrier);
    assert_eq!(requests.len(), 4);
    let mut truncated = glb.clone();
    truncated.truncate(truncated.len() - 1);
    assert!(source_carrier_range(truncated.len(), |range| Ok(truncated[range].to_vec())).is_err());
}
