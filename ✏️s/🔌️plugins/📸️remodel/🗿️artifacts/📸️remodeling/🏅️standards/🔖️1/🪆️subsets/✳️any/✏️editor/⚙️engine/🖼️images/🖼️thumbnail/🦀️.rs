//! 🖼️ Bounded thumbnail preparation from decoded RGBA.
use super::{ImageError, ImageRgba8, MAX_STILL_PIXELS};
use semio_framework_pixels::png_encoding::PngRowEncoder;

pub use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::THUMBNAIL_RECIPE;
pub const THUMBNAIL_EDGE_MAX: u32 = 256;
pub const THUMBNAIL_BYTES_MAX: usize = 65_536;
pub const THUMBNAIL_PIXELS_PER_STEP: usize = 4_096;

/// 🖼️ Encoded image whose descriptor follows the sibling neutral schema.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thumbnail {
    pub recipe: &'static str,
    pub mime: &'static str,
    pub width: u32,
    pub height: u32,
    pub bytes: Vec<u8>,
}

/// 📋️ Wire-neutral metadata defined by the sibling JSON schema.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThumbnailDescriptor {
    pub recipe: &'static str,
    pub mime: &'static str,
    pub width: u32,
    pub height: u32,
    pub byte_length: usize,
}

impl Thumbnail {
    /// 📏️ Metadata for the encoded payload.
    pub fn descriptor(&self) -> ThumbnailDescriptor {
        ThumbnailDescriptor { recipe: self.recipe, mime: self.mime, width: self.width, height: self.height, byte_length: self.bytes.len() }
    }
}

/// ⏱️ Outcome of a preparation step.
pub enum ThumbnailProgress {
    Working,
    Complete(Thumbnail),
    Failed(ImageError),
}

#[derive(Clone, Copy, Default, semio_framework_value::RetireOwned)]
struct Cell { weighted_rgb: [u64; 3], alpha: u64, count: u64 }

/// 🧮️ Incremental box reduction. Dropping the job cancels it; encoding advances in bounded PNG blocks.
pub struct ThumbnailJob<'a> {
    source: std::borrow::Cow<'a, ImageRgba8>,
    width: u32,
    height: u32,
    cells: Vec<Cell>,
    pixels: Vec<u8>,
    read: usize,
    written: usize,
    reset: Option<usize>,
    encoder: Option<PngRowEncoder>,
    encoded: Vec<u8>,
    finished: bool,
}

impl<'a> ThumbnailJob<'a> {
    /// 📥️ Validates the raster before allocating bounded accumulators.
    pub fn new(source: &'a ImageRgba8) -> Result<Self, ImageError> {
        let (width, height) = Self::dimensions(source)?;
        Ok(Self::from_source(std::borrow::Cow::Borrowed(source), width, height, false))
    }

