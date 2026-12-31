//! 🔻️ Funded alpha-aware box reduction of an owned paged raster.
use semio_framework_pixels::{Orientation, PagedRaster, RasterImage};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, retirement::controlled::ControlledRetirement};
use std::mem::size_of;

type RasterDonor = ControlledRetirement<PagedRaster>;
type PreviewDonor = ControlledRetirement<RasterImage>;

/// 🧮️ Retains source and output owners while one bounded source batch or destination pixel advances.
pub struct OriginalPreviewReduction {
    source: RasterDonor,
    output: PreviewDonor,
    orientation: Orientation,
    oriented_width: usize,
    oriented_height: usize,
    cell: usize,
    in_cell: usize,
    weighted: [u64; 3],
    alpha: u64,
    count: u64,
    transferred: bool,
}

impl OriginalPreviewReduction {
    fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "preview raster or funding is invalid") }

    /// 📥️ Receives the complete raster and validates its bounded extent without visiting samples.
    pub fn new(source: RasterDonor, orientation: Orientation, edge: u32) -> Result<Self, (ValueError, RasterDonor)> {
        let Some(raster) = source.original() else { return Err((Self::invalid(), source)) };
        let (w, h) = (raster.width as usize, raster.height as usize);
        let Some(count) = w.checked_mul(h) else { return Err((Self::invalid(), source)) };
        if edge == 0 || edge > 256 || count == 0 || count > 16_777_216 || raster.samples.len() != count { return Err((Self::invalid(), source)); }
        let swapped = matches!(orientation, Orientation::Rotate90 | Orientation::Rotate270 | Orientation::Rotate90FlipHorizontal | Orientation::Rotate270FlipHorizontal);
        let (ow, oh) = if swapped { (h, w) } else { (w, h) };
        let longest = ow.max(oh);
        let width = ((ow as u64 * u64::from(edge) / longest as u64) as usize).clamp(1, ow);
        let height = ((oh as u64 * u64::from(edge) / longest as u64) as usize).clamp(1, oh);
        let image = RasterImage { width: width as u32, height: height as u32, pixels: Vec::new() };
        Ok(Self { source, output: ControlledRetirement::retain(image), orientation, oriented_width: ow, oriented_height: oh, cell: 0, in_cell: 0, weighted: [0; 3], alpha: 0, count: 0, transferred: false })
    }

    fn output_extent(&self) -> Result<(usize, usize), ValueError> {
        let output = self.output.original().ok_or_else(Self::invalid)?;
        Ok((output.width as usize, output.height as usize))
    }

    fn bounds(&self) -> Result<(usize, usize, usize, usize), ValueError> {
        let (width, height) = self.output_extent()?;
        let (x, y) = (self.cell % width, self.cell / width);
        let edge = |position: usize, extent: usize, cells: usize| ((position as u64 * extent as u64).div_ceil(cells as u64)) as usize;
        Ok((edge(x, self.oriented_width, width), edge(x + 1, self.oriented_width, width), edge(y, self.oriented_height, height), edge(y + 1, self.oriented_height, height)))
    }

    fn source_index(&self) -> Result<usize, ValueError> {
        let (x0, x1, y0, _) = self.bounds()?;
        let x = x0 + self.in_cell % (x1 - x0);
        let y = y0 + self.in_cell / (x1 - x0);
        let raster = self.source.original().ok_or_else(Self::invalid)?;
        let (w, h) = (raster.width as usize, raster.height as usize);
        let (sx, sy) = match self.orientation {
            Orientation::NoTransforms => (x, y),
            Orientation::FlipHorizontal => (w - 1 - x, y),
            Orientation::Rotate180 => (w - 1 - x, h - 1 - y),
            Orientation::FlipVertical => (x, h - 1 - y),
            Orientation::Rotate90FlipHorizontal => (y, x),
            Orientation::Rotate90 => (y, h - 1 - x),
            Orientation::Rotate270FlipHorizontal => (w - 1 - y, h - 1 - x),
            Orientation::Rotate270 => (w - 1 - y, x),
        };
        Ok(sy * w + sx)
    }

    /// 📊️ Reports output pixels completed and their total.
    pub fn progress(&self) -> (usize, usize) {
        self.output.original().map_or((self.cell, self.cell), |image| (self.cell, image.width as usize * image.height as usize))
    }

    /// ✅️ Reports a complete RGBA preview awaiting transfer.
    pub fn is_ready(&self) -> bool { !self.transferred && self.progress().0 == self.progress().1 }

    /// 📐️ Quotes the next allocation, source sample, or output pixel.
    pub fn demand(&self) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        if self.transferred || self.is_ready() { return Ok(None); }
        let output = self.output.original().ok_or_else(Self::invalid)?;
        let total = output.width as usize * output.height as usize;
        if output.pixels.capacity() == 0 { return Ok(Some((RetirementDemand { capacity_bytes: total * 4, depth: 1, ..Default::default() }, 1))); }
        let (x0, x1, y0, y1) = self.bounds()?;
        if self.in_cell == (x1 - x0) * (y1 - y0) {
            return Ok(Some((RetirementDemand { copy_bytes: 4 + size_of::<[u64; 5]>() + 2 * size_of::<usize>(), depth: 1, ..Default::default() }, 1)));
        }
        let raster = self.source.original().ok_or_else(Self::invalid)?;
        let index = self.source_index()?;
        let depth = raster.samples.next_get_depth_demand(index).map_err(ValueError::from)?;
        let work = raster.samples.get_source_work_demand(index).map_err(ValueError::from)?.checked_add(1).ok_or_else(Self::invalid)?;
        Ok(Some((RetirementDemand { copy_bytes: 4 + size_of::<[u64; 5]>() + size_of::<usize>(), depth, ..Default::default() }, work)))
    }

    /// 🪜️ Advances one allocation or up to 256 funded source samples and output pixels.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let Some((demand, work)) = self.demand()? else { return Ok(None) };
        if !effect.funds(demand, work)? { return Ok(None); }
        let output = self.output.original_mut().ok_or_else(Self::invalid)?;
        if output.pixels.capacity() == 0 {
            if effect.actual().is_some() { return Err(Self::invalid()); }
            if !effect.performed(work)? { return Err(Self::invalid()); }
            *effect.actual() = Some(0);
            let result = output.pixels.try_reserve_exact(demand.capacity_bytes);
            let capacity = output.pixels.capacity();
            *effect.actual() = Some(capacity);
            let receipt = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: capacity, ..Default::default() };
            if result.is_err() || capacity < demand.capacity_bytes || capacity > effect.grant().maximum_capacity_bytes {
                return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "preview output allocation refused").with_retained_progress(receipt));
            }
            return Ok(Some(receipt));
        }
        let grant = effect.grant();
        let mut receipt = RetainedCloneProgress::default();
        while receipt.copied_items < grant.maximum_items.min(256) {
            let Some((next, work)) = self.demand().map_err(|error| error.with_retained_progress(receipt))? else { break; };
            let copy = receipt.copied_bytes.checked_add(next.copy_bytes).ok_or_else(|| Self::invalid().with_retained_progress(receipt))?;
            if copy > grant.maximum_copy_bytes || !effect.funds(next, work).map_err(|error| error.with_retained_progress(receipt))? { break; }
            let (x0, x1, y0, y1) = self.bounds().map_err(|error| error.with_retained_progress(receipt))?;
            if !effect.performed(work).map_err(|error| error.with_retained_progress(receipt))? { return Err(Self::invalid().with_retained_progress(receipt)); }
            if self.in_cell == (x1 - x0) * (y1 - y0) {
                let rgb = self.weighted.map(|sum| ((sum + self.alpha / 2) / self.alpha.max(1)) as u8);
                let alpha = ((self.alpha + self.count / 2) / self.count) as u8;
                let output = self.output.original_mut().ok_or_else(|| Self::invalid().with_retained_progress(receipt))?;
                output.pixels.extend_from_slice(&[rgb[0], rgb[1], rgb[2], alpha]);
                self.cell += 1;
                self.in_cell = 0;
                self.weighted = [0; 3];
                self.alpha = 0;
                self.count = 0;
            } else {
                let index = self.source_index().map_err(|error| error.with_retained_progress(receipt))?;
                let source = self.source.original().ok_or_else(|| Self::invalid().with_retained_progress(receipt))?;
                let sample = *source.samples.get(index).ok_or_else(|| Self::invalid().with_retained_progress(receipt))?;
                let alpha = u64::from(sample[3]);
                for i in 0..3 { self.weighted[i] += u64::from(sample[i]) * alpha; }
                self.alpha += alpha;
                self.count += 1;
                self.in_cell += 1;
            }
            receipt.copied_items += 1;
            receipt.copied_bytes = copy;
        }
        Ok(Some(receipt))
    }

    /// 📏️ Quotes the final preview ownership move.
    pub fn result_demand(&self) -> Option<(RetirementDemand, u64)> {
        self.is_ready().then_some((RetirementDemand { copy_bytes: size_of::<RasterImage>(), depth: 1, ..Default::default() }, 1))
    }

    /// 📤️ Transfers a complete small RGBA preview under the original effect.
    pub fn take_result(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RasterImage, RetainedCloneProgress)>, ValueError> {
        let Some((demand, work)) = self.result_demand() else { return Ok(None) };
        if !effect.funds(demand, work)? { return Ok(None); }
        if !effect.performed(1)? { return Err(Self::invalid()); }
        let image = self.output.take_original().ok_or_else(Self::invalid)?;
        self.transferred = true;
        Ok(Some((image, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// 👁️ Borrows both owners to quote controlled retirement.
    pub fn owners(&self) -> (&RasterDonor, &PreviewDonor) { (&self.source, &self.output) }

    /// 🪢️ Lends both owners for controlled retirement without moving their backing.
    pub fn owners_mut(&mut self) -> (&mut RasterDonor, &mut PreviewDonor) { (&mut self.source, &mut self.output) }

    /// ♻️ Returns both original owners for controlled retirement on cancellation or completion.
    pub fn into_owners(self) -> (RasterDonor, PreviewDonor) { (self.source, self.output) }
}
