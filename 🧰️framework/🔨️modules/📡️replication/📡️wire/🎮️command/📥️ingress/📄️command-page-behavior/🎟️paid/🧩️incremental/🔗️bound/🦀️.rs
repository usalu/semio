//! 🔗️ Incremental command page with a single borrowed original for its entire lifetime.
use super::{FixedCommandPage, PartialFixedCommandPage};
use semio_framework_value::{
    RetainedAllocationEffect, RetainedCloneRef, RetainedCloneStep, RetainedWorkOutcome,
    RetirementDemand, ValueError, ValueRefusalKind,
};

/// 🔗️ Keeps the issued original live until the owned page is released or handed off.
pub struct BoundPartialFixedCommandPage<'source> {
    source: RetainedCloneRef<'source, [u8]>,
    page: Option<PartialFixedCommandPage>,
}

impl<'source> BoundPartialFixedCommandPage<'source> {
    /// 🧭️ Selects one issued original without allocating or acquiring another lease.
    pub fn new(source: RetainedCloneRef<'source, [u8]>) -> Self {
        Self { source, page: None }
    }

    /// 📏️ Quotes the fixed allocation and partial page owner.
    pub fn birth_demand(&self) -> Result<RetirementDemand, ValueError> {
        PartialFixedCommandPage::birth_demand(self.source.get().len())
    }

    /// 🌱️ Allocates under the caller’s original effect.
    pub fn birth_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        PartialFixedCommandPage::birth_step(self.source, &mut self.page, effect)
    }

    /// 📍️ Reports the initialized physical prefix.
    pub fn initialized(&self) -> usize {
        self.page.as_ref().map_or(0, PartialFixedCommandPage::initialized)
    }

    /// 🪪️ Observes the retained allocation without reading uninitialized storage.
    pub fn backing_identity(&self) -> Option<*const u8> {
        self.page.as_ref().and_then(PartialFixedCommandPage::backing_identity)
    }

    /// ✍️ Initializes the next funded prefix of the same original.
    pub fn fill_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        match self.page.as_mut() {
            Some(page) => page.fill_step(self.source, effect),
            None => RetainedWorkOutcome {
                result: Err(ValueError::literal(ValueRefusalKind::InvalidValue, "partial page source is absent")),
                work: 0,
            },
        }
    }

    /// 🧾️ Transfers the one initialized allocation to its fixed page owner.
    pub fn finish_step(&mut self, output: &mut Option<FixedCommandPage>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        PartialFixedCommandPage::finish_step(self.source, &mut self.page, output, effect)
    }

    /// 📏️ Quotes release of the original physical backing.
    pub fn close_demand(&self) -> RetirementDemand {
        self.page.as_ref().map_or_else(Default::default, PartialFixedCommandPage::close_demand)
    }

    /// 🧹️ Retires the page backing while its original remains live.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        let Some(page) = self.page.as_mut() else {
            return RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(Default::default())), work: 0 };
        };
        let outcome = page.close_step(effect);
        if matches!(&outcome.result, Ok(RetainedCloneStep::Complete(_))) {
            self.page = None;
        }
        outcome
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
