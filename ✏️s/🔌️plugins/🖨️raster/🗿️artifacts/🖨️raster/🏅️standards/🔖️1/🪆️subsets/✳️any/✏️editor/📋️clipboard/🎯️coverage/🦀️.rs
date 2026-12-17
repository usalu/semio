//! 🎯️ Visits sparse selection runs in increasing source-pixel order.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_s_artifact_raster_raster_model::{RasterSelectionSpan, RasterSelectionSpans};

/// 📏️ One bounded sparse observation or coverage-constant run.
pub enum CoverageAdvance {
    Pending,
    Progress(RetainedCloneProgress),
    Run { coverage: u8, length: usize },
}

/// 🧭️ A scalar cursor never owns a selection page or advances beyond an unpaid observation.
#[derive(Default)]
pub struct CoverageCursor {
    rank: usize,
    span: Option<RasterSelectionSpan>,
}

impl CoverageCursor {
    /// ⛽️ Quotes the next sparse rank; all other transitions retain only scalar values.
    pub fn demands(&self, spans: Option<&RasterSelectionSpans>) -> Result<RetirementDemand, ValueError> {
        match spans {
            Some(spans) if self.span.is_none() && self.rank < spans.len() => {
                let mut demand = spans.rank_observation_demand(self.rank)?;
                demand.copy_bytes = demand.copy_bytes.max(std::mem::size_of::<RasterSelectionSpan>());
                Ok(demand)
            }
            _ => Ok(RetirementDemand { depth: 1, ..Default::default() }),
        }
    }

    /// 🧮️ Returns one coverage-constant run, progress, or a pending funded transition.
    pub fn advance(&mut self, spans: Option<&RasterSelectionSpans>, index: usize, available: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<CoverageAdvance, ValueError> {
        if available == 0 { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "clipboard coverage run is empty")); }
        let demand = self.demands(spans)?;
        if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(CoverageAdvance::Pending); }
        let Some(spans) = spans else { return Ok(CoverageAdvance::Run { coverage: 255, length: available }); };
        if self.span.is_none() && self.rank < spans.len() {
            let bound = 2 + 16 * demand.depth.saturating_sub(1);
            if effect.remaining_work_units()? < bound as u64 { return Ok(CoverageAdvance::Pending); }
            let (span, work) = spans.get_with_work(self.rank);
            let span = span.ok_or_else(|| ValueError::invariant("clipboard selection rank is absent"))?;
            if !effect.performed(work)? { return Ok(CoverageAdvance::Pending); }
            self.span = Some(*span);
            return Ok(CoverageAdvance::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
        }
        let Some(span) = self.span.as_ref() else { return Ok(CoverageAdvance::Run { coverage: 0, length: available }); };
        let start = span.start as usize;
        let end = start.checked_add(span.length as usize).ok_or_else(|| ValueError::invariant("clipboard selection run overflow"))?;
        if index >= end {
            if effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(CoverageAdvance::Pending); }
            self.span = None;
            self.rank += 1;
            return Ok(CoverageAdvance::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() }));
        }
        if index < start { return Ok(CoverageAdvance::Run { coverage: 0, length: available.min(start - index) }); }
        let coverage = u8::try_from(span.coverage).map_err(|_| ValueError::invariant("clipboard selection coverage exceeds one byte"))?;
        Ok(CoverageAdvance::Run { coverage, length: available.min(end - index) })
    }
}
