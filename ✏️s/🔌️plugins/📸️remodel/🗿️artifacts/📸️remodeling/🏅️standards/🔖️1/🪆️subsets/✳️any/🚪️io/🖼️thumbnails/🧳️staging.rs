//! 🧳️ Owned thumbnail custody before encoded-image admission.

#[path = "🔍️pixel-decode.rs"]
mod pixel_decode;
pub use pixel_decode::{PngDecodeError, PngDecodeProgress, ThumbnailOwnedLeaf, ThumbnailPixelAdmission, ThumbnailPixelJob, VerifiedThumbnailInfo};

use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{THUMBNAIL_BYTES_MAX, THUMBNAIL_RECIPE};

/// ⚠️ An input did not match the bounded producer contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThumbnailStagingError { InvalidMetadata }

fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") || bytes.get(8..16) != Some(&b"\0\0\0\rIHDR"[..]) { return None; }
    Some((u32::from_be_bytes(bytes.get(16..20)?.try_into().ok()?), u32::from_be_bytes(bytes.get(20..24)?.try_into().ok()?)))
}
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{RemodelingContentDigest, REMODELING_DURABLE_CHUNK_RAW_BYTES, THUMBNAIL_EDGE_MAX};

/// 📥️ Exact produced bytes and their original content identity; invalid admission returns this owner.
#[derive(semio_framework_value::RetireOwned)]
pub struct ThumbnailStagingInput {
    pub source_content_id: String,
    pub width: u32,
    pub height: u32,
    pub bytes: Vec<u8>,
}

/// 🧮️ Owned, effect-funded digest work; this does not assert decoded validity.
#[derive(semio_framework_value::RetireOwned)]
pub struct ThumbnailStaging {
    input: Option<ThumbnailStagingInput>,
    digest: RemodelingContentDigest,
    offset: usize,
}

/// 🧾️ Complete digest and exact unvalidated bytes, owned until admission or retirement.
#[derive(semio_framework_value::RetireOwned)]
pub struct HashedThumbnail {
    input: ThumbnailStagingInput,
    digest: RemodelingContentDigest,
}

impl ThumbnailStagingInput {
    /// ♻️ Returns a refused input to controlled retirement.
    pub fn into_retirement(self) -> Result<ControlledRetirement<Self>, (ValueError, Self)> { ControlledRetirement::new(self) }
}

impl ThumbnailStaging {
    /// 📥️ Refuses unsupported metadata without discarding either caller-owned allocation.
    pub fn new(recipe: &str, mime: &str, input: ThumbnailStagingInput) -> Result<Self, (ThumbnailStagingError, ThumbnailStagingInput)> {
        let source = &input.source_content_id;
        let valid_source = !source.is_empty() && source.len() <= 160 && source.capacity() <= 160 && source.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'));
        let valid = valid_source && recipe == THUMBNAIL_RECIPE && mime == "image/png" && (1..=THUMBNAIL_EDGE_MAX).contains(&input.width) && (1..=THUMBNAIL_EDGE_MAX).contains(&input.height) && !input.bytes.is_empty() && input.bytes.len() <= THUMBNAIL_BYTES_MAX && input.bytes.capacity() <= THUMBNAIL_BYTES_MAX + 4_736 && png_size(&input.bytes) == Some((input.width, input.height)) && input.bytes.get(24..29) == Some(&[8, 6, 0, 0, 0][..]);
        if !valid { return Err((ThumbnailStagingError::InvalidMetadata, input)); }
        Ok(Self { input: Some(input), digest: RemodelingContentDigest::default(), offset: 0 })
    }

    /// 📏️ Quotes the next at-most-4096-byte digest turn.
    pub fn hash_demand(&self, budget: usize) -> Option<(RetirementDemand, u64)> {
        let input = self.input.as_ref()?;
        let count = input.bytes.len().checked_sub(self.offset)?.min(budget).min(4096);
        (count > 0).then_some((RetirementDemand { copy_bytes: count, depth: 1, ..Default::default() }, count as u64))
    }

