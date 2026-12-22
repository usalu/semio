//! 🛤️ Owns one checked URI from encoded page staging through original raster decode.

use super::{codec::RasterCodec, raster_data::{RasterDataCursor, RasterEncodedBytes}, CheckedRasterSource, RasterDecodeMime};
use semio_framework_pixels::RasterImage;
use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, SharedUtf8, ValueError, ValueRefusalKind};
use std::{mem::size_of, ops::Range};

/// 🖼️ A checked raster offer and every backing it acquires before publication.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub struct PendingRasterDecode {
    source: CheckedRasterSource,
    encoded: Option<RasterDataCursor>,
    codec: ControlledRetirement<RasterCodec>,
    image: Option<RasterImage>,
    decoded: bool,
}

impl PendingRasterDecode {
    pub fn new(source: CheckedRasterSource) -> Self {
        Self { source, encoded: None, codec: ControlledRetirement::empty(), image: None, decoded: false }
    }

    pub(crate) fn source_mut(&mut self) -> Option<&mut CheckedRasterSource> {
        (self.encoded.is_none() && self.codec.terminal_is_empty() && self.image.is_none()).then_some(&mut self.source)
    }

    pub(crate) fn encoded_len(&self) -> usize { self.source.encoded_len() }

    pub(crate) fn matches(&self, source: &SharedUtf8, range: &Range<usize>, mime: RasterDecodeMime, generation: u64) -> bool {
        self.source.matches(source, range, mime, generation)
    }

    pub(crate) fn next_demand(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if self.decoded { return Ok((RetirementDemand::default(), 0)); }
        if self.image.is_some() {
            if self.codec.terminal_is_empty() { return Ok((transfer(size_of::<bool>()), 1)); }
            return Ok((self.codec.next_demand(body)?, self.codec.next_computational_work(body)?));
        }
        if let Some(codec) = self.codec.original() {
            if codec.done() { return Ok((transfer(size_of::<RasterImage>() + size_of::<Option<RasterImage>>()), 2)); }
            return codec.next_demand();
        }
        if let Some(encoded) = &self.encoded {
            if encoded.is_complete() {
                let bytes = size_of::<Option<RasterEncodedBytes>>() + size_of::<ControlledRetirement<RasterCodec>>();
                return Ok((transfer(bytes), 2));
            }
            return encoded.next_demand();
        }
        Ok((transfer(size_of::<Option<RasterDataCursor>>()), 1))
    }

    pub(crate) fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.ready_for_codec_close() { return Ok(Default::default()); }
        let (demand, work) = self.next_demand(effect.grant().maximum_copy_bytes)?;
        if work == 0 || !effect.funds(demand, work)? { return Ok(Default::default()); }
        if self.image.is_some() {
            if !effect.performed(1)? { return Err(work_limit()); }
            self.decoded = true;
            return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<bool>(), ..Default::default() });
        }
        if let Some(codec) = self.codec.original_mut() {
            if !codec.done() { return codec.advance(effect); }
            let movement = size_of::<Option<RasterImage>>();
            if !effect.performed(1)? { return Err(work_limit()); }
            let mut grant = effect.grant();
            grant.maximum_copy_bytes -= movement;
            let Some((image, mut progress)) = codec.take_decoded(&mut effect.nested(grant))?
                else { return Ok(Default::default()); };
            self.image = Some(image);
            progress.copied_bytes += movement;
            return Ok(progress);
        }
        if let Some(encoded) = self.encoded.as_mut() {
            if !encoded.is_complete() { return encoded.advance(self.source.mime, &self.source.data()?, effect); }
            let movement = size_of::<ControlledRetirement<RasterCodec>>();
            if !effect.performed(1)? { return Err(work_limit()); }
            let mut grant = effect.grant();
            grant.maximum_copy_bytes -= movement;
            let Some((bytes, mut progress)) = encoded.take(&mut effect.nested(grant))?
                else { return Ok(Default::default()); };
            self.codec = ControlledRetirement::retain(RasterCodec::new(self.source.mime, bytes));
            progress.copied_bytes += movement;
            return Ok(progress);
        }
        if !effect.performed(1)? { return Err(work_limit()); }
        self.encoded = Some(RasterDataCursor::new(self.source.mime, &self.source.data()?)?);
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    pub(crate) fn is_decoded(&self) -> bool { self.decoded }

    pub(crate) fn has_codec_backing(&self) -> bool { !self.codec.terminal_is_empty() }

    pub(crate) fn ready_for_codec_close(&self) -> bool { self.image.is_some() && self.has_codec_backing() }

    pub(crate) fn close_codec_body(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        self.codec.step(body, effect)
    }

    pub(crate) fn dimensions(&self) -> Option<(u32, u32)> {
        if !self.decoded { return None; }
        self.image.as_ref().map(|image| (image.width, image.height))
    }

    pub(crate) fn take_decode_source(&mut self) -> Option<SharedUtf8> {
        (self.decoded && self.image.is_none() && self.source.original.has_owner())
            .then(|| std::mem::take(&mut self.source.original))
    }

    pub(crate) fn take_image(&mut self) -> Option<RasterImage> {
        if !self.decoded { return None; }
        self.image.take()
    }
}

fn transfer(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }

fn work_limit() -> ValueError { ValueError::literal(ValueRefusalKind::WorkLimit, "raster decoder movement exceeded original work") }

#[cfg(test)]
#[path = "🧪️tests/codec.rs"]
mod tests;
