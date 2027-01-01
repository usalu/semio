//! 📦️ Fixed Acoustic analysis results as paid ToolRun tick payload sources.

use semio_framework_tool_run::ToolRunPayloadUpdate;
use semio_framework_tool_run_tick_wire::ToolRunTickPayloadSource;
use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};
use super::result::{encode_ref, RESULT_BYTES};

/// 🧱️ Inline result bytes; retain at a stable address throughout tick publication.
pub(super) struct FixedToolRunPayload<const N: usize> { bytes: [u8; N] }
pub(super) type SpecularPayload = FixedToolRunPayload<RESULT_BYTES>;

impl FixedToolRunPayload<RESULT_BYTES> {
    /// 📊️ Encodes a completed cursor without allocating owned identifier strings.
    pub(super) fn from_cursor(cursor:&semio_acoustic_simulation::specular::SpecularCursor) -> Result<Self, &'static str> {
        let result=cursor.result_ref().ok_or("specular analysis is incomplete")?;
        Ok(Self::new(encode_ref(&result)?))
    }
}

impl<const N: usize> FixedToolRunPayload<N> {
    pub(super) fn new(bytes: [u8; N]) -> Self { Self { bytes } }

    fn range(&self,offset:usize,count:usize) -> Result<&[u8],ValueError> {
        let end=offset.checked_add(count).filter(|end| *end<=N).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue,"acoustic payload range exceeds its source"))?;
        Ok(&self.bytes[offset..end])
    }
}
impl<const N: usize> ToolRunTickPayloadSource for FixedToolRunPayload<N> {
    fn update(&self) -> ToolRunPayloadUpdate { ToolRunPayloadUpdate::Replace }
    fn original_identity(&self) -> usize { self.bytes.as_ptr() as usize }
    fn byte_len(&self) -> usize { N }
    fn range_demands(&self,offset:usize,count:usize) -> Result<RetirementDemand,ValueError> {
        self.range(offset,count)?;
        Ok(RetirementDemand { copy_bytes:2*count, depth:1, ..Default::default() })
    }
    fn write_range(&self,offset:usize,target:&mut [u8]) -> Result<(),ValueError> {
        target.copy_from_slice(self.range(offset,target.len())?); Ok(())
    }
}

/// 🗺️ Publishes one complete coverage row as an ordered range.
pub(super) struct CoveragePayload {
    bytes: FixedToolRunPayload<{semio_acoustic_simulation::coverage_record::COVERAGE_ROW_SIZE}>,
    range: ToolRunPayloadUpdate,
}

impl CoveragePayload {
    /// 🧱 Publishes a completed row prepared by a bounded producer.
    pub(super) fn from_row(bytes: [u8; semio_acoustic_simulation::coverage_record::COVERAGE_ROW_SIZE], publication: u64) -> Result<Self, ValueError> {
        use semio_acoustic_simulation::coverage_record::{validate_row, COVERAGE_ROW_SIZE};
        let header = validate_row(&bytes).map_err(|message| ValueError::literal(ValueRefusalKind::InvalidValue, message))?;
        let range = ToolRunPayloadUpdate::Range {
            publication, total_bytes: (usize::from(header.rows) * COVERAGE_ROW_SIZE) as u64,
            offset: (usize::from(header.row) * COVERAGE_ROW_SIZE) as u64, chunk_bytes: COVERAGE_ROW_SIZE as u32,
            final_chunk: header.row + 1 == header.rows,
        };
        range.validate(COVERAGE_ROW_SIZE)?;
        Ok(Self { bytes: FixedToolRunPayload::new(bytes), range })
    }
}

impl ToolRunTickPayloadSource for CoveragePayload {
    fn update(&self) -> ToolRunPayloadUpdate { self.range }
    fn original_identity(&self) -> usize { self.bytes.original_identity() }
    fn byte_len(&self) -> usize { self.bytes.byte_len() }

    fn range_demands(&self, offset: usize, count: usize) -> Result<RetirementDemand, ValueError> {
        self.bytes.range_demands(offset, count)
    }

    fn write_range(&self, offset: usize, target: &mut [u8]) -> Result<(), ValueError> {
        self.bytes.write_range(offset, target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coverage_source_publishes_exact_ordered_ranges() {
        use semio_acoustic_simulation::{CoverageGrid, CoveragePlan, coverage_record::{validate_row, COVERAGE_ROW_SIZE}};
        let scene = semio_acoustic_simulation::default_scene();
        let grid = CoverageGrid { rows: 32, columns: 32, height: 1.5 };
        let plan = CoveragePlan::new(&scene.room, &scene.sources[0], grid).unwrap();
        assert!(!std::mem::needs_drop::<CoveragePayload>());
        for row in 0..32_u8 {
            let payload = CoveragePayload::from_row(plan.record_row(row, 0).unwrap(), 9).unwrap();
            assert_eq!(payload.update(), ToolRunPayloadUpdate::Range {
                publication: 9, offset: u64::from(row) * COVERAGE_ROW_SIZE as u64,
                total_bytes: 32 * COVERAGE_ROW_SIZE as u64, chunk_bytes: COVERAGE_ROW_SIZE as u32, final_chunk: row == 31,
            });
            assert_eq!(payload.byte_len(), COVERAGE_ROW_SIZE);
            let mut record = [0; COVERAGE_ROW_SIZE];
            for (index, chunk) in record.chunks_mut(64).enumerate() {
                let offset = index * 64;
                assert_eq!(payload.range_demands(offset, chunk.len()).unwrap().copy_bytes, 2 * chunk.len());
                payload.write_range(offset, chunk).unwrap();
            }
            assert_eq!(validate_row(&record).unwrap().row, row);
            assert_eq!(record, plan.record_row(row, 0).unwrap());
            assert!(payload.write_range(COVERAGE_ROW_SIZE, &mut [0]).is_err());
        }
        assert!(CoveragePayload::from_row(plan.record_row(0, 0).unwrap(), 0).is_err());
    }

    #[test]
    fn fixed_source_lends_bounded_ranges_without_owning_heap() {
        assert!(!std::mem::needs_drop::<SpecularPayload>());
        let scene=semio_acoustic_simulation::default_scene();
        let result=semio_acoustic_simulation::specular::analyze(&scene,"source-1","receiver-1",2).unwrap();
        let mut cursor=semio_acoustic_simulation::specular::SpecularCursor::new(&scene,"source-1","receiver-1",2).unwrap();
        assert!(SpecularPayload::from_cursor(&cursor).is_err());
        while !cursor.advance(4).unwrap().finished {}
        let source=SpecularPayload::from_cursor(&cursor).unwrap();
        let expected=super::super::result::encode(&result).unwrap();
        assert_eq!(source.bytes,expected);
        assert_eq!(source.byte_len(),RESULT_BYTES);
        assert!(matches!(source.update(),ToolRunPayloadUpdate::Replace));
        assert_eq!(source.original_identity(),source.original_identity());
        for (start,count) in [(0,0),(0,64),(64,64),(RESULT_BYTES-13,13)] {
            let demand=source.range_demands(start,count).unwrap();
            assert_eq!(demand.copy_bytes,2*count); assert_eq!(demand.depth,1);
            let mut output=vec![0;count]; source.write_range(start,&mut output).unwrap(); assert_eq!(output,&expected[start..start+count]);
        }
        assert!(source.range_demands(usize::MAX,1).is_err());
        assert!(source.write_range(RESULT_BYTES,&mut [0]).is_err());
    }
}