    /// 🧾️ Hashes only an admitted range and reports the original work and byte receipt.
    pub fn hash_with_effect(&mut self, budget: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneStep>, ValueError> {
        let Some((demand, units)) = self.hash_demand(budget) else { return Ok(None) };
        if !effect.funds(demand, units)? { return Ok(Some(RetainedCloneStep::Progress(Default::default()))); }
        if !effect.performed(units)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "thumbnail digest work refused")); }
        let input = self.input.as_ref().expect("input checked");
        let end = self.offset + demand.copy_bytes;
        self.digest.record(&input.bytes[self.offset..end]);
        self.offset = end;
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        Ok(Some(if end == input.bytes.len() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) }))
    }

    /// 📏️ Quotes moving the complete hashed owner without copying its byte backing.
    pub fn transfer_demand(&self) -> Option<(RetirementDemand, u64)> {
        let input = self.input.as_ref()?;
        (self.offset == input.bytes.len()).then_some((RetirementDemand { copy_bytes: std::mem::size_of::<HashedThumbnail>(), depth: 1, ..Default::default() }, 1))
    }

    /// 📤️ Transfers custody once; image validation and binding remain separate operations.
    pub fn take_hashed_with_effect(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(HashedThumbnail, RetainedCloneProgress)>, ValueError> {
        let Some((demand, units)) = self.transfer_demand() else { return Ok(None) };
        if !effect.funds(demand, units)? { return Ok(None); }
        if !effect.performed(units)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "thumbnail custody transfer refused")); }
        let input = self.input.take().expect("input checked");
        Ok(Some((HashedThumbnail { input, digest: self.digest }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// ♻️ Returns any untransferred input to controlled retirement.
    pub fn into_retirement(self) -> Result<ControlledRetirement<Self>, (ValueError, Self)> { ControlledRetirement::new(self) }
}

impl HashedThumbnail {
    /// 📖️ Borrows the exact input and its finished digest without allocating.
    pub fn parts(&self) -> (&ThumbnailStagingInput, RemodelingContentDigest) { (&self.input, self.digest) }
    /// ♻️ Returns an unpublished hashed input to controlled retirement.
    pub fn into_retirement(self) -> Result<ControlledRetirement<Self>, (ValueError, Self)> { ControlledRetirement::new(self) }
}

/// 🧱️ Grant-driven verification of canonical PNG chunks and checksums over owned, hashed bytes.
#[derive(semio_framework_value::RetireOwned)]
pub struct ThumbnailPngEnvelope {
    hashed: HashedThumbnail,
    cursor: usize,
    data_end: usize,
    crc: u32,
    kind: [u8; 4],
    idats: usize,
    leaf_offset: usize,
    leaf_lent: bool,
    phase: u8,
}

/// 🧱️ One borrowed candidate leaf; pixel decoding and durable storage remain separate.
pub struct ThumbnailLeafLoan<'a> {
    pub index: u32,
    pub count: u32,
    pub bytes: &'a [u8],
}

fn crc_update(mut crc: u32, bytes: &[u8]) -> u32 {
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 { crc = (crc >> 1) ^ (0xedb88320 & 0u32.wrapping_sub(crc & 1)); }
    }
    crc
}

impl ThumbnailPngEnvelope {
    /// 📥️ Keeps the hashed input in the validator without copying its byte backing.
    pub fn new(hashed: HashedThumbnail) -> Self {
        Self { hashed, cursor: 8, data_end: 0, crc: 0, kind: [0; 4], idats: 0, leaf_offset: 0, leaf_lent: false, phase: 0 }
    }

    /// 📏️ Quotes a bounded header, CRC body, or checksum turn.
    pub fn validation_demand(&self, budget: usize) -> Option<(RetirementDemand, u64)> {
        let count = match self.phase {
            0 if budget >= 8 => 8,
            1 => self.data_end.checked_sub(self.cursor)?.min(4096).min(budget),
            2 if budget >= 4 => 4,
            _ => 0,
        };
        (count > 0).then_some((RetirementDemand { copy_bytes: count, depth: 1, ..Default::default() }, count as u64))
    }

