//! 📦️ Block admission maps the shared source carrier's refusals.

use super::Refusal;
pub use semio_s_artifact_stdio_semio_brep_schema::carrier::{BrepSourceCarrier, SourceCarrierHeader, Refusal as SourceCarrierRefusal, SOURCE_CARRIER_HEADER_BYTES, MAX_SOURCE_ID_BYTES, MAX_SOURCE_ID_CHARACTERS, parse_header};
use semio_s_artifact_stdio_semio_brep_schema::carrier::{self as shared, Frame, Unit};

impl From<shared::Refusal> for Refusal {
    fn from(value: shared::Refusal) -> Self {
        match value { shared::Refusal::SourceId => Self::SourceId, shared::Refusal::Unit => Self::Unit, shared::Refusal::Frame => Self::Frame, shared::Refusal::Encoding => Self::Encoding, shared::Refusal::PackLimit { bytes, maximum } => Self::PackLimit { bytes, maximum } }
    }
}

/// 🔍️ Checks the fixed prefix and exact declared extent.
pub fn parse_source_header(prefix: &[u8], carrier_bytes: usize) -> Result<SourceCarrierHeader, Refusal> {
    shared::parse_source_header(prefix, carrier_bytes).map_err(Into::into)
}

/// 📥️ Borrows a complete carrier.
pub fn parse_source_carrier(bytes: &[u8]) -> Result<BrepSourceCarrier<'_>, Refusal> {
    shared::parse_source_carrier(bytes).map_err(Into::into)
}

/// 📤️ Wraps the exact Pack bytes.
pub fn encode_source_carrier(source_id: &str, unit: Unit, frame: Frame, pack: &[u8]) -> Result<Vec<u8>, Refusal> {
    shared::encode_source_carrier(source_id, unit, frame, pack).map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brep::MAX_SOURCE_PACK_BYTES;
    const MAGIC: &[u8; 5] = b"SBRP\x01";
    use crate::brep::{INLINE_SOURCE_MAX_DECODED_BYTES, parse_inline_carrier};

    fn fixture() -> serde_json::Value {
        serde_json::from_str(include_str!("../🧪️tests/🔣️carrier-boundaries.json")).unwrap()
    }

    #[test]
    fn shared_codec_matches_fixed_wire_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📦️carrier/🧪️wire.json")).unwrap();
        let bytes = |key: &str| fixture[key].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect::<Vec<_>>();
        let expected = bytes("carrier");
        let pack = bytes("pack");
        let source = fixture["sourceId"].as_str().unwrap();
        assert_eq!(encode_source_carrier(source, Unit::Metre, Frame::ZUp, &pack).unwrap(), expected);
        let parsed = parse_inline_carrier(&expected).unwrap();
        assert_eq!(parsed.claimed_source_id, source);
        assert_eq!(parsed.pack, pack);
        assert_eq!(parsed.unit, Unit::Metre);
        assert_eq!(parsed.frame, Frame::ZUp);
    }

    #[test]
    fn exact_file_and_archive_headers_share_the_source_layout() {
        let fixture = fixture();
        let source_id = fixture["sourceId"].as_str().unwrap();
        let pack = include_bytes!("../../../../🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🖼️assets/🧊️solid/🎒️.pack.semio");
        let bytes = encode_source_carrier(source_id, Unit::Millimetre, Frame::ZUp, pack).unwrap();
        let header = parse_source_header(&bytes[..SOURCE_CARRIER_HEADER_BYTES], bytes.len()).unwrap();
        assert_eq!(header.source_id_bytes, source_id.len());
        assert_eq!(header.pack_bytes, pack.len());
        assert_eq!(header.pack_offset(), bytes.len() - pack.len());
        let archive = parse_source_carrier(&bytes).unwrap();
        let inline = parse_inline_carrier(&bytes).unwrap();
        assert_eq!(archive, inline);
        assert_eq!(archive.claimed_source_id, source_id);
        assert_eq!(archive.pack, pack);
        assert_eq!(archive.unit, Unit::Millimetre);
        assert_eq!(archive.frame, Frame::ZUp);
        assert_eq!(parse_source_header(&bytes[..12], bytes.len()), Err(Refusal::Encoding));
        assert_eq!(parse_source_header(&bytes, bytes.len() - 1), Err(Refusal::Encoding));

        let mut bad = bytes.clone();
        bad[5] = 0;
        assert_eq!(parse_source_header(&bad, bad.len()), Err(Refusal::Unit));
        bad[5] = 2;
        bad[6] = 0;
        assert_eq!(parse_source_header(&bad, bad.len()), Err(Refusal::Frame));
        bad[6] = 2;
        bad[SOURCE_CARRIER_HEADER_BYTES] = 0xff;
        assert_eq!(parse_source_carrier(&bad), Err(Refusal::Encoding));
        assert!(parse_inline_carrier(&bad).is_err());
    }

    #[test]
    fn archive_limits_are_independent_of_inline_limits() {
        let fixture = fixture();
        assert_eq!(fixture["inlinePackLimit"].as_u64().unwrap() as usize, INLINE_SOURCE_MAX_DECODED_BYTES);
        assert_eq!(fixture["archivePackLimit"].as_u64().unwrap() as usize, MAX_SOURCE_PACK_BYTES);
        let source_id = fixture["sourceId"].as_str().unwrap();
        let mut prefix = [0; SOURCE_CARRIER_HEADER_BYTES];
        prefix[..MAGIC.len()].copy_from_slice(MAGIC);
        prefix[5] = 2;
        prefix[6] = 2;
        prefix[7..9].copy_from_slice(&(source_id.len() as u16).to_le_bytes());
        for case in fixture["cases"].as_array().unwrap() {
            let pack_bytes = case["packBytes"].as_u64().unwrap() as usize;
            prefix[9..].copy_from_slice(&(pack_bytes as u32).to_le_bytes());
            let total = SOURCE_CARRIER_HEADER_BYTES + source_id.len() + pack_bytes;
            assert_eq!(parse_header(&prefix, total, INLINE_SOURCE_MAX_DECODED_BYTES).is_ok(), case["inline"].as_bool().unwrap());
            assert_eq!(parse_source_header(&prefix, total).is_ok(), case["archive"].as_bool().unwrap());
        }
    }
}
