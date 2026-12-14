//! 🔎️ Bounded staged post-apply edge query framing; source authority rides the host lease.

const MAGIC: [u8; 4] = *b"SQE1";
const FIELDS: usize = 3;
/// 📏️ Fixed frame prefix size.
pub const HEADER_BYTES: usize = 4 + FIELDS * 4;
/// 📐️ Maximum bounded query metadata payload.
pub const MAXIMUM_QUERY_BYTES: usize = 4096;

/// 📜️ Borrows query values and one exact candidate pair; the host lease supplies authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EdgeQueryWire<'a> { pub query: &'a [u8], pub pack: &'a [u8], pub spr: &'a [u8] }
impl<'a> EdgeQueryWire<'a> {
    /// 📦️ Borrows the canonical field order.
    pub fn fields(self) -> [&'a [u8]; FIELDS] { [self.query, self.pack, self.spr] }
    /// 📏️ Encodes bounded lengths without copying the pair.
    pub fn header(self) -> Option<[u8; HEADER_BYTES]> {
        let fields = self.fields(); let lengths = fields.map(<[u8]>::len);
        if !valid_lengths(lengths) { return None }
        let mut header = [0; HEADER_BYTES]; header[..4].copy_from_slice(&MAGIC);
        for (target, length) in header[4..].chunks_exact_mut(4).zip(lengths) { target.copy_from_slice(&u32::try_from(length).ok()?.to_be_bytes()); }
        Some(header)
    }
    /// 🔎️ Borrows a complete frame after exact extent validation.
    pub fn parse(bytes: &'a [u8]) -> Option<Self> {
        let (header, mut bytes) = bytes.split_at_checked(HEADER_BYTES)?;
        if header[..4] != MAGIC { return None }
        let mut fields = [&[][..]; FIELDS];
        for (index, word) in header[4..].chunks_exact(4).enumerate() {
            let length = usize::try_from(u32::from_be_bytes(word.try_into().ok()?)).ok()?;
            (fields[index], bytes) = bytes.split_at_checked(length)?;
        }
        if !bytes.is_empty() || !valid_lengths(fields.map(<[u8]>::len)) { return None }
        Some(Self { query: fields[0], pack: fields[1], spr: fields[2] })
    }
}
fn valid_lengths([query, pack, spr]: [usize; FIELDS]) -> bool { (1..=MAXIMUM_QUERY_BYTES).contains(&query) && pack != 0 && spr != 0 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portable_frame_round_trips_and_refuses_extra_or_truncated_bytes() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("edge-query-wire.json")).unwrap();
        let query = fixture["query"].as_str().unwrap();
        let request = EdgeQueryWire { query: query.as_bytes(), pack: &[1, 2], spr: &[3] };
        let mut bytes = request.header().unwrap().to_vec();
        for field in request.fields() { bytes.extend_from_slice(field); }
        assert_eq!(bytes.iter().map(|b| format!("{b:02x}")).collect::<String>(), fixture["hex"].as_str().unwrap());
        assert_eq!(EdgeQueryWire::parse(&bytes), Some(request));
        assert!(EdgeQueryWire::parse(&bytes[..bytes.len()-1]).is_none());
        bytes.push(0); assert!(EdgeQueryWire::parse(&bytes).is_none());
    }
}
