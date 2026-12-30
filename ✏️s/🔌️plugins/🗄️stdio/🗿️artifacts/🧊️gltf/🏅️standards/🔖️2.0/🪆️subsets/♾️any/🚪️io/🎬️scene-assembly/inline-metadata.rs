//! 🖼️ Bounded-prefix metadata for canonical inline PNG resources.
use super::{body::PNG_MAGIC, mix_content_key};
use crate::standards::v2_0::subsets::any::io::data_uri::{self, DataUriEncoding};

pub(super) struct Metadata {
    pub length: usize,
    pub size: Option<[u32; 2]>,
    pub key: u64,
}

fn digit(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

pub(super) fn png(uri: &str) -> Option<Metadata> {
    let (header, payload) = uri.split_once(',')?;
    if !data_uri::has_scheme(header) || data_uri::strip_base64_marker(header).is_none() || payload.len() % 4 != 0 {
        return None;
    }
    let encoded = payload.as_bytes();
    let padding = usize::from(encoded.ends_with(b"=")) + usize::from(encoded.ends_with(b"=="));
    if padding > 0 {
        let last = digit(*encoded.get(encoded.len().checked_sub(padding + 1)?)?)?;
        if (padding == 1 && last & 3 != 0) || (padding == 2 && last & 15 != 0) {
            return None;
        }
    }
    let length = encoded.len().checked_div(4)?.checked_mul(3)?.checked_sub(padding)?;
    if length < PNG_MAGIC.len() {
        return None;
    }
    let mut state = mix_content_key(0, length as u64);
    let mut prefix = [0u8; 24];
    let mut block = [0u8; 8];
    let mut count = 0;
    let mut decoder = data_uri::DataUriPayloadDecoder::new(DataUriEncoding::Base64);
    for (index, input) in encoded.iter().copied().enumerate() {
        if index < encoded.len() - padding && digit(input).is_none() {
            return None;
        }
        if let Some(byte) = decoder.push(input).ok()? {
            if count < PNG_MAGIC.len() && byte != PNG_MAGIC[count] {
                return None;
            }
            if count < prefix.len() {
                prefix[count] = byte;
            }
            let offset = count % block.len();
            block[offset] = byte;
            count += 1;
            if offset + 1 == block.len() {
                state = mix_content_key(state, u64::from_le_bytes(block));
            }
        }
    }
    decoder.finish().ok()?;
    if count != length {
        return None;
    }
    for byte in &block[..count % block.len()] {
        state = mix_content_key(state, u64::from(*byte));
    }
    let size = super::body::image_size(&prefix[..length.min(prefix.len())]);
    Some(Metadata { length, size, key: state })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::v2_0::subsets::any::io::decode_data_uri;

    #[test]
    fn inline_png_matches_independent_fixture_and_legacy_key() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("inline-png.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let uri = case["uri"].as_str().unwrap();
            let decoded = decode_data_uri(uri).unwrap();
            let metadata = png(uri).unwrap();
            let expected_size = case["size"].as_array().map(|size| [size[0].as_u64().unwrap() as u32, size[1].as_u64().unwrap() as u32]);
            assert_eq!(metadata.length, case["length"].as_u64().unwrap() as usize);
            assert_eq!(metadata.size, expected_size);
            assert_eq!(super::super::body::sniffed_mime(&decoded), Some("image/png"));
            assert_eq!(format!("{:016x}", metadata.key), case["key"].as_str().unwrap());
            assert_eq!(metadata.key, super::super::hash(0, &decoded));
        }
        for uri in fixture["fallback"].as_array().unwrap() {
            assert!(png(uri.as_str().unwrap()).is_none());
        }
    }
}
