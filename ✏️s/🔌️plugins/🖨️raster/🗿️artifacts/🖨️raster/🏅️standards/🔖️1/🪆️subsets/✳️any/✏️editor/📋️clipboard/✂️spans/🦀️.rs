//! ✂️ Copies original sparse selection spans into the Cut mutation under bounded grants.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetireOwned, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits};
use semio_s_artifact_raster_raster_model::{RasterSelectionSpan, RasterSelectionSpans, RasterSelectionSpansBuilder};
use std::mem::size_of;

#[derive(Default, RetireOwned)]
#[value(send_only)]
pub struct CutSpans {
    builder: Option<RasterSelectionSpansBuilder>,
    pending: Option<RasterSelectionSpan>,
    output: Option<RasterSelectionSpans>,
    rank: usize,
    original: usize,
    taken: bool,
}

#[derive(Clone, Copy)]
enum Frontier { Start, Row, Push, Finish, Advance, Take, Done }

fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }

impl CutSpans {
    fn frontier(&self, len: usize) -> Frontier {
        if self.output.is_some() || self.taken { return Frontier::Done; }
        let Some(builder) = self.builder.as_ref() else { return Frontier::Start; };
        if builder.output_ready() { return Frontier::Take; }
        if builder.finishing() { return Frontier::Advance; }
        if self.rank == len { return Frontier::Finish; }
        if !builder.accepts_row() { return Frontier::Advance; }
        if self.pending.is_some() { return Frontier::Push; }
        Frontier::Row
    }

    pub fn ready(&self) -> bool { self.output.is_some() }

    pub fn demands(&self, source: &RasterSelectionSpans) -> Result<RetirementDemand, ValueError> {
        let builder = || self.builder.as_ref().ok_or_else(|| ValueError::invariant("cut coverage builder is absent"));
        match self.frontier(source.len()) {
            Frontier::Start => Ok(fixed(size_of::<Option<RasterSelectionSpansBuilder>>() + size_of::<usize>())),
            Frontier::Row => {
                let mut demand = source.rank_observation_demand(self.rank)?;
                demand.copy_bytes = demand.copy_bytes.max(size_of::<Option<RasterSelectionSpan>>());
                Ok(demand)
            }
            Frontier::Push => builder()?.push_demands(),
            Frontier::Finish => builder()?.finish_demands(),
            Frontier::Advance => builder()?.demands(),
            Frontier::Take => builder()?.take_demands(),
            Frontier::Done => Ok(RetirementDemand::default()),
        }
    }

    pub fn advance(&mut self, source: &RasterSelectionSpans, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        let original = source as *const RasterSelectionSpans as usize;
        if self.original != 0 && self.original != original { return Err(ValueError::invariant("cut coverage source changed")); }
        let frontier = self.frontier(source.len());
        let demand = self.demands(source)?;
        if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(RetainedCloneProgress::default()); }
        let posted = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        match frontier {
            Frontier::Start => {
                if !effect.performed(1)? { return Ok(RetainedCloneProgress::default()); }
                self.builder = Some(RasterSelectionSpansBuilder::new(source.len())?);
                self.original = original;
                Ok(posted)
            }
            Frontier::Row => {
                let bound = 2 + 16 * demand.depth.saturating_sub(1);
                if effect.remaining_work_units()? < bound as u64 { return Ok(RetainedCloneProgress::default()); }
                let (row, work) = source.get_with_work(self.rank);
                let row = *row.ok_or_else(|| ValueError::invariant("cut coverage rank is absent"))?;
                if !effect.performed(work)? { return Err(ValueError::invariant("cut coverage observation exceeded its work grant")); }
                self.pending = Some(row);
                Ok(posted)
            }
            Frontier::Push => {
                let progress = self.builder.as_mut().expect("checked builder").push(&mut self.pending, effect)?.progress();
                if self.pending.is_none() { self.rank += 1; }
                Ok(progress)
            }
            Frontier::Finish => self.builder.as_mut().expect("checked builder").finish(effect).map(|step| step.progress()),
            Frontier::Advance => self.builder.as_mut().expect("checked builder").advance(effect)?.transpose().map(|step| step.map_or(Default::default(), |step| step.progress())),
            Frontier::Take => {
                self.output = self.builder.as_mut().expect("checked builder").take(effect)?;
                Ok(if self.output.is_some() { posted } else { Default::default() })
            }
            Frontier::Done => Ok(Default::default()),
        }
    }

    pub fn take(&mut self, grant: semio_framework_value::RetainedCloneGrant) -> Option<(RasterSelectionSpans, RetainedCloneProgress)> {
        let bytes = size_of::<Option<RasterSelectionSpans>>() + size_of::<bool>();
        if self.output.is_none() || !retained_clone_grant_admits(grant, fixed(bytes)) { return None; }
        self.taken = true;
        Some((self.output.take().expect("cut coverage output was checked"), RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }
}