    /// 📦️ Moves a raster into a job, returning it unchanged if admission fails.
    pub fn owned(source: ImageRgba8) -> Result<ThumbnailJob<'static>, (ImageError, ImageRgba8)> {
        let (width, height) = match Self::dimensions(&source) {
            Ok(extent) => extent,
            Err(error) => return Err((error, source)),
        };
        Ok(ThumbnailJob::from_source(std::borrow::Cow::Owned(source), width, height, false))
    }

    fn dimensions(source: &ImageRgba8) -> Result<(u32, u32), ImageError> {
        let count = u64::from(source.width) * u64::from(source.height);
        if count == 0 || count > MAX_STILL_PIXELS || source.data.capacity() > MAX_STILL_PIXELS as usize * 4 || usize::try_from(count).ok().and_then(|n| n.checked_mul(4)) != Some(source.data.len()) {
            return Err(ImageError::Dimensions);
        }
        let longest = source.width.max(source.height);
        let width = ((u64::from(source.width) * u64::from(THUMBNAIL_EDGE_MAX)) / u64::from(longest)).clamp(1, u64::from(source.width)) as u32;
        let height = ((u64::from(source.height) * u64::from(THUMBNAIL_EDGE_MAX)) / u64::from(longest)).clamp(1, u64::from(source.height)) as u32;
        Ok((width, height))
    }

    fn from_source(source: std::borrow::Cow<'a, ImageRgba8>, width: u32, height: u32, deferred: bool) -> Self {
        let cells = if deferred { Vec::new() } else { vec![Cell::default(); width as usize * height as usize] };
        Self { source, width, height, cells, pixels: Vec::new(), read: 0, written: 0, reset: None, encoder: None, encoded: Vec::new(), finished: false }
    }

    fn owned_deferred(source: ImageRgba8) -> Result<ThumbnailJob<'static>, (ImageError, ImageRgba8)> {
        let (width, height) = match Self::dimensions(&source) {
            Ok(extent) => extent,
            Err(error) => return Err((error, source)),
        };
        Ok(ThumbnailJob::from_source(std::borrow::Cow::Owned(source), width, height, true))
    }

    /// 📊️ Source pixels processed in the current size attempt.
    pub fn processed_pixels(&self) -> usize { self.read }

    /// ⏭️ Processes at most the budgeted source or output pixels; PNG encoding advances one bounded block per step.
    pub fn advance(&mut self, budget: usize) -> ThumbnailProgress {
        if self.finished { return ThumbnailProgress::Failed(ImageError::Encode("thumbnail job already finished".into())); }
        let budget = budget.min(THUMBNAIL_PIXELS_PER_STEP);
        if budget == 0 { return ThumbnailProgress::Working; }
        if let Some(start) = self.reset {
            let end = start.saturating_add(budget).min(self.cells.len());
            self.cells[start..end].fill(Cell::default());
            self.reset = (end < self.cells.len()).then_some(end);
            return ThumbnailProgress::Working;
        }
        let count = self.source.data.len() / 4;
        if self.read < count {
            let end = self.read.saturating_add(budget).min(count);
            for index in self.read..end {
                let x = index % self.source.width as usize;
                let y = index / self.source.width as usize;
                let column = x * self.width as usize / self.source.width as usize;
                let row = y * self.height as usize / self.source.height as usize;
                let cell = &mut self.cells[row * self.width as usize + column];
                let [red, green, blue, alpha]: [u8; 4] = self.source.data[index * 4..index * 4 + 4].try_into().expect("validated RGBA pixels");
                let alpha = u64::from(alpha);
                for (sum, channel) in cell.weighted_rgb.iter_mut().zip([red, green, blue]) { *sum += u64::from(channel) * alpha; }
                cell.alpha += alpha;
                cell.count += 1;
            }
            self.read = end;
            return ThumbnailProgress::Working;
        }
        if self.written < self.cells.len() {
            let end = self.written.saturating_add(budget).min(self.cells.len());
            for cell in &self.cells[self.written..end] {
                let rgb = cell.weighted_rgb.map(|sum| ((sum + cell.alpha / 2) / cell.alpha.max(1)) as u8);
                self.pixels.extend([rgb[0], rgb[1], rgb[2], ((cell.alpha + cell.count / 2) / cell.count) as u8]);
            }
            self.written = end;
            return ThumbnailProgress::Working;
        }
        if self.encoder.is_none() {
            match PngRowEncoder::new(self.width, self.height) {
                Ok(encoder) => self.encoder = Some(encoder),
                Err(error) => { self.finished = true; return ThumbnailProgress::Failed(ImageError::Encode(error.to_string())); }
            }
            if self.encoded.capacity() == 0 { self.encoded = Vec::with_capacity(THUMBNAIL_BYTES_MAX + PngRowEncoder::MAXIMUM_APPEND_BYTES); }
        }
        let encoder = self.encoder.as_mut().expect("encoder initialized");
        if let Err(error) = encoder.encode(&self.pixels, 0, &mut self.encoded) {
            self.finished = true;
            return ThumbnailProgress::Failed(ImageError::Encode(error.to_string()));
        }
        if self.encoded.len() > THUMBNAIL_BYTES_MAX {
            if self.width == 1 && self.height == 1 {
                self.finished = true;
                return ThumbnailProgress::Failed(ImageError::Encode("thumbnail exceeds its byte limit".into()));
            }
            self.width = (self.width / 2).max(1);
            self.height = (self.height / 2).max(1);
            self.cells.truncate(self.width as usize * self.height as usize);
            self.reset = Some(0);
            self.pixels.clear();
            self.encoded.clear();
            self.encoder = None;
            self.read = 0;
            self.written = 0;
            return ThumbnailProgress::Working;
        }
        if !encoder.done() { return ThumbnailProgress::Working; }
        self.finished = true;
        ThumbnailProgress::Complete(Thumbnail { recipe: THUMBNAIL_RECIPE, mime: "image/png", width: self.width, height: self.height, bytes: std::mem::take(&mut self.encoded) })
    }
}

