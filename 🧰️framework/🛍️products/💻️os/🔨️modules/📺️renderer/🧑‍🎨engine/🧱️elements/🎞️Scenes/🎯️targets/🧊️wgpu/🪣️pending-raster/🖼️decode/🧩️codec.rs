//! 🧩️ First-party PNG and JPEG decode turns under the asset caller's original grant.

use super::{raster_data::RasterEncodedBytes, RasterDecodeMime};
use semio_framework_pixels::{jpeg_decoding::{JpegDecodeError, JpegDecodeInput, JpegDecodeJob}, png_decoding::{PngDecodeError, PngDecodeJob, PngDecodeLimits}, RasterImage};
use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::size_of;

const MAX_PIXELS: usize = 1024 * 1024 / 4;
const MAX_INPUT: usize = 2 * 1024 * 1024;
const MAX_MARKERS: usize = 65_536;
const JPEG_WORKING_BYTES: usize = 16 * 1024 * 1024;
const COPY_BYTES: usize = 4096;
const PNG_BIRTH_WORK: u64 = 256 * 4 + 9;
const JPEG_BIRTH_WORK: u64 = size_of::<JpegDecodeJob>() as u64;

#[derive(semio_framework_value::RetireOwned)]
enum DecodeJob {
    Png(PngDecodeJob<RasterEncodedBytes>),
    Jpeg(JpegDecodeJob),
}

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub(crate) struct RasterCodec {
    mime: RasterDecodeMime,
    input: ControlledRetirement<RasterEncodedBytes>,
    jpeg_input: Vec<u8>,
    job: Option<DecodeJob>,
}

impl RasterCodec {
    pub(crate) fn new(mime: RasterDecodeMime, bytes: RasterEncodedBytes) -> Self {
        Self { mime, input: ControlledRetirement::retain(bytes), jpeg_input: Vec::new(), job: None }
    }

    pub(crate) fn done(&self) -> bool {
        match &self.job {
            Some(DecodeJob::Png(job)) => job.progress().done,
            Some(DecodeJob::Jpeg(job)) => job.progress().done,
            None => false,
        }
    }

    fn input(&self) -> Result<&RasterEncodedBytes, ValueError> {
        self.input.original().ok_or_else(|| ValueError::invariant("encoded raster lost its original backing"))
    }

