//! 🔍️ Owned, effect-funded PNG pixel validation for a bounded thumbnail.

use super::*;
#[path = "📦️verified-leaf.rs"]
mod verified_leaf;
pub use verified_leaf::ThumbnailOwnedLeaf;
pub use semio_framework_pixels::png_decoding::{PngDecodeError, PngDecodeProgress};
use semio_framework_pixels::png_decoding::{PngDecodeInput, PngDecodeJob};

/// 📥️ The checksum-verified owner either stays with its caller or becomes a retained decoder.
pub enum ThumbnailPixelAdmission {
    Pending(ThumbnailPngEnvelope),
    Ready(ThumbnailPixelJob, RetainedCloneProgress),
    Rejected(ThumbnailPngEnvelope, PngDecodeError, RetainedCloneProgress),
}

/// 🧳️ Exact encoded bytes and decoder buffers owned together until controlled retirement.
#[derive(semio_framework_value::RetireOwned)]
pub struct ThumbnailPixelJob {
    source_content_id: String,
    digest: RemodelingContentDigest,
    width: u32,
    height: u32,
    leaf_offset: usize,
    leaf_lent: bool,
    decoder: PngDecodeJob,
}

/// 🧾️ Identity and bounded extent for a completely decoded thumbnail.
pub struct VerifiedThumbnailInfo<'a> {
    pub source_content_id: &'a str,
    pub digest: RemodelingContentDigest,
    pub width: u32,
    pub height: u32,
    pub byte_length: usize,
    pub leaf_count: u32,
}

impl ThumbnailPngEnvelope {
    /// 📏️ Quotes the fixed decoder-state birth and owned-source transfer.
    pub fn pixel_birth_demand(&self) -> Option<(RetirementDemand, u64)> {
        (self.phase == 3 && !self.leaf_lent && self.leaf_offset == 0).then_some((RetirementDemand { copy_bytes: std::mem::size_of::<ThumbnailPngEnvelope>() + std::mem::size_of::<ThumbnailPixelJob>(), depth: 1, ..Default::default() }, 40))
    }

    /// 📥️ Moves the original PNG backing into the retained decoder only after its original effect admits the birth.
    pub fn admit_pixel_decoder(mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<ThumbnailPixelAdmission, (ValueError, Self)> {
        let Some((demand, units)) = self.pixel_birth_demand() else { return Err((ValueError::literal(ValueRefusalKind::InvalidValue, "thumbnail PNG owner is not available"), self)) };
        match effect.funds(demand, units) {
            Ok(false) => return Ok(ThumbnailPixelAdmission::Pending(self)),
            Err(error) => return Err((error, self)),
            Ok(true) => {},
        }
        match effect.performed(units) {
            Ok(true) => {},
            Ok(false) => return Err((ValueError::literal(ValueRefusalKind::WorkLimit, "thumbnail decoder birth refused"), self)),
            Err(error) => return Err((error, self)),
        }
        let bytes = std::mem::take(&mut self.hashed.input.bytes);
        let input = PngDecodeInput { data: bytes, max_pixels: 65_536, max_bytes: THUMBNAIL_BYTES_MAX, max_chunks: 67 };
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        match PngDecodeJob::new(input) {
            Ok(decoder) => {
                let source_content_id = std::mem::take(&mut self.hashed.input.source_content_id);
                let job = ThumbnailPixelJob { source_content_id, digest: self.hashed.digest, width: self.hashed.input.width, height: self.hashed.input.height, leaf_offset: 0, leaf_lent: false, decoder };
                Ok(ThumbnailPixelAdmission::Ready(job, receipt))
            }
            Err((error, input)) => {
                self.hashed.input.bytes = input.data;
                Ok(ThumbnailPixelAdmission::Rejected(self, error, receipt))
            }
        }
    }
}

impl ThumbnailPixelJob {
    /// 📏️ Quotes the decoder's next retained allocation, source copy and original work.
    pub fn next_demand(&self) -> Result<(RetirementDemand, u64), PngDecodeError> {
        Ok((RetirementDemand { copy_bytes: self.decoder.next_copy_byte_demand()?, capacity_bytes: self.decoder.next_capacity_byte_demand()?, depth: self.decoder.next_depth_demand()?, ..Default::default() }, self.decoder.next_work_unit_demand()?))
    }

