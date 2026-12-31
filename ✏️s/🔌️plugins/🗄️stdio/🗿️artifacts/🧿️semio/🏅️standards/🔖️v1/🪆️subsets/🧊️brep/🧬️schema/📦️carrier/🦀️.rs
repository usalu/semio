//! 📦️ The source carrier shared by file intake and archive storage.

/// 📏️ Units carried by an exact BRep source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit { Metre, Millimetre }

/// 🧭️ Coordinate frames carried by an exact BRep source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frame { YUp, ZUp }

semio_framework_value::artifact_retire_leaf!(Unit);
semio_framework_value::artifact_retire_leaf!(Frame);

/// 🚫️ Invalid source carrier metadata or encoding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal { SourceId, Unit, Frame, Encoding, PackLimit { bytes: usize, maximum: usize } }

/// 📏️ Maximum native Pack size in an archive carrier.
pub const MAX_SOURCE_PACK_BYTES: usize = 4 * 1024 * 1024;

const MAGIC: &[u8; 5] = b"SBRP\x01";
pub const MAX_SOURCE_ID_BYTES: usize = 1024;
pub const MAX_SOURCE_ID_CHARACTERS: usize = 256;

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

    /// 🪪️ Checks the source identifier before reading any Pack bytes.
    pub fn claim(self, prefix: &[u8]) -> Result<&str, Refusal> {
        let id = prefix.get(SOURCE_CARRIER_HEADER_BYTES..self.pack_offset()).ok_or(Refusal::Encoding)?;
        let source = std::str::from_utf8(id).map_err(|_| Refusal::Encoding)?;
        validate_claim(source)?;
        Ok(source)
    }

    pub fn borrow(self, bytes: &[u8]) -> Result<BrepSourceCarrier<'_>, Refusal> {
        let pack = bytes.get(self.pack_offset()..).filter(|pack| pack.len() == self.pack_bytes).ok_or(Refusal::Encoding)?;
        Ok(BrepSourceCarrier { claimed_source_id: self.claim(bytes)?, unit: self.unit, frame: self.frame, pack })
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

pub fn parse_header(prefix: &[u8], carrier_bytes: usize, pack_limit: usize) -> Result<SourceCarrierHeader, Refusal> {
    let header = prefix.get(..SOURCE_CARRIER_HEADER_BYTES).ok_or(Refusal::Encoding)?;
    if !header.starts_with(MAGIC) { return Err(Refusal::Encoding); }
    let unit = match header[5] { 1 => Unit::Metre, 2 => Unit::Millimetre, _ => return Err(Refusal::Unit) };
    let frame = match header[6] { 1 => Frame::YUp, 2 => Frame::ZUp, _ => return Err(Refusal::Frame) };
    let source_id_bytes = u16::from_le_bytes([header[7], header[8]]) as usize;
    let pack_bytes = u32::from_le_bytes([header[9], header[10], header[11], header[12]]) as usize;
    let extent = SOURCE_CARRIER_HEADER_BYTES.checked_add(source_id_bytes).and_then(|value| value.checked_add(pack_bytes));
    if !(1..=MAX_SOURCE_ID_BYTES).contains(&source_id_bytes) || pack_bytes == 0 || extent != Some(carrier_bytes) {
        return Err(Refusal::Encoding);
    }
    if pack_bytes > pack_limit { return Err(Refusal::PackLimit { bytes: pack_bytes, maximum: pack_limit }); }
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

/// 📤️ Encodes the bounded carrier prefix before streaming the exact Pack bytes.
pub fn encode_source_prefix(source_id: &str, unit: Unit, frame: Frame, pack_bytes: usize) -> Result<Vec<u8>, Refusal> {
    validate_claim(source_id)?;
    if !(1..=MAX_SOURCE_PACK_BYTES).contains(&pack_bytes) { return Err(Refusal::Encoding); }
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(SOURCE_CARRIER_HEADER_BYTES + source_id.len()).map_err(|_| Refusal::Encoding)?;
    bytes.extend_from_slice(MAGIC);
    bytes.push(match unit { Unit::Metre => 1, Unit::Millimetre => 2 });
    bytes.push(match frame { Frame::YUp => 1, Frame::ZUp => 2 });
    bytes.extend_from_slice(&(source_id.len() as u16).to_le_bytes());
    bytes.extend_from_slice(&(pack_bytes as u32).to_le_bytes());
    bytes.extend_from_slice(source_id.as_bytes());
    Ok(bytes)
}

/// 📦️ Wraps the exact Pack bytes in the file and archive carrier.
pub fn encode_source_carrier(source_id: &str, unit: Unit, frame: Frame, pack: &[u8]) -> Result<Vec<u8>, Refusal> {
    let mut bytes = encode_source_prefix(source_id, unit, frame, pack.len())?;
    bytes.try_reserve_exact(pack.len()).map_err(|_| Refusal::Encoding)?;
    bytes.extend_from_slice(pack);
    Ok(bytes)
}

#[cfg(test)]
#[path = "🧪️limits.rs"]
mod limit_tests;
