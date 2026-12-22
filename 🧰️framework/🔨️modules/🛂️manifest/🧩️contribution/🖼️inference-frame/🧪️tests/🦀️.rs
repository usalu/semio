use super::*;

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("the authored frame law parses")
}

fn bytes(hex: &str) -> Vec<u8> {
    hex.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect()
}

fn generated(length: u64, multiplier: u64, increment: u64) -> Vec<u8> {
    (0..length).map(|index| (index.wrapping_mul(multiplier).wrapping_add(increment) % 256) as u8).collect()
}

#[test]
fn frames_match_the_authored_bytes() {
    let law = law();
    assert_eq!(law["frameMagic"].as_str().unwrap().as_bytes(), INFERENCE_FRAME_MAGIC);
    assert_eq!(law["chunkMagic"].as_str().unwrap().as_bytes(), INFERENCE_CHUNK_MAGIC);
    assert_eq!(law["chunkBytes"].as_u64().unwrap(), INFERENCE_CHUNK_BYTES as u64);
    for row in law["frames"].as_array().unwrap() {
        let header = row["header"].as_str().unwrap().as_bytes();
        let segments: Vec<Vec<u8>> = serde_json::from_value(row["segments"].clone()).unwrap();
        let borrowed: Vec<&[u8]> = segments.iter().map(Vec::as_slice).collect();
        let frame = encode_inference_frame(header, &borrowed).unwrap();
        assert_eq!(frame, bytes(row["frameHex"].as_str().unwrap()));
        let (decoded, mut body) = split_inference_frame(&frame).unwrap();
        assert_eq!(decoded, header);
        for segment in &segments {
            assert_eq!(take_inference_segment(&mut body, segment.len() as u64).unwrap(), segment.as_slice());
        }
        assert!(body.is_empty());
        assert!(take_inference_segment(&mut body, 1).is_none());
    }
    for hex in law["refused"].as_array().unwrap() {
        assert!(split_inference_frame(&bytes(hex.as_str().unwrap())).is_none());
    }
}

#[test]
fn a_document_over_32_mebibytes_and_its_child_travel_byte_for_byte() {
    let law = law();
    let transport = &law["transport"];
    let number = |key: &str| transport[key].as_u64().unwrap();
    let document = generated(number("documentBytes"), number("multiplier"), number("increment"));
    let child = generated(number("childBytes"), number("increment"), number("multiplier"));
    assert!(document.len() > 32 << 20);
    let header = serde_json::json!({ "canonicalPayload": document.len(), "dependencies": [["child:body/a", child.len()]] }).to_string();
    let frame = encode_inference_frame(header.as_bytes(), &[&document, &child]).unwrap();
    assert_eq!(frame.len(), INFERENCE_FRAME_PREFIX_BYTES + header.len() + document.len() + child.len());
    let mut received = Vec::new();
    for piece in frame.chunks(INFERENCE_CHUNK_BYTES) {
        received.extend_from_slice(piece);
    }
    let (decoded, mut body) = split_inference_frame(&received).unwrap();
    let decoded: serde_json::Value = serde_json::from_slice(decoded).unwrap();
    assert!(take_inference_segment(&mut body, decoded["canonicalPayload"].as_u64().unwrap()).unwrap() == document.as_slice());
    assert!(take_inference_segment(&mut body, decoded["dependencies"][0][1].as_u64().unwrap()).unwrap() == child.as_slice());
    assert!(body.is_empty());
}