    pub(crate) fn next_demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
        match &self.job {
            Some(DecodeJob::Png(job)) => {
                let demand = RetirementDemand {
                    copy_bytes: job.next_copy_byte_demand().map_err(png_error)?,
                    capacity_bytes: job.next_capacity_byte_demand().map_err(png_error)?,
                    depth: job.next_depth_demand().map_err(png_error)?, ..Default::default()
                };
                Ok((demand, job.next_work_unit_demand().map_err(png_error)?))
            }
            Some(DecodeJob::Jpeg(job)) => {
                let demand = RetirementDemand {
                    copy_bytes: job.next_copy_byte_demand(), capacity_bytes: job.next_capacity_byte_demand(),
                    depth: job.next_depth_demand(), ..Default::default()
                };
                Ok((demand, job.next_work_unit_demand()))
            }
            None if self.mime == RasterDecodeMime::Png => Ok((PngDecodeJob::<RasterEncodedBytes>::paged_birth_demand(), PNG_BIRTH_WORK)),
            None if self.jpeg_input.capacity() == 0 => Ok((RetirementDemand {
                copy_bytes: size_of::<Vec<u8>>(), capacity_bytes: self.input()?.len(), depth: 1, ..Default::default()
            }, 1)),
            None if self.jpeg_input.len() < self.input()?.len() => {
                let fragment = self.input()?.contiguous_at(self.jpeg_input.len()).ok_or_else(|| ValueError::invariant("JPEG source lost its next page"))?;
                let count = fragment.len().min(COPY_BYTES);
                let demand = RetirementDemand { copy_bytes: count + size_of::<usize>(), depth: 1, ..Default::default() };
                Ok((demand, count as u64 + 1))
            }
            None => Ok((RetirementDemand { copy_bytes: size_of::<Option<DecodeJob>>() + size_of::<Vec<u8>>(), depth: 1, ..Default::default() }, JPEG_BIRTH_WORK))
        }
    }

    pub(crate) fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        let (demand, work) = self.next_demand()?;
        if !effect.funds(demand, work)? { return Ok(Default::default()); }
        match &mut self.job {
            Some(DecodeJob::Png(job)) => job.advance(effect).map(|(_, progress)| progress)
                .map_err(|error| png_error(error).with_retained_progress(job.last_turn_progress())),
            Some(DecodeJob::Jpeg(job)) => job.advance(effect).map(|(_, progress)| progress)
                .map_err(|error| jpeg_error(error).with_retained_progress(job.last_turn_progress())),
            None if self.mime == RasterDecodeMime::Png => {
                let limits = PngDecodeLimits { max_pixels: MAX_PIXELS, max_bytes: MAX_INPUT, max_chunks: MAX_MARKERS };
                let Some((job, progress)) = PngDecodeJob::admit_paged(&mut self.input, limits, effect).map_err(png_error)?
                    else { return Ok(Default::default()); };
                self.job = Some(DecodeJob::Png(job));
                Ok(progress)
            }
            None => self.advance_jpeg_admission(demand, work, effect),
        }
    }

    fn advance_jpeg_admission(&mut self, demand: RetirementDemand, work: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if !effect.performed(work)? { return Err(work_limit()); }
        let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        if self.jpeg_input.capacity() == 0 {
            if effect.actual().is_some() { return Err(ValueError::invariant("JPEG allocation marker is occupied")); }
            *effect.actual() = Some(0);
            let reserved = self.jpeg_input.try_reserve_exact(demand.capacity_bytes);
            let actual = self.jpeg_input.capacity();
            *effect.actual() = Some(actual);
            progress.retained_capacity_bytes = actual;
            if reserved.is_err() || actual > effect.grant().maximum_capacity_bytes {
                return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "JPEG input allocation refused").with_retained_progress(progress));
            }
        } else if self.jpeg_input.len() < self.input()?.len() {
            let at = self.jpeg_input.len();
            let fragment = self.input.original().and_then(|input| input.contiguous_at(at))
                .ok_or_else(|| ValueError::invariant("JPEG original fragment is unavailable"))?;
            self.jpeg_input.extend_from_slice(&fragment[..fragment.len().min(COPY_BYTES)]);
        } else {
            let input = JpegDecodeInput {
                data: std::mem::take(&mut self.jpeg_input), max_pixels: MAX_PIXELS, max_bytes: MAX_INPUT,
                max_segments: MAX_MARKERS, max_working_bytes: JPEG_WORKING_BYTES
            };
            match JpegDecodeJob::new(input) {
                Ok(job) => self.job = Some(DecodeJob::Jpeg(job)),
                Err((error, input)) => {
                    self.jpeg_input = input.data;
                    return Err(jpeg_error(error));
                }
            }
        }
        Ok(progress)
    }

    pub(crate) fn take_decoded(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RasterImage, RetainedCloneProgress)>, ValueError> {
        if !self.done() { return Ok(None); }
        let demand = RetirementDemand { copy_bytes: size_of::<RasterImage>(), depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? { return Ok(None); }
        match self.job.as_mut().unwrap() {
            DecodeJob::Png(job) => {
                if !effect.performed(1)? { return Err(work_limit()); }
                job.take_result(effect.grant()).map_err(png_error)
            }
            DecodeJob::Jpeg(job) => job.take_result(effect).map_err(jpeg_error),
        }
    }
}

fn work_limit() -> ValueError { ValueError::literal(ValueRefusalKind::WorkLimit, "raster decoder exceeded original work") }

fn png_error(error: PngDecodeError) -> ValueError {
    let kind = match error {
        PngDecodeError::WorkLimit => ValueRefusalKind::WorkLimit,
        PngDecodeError::AllocationFailed => ValueRefusalKind::AllocationFailed,
        _ => ValueRefusalKind::InvalidValue,
    };
    ValueError::literal(kind, "PNG raster decoder refused")
}

fn jpeg_error(error: JpegDecodeError) -> ValueError {
    let kind = if error == JpegDecodeError::WorkLimit { ValueRefusalKind::WorkLimit } else { ValueRefusalKind::InvalidValue };
    ValueError::literal(kind, "JPEG raster decoder refused")
}
