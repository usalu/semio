//! 🧪️ Unmounted controlled retirement adapter for FindPattern::needle.

use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetirementDemand, ValueError};
use semio_framework_value::retirement::controlled::ControlledRetirement;

pub type FindNeedleRetirement = ControlledRetirement<Vec<char>>;

pub fn retain_needle(needle: Vec<char>) -> Result<FindNeedleRetirement, (ValueError, Vec<char>)> {
    ControlledRetirement::new(needle)
}

pub fn demand(owner: &FindNeedleRetirement, body: usize) -> Result<RetirementDemand, ValueError> {
    owner.selected_demand(body)
}

pub fn step(owner: &mut FindNeedleRetirement, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
    owner.step(body, effect)
}

pub fn terminal_is_empty(owner: &FindNeedleRetirement) -> bool {
    owner.terminal_is_empty()
}
