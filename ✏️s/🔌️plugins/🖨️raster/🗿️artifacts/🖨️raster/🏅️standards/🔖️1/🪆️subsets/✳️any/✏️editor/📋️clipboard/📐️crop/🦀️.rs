//! 📏️ Resolves sparse selected pixels to their exact layer-local bounding rectangle.
use semio_framework_pixels::editing::PixelRect;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, ValueError, ValueRefusalKind, retained_clone::retained_clone_grant_admits};
use semio_s_artifact_raster_raster_model::{RasterSelectionSpan, RasterSelectionSpans};
use std::mem::size_of;

#[derive(Default)]
pub struct CropBounds {
    rank: usize,
    bounds: Option<PixelRect>,
}

fn invalid(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, message)
}

fn span_bounds(start: u32, length: u32, width: u32, height: u32) -> Result<PixelRect, ValueError> {
    let end = length.checked_sub(1).and_then(|length| start.checked_add(length))
        .ok_or_else(|| invalid("clipboard selection span is empty or overflows"))?;
    if width == 0 || end / width >= height {
        return Err(invalid("clipboard selection span is outside the source"));
    }
    let top = start / width;
    let bottom = end / width;
    let (left, right) = if top == bottom { (start % width, end % width) } else { (0, width - 1) };
    Ok(PixelRect { x: left, y: top, width: right - left + 1, height: bottom - top + 1 })
}

fn union(left: PixelRect, right: PixelRect) -> PixelRect {
    let x = left.x.min(right.x);
    let y = left.y.min(right.y);
    let width = (left.x + left.width).max(right.x + right.width) - x;
    let height = (left.y + left.height).max(right.y + right.height) - y;
    PixelRect { x, y, width, height }
}

impl CropBounds {
    pub fn result(&self) -> Option<PixelRect> { self.bounds }

    pub fn complete(&self, spans: &RasterSelectionSpans) -> bool { self.rank == spans.len() }

    pub fn advance(
        &mut self,
        spans: &RasterSelectionSpans,
        width: u32,
        height: u32,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        if spans.is_empty() { return Err(invalid("clipboard selection contains no pixels")); }
        if self.rank == spans.len() { return Ok(RetainedCloneStep::Complete(Default::default())); }

        let mut demand = spans.rank_observation_demand(self.rank)?;
        demand.copy_bytes = demand.copy_bytes.max(size_of::<RasterSelectionSpan>()) + size_of::<Option<PixelRect>>() + size_of::<usize>();
        let maximum_work = (3 + 16 * demand.depth.saturating_sub(1)) as u64;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < maximum_work {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        let (span, work) = spans.get_with_work(self.rank);
        if !effect.performed(work + 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let span = span.ok_or_else(|| invalid("clipboard selection span is absent"))?;
        let start = u32::try_from(span.start).map_err(|_| invalid("clipboard crop start exceeds the source"))?;
        let length = u32::try_from(span.length).map_err(|_| invalid("clipboard crop run exceeds the source"))?;
        let current = span_bounds(start, length, width, height)?;
        self.bounds = Some(self.bounds.map_or(current, |previous| union(previous, current)));
        self.rank += 1;
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        Ok(if self.rank == spans.len() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asymmetric_and_wraparound_runs_quote_exact_xy_bounds() {
        let spans = [(4 * 32 + 3, 5), (7 * 32 + 6, 4), (8 * 32 + 7, 1)];
        let actual = spans.into_iter().map(|(start, count)| span_bounds(start, count, 32, 32).unwrap()).reduce(union).unwrap();
        assert_eq!([actual.x, actual.y, actual.width, actual.height], [3, 4, 7, 5]);
        let wraps = span_bounds(30, 5, 32, 32).unwrap();
        assert_eq!([wraps.x, wraps.y, wraps.width, wraps.height], [0, 0, 32, 2]);
        assert!(span_bounds(1023, 2, 32, 32).is_err());
    }
}
