//! 🚂️ One turn of the queue's driver: what was seen of the window's parametric run goes in, journal events and at most
//! one start, one abort and one dismissal come out. The editor verbs only translate the answer into publications and
//! host effects. A variant's run is dismissed once read, so the last normal results show again everywhere.

use super::journal;
use crate::report::Comparable;
use crate::session::run_queue::{QueueEvent, QueueRefusal, RunQueue, Sighting};
use semio_framework_tool_run::ToolRunState;

/// ⏱️ Milliseconds between two beats of the driver.
pub const BEAT_MS: u32 = 500;
/// 🔂️ A wanted start is dispatched on the first beat and again every this many.
pub const DISPATCH_EVERY: u32 = 10;
/// 🚪️ Beats after which a run that never appeared counts as failed.
pub const BEAT_LIMIT: u32 = 60;

/// 📤️ What a turn asks of the host; `again` arms the next beat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Turn {
    pub start: bool,
    pub abort: Option<u64>,
    pub dismiss: Option<u64>,
    pub again: bool,
}

/// 🚫️ The entry is settled or unknown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settled;

/// 🚂️ The queue with the journal it was folded from; every event goes to both.
pub struct Driver {
    journal: String,
    queue: RunQueue<Comparable>,
}

impl Driver {
    pub fn new(journal: &str) -> Self {
        Self { journal: journal.to_string(), queue: journal::read(journal) }
    }

    pub fn queue(&self) -> &RunQueue<Comparable> {
        &self.queue
    }

    pub fn journal(&self) -> &str {
        &self.journal
    }

    pub fn take(&mut self, events: Vec<QueueEvent<Comparable>>) {
        if events.is_empty() {
            return;
        }
        self.journal = journal::append(&self.journal, &events);
        events.into_iter().for_each(|event| self.queue.apply(event));
    }

    fn observe(&mut self, seen: Option<&Sighting<Comparable>>) {
        if let Some(seen) = seen {
            self.take(self.queue.observe(seen));
        }
    }

    fn own(&self, seen: &Sighting<Comparable>) -> bool {
        seen.tag.is_some_and(|tag| tag.queue == self.queue.id())
    }

    /// 🧹️ A run of this queue that no entry waits for is aborted while it computes and dismissed once terminal.
    fn sweep(&self, seen: Option<&Sighting<Comparable>>, turn: &mut Turn) {
        let Some(seen) = seen.filter(|seen| self.own(seen) && seen.tag != self.queue.ticket().map(|(tag, _)| tag)) else { return };
        if seen.state.is_terminal() {
            turn.dismiss = Some(seen.run);
        } else if matches!(seen.state, ToolRunState::Starting | ToolRunState::Running | ToolRunState::Paused) {
            turn.abort = Some(seen.run);
        }
    }

    /// 💓️ One beat. `held` is whether this window still holds the normal run back; losing the hold cancels the queue.
    /// A start is wanted only while no run of this queue, or none that has not recorded its tag yet, is still alive.
    pub fn advance(&mut self, seen: Option<&Sighting<Comparable>>, revision: [u8; 32], held: bool, resume: bool) -> Turn {
        self.observe(seen);
        if !held {
            self.take(self.queue.cancel());
        }
        if resume {
            let tag = self.queue.ticket().map(|(tag, _)| tag);
            self.take(self.queue.resume(seen.filter(|seen| seen.tag == tag).map(|seen| seen.run)));
        }
        self.take(self.queue.supersede(revision));
        let mut turn = Turn::default();
        if !seen.is_some_and(|seen| !seen.state.is_terminal() && (seen.tag.is_none() || self.own(seen))) {
            self.take(self.queue.beat(BEAT_LIMIT));
            turn.start = self.queue.requested().is_some() && self.queue.attempts() % DISPATCH_EVERY == 1;
        }
        self.sweep(seen, &mut turn);
        turn.again = self.queue.active() || seen.is_some_and(|seen| self.own(seen));
        turn
    }

    /// ✂️ Cancels one entry or all of them.
    pub fn cancel(&mut self, entry: Option<usize>, seen: Option<&Sighting<Comparable>>) -> Result<Turn, Settled> {
        self.observe(seen);
        match entry {
            None => self.take(self.queue.cancel()),
            Some(index) => {
                let events = self.queue.skip(index);
                if events.is_empty() {
                    return Err(Settled);
                }
                self.take(events);
            }
        }
        let mut turn = Turn::default();
        self.sweep(seen, &mut turn);
        Ok(turn)
    }

    /// ⏭️ Goes on with the changed model.
    pub fn continue_with(&mut self, revision: [u8; 32]) -> Result<(), QueueRefusal> {
        let events = self.queue.continue_with(revision)?;
        self.take(events);
        Ok(())
    }

    /// 🗑️ Forgets an ended queue.
    pub fn discard(&mut self) -> Result<(), QueueRefusal> {
        let events = self.queue.discard()?;
        self.take(events);
        Ok(())
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
