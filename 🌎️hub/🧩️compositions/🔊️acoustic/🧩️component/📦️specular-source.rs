//! 📦️ Fixed native result as a paid ToolRun tick payload source.

use semio_framework_tool_run::ToolRunPayloadUpdate;
use semio_framework_tool_run_tick_wire::ToolRunTickPayloadSource;
use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};
use super::specular_result::{encode_ref, RESULT_BYTES};

/// 🧱️ Inline result bytes; retain at a stable address throughout tick publication.
pub(super) struct SpecularPayload { bytes:[u8;RESULT_BYTES] }
impl SpecularPayload {
    /// 📊️ Encodes a completed cursor without allocating owned identifier strings.
    pub(super) fn from_cursor(cursor:&semio_acoustic_simulation::specular::SpecularCursor) -> Result<Self, &'static str> {
        let result=cursor.result_ref().ok_or("specular analysis is incomplete")?;
        Ok(Self { bytes:encode_ref(&result)? })
    }
    fn range(&self,offset:usize,count:usize) -> Result<&[u8],ValueError> {
        let end=offset.checked_add(count).filter(|end| *end<=RESULT_BYTES).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue,"specular payload range exceeds its source"))?;
        Ok(&self.bytes[offset..end])
    }
}
impl ToolRunTickPayloadSource for SpecularPayload {
    fn update(&self) -> ToolRunPayloadUpdate { ToolRunPayloadUpdate::Replace }
    fn original_identity(&self) -> usize { self.bytes.as_ptr() as usize }
    fn byte_len(&self) -> usize { RESULT_BYTES }
    fn range_demands(&self,offset:usize,count:usize) -> Result<RetirementDemand,ValueError> {
        self.range(offset,count)?;
        Ok(RetirementDemand { copy_bytes:2*count, depth:1, ..Default::default() })
    }
    fn write_range(&self,offset:usize,target:&mut [u8]) -> Result<(),ValueError> {
        target.copy_from_slice(self.range(offset,target.len())?); Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_source_lends_bounded_ranges_without_owning_heap() {
        assert!(!std::mem::needs_drop::<SpecularPayload>());
        let scene=semio_acoustic_simulation::default_scene();
        let result=semio_acoustic_simulation::specular::analyze(&scene,"source-1","receiver-1",2).unwrap();
        let mut cursor=semio_acoustic_simulation::specular::SpecularCursor::new(&scene,"source-1","receiver-1",2).unwrap();
        assert!(SpecularPayload::from_cursor(&cursor).is_err());
        while !cursor.advance(4).unwrap().finished {}
        let source=SpecularPayload::from_cursor(&cursor).unwrap();
        let expected=super::super::specular_result::encode(&result).unwrap();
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
