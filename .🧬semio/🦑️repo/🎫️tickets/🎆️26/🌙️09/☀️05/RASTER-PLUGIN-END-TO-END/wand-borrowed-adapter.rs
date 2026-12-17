//! 🧪️ Drives the staged scoped flood using actual original effect grants.
use crate::{candidate::BorrowedFlood, spec::{BorrowedWandCandidate, Frame}};
use semio_framework_pixels::{BlockingTurns, EffectTurns};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep, RetainedWorkPoll, retirement::controlled::ControlledRetirement};
use std::sync::Arc;

pub struct BorrowedWand {
    work: Option<BorrowedFlood<Frame>>,
    retirement: Option<ControlledRetirement<BorrowedFlood<Frame>>>,
    last_work: usize,
    last_copy: usize,
}

impl BorrowedWandCandidate for BorrowedWand {
    type Failure = String;

    fn new(source: &Arc<Frame>, width: u32, height: u32, seed: [u32; 2], tolerance: u8) -> Result<Self, Self::Failure> {
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 8192, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 64 };
        let mut turns = BlockingTurns::new(1);
        let (work, progress) = turns.turn(grant, |effect| BorrowedFlood::admit(source, width, height, seed, tolerance, effect)).map_err(|error| error.to_string())?.map_err(|error| error.to_string())?.ok_or_else(|| "flood birth was not funded".to_owned())?;
        if !progress.fits(grant) || progress.retained_capacity_bytes != 0 { return Err("flood source birth reported unexpected allocation".to_owned()); }
        Ok(Self { work: Some(work), retirement: None, last_work: 0, last_copy: 0 })
    }

    fn advance(&mut self, source: &Arc<Frame>, budget: usize, selection: Option<&[u8]>) -> Result<bool, Self::Failure> {
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 8192, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 64 };
        let work = self.work.as_mut().ok_or_else(|| "flood is closing".to_owned())?;
        let mut turns = BlockingTurns::new(budget as u64);
        let step = turns.turn(grant, |effect| work.advance(source, selection, effect)).map_err(|error| error.to_string())?.map_err(|error| error.to_string())?;
        self.last_work = work.last_work_units();
        self.last_copy = step.progress().copied_bytes;
        Ok(matches!(step, RetainedCloneStep::Complete(_)))
    }

    fn result(&self) -> Result<&[u8], Self::Failure> { self.work.as_ref().ok_or_else(|| "flood is closing".to_owned())?.result().map_err(|error| error.to_string()) }
    fn last_work_units(&self) -> usize { self.last_work }
    fn last_copy_bytes(&self) -> usize { self.last_copy }

    fn cancel_and_retire(&mut self, budget: usize, release: usize) -> Result<bool, Self::Failure> {
        if self.retirement.is_none() {
            let work = self.work.take().ok_or_else(|| "flood is absent".to_owned())?;
            self.retirement = Some(ControlledRetirement::retain(work));
        }
        let close = self.retirement.as_mut().unwrap();
        if close.terminal_is_empty() { return Ok(true); }
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 8192, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: release, maximum_depth: 64 };
        let mut turns = BlockingTurns::new(budget as u64);
        if let RetainedWorkPoll::Complete(turn) = turns.turn(grant, |effect| close.step(8192, effect)).map_err(|error| error.to_string())? { turn.result.map_err(|error| error.to_string())?; }
        Ok(close.terminal_is_empty())
    }
}
