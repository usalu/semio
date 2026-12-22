//! 📨️ Bounded data-URI decoding over the exact inline or paged raster source.

use super::{RasterDecodeMime, RASTER_DATA_URI_BYTE_CAPACITY};
use semio_framework_io_base64::decode_standard_quad;
use semio_framework_value::{paged::{PagedBytes, PagedUtf8, Utf8Text}, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::size_of;

const CHUNK: usize = 128;
pub(crate) type RasterEncodedBytes = PagedBytes<RASTER_DATA_URI_BYTE_CAPACITY>;

pub(crate) enum RasterData<'a> {
    Inline(&'a str),
    Paged(&'a PagedUtf8<{ usize::MAX }>),
}

impl RasterData<'_> {
    fn identity(&self) -> (usize, usize, bool) {
        match self {
            Self::Inline(text) => (text.as_ptr() as usize, text.len(), false),
            Self::Paged(text) => (*text as *const _ as usize, text.len(), true),
        }
    }

    fn chunk(&self, index: usize) -> Option<&[u8]> {
        match self {
            Self::Inline(text) => text.text_chunk(index),
            Self::Paged(text) => text.text_chunk(index),
        }.map(str::as_bytes)
    }
}

fn prefix(mime: RasterDecodeMime) -> &'static [u8] {
    match mime {
        RasterDecodeMime::Png => b"data:image/png;base64,",
        RasterDecodeMime::Jpeg => b"data:image/jpeg;base64,",
    }
}

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, message) }

fn work(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand, units: u64) -> Result<bool, ValueError> {
    if !effect.funds(demand, units)? { return Ok(false); }
    if !effect.performed(units)? {
        return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "raster source decoding exceeded its work grant"));
    }
    Ok(true)
}

fn decode_block(encoded: &[u8], last: bool, decoded: &mut [u8; CHUNK / 4 * 3]) -> Result<usize, ValueError> {
    let (quads, tail) = encoded.as_chunks::<4>();
    if !tail.is_empty() || quads.is_empty() { return Err(invalid("invalid raster base64 length")); }
    let mut length = 0;
    for (index, quad) in quads.iter().enumerate() {
        let (bytes, count) = decode_standard_quad(*quad, index * 4, last && index + 1 == quads.len())
            .map_err(|_| invalid("invalid raster base64 quartet"))?;
        decoded[length..length + count].copy_from_slice(&bytes[..count]);
        length += count;
    }
    Ok(length)
}

#[derive(semio_framework_value::RetireOwned)]
pub(crate) struct RasterDataCursor {
    source: (usize, usize, bool),
    prefix_length: usize,
    at: usize,
    chunk: usize,
    offset: usize,
    pending: [u8; CHUNK / 4 * 3],
    pending_at: usize,
    pending_end: usize,
    output: Option<RasterEncodedBytes>,
}

impl RasterDataCursor {
    pub(crate) fn new(mime: RasterDecodeMime, data: &RasterData<'_>) -> Result<Self, ValueError> {
        let source = data.identity();
        let prefix_length = prefix(mime).len();
        let payload = source.1.checked_sub(prefix_length).ok_or_else(|| invalid("missing raster data URI"))?;
        if source.1 > RASTER_DATA_URI_BYTE_CAPACITY || payload == 0 || !payload.is_multiple_of(4) {
            return Err(invalid("raster data URI has an invalid encoded extent"));
        }
        Ok(Self {
            source, prefix_length, at: 0, chunk: 0, offset: 0, pending: [0; CHUNK / 4 * 3],
            pending_at: 0, pending_end: 0, output: Some(Default::default()),
        })
    }

    fn read(&self, data: &RasterData<'_>, buffer: &mut [u8]) -> Result<(usize, usize, usize), ValueError> {
        let (mut at, mut index, mut offset) = (self.at, self.chunk, self.offset);
        let mut target = 0;
        while target < buffer.len() {
            let chunk = data.chunk(index).ok_or_else(|| invalid("raster source extent changed"))?;
            let rest = chunk.get(offset..).ok_or_else(|| invalid("raster source chunk changed"))?;
            let count = rest.len().min(buffer.len() - target);
            if count == 0 { return Err(invalid("raster source returned an empty chunk")); }
            buffer[target..target + count].copy_from_slice(&rest[..count]);
            offset += count;
            at += count;
            target += count;
            if offset == chunk.len() { index += 1; offset = 0; }
        }
        Ok((at, index, offset))
    }

