//! 🧱️ Borrowed original PSD layer headers and channel-length tables.
use super::{PsdError, PsdRect, PsdVersion, Reader};

/// 📏️ A validated original channel table in the source document.
#[derive(Clone, Copy)]
pub struct PsdLayerChannels<'a> { bytes: &'a [u8], wide: bool }
impl PsdLayerChannels<'_> {
    /// 📋️ Iterates the bounded original channel identities and encoded lengths.
    pub fn iter(&self) -> impl Iterator<Item = (i16, u64)> + '_ {
        let wide = self.wide;
        self.bytes.chunks_exact(if wide { 10 } else { 6 }).map(move |row| {
            let id = i16::from_be_bytes([row[0], row[1]]);
            let length = row[2..].iter().fold(0_u64, |value, byte| (value << 8) | u64::from(*byte));
            (id, length)
        })
    }
    /// 📎️ The exact original channel table bytes.
    pub fn bytes(&self) -> &[u8] { self.bytes }
}

/// 🧾️ A validated fixed record and borrowed extra-data span.
pub struct PsdLayerRecordRef<'a> {
    pub rect: PsdRect, pub blend_key: [u8; 4], pub opacity: u8, pub clipping: u8, pub flags: u8,
    pub extra: &'a [u8], pub channel_table: PsdLayerChannels<'a>,
}
impl PsdLayerRecordRef<'_> {
    /// 📋️ Iterates the original channel identities and lengths.
    pub fn channels(&self) -> impl Iterator<Item = (i16, u64)> + '_ { self.channel_table.iter() }
}

/// 🧭️ Reads complete records in source order without copying channel tables or extra data.
pub struct PsdLayerRecordCursor<'a> { info: Reader<'a>, version: PsdVersion }
impl<'a> PsdLayerRecordCursor<'a> {
    /// 🎟️ Borrows the record stream; the caller owns the declared record count.
    pub fn new(info: &'a [u8], version: PsdVersion) -> Self { Self { info: Reader::new(info, "the layer info"), version } }
    /// ⏭️ Admits one record, bounded by the maximum of 59 channels.
    pub fn next_record(&mut self) -> Result<PsdLayerRecordRef<'a>, PsdError> { read(&mut self.info, self.version) }
}

pub(super) fn read_info_header(info: &mut Reader<'_>, maximum: usize) -> Result<(usize, bool), PsdError> {
    let mut next = *info;
    let declared = next.i16()?; let count = usize::from(declared.unsigned_abs());
    if count > maximum { return Err(PsdError::Limit { what: "layers", requested: count as u64, limit: maximum as u64 }) }
    *info = next; Ok((count, declared < 0))
}

pub(super) fn read<'a>(info: &mut Reader<'a>, version: PsdVersion) -> Result<PsdLayerRecordRef<'a>, PsdError> {
    let mut next = *info;
    let rect = next.rect()?; let count = usize::from(next.u16()?);
    if count > 59 { return Err(PsdError::Malformed("a layer channel count")) }
    let start = next.at; let mut seen = [0_i16; 59];
    for index in 0..count {
        let id = next.i16()?;
        if version == PsdVersion::Psb { next.u64()?; } else { next.u32()?; }
        if seen[..index].contains(&id) { return Err(PsdError::Malformed("a duplicated layer channel")) }
        seen[index] = id;
    }
    let table = PsdLayerChannels { bytes: &next.bytes[start..next.at], wide: version == PsdVersion::Psb };
    if &next.array::<4>()? != b"8BIM" { return Err(PsdError::Malformed("a layer record")) }
    let blend_key = next.array::<4>()?; let [opacity, clipping, flags, _] = next.array::<4>()?;
    let extra = next.section(false, "a layer record")?.rest();
    *info = next;
    Ok(PsdLayerRecordRef { rect, blend_key, opacity, clipping, flags, extra, channel_table: table })
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