/// 🧳️ An imported photo and thumbnail that are ready to be committed together.
pub struct PreparedPhotoThumbnail {
    pub photo: super::PreparedPhoto,
    pub thumbnail: Thumbnail,
}

/// ⏱️ Progress while deriving a thumbnail from prepared photo pixels.
pub enum PhotoThumbnailProgress {
    Working,
    NeedsAccumulators,
    NeedsPixels,
    NeedsPngOutput,
    Complete(PreparedPhotoThumbnail),
    Failed(ImageError),
}

/// 🧺️ Photo and thumbnail workspace after it enters controlled retirement.
#[derive(semio_framework_value::RetireOwned)]
pub struct PhotoThumbnailRetirement {
    photo: Option<super::PreparedPhoto>,
    source: ImageRgba8,
    cells: Vec<Cell>,
    pixels: Vec<u8>,
    encoder: Option<super::OpaqueOwner<PngRowEncoder>>,
    encoded: Vec<u8>,
}

/// 🧺️ Completed photo and thumbnail payloads under controlled retirement.
#[derive(semio_framework_value::RetireOwned)]
pub struct PhotoThumbnailOutputRetirement {
    photo: super::PreparedPhoto,
    bytes: Vec<u8>,
}

fn photo_capacity(photo: &super::PreparedPhoto) -> usize {
    photo.bytes.capacity().saturating_add(photo.mime.capacity()).saturating_add(photo.camera_name.as_ref().map_or(0, String::capacity))
}

impl PreparedPhotoThumbnail {
    /// 📦️ Heap capacity transferred to this completed output.
    pub fn retained_capacity_bytes(&self) -> usize {
        photo_capacity(&self.photo).saturating_add(self.thumbnail.bytes.capacity())
    }

    /// ♻️ Returns both unpublished payloads to controlled retirement.
    pub fn into_retirement(self) -> Result<semio_framework_value::retirement::controlled::ControlledRetirement<PhotoThumbnailOutputRetirement>, (semio_framework_value::ValueError, PhotoThumbnailOutputRetirement)> {
        semio_framework_value::retirement::controlled::ControlledRetirement::new(PhotoThumbnailOutputRetirement { photo: self.photo, bytes: self.thumbnail.bytes })
    }
}

fn buffer_birth_demand<T>(buffer: &Vec<T>, count: usize) -> semio_framework_value::RetirementDemand {
    semio_framework_value::RetirementDemand { capacity_bytes: if buffer.capacity() >= count { 0 } else { count * std::mem::size_of::<T>() }, depth: 1, ..Default::default() }
}

fn fund_buffer<T>(buffer: &mut Vec<T>, count: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
    use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, ValueError, ValueRefusalKind};
    if buffer.capacity() >= count { return Ok(RetainedCloneStep::Complete(Default::default())); }
    if buffer.capacity() != 0 { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "thumbnail buffer would require reallocation")); }
    let demand = buffer_birth_demand(buffer, count);
    if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
    if effect.actual().is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "thumbnail allocation marker is occupied")); }
    if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "thumbnail allocation work refused")); }
    *effect.actual() = Some(0);
    buffer.try_reserve_exact(count).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "thumbnail buffer allocation refused").with_retained_progress(RetainedCloneProgress { copied_items: 1, ..Default::default() }))?;
    let actual = buffer.capacity() * std::mem::size_of::<T>();
    *effect.actual() = Some(actual);
    let progress = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: actual, ..Default::default() };
    if actual > effect.grant().maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "thumbnail buffer exceeded its grant").with_retained_progress(progress)); }
    Ok(RetainedCloneStep::Complete(progress))
}

/// 📥️ Holds a prepared still and moves its raster through cancellable thumbnail steps.
pub struct PhotoThumbnailJob {
    photo: Option<super::PreparedPhoto>,
    thumbnail: ThumbnailJob<'static>,
}

