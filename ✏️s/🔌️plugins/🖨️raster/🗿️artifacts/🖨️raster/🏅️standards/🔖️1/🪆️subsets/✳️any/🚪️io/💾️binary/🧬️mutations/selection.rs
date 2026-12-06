//! 🧮️ Original selection rows enter packed coverage in admitted turns.

use super::{failed, fixed};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetireOwned, RetirementDemand, ValueError};
use semio_s_artifact_raster_raster_model::{RasterSelectionSpan, RasterSelectionSpans, RasterSelectionSpansBuilder};
use std::mem::size_of;

#[derive(Default, RetireOwned)]
#[value(send_only)]
pub(super) struct Selection {
    builder: Option<RasterSelectionSpansBuilder>,
    pending: Option<RasterSelectionSpan>,
    output: Option<RasterSelectionSpans>,
    rank: usize,
}

#[derive(Clone, Copy)]
enum Frontier {
    Start,
    Row,
    Push,
    Finish,
    Advance,
    Take,
}

impl Selection {
    pub(super) fn ready(&self) -> bool {
        self.output.is_some()
    }

    pub(super) fn take(&mut self) -> Option<RasterSelectionSpans> {
        self.output.take()
    }

    fn frontier(&self, len: usize) -> Frontier {
        let Some(builder) = self.builder.as_ref() else {
            return Frontier::Start;
        };
        if builder.output_ready() {
            return Frontier::Take;
        }
        if builder.finishing() {
            return Frontier::Advance;
        }
        if self.rank == len {
            return Frontier::Finish;
        }
        if !builder.accepts_row() {
            return Frontier::Advance;
        }
        if self.pending.is_some() {
            return Frontier::Push;
        }
        Frontier::Row
    }

    pub(super) fn demand(&self, len: usize) -> Result<RetirementDemand, ValueError> {
        let builder = || self.builder.as_ref().ok_or_else(failed);
        match self.frontier(len) {
            Frontier::Start => Ok(fixed(size_of::<Option<RasterSelectionSpansBuilder>>())),
            Frontier::Row => Ok(fixed(size_of::<Option<RasterSelectionSpan>>())),
            Frontier::Push => builder()?.push_demands(),
            Frontier::Finish => builder()?.finish_demands(),
            Frontier::Advance => builder()?.demands(),
            Frontier::Take => builder()?.take_demands(),
        }
    }

    pub(super) fn work(&self, len: usize) -> Result<u64, ValueError> {
        if matches!(self.frontier(len), Frontier::Advance) { self.builder.as_ref().ok_or_else(failed)?.advance_work_demand() } else { Ok(1) }
    }

    pub(super) fn step(&mut self, source: &[RasterSelectionSpan], effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        let demand = self.demand(source.len())?;
        let posted = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        match self.frontier(source.len()) {
            Frontier::Push => {
                let progress = self.builder.as_mut().ok_or_else(failed)?.push(&mut self.pending, effect)?.progress();
                if self.pending.is_none() {
                    self.rank += 1;
                }
                Ok(progress)
            }
            Frontier::Finish => self.builder.as_mut().ok_or_else(failed)?.finish(effect).map(|step| step.progress()),
            Frontier::Advance => {
                let turn = self.builder.as_mut().ok_or_else(failed)?.advance(effect)?;
                turn.transpose().map(|step| step.map_or(Default::default(), |step| step.progress()))
            }
            Frontier::Take => {
                self.output = self.builder.as_mut().ok_or_else(failed)?.take(effect)?;
                Ok(if self.output.is_some() { posted } else { Default::default() })
            }
            frontier @ (Frontier::Start | Frontier::Row) => {
                if !effect.performed(1)? {
                    return Ok(Default::default());
                }
                if matches!(frontier, Frontier::Start) {
                    self.builder = Some(RasterSelectionSpansBuilder::new(source.len())?);
                } else {
                    self.pending = Some(*source.get(self.rank).ok_or_else(failed)?);
                }
                Ok(posted)
            }
        }
    }
}