    /// 🧾️ Validates one original-effect turn; a failure leaves the input under this owner.
    pub fn validate_with_effect(&mut self, budget: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneStep>, ValueError> {
        let Some((demand, units)) = self.validation_demand(budget) else { return Ok(None) };
        if !effect.funds(demand, units)? { return Ok(Some(RetainedCloneStep::Progress(Default::default()))); }
        if !effect.performed(units)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "thumbnail PNG validation refused")); }
        let bytes = &self.hashed.input.bytes;
        let valid = match self.phase {
            0 => {
                if let Some(header) = bytes.get(self.cursor..self.cursor.saturating_add(8)) {
                    let length = u32::from_be_bytes([header[0], header[1], header[2], header[3]]) as usize;
                    let kind = [header[4], header[5], header[6], header[7]];
                    let end = self.cursor.checked_add(8).and_then(|start| start.checked_add(length));
                    let expected = ((self.hashed.input.width as usize * 4 + 1) * self.hashed.input.height as usize).div_ceil(4096);
                    let shape = if self.cursor == 8 { kind == *b"IHDR" && length == 13 } else if kind == *b"IDAT" { self.idats += 1; self.idats <= expected } else { kind == *b"IEND" && length == 0 && self.idats == expected && end.and_then(|end| end.checked_add(4)) == Some(bytes.len()) };
                    if shape && end.and_then(|end| end.checked_add(4)).is_some_and(|end| end <= bytes.len()) {
                        self.kind = kind; self.crc = crc_update(0xffff_ffff, &kind); self.cursor += 8; self.data_end = end.expect("validated end"); self.phase = if length == 0 { 2 } else { 1 }; true
                    } else { false }
                } else { false }
            }
            1 => {
                let end = self.cursor + demand.copy_bytes;
                self.crc = crc_update(self.crc, &bytes[self.cursor..end]);
                self.cursor = end;
                if end == self.data_end { self.phase = 2; }
                true
            }
            2 => {
                if let Some(checksum) = bytes.get(self.cursor..self.cursor.saturating_add(4)) {
                    let actual = u32::from_be_bytes([checksum[0], checksum[1], checksum[2], checksum[3]]);
                    self.cursor += 4;
                    if actual == (self.crc ^ 0xffff_ffff) { self.phase = if self.kind == *b"IEND" { 3 } else { 0 }; true } else { false }
                } else { false }
            }
            _ => false,
        };
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        if !valid { self.phase = 4; return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "invalid thumbnail PNG envelope").with_retained_progress(progress)); }
        Ok(Some(if self.phase == 3 { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) }))
    }

    /// 📖️ Borrows checksum-verified bytes; compressed pixels still require decoding.
    pub fn validated_parts(&self) -> Option<(&ThumbnailStagingInput, RemodelingContentDigest)> {
        (self.phase == 3).then(|| self.hashed.parts())
    }

    /// 📏️ Quotes the fixed metadata move for lending the current candidate leaf.
    pub fn leaf_demand(&self) -> Option<(RetirementDemand, u64)> {
        (self.phase == 3 && self.leaf_offset < self.hashed.input.bytes.len()).then_some((RetirementDemand { copy_bytes: std::mem::size_of::<ThumbnailLeafLoan<'_>>(), depth: 1, ..Default::default() }, 1))
    }

    /// 📤️ Lends the same bounded window until its owner acknowledges it.
    pub fn lend_leaf_with_effect<'a>(&'a mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(ThumbnailLeafLoan<'a>, RetainedCloneProgress)>, ValueError> {
        let Some((demand, units)) = self.leaf_demand() else { return Ok(None) };
        if !effect.funds(demand, units)? { return Ok(None); }
        if !effect.performed(units)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "thumbnail leaf loan refused")); }
        self.leaf_lent = true;
        let input = &self.hashed.input.bytes;
        let end = self.leaf_offset.saturating_add(REMODELING_DURABLE_CHUNK_RAW_BYTES).min(input.len());
        let loan = ThumbnailLeafLoan { index: (self.leaf_offset / REMODELING_DURABLE_CHUNK_RAW_BYTES) as u32, count: input.len().div_ceil(REMODELING_DURABLE_CHUNK_RAW_BYTES) as u32, bytes: &input[self.leaf_offset..end] };
        Ok(Some((loan, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// 📏️ Quotes acknowledgement of the current window after downstream custody accepts it.
    pub fn leaf_ack_demand(&self, index: u32) -> Option<(RetirementDemand, u64)> {
        (self.phase == 3 && self.leaf_lent && self.leaf_offset < self.hashed.input.bytes.len() && index as usize == self.leaf_offset / REMODELING_DURABLE_CHUNK_RAW_BYTES).then_some((RetirementDemand { depth: 1, ..Default::default() }, 1))
    }

    /// ✅️ Advances only the matching accepted window; refusal leaves it available for replay.
    pub fn acknowledge_leaf_with_effect(&mut self, index: u32, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneStep>, ValueError> {
        if self.phase != 3 || self.leaf_offset >= self.hashed.input.bytes.len() { return Ok(None); }
        if !self.leaf_lent || index as usize != self.leaf_offset / REMODELING_DURABLE_CHUNK_RAW_BYTES { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "thumbnail leaf acknowledgement is stale")); }
        let (demand, units) = self.leaf_ack_demand(index).expect("index checked");
        if !effect.funds(demand, units)? { return Ok(Some(RetainedCloneStep::Progress(Default::default()))); }
        if !effect.performed(units)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "thumbnail leaf acknowledgement refused")); }
        self.leaf_offset = self.leaf_offset.saturating_add(REMODELING_DURABLE_CHUNK_RAW_BYTES).min(self.hashed.input.bytes.len());
        self.leaf_lent = false;
        let progress = RetainedCloneProgress { copied_items: 1, ..Default::default() };
        Ok(Some(if self.leaf_offset == self.hashed.input.bytes.len() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) }))
    }

    /// ♻️ Returns the owned input to controlled retirement in every phase.
    pub fn into_retirement(self) -> Result<ControlledRetirement<Self>, (ValueError, Self)> { ControlledRetirement::new(self) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaf_sizes_match_the_neutral_law() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        for case in fixture["leafCases"].as_array().unwrap() {
            let length = case["bytes"].as_u64().unwrap() as usize;
            let sizes: Vec<usize> = (0..length).step_by(REMODELING_DURABLE_CHUNK_RAW_BYTES).map(|start| (length - start).min(REMODELING_DURABLE_CHUNK_RAW_BYTES)).collect();
            let expected: Vec<usize> = case["sizes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as usize).collect();
            assert_eq!(sizes, expected);
        }
    }

    #[test]
    fn crc_matches_the_neutral_vector() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let bytes = fixture["crcVectorAscii"].as_str().unwrap().as_bytes();
        assert_eq!(u64::from(crc_update(0xffff_ffff, bytes) ^ 0xffff_ffff), fixture["crcVectorValue"].as_u64().unwrap());
    }
}
