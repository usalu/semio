use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value_persistent::list::{SharedPagedListReader, StablePagedListField};

type RasterReader = SharedPagedListReader<crate::PagedRaster, [u8; 4], { usize::MAX }>;

// An immutable shared raster keeps the samples in a direct, stable field.
unsafe impl StablePagedListField<[u8; 4], { usize::MAX }> for crate::PagedRaster {
    fn stable_paged_list(&self) -> &semio_framework_value_persistent::list::PagedList<[u8; 4], { usize::MAX }> {
        &self.samples
    }
}

fn raster_reader_overhead(mut quote: RetirementDemand) -> RetirementDemand {
    quote.copy_bytes += size_of::<Option<RasterReader>>();
    quote
}

impl crate::png_encoding::PagedPngRasterSource for PagedRasterLease {
    type ByteRead = Option<RasterReader>;

    fn width(&self) -> u32 { self.width }
    fn height(&self) -> u32 { self.height }
    fn byte_len(&self) -> usize { self.samples.len().saturating_mul(4) }

    fn byte_read_demand(&self, cursor: &Self::ByteRead, index: usize) -> Result<RetirementDemand, ValueError> {
        if index / 4 >= self.samples.len() {
            return Err(ValueError::invariant("PNG raster byte index is outside the original"));
        }
        match cursor {
            Some(cursor) => cursor.read_demand(index / 4),
            None => Ok(raster_reader_overhead(RasterReader::birth_demand())),
        }
    }

    fn byte_read_step(&self, cursor: &mut Self::ByteRead, index: usize, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<(RetainedCloneProgress, Option<u8>), ValueError>
    {
        if let Some(cursor) = cursor {
            let (progress, sample) = cursor.step(index / 4, effect)?;
            return Ok((progress, sample.map(|sample| sample[index % 4])));
        }
        let grant = effect.grant();
        let overhead = size_of::<Option<RasterReader>>();
        let Some(copy) = grant.maximum_copy_bytes.checked_sub(overhead) else {
            return Ok((Default::default(), None));
        };
        let (reader, mut progress) = RasterReader::begin(&self.0,
            &mut effect.nested(RetainedCloneGrant { maximum_copy_bytes: copy, ..grant }))?;
        if reader.is_some() {
            *cursor = reader;
            progress.copied_bytes += overhead;
        }
        Ok((progress, None))
    }

    fn byte_read_close_demand(&self, cursor: &Self::ByteRead) -> Option<RetirementDemand> {
        cursor.as_ref().map(|_| raster_reader_overhead(RasterReader::close_demand()))
    }

    fn byte_read_close(&self, cursor: &mut Self::ByteRead, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<RetainedCloneProgress, ValueError>
    {
        let Some(reader) = cursor.as_mut() else { return Ok(Default::default()); };
        let grant = effect.grant();
        let overhead = size_of::<Option<RasterReader>>();
        let Some(copy) = grant.maximum_copy_bytes.checked_sub(overhead) else {
            return Ok(Default::default());
        };
        let (closed, mut progress) = reader.close(&self.0,
            &mut effect.nested(RetainedCloneGrant { maximum_copy_bytes: copy, ..grant }))?;
        if closed {
            *cursor = None;
            progress.copied_bytes += overhead;
        }
        Ok(progress)
    }
}
