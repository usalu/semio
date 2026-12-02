//! 🔗️ The original typed Puzzle snapshot moves into a resident shared backing.

use crate::Puzzle2dSnapshot;
use semio_framework_value::{RetainedAllocationEffect, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::RetainedCloneStep;
use semio_framework_value::retirement::allocation_return::{
    publish_uninitialized_arc_from, release_uninitialized_arc_from, shared_arc_publication_demand,
    shared_arc_publication_work_demand, shared_uninitialized_demand, shared_uninitialized_work_demand,
    try_uninitialized_arc_into, uninitialized_arc_release_demand,
};
use std::mem::{ManuallyDrop, MaybeUninit};
use std::sync::Arc;

enum Stage { Allocate, Publish, Done }

/// 🪺️ Holds the exact empty backing until publication or paid cancellation.
#[derive(Default)]
pub(super) struct Puzzle2dTypedArcPreparation {
    storage: ManuallyDrop<Option<Arc<MaybeUninit<Puzzle2dSnapshot>>>>,
}

impl Puzzle2dTypedArcPreparation {
    fn stage(&self, input: &Option<Puzzle2dSnapshot>, output: &Option<Arc<Puzzle2dSnapshot>>) -> Result<Stage, ValueError> {
        match (input.is_some(), self.storage.is_some(), output.is_some()) {
            (true, false, false) => Ok(Stage::Allocate),
            (true, true, false) => Ok(Stage::Publish),
            (false, false, true) => Ok(Stage::Done),
            _ => Err(ValueError::invariant("typed snapshot Arc has inconsistent resident slots")),
        }
    }

    /// 📏️ Quotes the selected original allocation or typed handoff.
    pub(super) fn advance_demand(&self, input: &Option<Puzzle2dSnapshot>, output: &Option<Arc<Puzzle2dSnapshot>>) -> Result<(RetirementDemand, u64), ValueError> {
        Ok(match self.stage(input, output)? {
            Stage::Allocate => (shared_uninitialized_demand::<Puzzle2dSnapshot>()?, shared_uninitialized_work_demand()),
            Stage::Publish => (shared_arc_publication_demand::<Puzzle2dSnapshot>()?, shared_arc_publication_work_demand()),
            Stage::Done => (RetirementDemand::default(), 0),
        })
    }

    /// 📥️ Advances only the selected backing or output step through the supplied Original effect.
    pub(super) fn advance(&mut self, input: &mut Option<Puzzle2dSnapshot>, output: &mut Option<Arc<Puzzle2dSnapshot>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        match self.stage(input, output) {
            Ok(Stage::Allocate) => {
                let turn = try_uninitialized_arc_into(&mut self.storage, effect);
                RetainedWorkOutcome {
                    result: turn.result.map(|step| RetainedCloneStep::Progress(step.progress())),
                    work: turn.work,
                }
            }
            Ok(Stage::Publish) => publish_uninitialized_arc_from(&mut self.storage, input, output, effect),
            Ok(Stage::Done) => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(Default::default())), work: 0 },
            Err(error) => RetainedWorkOutcome { result: Err(error), work: 0 },
        }
    }

    /// 🧾️ Quotes cancellation of the empty backing without taking either caller slot.
    pub(super) fn release_demand(&self) -> (RetirementDemand, u64) {
        (uninitialized_arc_release_demand(&self.storage), u64::from(self.storage.is_some()))
    }

    /// ♻️ Returns the empty backing through its actual release grant.
    pub(super) fn release(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        release_uninitialized_arc_from(&mut self.storage, effect)
    }

    /// 🪹️ Confirms that this preparation retains no backing.
    pub(super) fn terminal_is_empty(&self) -> bool { self.storage.is_none() }
}

impl Drop for Puzzle2dTypedArcPreparation {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "typed snapshot Arc backing requires paid release or publication");
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
