//! 🔁️ The rule both shells follow for a finished action whose publication the document overtook: it is held until the program
//! confirms or refuses it, run again unchanged while the refusal is [`STALE_FAULT_CODE`], at most [`RERUN_LIMIT`] times and
//! never after a later action that could change what it means. The TypeScript twin is `🟦️.ts` beside this file; both run
//! `🧪️tests/🧫️fixtures/🔣️.json`.

use std::collections::VecDeque;

pub const STALE_FAULT_CODE: &str = "interactive-job.stale";
pub const RERUN_LIMIT: u32 = 8;
pub const HELD_CAPACITY: usize = 32;
pub const HELD_BYTES: usize = 1 << 20;

/// 👀️ Verbs that only look: every other later action supersedes what is held, so a rerun never runs out of order.
pub const PASSIVE_VERBS: [&str; 4] = ["canvasPointerMove", "interactionHover", "canvasDragOver", "canvasDragLeave"];

/// 📦️ One action held until its operation settles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held<A, K = u64> {
    pub operation: K,
    pub attempt: u32,
    pub bytes: usize,
    pub superseded: bool,
    pub action: A,
}

/// ⚖️ What a settled operation means for the action held for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict<A, K = u64> {
    Confirmed(Held<A, K>),
    Rerun(Held<A, K>),
    Refused(Held<A, K>),
}

/// ⚖️ Whether a refusal of attempt `attempt` with `code` is answered by running the action again.
pub fn reruns(code: &str, attempt: u32, superseded: bool) -> bool {
    code == STALE_FAULT_CODE && attempt < RERUN_LIMIT && !superseded
}

/// 📒️ The held actions of one program instance, oldest first, bounded in number and bytes.
#[derive(Debug)]
pub struct RerunLedger<A, K = u64> {
    held: VecDeque<Held<A, K>>,
}

impl<A, K> Default for RerunLedger<A, K> {
    fn default() -> Self {
        Self { held: VecDeque::new() }
    }
}

impl<A, K: PartialEq> RerunLedger<A, K> {
    /// 📥️ Holds an unsettled action and returns what no longer fits, oldest first: those stay unconfirmed and are told.
    pub fn hold(&mut self, operation: K, attempt: u32, bytes: usize, action: A) -> Vec<Held<A, K>> {
        self.held.push_back(Held { operation, attempt, bytes, superseded: false, action });
        let mut dropped = Vec::new();
        while self.held.len() > HELD_CAPACITY || self.held.iter().map(|held| held.bytes).sum::<usize>() > HELD_BYTES {
            dropped.extend(self.held.pop_front());
        }
        dropped
    }

    /// 🔎️ Whether this exact operation identity is held.
    pub fn contains(&self, operation: &K) -> bool { self.held.iter().any(|held| &held.operation == operation) }

    /// 🚦️ Notes a later action sent to the same instance.
    pub fn dispatched(&mut self, verb: &str) {
        if !PASSIVE_VERBS.contains(&verb) {
            self.held.iter_mut().for_each(|held| held.superseded = true);
        }
    }

    /// 🏁️ Settles the operation once: a second answer for it finds nothing, so nothing runs twice.
    pub fn settle(&mut self, operation: K, fault: Option<&str>) -> Option<Verdict<A, K>> {
        let at = self.held.iter().position(|held| held.operation == operation)?;
        let mut held = self.held.remove(at)?;
        Some(match fault {
            None => Verdict::Confirmed(held),
            Some(code) if reruns(code, held.attempt, held.superseded) => {
                held.attempt += 1;
                Verdict::Rerun(held)
            }
            Some(_) => Verdict::Refused(held),
        })
    }

    /// 🚪️ Gives everything up when the instance's document is replaced; nothing held is ever run against another document.
    pub fn close(&mut self) -> Vec<Held<A, K>> {
        self.held.drain(..).collect()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
