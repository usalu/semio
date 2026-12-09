//! ♻️ Resident and parked gumball previews: the preview of the open gesture's current tick stays resident between renders and is painted by every canvas window of that tick, a superseded one is parked without retirement work in the render turn, and the mounted maintenance and close turns of the same app instance drive parked ones to their terminal-empty witness. See [`ParkedPreviews`].

use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value::{RetainedCloneGrant, RetirementDemand, ValueError};
use semio_plugin::{PluginLifecycleFailure, PluginLifecycleStep, StepContext};

/// 🅿️ The most preview owners one thread holds, resident and parked together; a render that finds no room paints the committed document instead of a preview.
pub const PARKED_PREVIEW_CAPACITY: usize = 32;

struct Parked<T: RetireOwned> {
    instance: u32,
    tick: Option<u64>,
    owner: ControlledRetirement<T>,
}

/// 🅿️ Bounded queue of preview owners, oldest first, each tagged with the app instance whose turns retire it; the one tagged with a tick key is the resident preview of that instance's open gesture and waits for its tick to be superseded or its gesture to end.
pub struct ParkedPreviews<T: RetireOwned> {
    owners: Vec<Parked<T>>,
    steps: usize,
    turns: usize,
}

impl<T: RetireOwned> ParkedPreviews<T> {
    /// 🌱️ An empty queue.
    pub const fn new() -> Self {
        Self { owners: Vec::new(), steps: 0, turns: 0 }
    }

    /// 🪑️ Whether one more preview can be held.
    pub fn has_room(&self) -> bool {
        self.owners.len() < PARKED_PREVIEW_CAPACITY
    }

    /// ⏳️ Whether this instance still owns a superseded preview whose retirement the maintenance turns drive; its resident preview is no maintenance work.
    pub fn pending(&self, instance: u32) -> bool {
        self.owners.iter().any(|parked| parked.instance == instance && parked.tick.is_none())
    }

    /// 🫙️ Whether this instance still owns any preview, resident or parked, which its close turns must retire.
    pub fn holds(&self, instance: u32) -> bool {
        self.owners.iter().any(|parked| parked.instance == instance)
    }

    /// 🔢️ How many funded retirement steps this queue ran since it was created, inside render turns and host turns together.
    pub const fn steps(&self) -> usize {
        self.steps
    }

    /// 🧮️ How many host maintenance or close turns drove this queue since it was created; the steps beyond these ran inside render turns.
    pub const fn turns(&self) -> usize {
        self.turns
    }

    /// 🎨️ Paints with the preview of the open gesture's tick `key` of `instance`, or with `None` when no gesture is open or the queue has no room. The tick's preview is built once by `build` and stays resident, so every canvas window of the tick paints the same snapshot and a render never builds or retires one for a sibling; the next tick or the gesture's end parks the superseded preview, and the render turn spends at most half of its items on retiring parked ones, the rest waits for the maintenance and close turns.
    pub fn paint<R>(&mut self, instance: u32, key: Option<u64>, build: impl FnOnce() -> Option<T>, paint: impl FnOnce(Option<&T>) -> R, cx: &mut StepContext<'_>) -> R {
        let painted = match self.owners.iter().position(|parked| parked.instance == instance && parked.tick.is_some()) {
            Some(index) if self.owners[index].tick == key => paint(self.owners[index].owner.original()),
            resident => {
                if let Some(index) = resident {
                    self.owners[index].tick = None;
                }
                let built = key.filter(|_| self.has_room()).and_then(|_| build());
                match built {
                    Some(preview) => {
                        self.owners.push(Parked { instance, tick: key, owner: ControlledRetirement::retain(preview) });
                        paint(self.owners.last().and_then(|parked| parked.owner.original()))
                    }
                    None => paint(None),
                }
            }
        };
        self.retire_within_render(instance, cx);
        painted
    }

    /// 🧹️ Advances this instance's parked owners inside the render turn's own original retirement scope while they make progress, spending at most half of the turn's items.
    fn retire_within_render(&mut self, instance: u32, cx: &mut StepContext<'_>) {
        let floor = cx.retained_grant().maximum_items / 2;
        let _ = cx.with_original_retirement(|cx| {
            while self.pending(instance) {
                let before = cx.retained_progress();
                let grant = cx.retained_grant();
                if grant.maximum_items <= floor || cx.retirement_should_yield() || self.advance(instance, false, cx, grant).is_err() || cx.retained_progress() == before {
                    break;
                }
            }
            Ok(())
        });
    }

    /// 📏️ Quotes the next [`Self::step`] turn of this instance; a closing instance also quotes its resident preview.
    pub fn demands(&self, instance: u32, closing: bool, body: usize) -> Result<RetirementDemand, ValueError> {
        match self.owners.iter().find(|parked| parked.instance == instance && (closing || parked.tick.is_none())) {
            Some(parked) => parked.owner.selected_demand(body),
            None => Ok(RetirementDemand::default()),
        }
    }

    /// 🔧️ One host maintenance or close turn: advances the oldest unfinished preview of this instance by one funded original step and releases it once terminal-empty; a cold preview retires in that one step.
    pub fn step(&mut self, instance: u32, closing: bool, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<PluginLifecycleStep, PluginLifecycleFailure> {
        self.turns += 1;
        self.advance(instance, closing, cx, grant)
    }

    fn advance(&mut self, instance: u32, closing: bool, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<PluginLifecycleStep, PluginLifecycleFailure> {
        let Some(index) = self.owners.iter().position(|parked| parked.instance == instance && (closing || parked.tick.is_none())) else { return Ok(PluginLifecycleStep::Complete(Default::default())) };
        self.steps += 1;
        let owner = &mut self.owners[index].owner;
        let demand = owner.selected_demand(grant.maximum_copy_bytes)?;
        let step = semio_plugin::app::original_lifecycle_effect_step(cx, grant, demand, |_, effect| {
            let body = effect.grant().maximum_copy_bytes;
            let progress = semio_plugin::app::plugin_settle_poll(owner.step(body, effect))?.progress();
            Ok((PluginLifecycleStep::Progress(progress), owner.terminal_is_empty()))
        })?;
        if self.owners[index].owner.terminal_is_empty() {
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
        for parked in self.owners.drain(..) {
            if !parked.owner.terminal_is_empty() {
                std::mem::forget(parked.owner);
            }
        }
    }
}
