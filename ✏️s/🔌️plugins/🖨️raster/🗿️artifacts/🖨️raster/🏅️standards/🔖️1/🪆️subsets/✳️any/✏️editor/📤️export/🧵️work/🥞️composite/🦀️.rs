//! 🖼️ Retains each completed Raster band in fixed pages for planar Photoshop output.
use super::{fault, pay_export_work, OriginalRetirementFailure, RasterCompositeWork, RasterSnapshot, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError};
use semio_s_artifact_raster_raster_io_formats::PsdMergedFrame;
use std::mem::size_of;

const PAGE_BYTES: usize = 64 * 1024;
const WORK_BODY: usize = 32_768;
const COPY_BYTES: usize = 4096;

pub(super) struct PhotoshopCompositePages {
    width: u32,
    height: u32,
    bytes: usize,
    written: usize,
}

impl PhotoshopCompositePages {
    pub fn new(width: u32, height: u32) -> Result<Self, ValueError> {
        let bytes = (width as usize).checked_mul(height as usize).and_then(|pixels| pixels.checked_mul(4))
            .filter(|&bytes| bytes > 0).ok_or_else(|| fault("raster.psd.composite-extent"))?;
        Ok(Self { width, height, bytes, written: 0 })
    }

    pub fn frame<'a>(&self, pages: &'a [Vec<u8>]) -> Option<PsdMergedFrame<'a>> {
        (self.written == self.bytes).then_some(PsdMergedFrame {
            width: self.width, height: self.height, pages, page_bytes: PAGE_BYTES,
        })
    }

    fn band_offset(&self, width: u32, height: u32, first_row: u32, rgba: &[u8]) -> Result<usize, ValueError> {
        if (width, height) != (self.width, self.height) { return Err(fault("raster.psd.composite-extent")); }
        self.written.checked_sub(first_row as usize * width as usize * 4)
            .filter(|offset| *offset <= rgba.len()).ok_or_else(|| fault("raster.psd.composite-band"))
    }

    pub fn demands(&self, work: Option<&RasterCompositeWork>, pages: &Vec<Vec<u8>>) -> Result<RetirementDemand, ValueError> {
        let mut demand = RetirementDemand { depth: 1, ..Default::default() };
        if self.written == self.bytes { demand.copy_bytes = 1; return Ok(demand); }
        if pages.capacity() == 0 {
            demand.capacity_bytes = self.bytes.div_ceil(PAGE_BYTES) * size_of::<Vec<u8>>();
            return Ok(demand);
        }
        let Some(work) = work else { return Ok(demand); };
        let Some((width, height, first, rgba)) = work.band() else { return work.demands(WORK_BODY); };
        let offset = self.band_offset(width, height, first, rgba)?;
        if offset == rgba.len() { return Ok(demand); }
        if self.written == pages.len() * PAGE_BYTES {
            demand.capacity_bytes = (self.bytes - self.written).min(PAGE_BYTES);
            demand.copy_bytes = size_of::<Vec<u8>>();
            return Ok(demand);
        }
        demand.copy_bytes = 1;
        Ok(demand)
    }

    pub fn advance(&mut self, snapshot: &RasterSnapshot, work: &mut Option<RasterCompositeWork>, pages: &mut Vec<Vec<u8>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, OriginalRetirementFailure> {
        let mut receipt = RetainedCloneProgress { copied_items: 1, ..Default::default() };
        if pages.capacity() == 0 {
            pay_export_work(effect, 1)?;
            mark_allocation(effect)?;
            pages.try_reserve_exact(self.bytes.div_ceil(PAGE_BYTES)).map_err(|_| fault("raster.psd.composite-pages"))?;
            receipt.retained_capacity_bytes = pages.capacity() * size_of::<Vec<u8>>();
            *effect.actual() = Some(receipt.retained_capacity_bytes);
        } else if let Some(work) = work {
            let Some((width, height, first, rgba)) = work.band() else { return work.advance(snapshot, WORK_BODY, effect).result.map_err(Into::into); };
            let at = self.band_offset(width, height, first, rgba)?;
            if at == rgba.len() {
                pay_export_work(effect, 1)?;
                work.next_band();
            } else if self.written == pages.len() * PAGE_BYTES {
                if pages.len() == pages.capacity() { return Err(fault("raster.psd.composite-pages").into()); }
                pay_export_work(effect, 1)?;
                mark_allocation(effect)?;
                let mut page = Vec::new();
                page.try_reserve_exact((self.bytes - self.written).min(PAGE_BYTES)).map_err(|_| fault("raster.psd.composite-pages"))?;
                receipt.retained_capacity_bytes = page.capacity();
                receipt.copied_bytes = size_of::<Vec<u8>>();
                *effect.actual() = Some(receipt.retained_capacity_bytes);
                pages.push(page);
            } else {
                let page = pages.last_mut().ok_or_else(|| fault("raster.psd.composite-pages"))?;
                let available = (effect.remaining_work_units()? as usize).saturating_mul(4);
                let capacity = PAGE_BYTES.min(page.capacity()) - page.len();
                let count = capacity.min(self.bytes - self.written).min(rgba.len() - at).min(COPY_BYTES).min(effect.grant().maximum_copy_bytes).min(available);
                if count == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
                pay_export_work(effect, count.div_ceil(4) as u128)?;
                page.extend_from_slice(&rgba[at..at + count]);
                receipt.copied_bytes = count;
                self.written += count;
            }
        } else {
            pay_export_work(effect, 1)?;
            *work = Some(RasterCompositeWork::new(snapshot)?.banded());
        }
        Ok(RetainedCloneStep::Progress(receipt))
    }
}

fn mark_allocation(effect: &mut RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
    if effect.actual().is_some() { return Err(fault("raster.export-allocation-marker-occupied")); }
    *effect.actual() = Some(0);
    Ok(())
}
