//! 🧵️ One closeable leaf-to-preview preparation owner.
use super::{ByteBuffer, OriginalPagedSource, original_decode::OriginalPreviewDecode, original_reduce::OriginalPreviewReduction, original_png::OriginalPreviewPng};
use semio_framework_pixels::{PagedRaster, RasterImage, image_decoding::{EncodedOrientationCursor, ImageDecodeError, PagedImageDecodeJob, PagedImageLimits, PagedRasterFormat}};
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, retirement::controlled::ControlledRetirement};
use std::mem::size_of;

const MAXIMUM_ORIENTATION_READS: usize = 4096;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Source, Decode, Reduce, Png, Done }

#[derive(Clone, Copy)]
enum CloseTarget { Source, DecoderDonor, Decoder, Raster, Reduced, PngSource, PngBytes, RejectedRaster, RejectedImage }

/// 🧳️ Holds all intermediate original owners until the caller closes them under retained grants.
pub struct OriginalPreviewJob {
    source: OriginalPagedSource,
    decode: Option<OriginalPreviewDecode>,
    reduce: Option<OriginalPreviewReduction>,
    png: Option<OriginalPreviewPng>,
    rejected_raster: Option<ControlledRetirement<PagedRaster>>,
    rejected_image: Option<ControlledRetirement<RasterImage>>,
    format: PagedRasterFormat,
    limits: PagedImageLimits,
    orientation: EncodedOrientationCursor,
    orientation_reads: usize,
    edge: u32,
    phase: Phase,
    closing: bool,
    failed: bool,
}

impl OriginalPreviewJob {
    /// 🌱️ Binds one immutable leaf collection; its snapshot and identity must remain pinned.
    pub fn new(source: &[ByteBuffer], format: PagedRasterFormat, limits: PagedImageLimits, edge: u32) -> Self {
        Self { source: OriginalPagedSource::new(source, limits.max_bytes), decode: None, reduce: None, png: None, rejected_raster: None, rejected_image: None, format, limits, orientation: EncodedOrientationCursor::default(), orientation_reads: 0, edge, phase: Phase::Source, closing: false, failed: false }
    }

    fn invalid() -> ValueError { ValueError::invariant("preview preparation state is inconsistent") }
    fn decoder_error(error: ImageDecodeError) -> ValueError {
        let kind = match error {
            ImageDecodeError::Invalid(_) | ImageDecodeError::UnsupportedMime | ImageDecodeError::Incomplete => ValueRefusalKind::InvalidValue,
            ImageDecodeError::Cancelled => ValueRefusalKind::Canceled,
            ImageDecodeError::WorkLimit => ValueRefusalKind::WorkLimit,
            ImageDecodeError::AllocationFailed => ValueRefusalKind::AllocationFailed,
        };
        ValueError::literal(kind, "preview original image decode refused")
    }
    fn transition(mut demand: RetirementDemand, work: u64, bytes: usize) -> Result<(RetirementDemand, u64), ValueError> {
        demand.copy_bytes = demand.copy_bytes.checked_add(bytes).ok_or_else(Self::invalid)?;
        Ok((demand, work.checked_add(1).ok_or_else(Self::invalid)?))
    }
    fn nested(effect: &RetainedAllocationEffect<'_>, bytes: usize) -> RetainedCloneGrant {
        RetainedCloneGrant { maximum_copy_bytes: effect.grant().maximum_copy_bytes - bytes, ..effect.grant() }
    }

    /// 📊️ Names the active stage and progress; zero total denotes an unknown total.
    pub fn progress(&self) -> (&'static str, usize, usize) {
        match self.phase {
            Phase::Source if self.source.progress().1 && self.orientation_read().is_some() => ("orientation", self.orientation_reads, 0),
            Phase::Source => { let (bytes, _) = self.source.progress(); ("source", bytes, 0) }
            Phase::Decode => ("decode", 0, 0),
            Phase::Reduce => { let (done, total) = self.reduce.as_ref().map_or((0, 0), OriginalPreviewReduction::progress); ("reduce", done, total) }
            Phase::Png | Phase::Done => { let (done, total) = self.png.as_ref().map_or((0, 0), OriginalPreviewPng::progress); ("png", done as usize, total as usize) }
        }
    }

