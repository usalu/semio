//! 📐️ Projects live selected pixels into PNG scanlines without allocating a cropped image.
use super::coverage::{CoverageAdvance, CoverageCursor};
#[path = "../../../🧬️schema/📋️clipboard/🦀️.rs"]
mod schema;
use semio_framework_pixels::editing::{PixelRect, validate_extent};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError, ValueRefusalKind};
use semio_s_artifact_raster_raster_model::RasterSelectionSpans;

pub enum ScanlineAdvance {
    Progress(RetainedCloneProgress),
    Byte(u8, RetainedCloneProgress),
    Complete,
}

pub struct SelectedScanlineInput {
    source: Option<usize>,
    source_bytes: usize,
    source_width: usize,
    selection: Option<usize>,
    bounds: PixelRect,
    stride: usize,
    length: usize,
    position: usize,
    coverage: CoverageCursor,
    active_coverage: u8,
    run_pixels: usize,
    pixel: [u8; 4],
}

fn invalid(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, message)
}

impl SelectedScanlineInput {
    pub fn new(
        source: Option<&[u8]>,
        source_width: u32,
        source_height: u32,
        bounds: PixelRect,
        spans: Option<&RasterSelectionSpans>,
    ) -> Result<Self, ValueError> {
        let pixels = validate_extent(source_width, source_height)
            .map_err(|_| invalid("clipboard scanline source extent is invalid"))?;
        let source_bytes = pixels.checked_mul(4).ok_or_else(|| invalid("clipboard scanline source extent overflows"))?;
        if source.is_some_and(|source| source.len() != source_bytes)
            || bounds.width == 0 || bounds.height == 0
            || bounds.x.checked_add(bounds.width).is_none_or(|right| right > source_width)
            || bounds.y.checked_add(bounds.height).is_none_or(|bottom| bottom > source_height)
        {
            return Err(invalid("clipboard scanline crop is outside its original source"));
        }
        let stride = (bounds.width as usize).checked_mul(4).and_then(|bytes| bytes.checked_add(1))
            .ok_or_else(|| invalid("clipboard scanline width overflows"))?;
        let length = stride.checked_mul(bounds.height as usize)
            .ok_or_else(|| invalid("clipboard scanline length overflows"))?;
        Ok(Self {
            source: source.map(|source| source.as_ptr() as usize),
            source_bytes, source_width: source_width as usize,
            selection: spans.map(|spans| spans as *const RasterSelectionSpans as usize),
            bounds, stride, length, position: 0,
            coverage: CoverageCursor::default(), active_coverage: 0, run_pixels: 0, pixel: [0; 4],
        })
    }

    pub fn advance(
        &mut self,
        source: Option<&[u8]>,
        spans: Option<&RasterSelectionSpans>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<ScanlineAdvance, ValueError> {
        if source.map(|source| source.as_ptr() as usize) != self.source
            || source.is_some_and(|source| source.len() != self.source_bytes)
            || spans.map(|spans| spans as *const RasterSelectionSpans as usize) != self.selection
        {
            return Err(invalid("clipboard scanline source changed"));
        }
        if self.position == self.length { return Ok(ScanlineAdvance::Complete); }

        let within_row = self.position % self.stride;
        let channel = within_row.saturating_sub(1) % 4;
        let reads_pixel = within_row != 0 && channel == 0;
        let quote = if reads_pixel { 5 } else { 1 };
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < quote || grant.maximum_depth == 0
            || effect.remaining_work_units()? == 0
        {
            return Ok(ScanlineAdvance::Progress(Default::default()));
        }

        let mut next_run = None;
        let local_x = within_row.saturating_sub(1) / 4;
        let y = self.bounds.y as usize + self.position / self.stride;
        let index = y * self.source_width + self.bounds.x as usize + local_x;
        if reads_pixel && self.run_pixels == 0 {
            let available = self.bounds.width as usize - local_x;
            match self.coverage.advance(spans, index, available, effect)? {
                CoverageAdvance::Pending => return Ok(ScanlineAdvance::Progress(Default::default())),
                CoverageAdvance::Progress(receipt) => return Ok(ScanlineAdvance::Progress(receipt)),
                CoverageAdvance::Run { coverage, length } => next_run = Some((coverage, length)),
            }
        }

        if !effect.performed(1)? { return Ok(ScanlineAdvance::Progress(Default::default())); }
        if let Some((coverage, length)) = next_run {
            self.active_coverage = coverage;
            self.run_pixels = length;
        }
        if reads_pixel {
            let rgba = match source {
                Some(source) if self.active_coverage != 0 => source[index * 4..index * 4 + 4]
                    .try_into().expect("original clipboard extent was checked"),
                _ => [0; 4],
            };
            self.pixel = schema::selected_and_cleared(rgba, self.active_coverage).0;
            self.run_pixels -= 1;
        }
        self.position += 1;
        let value = if within_row == 0 { 0 } else { self.pixel[channel] };
        Ok(ScanlineAdvance::Byte(value, RetainedCloneProgress { copied_items: 1, copied_bytes: quote, ..Default::default() }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_value::{FromValue, ToValue};
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    use semio_s_artifact_raster_raster_model::RasterSelectionSpan;

    #[test]
    fn asymmetric_scanlines_match_the_shared_coverage_fixture() {
        let row: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📋️clipboard/🔣️.json")).unwrap();
        let pixels: Vec<[u8; 4]> = serde_json::from_value(row["rgba"].clone()).unwrap();
        let copied: Vec<[u8; 4]> = serde_json::from_value(row["copiedRgba"].clone()).unwrap();
        let coverage: Vec<u32> = serde_json::from_value(row["coverage"].clone()).unwrap();
        let spans = coverage.into_iter().enumerate().filter(|(_, coverage)| *coverage != 0)
            .map(|(index, coverage)| RasterSelectionSpan { start: index as u32, length: 1, coverage }).collect::<Vec<_>>();
        let spans = RasterSelectionSpans::from_value(spans.to_value()).unwrap();
        let pixels: Vec<u8> = pixels.into_iter().flatten().collect();
        let bounds = PixelRect { x: 1, y: 0, width: 2, height: 2 };
        let mut source = SelectedScanlineInput::new(Some(&pixels), 3, 2, bounds, Some(&spans)).unwrap();
        let mut fixture = OriginalWorkFixture::new();
        let grant = OriginalWorkFixture::stock();
        let mut actual = Vec::new();
        let mut complete = false;
        for _ in 0..96 {
            fixture.work_turn(grant, 4096, |cx| {
                let (step, work) = cx.with_original_source_effect(grant, |_, effect| source.advance(Some(&pixels), Some(&spans), effect))?.unwrap();
                cx.consume_work(work);
                match step? {
                    ScanlineAdvance::Progress(receipt) => cx.consume_retained(receipt)?,
                    ScanlineAdvance::Byte(byte, receipt) => { cx.consume_retained(receipt)?; actual.push(byte); }
                    ScanlineAdvance::Complete => complete = true,
                }
                Ok(())
            }).unwrap();
            if complete { break; }
        }
        let expected = [1, 2, 4, 5].chunks_exact(2)
            .flat_map(|row| std::iter::once(0).chain(row.iter().flat_map(|index| copied[*index])))
            .collect::<Vec<_>>();
        assert!(complete);
        assert_eq!(actual, expected);
        fixture.retire_owned(spans, grant);
        fixture.finish();
    }
}