impl PhotoThumbnailJob {
    /// 📐️ Rejects mismatched prepared image and raster dimensions.
    pub fn new(photo: super::PreparedPhoto, raster: ImageRgba8) -> Result<Self, (ImageError, super::PreparedPhoto, ImageRgba8)> {
        if (photo.width, photo.height) != (raster.width, raster.height) || photo.bytes.len() > super::MAX_JPEG_COMPRESSED_BYTES || photo.bytes.capacity() > super::MAX_JPEG_COMPRESSED_BYTES * 2 || photo.mime.capacity() > 64 || photo.camera_name.as_ref().is_some_and(|name| name.capacity() > 1024) { return Err((ImageError::Dimensions, photo, raster)); }
        let thumbnail = match ThumbnailJob::owned_deferred(raster) {
            Ok(thumbnail) => thumbnail,
            Err((error, raster)) => return Err((error, photo, raster)),
        };
        Ok(Self { photo: Some(photo), thumbnail })
    }

    /// 📊️ Source pixels processed in the current size attempt.
    pub fn processed_pixels(&self) -> usize { self.thumbnail.processed_pixels() }

    /// 📊️ Accumulator cells initialized in bounded steps.
    pub fn initialized_accumulator_cells(&self) -> usize { self.thumbnail.cells.len() }

    /// 📏️ Capacity needed for the uninitialized accumulator backing.
    pub fn accumulator_birth_demand(&self) -> semio_framework_value::RetirementDemand {
        buffer_birth_demand(&self.thumbnail.cells, self.thumbnail.width as usize * self.thumbnail.height as usize)
    }

