//! 🗜️ Funded bounded PNG encoding of a reduced RGBA preview.
use semio_framework_pixels::{RasterImage, png_encoding::PngRowEncoder};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, retirement::controlled::ControlledRetirement};
use std::mem::size_of;

type RasterDonor = ControlledRetirement<RasterImage>;
type BytesDonor = ControlledRetirement<Vec<u8>>;
const MAXIMUM_BYTES: usize = 65_536;

/// 🧳️ Keeps the reduced raster, bounded output, and inline PNG cursor until controlled close.
pub struct OriginalPreviewPng {
    source: RasterDonor,
    output: BytesDonor,
    encoder: PngRowEncoder,
    failed: bool,
    transferred: bool,
}

impl OriginalPreviewPng {
    fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "preview PNG encoding refused") }

    /// 📥️ Receives the complete reduced raster without copying its pixels.
    pub fn new(source: RasterDonor) -> Result<Self, (ValueError, RasterDonor)> {
        let Some(image) = source.original() else { return Err((Self::invalid(), source)) };
        let Some(length) = (image.width as usize).checked_mul(image.height as usize).and_then(|n| n.checked_mul(4)) else { return Err((Self::invalid(), source)) };
        if image.width == 0 || image.height == 0 || image.width > 256 || image.height > 256 || image.pixels.len() != length { return Err((Self::invalid(), source)); }
        let encoder = match PngRowEncoder::new(image.width, image.height) { Ok(encoder) => encoder, Err(_) => return Err((Self::invalid(), source)) };
        Ok(Self { source, output: ControlledRetirement::retain(Vec::new()), encoder, failed: false, transferred: false })
    }

    /// 📊️ Reports filtered source bytes processed and the total.
    pub fn progress(&self) -> (u64, u64) { self.encoder.progress() }

    /// ✅️ Reports a complete bounded PNG awaiting ownership transfer.
    pub fn is_ready(&self) -> bool { !self.failed && !self.transferred && self.encoder.done() }

    /// 📐️ Quotes either output backing or one first-party PNG block.
    pub fn demand(&self) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        if self.failed || self.transferred || self.is_ready() { return Ok(None); }
        let bytes = self.output.original().ok_or_else(Self::invalid)?;
        if bytes.capacity() == 0 {
            return Ok(Some((RetirementDemand { capacity_bytes: MAXIMUM_BYTES + PngRowEncoder::MAXIMUM_APPEND_BYTES, depth: 1, ..Default::default() }, 1)));
        }
        let (done, total) = self.encoder.progress();
        let remaining = total.checked_sub(done).ok_or_else(Self::invalid)?;
        Ok(Some((RetirementDemand { copy_bytes: PngRowEncoder::MAXIMUM_APPEND_BYTES, depth: 1, ..Default::default() }, remaining.min(4096))))
    }

    /// 🪜️ Reserves once or encodes at most one funded PNG block.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let Some((demand, work)) = self.demand()? else { return Ok(None) };
        if !effect.funds(demand, work)? { return Ok(None); }
        if self.output.original().ok_or_else(Self::invalid)?.capacity() == 0 {
            if effect.actual().is_some() { return Err(Self::invalid()); }
            if !effect.performed(work)? { return Err(Self::invalid()); }
            let output = self.output.original_mut().ok_or_else(Self::invalid)?;
            *effect.actual() = Some(0);
            let result = output.try_reserve_exact(demand.capacity_bytes);
            let capacity = output.capacity();
            *effect.actual() = Some(capacity);
            let receipt = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: capacity, ..Default::default() };
            if result.is_err() || capacity < demand.capacity_bytes || capacity > effect.grant().maximum_capacity_bytes {
                self.failed = true;
                return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "preview PNG buffer allocation refused").with_retained_progress(receipt));
            }
            return Ok(Some(receipt));
        }
        if !effect.performed(work)? { return Err(Self::invalid()); }
        let image = self.source.original().ok_or_else(Self::invalid)?;
        let output = self.output.original_mut().ok_or_else(Self::invalid)?;
        let before = output.len();
        let result = self.encoder.encode(&image.pixels, 0, output);
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: output.len() - before, ..Default::default() };
        if !matches!(result, Ok(count) if count == work as usize) || output.len() > MAXIMUM_BYTES {
            self.failed = true;
            return Err(Self::invalid().with_retained_progress(receipt));
        }
        Ok(Some(receipt))
    }

    /// 📏️ Quotes the final encoded output ownership move.
    pub fn result_demand(&self) -> Option<(RetirementDemand, u64)> {
        self.is_ready().then_some((RetirementDemand { copy_bytes: size_of::<Vec<u8>>(), depth: 1, ..Default::default() }, 1))
    }

    /// 📤️ Transfers a complete PNG without copying its backing.
    pub fn take_result(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Vec<u8>, RetainedCloneProgress)>, ValueError> {
        let Some((demand, work)) = self.result_demand() else { return Ok(None) };
        if !effect.funds(demand, work)? { return Ok(None); }
        if !effect.performed(work)? { return Err(Self::invalid()); }
        let output = self.output.take_original().ok_or_else(Self::invalid)?;
        self.transferred = true;
        Ok(Some((output, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// 👁️ Borrows both owners to quote controlled retirement.
    pub fn owners(&self) -> (&RasterDonor, &BytesDonor) { (&self.source, &self.output) }

    /// 🪢️ Lends both owners for controlled retirement without moving their backing.
    pub fn owners_mut(&mut self) -> (&mut RasterDonor, &mut BytesDonor) { (&mut self.source, &mut self.output) }

    /// ♻️ Returns both original owners for controlled retirement on completion or cancellation.
    pub fn into_owners(self) -> (RasterDonor, BytesDonor) { (self.source, self.output) }
}
