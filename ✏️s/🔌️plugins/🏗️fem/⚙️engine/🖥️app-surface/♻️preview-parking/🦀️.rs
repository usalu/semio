//! ♻️ Cross-turn parking of gumball preview owners: a render turn hands its displaced preview snapshot over without doing retirement work, and the mounted maintenance and close turns of the same app instance drive it to its terminal-empty witness. See [`ParkedPreviews`].

use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value::{RetainedCloneGrant, RetirementDemand, ValueError};
use semio_plugin::{PluginLifecycleFailure, PluginLifecycleStep, StepContext};

/// 🅿️ The most unfinished preview owners one thread parks; a render that finds no room paints the committed document instead of a preview.
pub const PARKED_PREVIEW_CAPACITY: usize = 32;

/// 🅿️ Bounded queue of unfinished preview retirements, oldest first, each tagged with the app instance whose turns retire it.
pub struct ParkedPreviews<T: RetireOwned> {
    owners: Vec<(u32, ControlledRetirement<T>)>,
}

impl<T: RetireOwned> ParkedPreviews<T> {
    /// 🌱️ An empty queue.
    pub const fn new() -> Self {
        Self { owners: Vec::new() }
    }

    /// 🪑️ Whether one more preview can be parked.
    pub fn has_room(&self) -> bool {
        self.owners.len() < PARKED_PREVIEW_CAPACITY
    }

    /// ⏳️ Whether this instance still owns an unfinished preview retirement.
    pub fn pending(&self, instance: u32) -> bool {
        self.owners.iter().any(|(owner, _)| *owner == instance)
    }

    /// 📥️ Takes custody of a displaced preview and advances this instance's parked owners inside the render turn's own original retirement scope while they make progress, spending at most half of the turn's items so the host keeps the rest for what follows the render; whatever waits on owners that only advance between turns, or exceeds that share, stays parked for the instance's maintenance and close turns, so the render never blocks or refuses.
    pub fn retire(&mut self, instance: u32, preview: T, cx: &mut StepContext<'_>) {
        self.owners.push((instance, ControlledRetirement::retain(preview)));
        let floor = cx.retained_grant().maximum_items / 2;
        let _ = cx.with_original_retirement(|cx| {
            while self.pending(instance) {
                let before = cx.retained_progress();
                let grant = cx.retained_grant();
                if grant.maximum_items <= floor || cx.retirement_should_yield() || self.step(instance, cx, grant).is_err() || cx.retained_progress() == before {
                    break;
                }
            }
            Ok(())
        });
    }

    /// 📏️ Quotes the next [`Self::step`] turn of this instance.
    pub fn demands(&self, instance: u32, body: usize) -> Result<RetirementDemand, ValueError> {
        match self.owners.iter().find(|(owner, _)| *owner == instance) {
            Some((_, owner)) => owner.selected_demand(body),
            None => Ok(RetirementDemand::default()),
        }
    }

    /// 🔧️ Advances the oldest unfinished preview of this instance by one funded original turn and releases it once terminal-empty.
    pub fn step(&mut self, instance: u32, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<PluginLifecycleStep, PluginLifecycleFailure> {
        let Some(index) = self.owners.iter().position(|(owner, _)| *owner == instance) else { return Ok(PluginLifecycleStep::Complete(Default::default())) };
        let owner = &mut self.owners[index].1;
        let demand = owner.selected_demand(grant.maximum_copy_bytes)?;
        let step = semio_plugin::app::original_lifecycle_effect_step(cx, grant, demand, |_, effect| {
            let body = effect.grant().maximum_copy_bytes;
            let progress = semio_plugin::app::plugin_settle_poll(owner.step(body, effect))?.progress();
            Ok((PluginLifecycleStep::Progress(progress), owner.terminal_is_empty()))
        })?;
        if self.owners[index].1.terminal_is_empty() {
            drop(self.owners.remove(index));
        }
        Ok(step)
    }
}

impl<T: RetireOwned> Default for ParkedPreviews<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: RetireOwned> Drop for ParkedPreviews<T> {
    fn drop(&mut self) {
        for (_, owner) in self.owners.drain(..) {
            if !owner.terminal_is_empty() {
                std::mem::forget(owner);
            }
        }
    }
}