    /// ✅️ Reports a complete bounded PNG awaiting transfer.
    pub fn is_ready(&self) -> bool { !self.closing && !self.failed && self.phase == Phase::Png && self.png.as_ref().is_some_and(OriginalPreviewPng::is_ready) }

    fn orientation_read(&self) -> Option<(usize, usize)> {
        if self.orientation_reads < MAXIMUM_ORIENTATION_READS { self.orientation.next_read() } else { None }
    }

    fn orientation_demand(&self, offset: usize, count: usize) -> Result<(RetirementDemand, u64), ValueError> {
        let pages = self.source.completed_pages().ok_or_else(Self::invalid)?;
        let mut demand = RetirementDemand { copy_bytes: size_of::<EncodedOrientationCursor>() + size_of::<usize>(), depth: 1, ..Default::default() };
        let mut work = 1u64;
        if let Some(end) = offset.checked_add(count).filter(|end| *end <= pages.len()) {
            for index in offset..end {
                demand.depth = demand.depth.max(pages.byte_read_depth(index)?);
                work = work.checked_add(pages.retained_bytes().get_source_work_demand(index).map_err(ValueError::from)?).ok_or_else(Self::invalid)?;
            }
        }
        Ok((demand, work))
    }

    /// 📐️ Quotes the next selected stage operation or ownership handoff.
    pub fn demand(&self, source: &[ByteBuffer]) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        if self.closing || self.failed || self.phase == Phase::Done || self.is_ready() { return Ok(None); }
        match self.phase {
            Phase::Source if self.source.progress().1 => {
                if let Some((offset, count)) = self.orientation_read() {
                    return self.orientation_demand(offset, count).map(Some);
                }
                if self.orientation.result().is_none() {
                    return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "photo orientation metadata exceeds the preview scan limit"));
                }
                self.source.donor_demand().map(|(d, w)| Self::transition(d, w, size_of::<Option<OriginalPreviewDecode>>())).transpose()
            },
            Phase::Source => self.source.demand(source),
            Phase::Decode => {
                let child = self.decode.as_ref().ok_or_else(Self::invalid)?;
                if child.is_ready() { child.result_demand().map(|(d, w)| Self::transition(d, w, size_of::<Option<OriginalPreviewReduction>>() + size_of::<Option<ControlledRetirement<PagedRaster>>>())).transpose() }
                else { child.demand().map_err(Self::decoder_error) }
            }
            Phase::Reduce => {
                let child = self.reduce.as_ref().ok_or_else(Self::invalid)?;
                if child.is_ready() { child.result_demand().map(|(d, w)| Self::transition(d, w, size_of::<Option<OriginalPreviewPng>>() + size_of::<Option<ControlledRetirement<RasterImage>>>())).transpose() }
                else { child.demand() }
            }
            Phase::Png => self.png.as_ref().ok_or_else(Self::invalid)?.demand(),
            Phase::Done => Ok(None),
        }
    }

    /// 🪜️ Runs one funded bounded stage operation and retains all unpublished owners.
    pub fn advance(&mut self, source: &[ByteBuffer], effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.failed { return Err(Self::invalid()); }
        let result = self.advance_inner(source, effect);
        if result.is_err() { self.failed = true; }
        result
    }

    fn advance_inner(&mut self, source: &[ByteBuffer], effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let Some((demand, work)) = self.demand(source)? else { return Ok(None) };
        if !effect.funds(demand, work)? { return Ok(None); }
        match self.phase {
            Phase::Source if self.source.progress().1 => {
                if let Some((offset, count)) = self.orientation_read() {
                    if !effect.performed(work)? { return Err(Self::invalid()); }
                    let pages = self.source.completed_pages().ok_or_else(Self::invalid)?;
                    let mut bytes = [0; EncodedOrientationCursor::MAXIMUM_READ_BYTES];
                    let read = if let Some(end) = offset.checked_add(count).filter(|end| *end <= pages.len()) {
                        for (target, index) in bytes.iter_mut().zip(offset..end) {
                            *target = *pages.retained_bytes().get(index).ok_or_else(Self::invalid)?;
                        }
                        &bytes[..count]
                    } else { &[] };
                    self.orientation.supply(read, pages.len());
                    self.orientation_reads += 1;
                    return Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
                }
                let extra = size_of::<Option<OriginalPreviewDecode>>();
                if !effect.performed(1)? { return Err(Self::invalid()); }
                let grant = Self::nested(effect, extra);
                let Some((donor, mut receipt)) = self.source.take_complete_donor(&mut effect.nested(grant))? else { return Ok(None) };
                self.decode = Some(OriginalPreviewDecode::new(donor, self.format, self.limits));
                self.phase = Phase::Decode;
                receipt.copied_bytes += extra;
                Ok(Some(receipt))
            }
            Phase::Source => self.source.advance(source, effect),
            Phase::Decode => {
                let child = self.decode.as_mut().ok_or_else(Self::invalid)?;
                if !child.is_ready() {
                    return child.advance(effect).map_err(|error| Self::decoder_error(error).with_retained_progress(child.last_turn_progress()));
                }
                let extra = size_of::<Option<OriginalPreviewReduction>>() + size_of::<Option<ControlledRetirement<PagedRaster>>>();
                if !effect.performed(1)? { return Err(Self::invalid()); }
                let grant = Self::nested(effect, extra);
                let Some((raster, mut receipt)) = child.take_result(&mut effect.nested(grant)).map_err(Self::decoder_error)? else { return Ok(None) };
                let donor = ControlledRetirement::retain(raster);
                receipt.copied_bytes += extra;
                match OriginalPreviewReduction::new(donor, self.orientation.result().unwrap_or_default(), self.edge) {
                    Ok(reduce) => { self.reduce = Some(reduce); self.phase = Phase::Reduce; Ok(Some(receipt)) }
                    Err((error, donor)) => { self.rejected_raster = Some(donor); Err(error.with_retained_progress(receipt)) }
                }
            }
            Phase::Reduce => {
                let child = self.reduce.as_mut().ok_or_else(Self::invalid)?;
                if !child.is_ready() { return child.advance(effect); }
                let extra = size_of::<Option<OriginalPreviewPng>>() + size_of::<Option<ControlledRetirement<RasterImage>>>();
                if !effect.performed(1)? { return Err(Self::invalid()); }
                let grant = Self::nested(effect, extra);
                let Some((image, mut receipt)) = child.take_result(&mut effect.nested(grant))? else { return Ok(None) };
                let donor = ControlledRetirement::retain(image);
                receipt.copied_bytes += extra;
                match OriginalPreviewPng::new(donor) {
                    Ok(png) => { self.png = Some(png); self.phase = Phase::Png; Ok(Some(receipt)) }
                    Err((error, donor)) => { self.rejected_image = Some(donor); Err(error.with_retained_progress(receipt)) }
                }
            }
            Phase::Png => self.png.as_mut().ok_or_else(Self::invalid)?.advance(effect),
            Phase::Done => Ok(None),
        }
    }

    /// 📏️ Quotes the completed PNG ownership move.
    pub fn result_demand(&self) -> Option<(RetirementDemand, u64)> { if self.is_ready() { self.png.as_ref()?.result_demand() } else { None } }

    /// 📤️ Transfers only a complete bounded PNG and retains the remaining owners for close.
    pub fn take_result(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Vec<u8>, RetainedCloneProgress)>, ValueError> {
        if !self.is_ready() { return Ok(None); }
        let result = self.png.as_mut().ok_or_else(Self::invalid)?.take_result(effect)?;
        if result.is_some() { self.phase = Phase::Done; }
        Ok(result)
    }

    fn close_target(&self) -> Option<CloseTarget> {
        if let Some(png) = &self.png { let (a, b) = png.owners(); if !b.terminal_is_empty() { return Some(CloseTarget::PngBytes); } if !a.terminal_is_empty() { return Some(CloseTarget::PngSource); } }
        if let Some(reduce) = &self.reduce { let (a, b) = reduce.owners(); if !b.terminal_is_empty() { return Some(CloseTarget::Reduced); } if !a.terminal_is_empty() { return Some(CloseTarget::Raster); } }
        if let Some(decode) = &self.decode { let (a, b) = decode.owners(); if !b.terminal_is_empty() { return Some(CloseTarget::Decoder); } if !a.terminal_is_empty() { return Some(CloseTarget::DecoderDonor); } }
        if self.rejected_image.as_ref().is_some_and(|o| !o.terminal_is_empty()) { return Some(CloseTarget::RejectedImage); }
        if self.rejected_raster.as_ref().is_some_and(|o| !o.terminal_is_empty()) { return Some(CloseTarget::RejectedRaster); }
        if !self.source.pages.terminal_is_empty() { return Some(CloseTarget::Source); }
        None
    }
    fn quote_close<T: semio_framework_value::RetireOwned>(owner: &ControlledRetirement<T>, body: usize) -> Result<(RetirementDemand, u64), ValueError> { Ok((owner.next_demand(body)?, owner.next_computational_work(body)?)) }

    /// 📐️ Quotes the next actual original-owner close turn.
    pub fn close_demand(&self, body: usize) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        let Some(target) = self.close_target() else { return Ok(None) };
        let quote = match target {
            CloseTarget::Source => Self::quote_close(&self.source.pages, body),
            CloseTarget::DecoderDonor => Self::quote_close(self.decode.as_ref().unwrap().owners().0, body),
            CloseTarget::Decoder => Self::quote_close(self.decode.as_ref().unwrap().owners().1, body),
            CloseTarget::Raster => Self::quote_close(self.reduce.as_ref().unwrap().owners().0, body),
            CloseTarget::Reduced => Self::quote_close(self.reduce.as_ref().unwrap().owners().1, body),
            CloseTarget::PngSource => Self::quote_close(self.png.as_ref().unwrap().owners().0, body),
            CloseTarget::PngBytes => Self::quote_close(self.png.as_ref().unwrap().owners().1, body),
            CloseTarget::RejectedRaster => Self::quote_close(self.rejected_raster.as_ref().unwrap(), body),
            CloseTarget::RejectedImage => Self::quote_close(self.rejected_image.as_ref().unwrap(), body),
        }?;
        Ok(Some(quote))
    }

    /// ♻️ Closes the selected owner under the caller's original effect and forbids further preparation.
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Option<OriginalRetirementPoll> {
        self.closing = true;
        Some(match self.close_target()? {
            CloseTarget::Source => self.source.pages.step(body, effect),
            CloseTarget::DecoderDonor => self.decode.as_mut()?.owners_mut().0.step(body, effect),
            CloseTarget::Decoder => self.decode.as_mut()?.owners_mut().1.step(body, effect),
            CloseTarget::Raster => self.reduce.as_mut()?.owners_mut().0.step(body, effect),
            CloseTarget::Reduced => self.reduce.as_mut()?.owners_mut().1.step(body, effect),
            CloseTarget::PngSource => self.png.as_mut()?.owners_mut().0.step(body, effect),
            CloseTarget::PngBytes => self.png.as_mut()?.owners_mut().1.step(body, effect),
            CloseTarget::RejectedRaster => self.rejected_raster.as_mut()?.step(body, effect),
            CloseTarget::RejectedImage => self.rejected_image.as_mut()?.step(body, effect),
        })
    }
}
