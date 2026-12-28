//! 📦️ The source carrier shared by file intake and archive storage.

use super::{Frame, MAX_SOURCE_PACK_BYTES, Refusal, Unit};

const MAGIC: &[u8; 5] = b"SBRP\x01";
pub(super) const MAX_SOURCE_ID_BYTES: usize = 1024;
pub(super) const MAX_SOURCE_ID_CHARACTERS: usize = 256;

/// 📏️ Number of fixed header bytes required before the source identifier or Pack arrive.
pub const SOURCE_CARRIER_HEADER_BYTES: usize = 13;

/// 📐️ A validated carrier layout, independent of the source identifier and Pack bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceCarrierHeader {
    pub unit: Unit,
    pub frame: Frame,
    pub source_id_bytes: usize,
    pub pack_bytes: usize,
}

impl SourceCarrierHeader {
    /// 📍️ Byte offset at which the exact native Pack starts.
    pub fn pack_offset(self) -> usize {
        SOURCE_CARRIER_HEADER_BYTES + self.source_id_bytes
    }

    pub(super) fn borrow(self, bytes: &[u8]) -> Result<BrepSourceCarrier<'_>, Refusal> {
        let offset = self.pack_offset();
        let id = bytes.get(SOURCE_CARRIER_HEADER_BYTES..offset).ok_or(Refusal::Encoding)?;
        let pack = bytes.get(offset..).filter(|pack| pack.len() == self.pack_bytes).ok_or(Refusal::Encoding)?;
        let claimed_source_id = std::str::from_utf8(id).map_err(|_| Refusal::Encoding)?;
        validate_claim(claimed_source_id)?;
        Ok(BrepSourceCarrier { claimed_source_id, unit: self.unit, frame: self.frame, pack })
    }
}

/// 📎️ Exact Pack bytes with a producer claim and explicit coordinate metadata.
#[derive(Debug, PartialEq, Eq)]
pub struct BrepSourceCarrier<'a> {
    pub claimed_source_id: &'a str,
    pub unit: Unit,
    pub frame: Frame,
    pub pack: &'a [u8],
}

fn validate_claim(source_id: &str) -> Result<(), Refusal> {
    if source_id.len() > MAX_SOURCE_ID_BYTES || source_id.chars().count() > MAX_SOURCE_ID_CHARACTERS {
        return Err(Refusal::Encoding);
    }
    if source_id.trim().is_empty() {
        return Err(Refusal::SourceId);
    }
    Ok(())
}

pub(super) fn parse_header(prefix: &[u8], carrier_bytes: usize, pack_limit: usize) -> Result<SourceCarrierHeader, Refusal> {
    let header = prefix.get(..SOURCE_CARRIER_HEADER_BYTES).ok_or(Refusal::Encoding)?;
    if !header.starts_with(MAGIC) { return Err(Refusal::Encoding); }
    let unit = match header[5] { 1 => Unit::Metre, 2 => Unit::Millimetre, _ => return Err(Refusal::Unit) };
    let frame = match header[6] { 1 => Frame::YUp, 2 => Frame::ZUp, _ => return Err(Refusal::Frame) };
    let source_id_bytes = u16::from_le_bytes([header[7], header[8]]) as usize;
    let pack_bytes = u32::from_le_bytes([header[9], header[10], header[11], header[12]]) as usize;
    if !(1..=MAX_SOURCE_ID_BYTES).contains(&source_id_bytes) || !(1..=pack_limit).contains(&pack_bytes)
        || SOURCE_CARRIER_HEADER_BYTES + source_id_bytes + pack_bytes != carrier_bytes
    {
        return Err(Refusal::Encoding);
    }
    Ok(SourceCarrierHeader { unit, frame, source_id_bytes, pack_bytes })
}

/// 🔍️ Checks the fixed prefix and exact declared extent without reading the Pack body.
pub fn parse_source_header(prefix: &[u8], carrier_bytes: usize) -> Result<SourceCarrierHeader, Refusal> {
    parse_header(prefix, carrier_bytes, MAX_SOURCE_PACK_BYTES)
}

/// 📥️ Borrows a complete carrier without parsing its Pack or authenticating the producer claim.
pub fn parse_source_carrier(bytes: &[u8]) -> Result<BrepSourceCarrier<'_>, Refusal> {
    parse_source_header(bytes, bytes.len())?.borrow(bytes)
}

/// 📤️ Wraps the exact Pack bytes in the file and archive carrier.
pub fn encode_source_carrier(source_id: &str, unit: Unit, frame: Frame, pack: &[u8]) -> Result<Vec<u8>, Refusal> {
    validate_claim(source_id)?;
    if !(1..=MAX_SOURCE_PACK_BYTES).contains(&pack.len()) { return Err(Refusal::Encoding); }
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(SOURCE_CARRIER_HEADER_BYTES + source_id.len() + pack.len()).map_err(|_| Refusal::Encoding)?;
    bytes.extend_from_slice(MAGIC);
    bytes.push(match unit { Unit::Metre => 1, Unit::Millimetre => 2 });
    bytes.push(match frame { Frame::YUp => 1, Frame::ZUp => 2 });
    bytes.extend_from_slice(&(source_id.len() as u16).to_le_bytes());
    bytes.extend_from_slice(&(pack.len() as u32).to_le_bytes());
    bytes.extend_from_slice(source_id.as_bytes());
    bytes.extend_from_slice(pack);
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brep::{INLINE_SOURCE_MAX_DECODED_BYTES, parse_inline_carrier};

    fn fixture() -> serde_json::Value {
        serde_json::from_str(include_str!("../🧪️tests/🔣️carrier-boundaries.json")).unwrap()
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
