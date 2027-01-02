//! 🚂️ One turn of the queue's driver: what was seen of the window's parametric run goes in, journal events and at most
//! one start, one abort and one dismissal come out. The editor verbs only translate the answer into publications and
//! host effects. A variant's run is dismissed once read, so the last normal results show again everywhere.

use super::journal;
pub use super::journal::JournalFull;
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

/// 🚫️ A requested change could not be applied to the queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriverRefusal {
    Settled,
    Queue(QueueRefusal),
    Journal(JournalFull),
}

impl From<JournalFull> for DriverRefusal {
    fn from(error: JournalFull) -> Self { Self::Journal(error) }
}

/// 🚂️ The queue with the journal it was folded from; every event goes to both.
pub struct Driver {
    journal: String,
    queue: RunQueue<Comparable>,
}

impl Driver {
    pub fn new(journal: &str) -> Result<Self, JournalFull> {
        Ok(Self { queue: journal::read(journal)?, journal: journal.to_owned() })
    }

    pub fn queue(&self) -> &RunQueue<Comparable> {
        &self.queue
    }

    pub fn journal(&self) -> &str {
        &self.journal
    }

    pub fn take(&mut self, events: Vec<QueueEvent<Comparable>>) -> Result<(), JournalFull> {
        if events.is_empty() {
            return Ok(());
        }
        let next = journal::append(&self.journal, &events)?;
        self.queue = journal::read(&next)?;
        self.journal = next;
        Ok(())
    }

    fn observe(&mut self, seen: Option<&Sighting<Comparable>>) -> Result<(), JournalFull> {
        if let Some(seen) = seen {
            self.take(self.queue.observe(seen))?;
        }
        Ok(())
    }

    fn staged<T, E>(&mut self, run: impl FnOnce(&mut Self) -> Result<T, E>) -> Result<T, E> {
        let mut next = Self { journal: self.journal.clone(), queue: self.queue.clone() };
        let answer = run(&mut next)?;
        *self = next;
        Ok(answer)
    }

    fn own(&self, seen: &Sighting<Comparable>) -> bool {
        seen.tag.is_some_and(|tag| tag.queue == self.queue.id())
    }

    fn current_sighting(&self, seen: &Sighting<Comparable>) -> bool {
        seen.tag == self.queue.ticket().map(|(tag, _)| tag)
            && self.queue.running().is_none_or(|run| run == seen.run)
    }

    /// 🧹️ A run of this queue that no entry waits for is aborted while it computes and dismissed once terminal.
    fn sweep(&self, seen: Option<&Sighting<Comparable>>, turn: &mut Turn) {
        let Some(seen) = seen.filter(|seen| self.own(seen) && !self.current_sighting(seen)) else { return };
        if seen.state.is_terminal() {
            turn.dismiss = Some(seen.run);
        } else if matches!(seen.state, ToolRunState::Starting | ToolRunState::Running | ToolRunState::Paused) {
            turn.abort = Some(seen.run);
        }
    }

    /// 💓️ One beat. `held` is whether this window still holds the normal run back; losing the hold cancels the queue.
    /// A start is wanted only while no run of this queue, or none that has not recorded its tag yet, is still alive.
    pub fn advance(&mut self, seen: Option<&Sighting<Comparable>>, revision: [u8; 32], held: bool, resume: bool) -> Result<Turn, JournalFull> {
        self.staged(|next| {
            next.observe(seen)?;
            if !held {
                next.take(next.queue.cancel())?;
            }
            if resume {
                let tag = next.queue.ticket().map(|(tag, _)| tag);
                next.take(next.queue.resume(seen.filter(|seen| seen.tag == tag).map(|seen| seen.run)))?;
            }
            next.take(next.queue.supersede(revision))?;
            let mut turn = Turn::default();
            if !seen.is_some_and(|seen| !seen.state.is_terminal() && (seen.tag.is_none() || next.own(seen))) {
                next.take(next.queue.beat(BEAT_LIMIT))?;
                turn.start = next.queue.requested().is_some() && next.queue.attempts() % DISPATCH_EVERY == 1;
            }
            next.sweep(seen, &mut turn);
            turn.again = next.queue.active() || seen.is_some_and(|seen| next.own(seen));
            Ok(turn)
        })
    }

    /// ✂️ Cancels one entry or all of them.
    pub fn cancel(&mut self, entry: Option<usize>, seen: Option<&Sighting<Comparable>>) -> Result<Turn, DriverRefusal> {
        self.staged(|next| {
            next.observe(seen)?;
            let events = match entry {
                None => next.queue.cancel(),
                Some(index) => {
                    let events = next.queue.skip(index);
                    if events.is_empty() {
                        return Err(DriverRefusal::Settled);
                    }
                    events
                }
            };
            next.take(events)?;
            let mut turn = Turn::default();
            next.sweep(seen, &mut turn);
            Ok(turn)
        })
    }

    /// ⏭️ Goes on with the changed model.
    pub fn continue_with(&mut self, revision: [u8; 32]) -> Result<(), DriverRefusal> {
        let events = self.queue.continue_with(revision).map_err(DriverRefusal::Queue)?;
        Ok(self.take(events)?)
    }

    /// 🗑️ Forgets an ended queue.
    pub fn discard(&mut self) -> Result<(), DriverRefusal> {
        let events = self.queue.discard().map_err(DriverRefusal::Queue)?;
        Ok(self.take(events)?)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