    /// 🧾️ Reserves accumulator backing under the original allocation effect.
    pub fn fund_accumulators(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
        if self.thumbnail.finished { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "thumbnail stage is finished")); }
        let count = self.thumbnail.width as usize * self.thumbnail.height as usize;
        let result = fund_buffer(&mut self.thumbnail.cells, count, effect);
        if result.is_err() { self.thumbnail.finished = true; }
        result
    }

    /// 📏️ Capacity needed for the RGBA intermediate backing.
    pub fn pixel_birth_demand(&self) -> semio_framework_value::RetirementDemand {
        buffer_birth_demand(&self.thumbnail.pixels, self.thumbnail.width as usize * self.thumbnail.height as usize * 4)
    }

    /// 🧾️ Reserves pixel backing under the original allocation effect.
    pub fn fund_pixels(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
        if self.thumbnail.finished { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "thumbnail stage is finished")); }
        let count = self.thumbnail.width as usize * self.thumbnail.height as usize * 4;
        let result = fund_buffer(&mut self.thumbnail.pixels, count, effect);
        if result.is_err() { self.thumbnail.finished = true; }
        result
    }

    /// 📏️ Capacity needed to reserve the PNG output without replacing an existing buffer.
    pub fn png_output_birth_demand(&self) -> semio_framework_value::RetirementDemand {
        buffer_birth_demand(&self.thumbnail.encoded, THUMBNAIL_BYTES_MAX + PngRowEncoder::MAXIMUM_APPEND_BYTES)
    }

    /// 🧾️ Reserves the retained PNG output only when the original effect funds its full capacity.
    pub fn fund_png_output(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
        if self.thumbnail.finished { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "thumbnail stage is finished")); }
        let result = fund_buffer(&mut self.thumbnail.encoded, THUMBNAIL_BYTES_MAX + PngRowEncoder::MAXIMUM_APPEND_BYTES, effect);
        if result.is_err() { self.thumbnail.finished = true; }
        result
    }

    /// 📦️ Heap capacity currently owned by this stage, excluding any completed output already transferred.
    pub fn retained_capacity_bytes(&self) -> usize {
        let photo = self.photo.as_ref().map_or(0, photo_capacity);
        let job = &self.thumbnail;
        photo.saturating_add(job.source.data.capacity()).saturating_add(job.cells.capacity().saturating_mul(std::mem::size_of::<Cell>())).saturating_add(job.pixels.capacity()).saturating_add(job.encoded.capacity())
    }

    /// ♻️ Moves all retained workspace into a grant-driven close frontier.
    pub fn into_retirement(self) -> Result<semio_framework_value::retirement::controlled::ControlledRetirement<PhotoThumbnailRetirement>, (semio_framework_value::ValueError, PhotoThumbnailRetirement)> {
        let ThumbnailJob { source, cells, pixels, encoder, encoded, .. } = self.thumbnail;
        let std::borrow::Cow::Owned(source) = source else { unreachable!("photo thumbnail job owns its source") };
        let owner = PhotoThumbnailRetirement { photo: self.photo, source, cells, pixels, encoder: encoder.map(super::OpaqueOwner), encoded };
        semio_framework_value::retirement::controlled::ControlledRetirement::new(owner)
    }

    /// 📏️ Quotes the next allocation-free raster turn, or none while a buffer or encoder turn is required.
    pub fn raster_step_demand(&self, budget: usize) -> Option<(semio_framework_value::RetirementDemand, u64)> {
        let job = &self.thumbnail;
        let budget = budget.min(THUMBNAIL_PIXELS_PER_STEP);
        if budget == 0 || job.finished { return None; }
        let cells = job.width as usize * job.height as usize;
        if job.cells.capacity() < cells { return None; }
        let (items, bytes_per_item) = if job.cells.len() < cells {
            ((cells - job.cells.len()).min(budget), std::mem::size_of::<Cell>())
        } else if let Some(start) = job.reset {
            ((job.cells.len() - start).min(budget), std::mem::size_of::<Cell>())
        } else if job.read < job.source.data.len() / 4 {
            ((job.source.data.len() / 4 - job.read).min(budget), 4)
        } else if job.pixels.capacity() < cells * 4 {
            return None;
        } else if job.written < job.cells.len() {
            ((job.cells.len() - job.written).min(budget), 4)
        } else {
            return None;
        };
        Some((semio_framework_value::RetirementDemand { copy_bytes: items * bytes_per_item, depth: 1, ..Default::default() }, items as u64))
    }

    /// 🧾️ Advances one raster turn only after its original work and copy grant admits it.
    pub fn advance_raster_with_effect(&mut self, budget: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_value::RetainedCloneStep>, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, ValueError, ValueRefusalKind};
        let Some((demand, units)) = self.raster_step_demand(budget) else { return Ok(None) };
        if !effect.funds(demand, units)? { return Ok(Some(RetainedCloneStep::Progress(Default::default()))); }
        if !effect.performed(units)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "thumbnail raster work refused")); }
        if !matches!(self.advance(budget), PhotoThumbnailProgress::Working) {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "thumbnail raster phase changed").with_retained_progress(RetainedCloneProgress { copied_items: 1, ..Default::default() }));
        }
        Ok(Some(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// 📏️ Quotes one PNG block, including its final block and an oversize retry.
    pub fn png_step_demand(&self) -> Option<(semio_framework_value::RetirementDemand, u64)> {
        let job = &self.thumbnail;
        if job.finished || job.reset.is_some() || job.cells.len() != job.width as usize * job.height as usize || job.read != job.source.data.len() / 4 || job.written != job.cells.len() || job.encoded.capacity() < THUMBNAIL_BYTES_MAX + PngRowEncoder::MAXIMUM_APPEND_BYTES { return None; }
        let total = (u64::from(job.width) * 4 + 1) * u64::from(job.height);
        let completed = job.encoder.as_ref().map_or(0, |encoder| encoder.progress().0);
        let remaining = total.checked_sub(completed)?;
        if remaining == 0 { return None; }
        Some((semio_framework_value::RetirementDemand { copy_bytes: PngRowEncoder::MAXIMUM_APPEND_BYTES, depth: 1, ..Default::default() }, remaining.min(4096)))
    }

    /// 🧾️ Encodes a funded block; oversized output restarts at half dimensions.
    pub fn advance_png_with_effect(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_value::RetainedCloneStep>, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, ValueError, ValueRefusalKind};
        let Some((demand, units)) = self.png_step_demand() else { return Ok(None) };
        if !effect.funds(demand, units)? { return Ok(Some(RetainedCloneStep::Progress(Default::default()))); }
        if !effect.performed(units)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "thumbnail PNG work refused")); }
        let job = &mut self.thumbnail;
        if job.encoder.is_none() {
            job.encoder = Some(PngRowEncoder::new(job.width, job.height).map_err(|_| ValueError::literal(ValueRefusalKind::InvalidValue, "thumbnail PNG extent refused").with_retained_progress(RetainedCloneProgress { copied_items: 1, ..Default::default() }))?);
        }
        let before = job.encoded.len();
        let result = job.encoder.as_mut().expect("PNG encoder initialized").encode(&job.pixels, 0, &mut job.encoded);
        let copied = job.encoded.len() - before;
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() };
        if !matches!(result, Ok(count) if count == units as usize) {
            job.finished = true;
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "thumbnail PNG block failed").with_retained_progress(progress));
        }
        if job.encoded.len() > THUMBNAIL_BYTES_MAX {
            if job.width == 1 && job.height == 1 {
                job.finished = true;
                return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "thumbnail exceeds its byte limit").with_retained_progress(progress));
            }
            job.width = (job.width / 2).max(1);
            job.height = (job.height / 2).max(1);
            job.cells.truncate(job.width as usize * job.height as usize);
            job.reset = Some(0);
            job.pixels.clear();
            job.encoded.clear();
            job.encoder = None;
            job.read = 0;
            job.written = 0;
            return Ok(Some(RetainedCloneStep::Progress(progress)));
        }
        Ok(Some(if job.encoder.as_ref().expect("PNG encoder initialized").done() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) }))
    }

    /// 📏️ Quotes the fixed-size move of the completed payload.
    pub fn output_transfer_demand(&self) -> Option<(semio_framework_value::RetirementDemand, u64)> {
        if self.thumbnail.finished || !self.thumbnail.encoder.as_ref().is_some_and(PngRowEncoder::done) || self.photo.is_none() { return None; }
        Some((semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<PreparedPhotoThumbnail>(), depth: 1, ..Default::default() }, 1))
    }

    /// 📤️ Transfers a complete bounded result while the caller retains this stage for controlled close.
    pub fn take_output_with_effect(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<(PreparedPhotoThumbnail, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
        let Some((demand, units)) = self.output_transfer_demand() else { return Ok(None) };
        if !effect.funds(demand, units)? { return Ok(None); }
        if !effect.performed(units)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "thumbnail transfer work refused")); }
        let copied = demand.copy_bytes;
        let job = &mut self.thumbnail;
        job.finished = true;
        let thumbnail = Thumbnail { recipe: THUMBNAIL_RECIPE, mime: "image/png", width: job.width, height: job.height, bytes: std::mem::take(&mut job.encoded) };
        let photo = self.photo.take().expect("photo checked");
        Ok(Some((PreparedPhotoThumbnail { photo, thumbnail }, RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() })))
    }

    /// ⏭️ Advances one bounded step without publishing either asset.
    pub fn advance(&mut self, budget: usize) -> PhotoThumbnailProgress {
        if budget > 0 && !self.thumbnail.finished {
            let count = self.thumbnail.width as usize * self.thumbnail.height as usize;
            if self.thumbnail.cells.capacity() < count { return PhotoThumbnailProgress::NeedsAccumulators; }
            if self.thumbnail.cells.len() < count {
                let end = self.thumbnail.cells.len().saturating_add(budget.min(THUMBNAIL_PIXELS_PER_STEP)).min(count);
                self.thumbnail.cells.resize(end, Cell::default());
                return PhotoThumbnailProgress::Working;
            }
            if self.thumbnail.read == self.thumbnail.source.data.len() / 4 && self.thumbnail.pixels.capacity() < count * 4 { return PhotoThumbnailProgress::NeedsPixels; }
            if self.thumbnail.read == self.thumbnail.source.data.len() / 4 && self.thumbnail.written == self.thumbnail.cells.len() && self.thumbnail.encoded.capacity() == 0 { return PhotoThumbnailProgress::NeedsPngOutput; }
        }
        match self.thumbnail.advance(budget) {
            ThumbnailProgress::Working => PhotoThumbnailProgress::Working,
            ThumbnailProgress::Failed(error) => PhotoThumbnailProgress::Failed(error),
            ThumbnailProgress::Complete(thumbnail) => match self.photo.take() {
                Some(photo) => PhotoThumbnailProgress::Complete(PreparedPhotoThumbnail { photo, thumbnail }),
                None => PhotoThumbnailProgress::Failed(ImageError::Encode("photo thumbnail job already finished".into())),
            },
        }
    }
}