    /// ⏭️ Drives the framework decoder only within the caller's original allocation and work effect.
    pub fn advance_with_effect(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<(PngDecodeProgress, RetainedCloneProgress), PngDecodeError> {
        self.decoder.advance(effect)
    }

    /// 📊️ Reports the decoder's last settled turn even when that turn failed.
    pub fn last_turn_progress(&self) -> RetainedCloneProgress { self.decoder.last_turn_progress() }
    /// ⏱️ Reports original work consumed by the most recent decoder turn.
    pub fn last_turn_work(&self) -> u64 { self.decoder.last_turn_work() }

    /// 📖️ Borrows the exact PNG only after the decoder has validated every pixel and checksum.
    pub fn verified_parts(&self) -> Option<(&str, RemodelingContentDigest, &[u8])> {
        let properties = self.decoder.decoded_properties().ok()?;
        if properties.width != self.width || properties.height != self.height || properties.color_type != 6 || properties.bit_depth != 8 { return None; }
        Some((&self.source_content_id, self.digest, self.decoder.source()))
    }

    /// 🧾️ Borrows the verified source identity, dimensions and durable-leaf shape.
    pub fn verified_info(&self) -> Option<VerifiedThumbnailInfo<'_>> {
        let (source_content_id, digest, bytes) = self.verified_parts()?;
        Some(VerifiedThumbnailInfo { source_content_id, digest, width: self.width, height: self.height, byte_length: bytes.len(), leaf_count: bytes.len().div_ceil(REMODELING_DURABLE_CHUNK_RAW_BYTES) as u32 })
    }

    /// 📏️ Quotes the fixed metadata move for lending the current verified leaf.
    pub fn leaf_demand(&self) -> Option<(RetirementDemand, u64)> {
        let (_, _, bytes) = self.verified_parts()?;
        (self.leaf_offset < bytes.len()).then_some((RetirementDemand { copy_bytes: std::mem::size_of::<ThumbnailLeafLoan<'_>>(), depth: 1, ..Default::default() }, 1))
    }

    /// 📤️ Lends the same verified source window until downstream custody acknowledges it.
    pub fn lend_leaf_with_effect<'a>(&'a mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(ThumbnailLeafLoan<'a>, RetainedCloneProgress)>, ValueError> {
        let Some((demand, units)) = self.leaf_demand() else { return Ok(None) };
        if !effect.funds(demand, units)? { return Ok(None); }
        if !effect.performed(units)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "verified thumbnail leaf loan refused")); }
        self.leaf_lent = true;
        let input = self.decoder.source();
        let end = self.leaf_offset.saturating_add(REMODELING_DURABLE_CHUNK_RAW_BYTES).min(input.len());
        let loan = ThumbnailLeafLoan { index: (self.leaf_offset / REMODELING_DURABLE_CHUNK_RAW_BYTES) as u32, count: input.len().div_ceil(REMODELING_DURABLE_CHUNK_RAW_BYTES) as u32, bytes: &input[self.leaf_offset..end] };
        Ok(Some((loan, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// 📏️ Quotes acknowledgement after a downstream owner has accepted the current leaf.
    pub fn leaf_ack_demand(&self, index: u32) -> Option<(RetirementDemand, u64)> {
        let (_, _, bytes) = self.verified_parts()?;
        (self.leaf_lent && self.leaf_offset < bytes.len() && index as usize == self.leaf_offset / REMODELING_DURABLE_CHUNK_RAW_BYTES).then_some((RetirementDemand { depth: 1, ..Default::default() }, 1))
    }

    /// ✅️ Advances only the matching accepted leaf and permits replay after denial.
    pub fn acknowledge_leaf_with_effect(&mut self, index: u32, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneStep>, ValueError> {
        let Some((_, _, bytes)) = self.verified_parts() else { return Ok(None) };
        let length = bytes.len();
        if self.leaf_offset >= length { return Ok(None); }
        if !self.leaf_lent || index as usize != self.leaf_offset / REMODELING_DURABLE_CHUNK_RAW_BYTES { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "verified thumbnail leaf acknowledgement is stale")); }
        let (demand, units) = self.leaf_ack_demand(index).expect("index checked");
        if !effect.funds(demand, units)? { return Ok(Some(RetainedCloneStep::Progress(Default::default()))); }
        if !effect.performed(units)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "verified thumbnail leaf acknowledgement refused")); }
        self.leaf_offset = self.leaf_offset.saturating_add(REMODELING_DURABLE_CHUNK_RAW_BYTES).min(length);
        self.leaf_lent = false;
        let progress = RetainedCloneProgress { copied_items: 1, ..Default::default() };
        Ok(Some(if self.leaf_offset == length { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) }))
    }

    /// 🛑️ Marks a running decoder for cancellation before controlled retirement.
    pub fn cancel(&mut self) { self.decoder.cancel(); }

    /// ♻️ Returns the encoded source, inflater, scanlines and output to controlled retirement.
    pub fn into_retirement(self) -> Result<ControlledRetirement<Self>, (ValueError, Self)> { ControlledRetirement::new(self) }
}
