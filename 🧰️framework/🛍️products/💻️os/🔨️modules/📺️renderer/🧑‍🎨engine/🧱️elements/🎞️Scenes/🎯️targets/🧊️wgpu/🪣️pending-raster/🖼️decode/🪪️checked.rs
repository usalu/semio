//! 🪪️ Original raster identity with separately retained unescaped input.

use super::{raster_data::RasterData, RasterDecodeMime};
use semio_framework_value::{paged::PagedUtf8, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, SharedUtf8, ValueError, ValueRefusalKind};
use std::{mem::size_of, ops::Range};

pub type PagedRasterUri = PagedUtf8<{ usize::MAX }>;

/// 🔗️ Owns the exact original URI lease and the separately funded decoded pages.
#[derive(semio_framework_value::RetireOwned)]
pub struct CheckedRasterSource {
    pub(crate) original: SharedUtf8,
    range: (usize, usize),
    pub(crate) mime: RasterDecodeMime,
    pub(crate) generation: u64,
    decoded: Option<Box<PagedRasterUri>>,
}

impl CheckedRasterSource {
    pub fn admit(original: &SharedUtf8, range: Range<usize>, mime: RasterDecodeMime, generation: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        if !original.has_owner() || range.start >= range.end
            || original.as_str().get(range.clone()).is_none()
        {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "raster source range lacks an exact original UTF-8 owner"));
        }
        let bytes = size_of::<Self>();
        if !effect.funds(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 2)? {
            return Ok(None);
        }
        if !effect.performed(1)? { return Err(work_limit()); }
        let (original, mut progress) = original.admit_clone(effect).result?;
        progress.copied_bytes += bytes;
        Ok(Some((Self { original, range: (range.start, range.end), mime, generation, decoded: None }, progress)))
    }

    pub fn matches(&self, source: &SharedUtf8, range: &Range<usize>, mime: RasterDecodeMime, generation: u64) -> bool {
        self.original.same_allocation(source) && self.range == (range.start, range.end) && self.mime == mime && self.generation == generation
    }

    /// 📥️ Transfers a previously funded decoded page owner without replacing the original token identity.
    pub fn attach_decoded(&mut self, original: &SharedUtf8, range: &Range<usize>, generation: u64, decoded: &mut Option<Box<PagedRasterUri>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.decoded.is_some() || !self.matches(original, range, self.mime, generation)
            || decoded.as_ref().is_none_or(|value| value.is_empty())
        {
            return Err(ValueError::invariant("decoded raster input changed its original token or page owner"));
        }
        let bytes = 2 * size_of::<Option<Box<PagedRasterUri>>>();
        if !effect.funds(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1)? {
            return Ok(None);
        }
        if !effect.performed(1)? { return Err(work_limit()); }
        self.decoded = decoded.take();
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }

    pub(crate) fn encoded_len(&self) -> usize {
        self.decoded.as_deref().map_or_else(|| self.range.1 - self.range.0, PagedRasterUri::len)
    }

    pub(crate) fn data(&self) -> Result<RasterData<'_>, ValueError> {
        if let Some(decoded) = self.decoded.as_deref() { return Ok(RasterData::Paged(decoded)); }
        self.original.as_str().get(self.range.0..self.range.1).map(RasterData::Inline)
            .ok_or_else(|| ValueError::invariant("retained raster input range is unavailable"))
    }
}

fn work_limit() -> ValueError {
    ValueError::literal(ValueRefusalKind::WorkLimit, "raster source admission exceeded original work")
}