    pub(crate) fn is_complete(&self) -> bool { self.at == self.source.1 && self.pending_at == self.pending_end }

    pub(crate) fn next_demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
        let state = 4 * size_of::<usize>();
        if self.pending_at != self.pending_end {
            let output = self.output.as_ref().ok_or_else(|| ValueError::invariant("raster source backing already moved"))?;
            let demand = output.byte_backing_demand()?;
            if demand.capacity_bytes != 0 || demand.copy_bytes != 0 { return Ok((demand, output.byte_backing_work()?)); }
            let count = output.cold_free_slots().min(self.pending_end - self.pending_at);
            return Ok((RetirementDemand { copy_bytes: state + count, depth: 1, ..Default::default() }, count as u64 + 1));
        }
        if self.is_complete() { return Ok((RetirementDemand::default(), 0)); }
        let count = if self.at == 0 { self.prefix_length } else { (self.source.1 - self.at).min(CHUNK) };
        let copied = state + count + if self.at == 0 { 0 } else { count / 4 * 3 };
        Ok((RetirementDemand { copy_bytes: copied, depth: 1, ..Default::default() }, (count * 3 + 1) as u64))
    }

    pub(crate) fn advance(&mut self, mime: RasterDecodeMime, data: &RasterData<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if data.identity() != self.source { return Err(invalid("raster data source identity changed")); }
        let (demand, units) = self.next_demand()?;
        if units == 0 { return Ok(Default::default()); }
        let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        if self.pending_at != self.pending_end {
            let output = self.output.as_mut().unwrap();
            let reserve = output.byte_backing_demand()?;
            if reserve.capacity_bytes != 0 || reserve.copy_bytes != 0 {
                return output.reserve_byte_backing_funded(effect);
            }
            if !work(effect, demand, units)? { return Ok(Default::default()); }
            let count = output.cold_free_slots().min(self.pending_end - self.pending_at);
            let accepted = output.cold_push_slice(&self.pending[self.pending_at..self.pending_at + count]);
            if accepted != count { return Err(ValueError::invariant("raster data lost its reserved backing")); }
            self.pending_at += count;
            return Ok(progress);
        }
        if !work(effect, demand, units)? { return Ok(Default::default()); }
        let mut encoded = [0; CHUNK];
        let next = if self.at == 0 {
            let next = self.read(data, &mut encoded[..self.prefix_length])?;
            if encoded.get(..self.prefix_length) != Some(prefix(mime)) { return Err(invalid("raster data MIME or header differs from the declared one")); }
            next
        } else {
            let count = (self.source.1 - self.at).min(CHUNK);
            let next = self.read(data, &mut encoded[..count])?;
            let mut decoded = [0; CHUNK / 4 * 3];
            let length = decode_block(&encoded[..count], next.0 == self.source.1, &mut decoded)?;
            self.pending[..length].copy_from_slice(&decoded[..length]);
            self.pending_at = 0;
            self.pending_end = length;
            progress.copied_bytes -= count / 4 * 3 - length;
            next
        };
        (self.at, self.chunk, self.offset) = next;
        Ok(progress)
    }

    pub(crate) fn take(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RasterEncodedBytes, RetainedCloneProgress)>, ValueError> {
        if !self.is_complete() { return Ok(None); }
        let bytes = size_of::<Option<RasterEncodedBytes>>();
        if !work(effect, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1)? { return Ok(None); }
        let output = self.output.take().ok_or_else(|| ValueError::invariant("raster data backing already moved"))?;
        Ok(Some((output, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn raster_data_requires_declared_mime_and_canonical_base64() {
        let cases: Vec<Value> = serde_json::from_str(include_str!("🧪️tests/raster-data.json")).unwrap();
        for row in cases {
            let mime = if row["mime"] == "image/png" { RasterDecodeMime::Png } else { RasterDecodeMime::Jpeg };
            let head = row["head"].as_str().unwrap();
            let body = row["body"].as_str().unwrap();
            let data = format!("{head}{body}");
            let mut output = [0; CHUNK / 4 * 3];
            let actual = RasterDataCursor::new(mime, &RasterData::Inline(&data)).ok()
                .filter(|_| head.as_bytes() == prefix(mime))
                .and_then(|_| decode_block(body.as_bytes(), true, &mut output).ok())
                .map(|length| serde_json::json!(&output[..length])).unwrap_or(Value::Null);
            assert_eq!(actual, row["expected"]);
        }
    }
}
