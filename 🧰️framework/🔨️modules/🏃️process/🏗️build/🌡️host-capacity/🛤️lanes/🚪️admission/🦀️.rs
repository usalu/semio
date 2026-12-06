//! 🚪️ Projects the shared gate roster into a lane request.
use super::{Ask, Lane, Policy};
use std::borrow::Cow;

#[derive(Clone, Copy)]
pub struct Work<'a> {
    pub id: &'a str,
    pub operation: &'a str,
    pub label: Option<&'a str>,
    pub interactive: bool,
}

impl Work<'_> {
    fn phase<'p>(&self, policy: &'p Policy) -> &'p str {
        for field in [self.operation, self.label.unwrap_or_default()] {
            let folded = if field.is_ascii() { Cow::Borrowed(field) } else { Cow::Owned(field.to_lowercase()) };
            for word in folded.split(|c: char| !c.is_ascii_alphabetic()).filter(|word| !word.is_empty()) {
                if let Some(phase) = policy.high_memory_phases.iter().find(|phase| phase.eq_ignore_ascii_case(word)) {
                    return phase;
                }
            }
        }
        "compile"
    }

    fn lane(&self, policy: &Policy) -> Lane {
        if self.interactive { Lane::Interactive } else { policy.lane(self.phase(policy), false) }
    }
}

pub struct Holding<'a> {
    pub work: Work<'a>,
    pub held_megabytes: u64,
    pub lent: bool,
    pub foreign: bool,
}

pub struct Waiting<'a> {
    pub work: Work<'a>,
    pub arrived_at_ms: u64,
}

pub struct Request<'a> {
    pub work: Work<'a>,
    pub need_megabytes: u64,
    pub wanted_megabytes: u64,
    pub waited_milliseconds: u64,
}

impl Request<'_> {
    /// 📋 Builds the lane inputs from current non-ancestor holders and queued peers.
    pub fn ask<'a>(&self, policy: &Policy, holdings: impl IntoIterator<Item = Holding<'a>>,
                   waiters: impl IntoIterator<Item = Waiting<'a>>, now_ms: u64, budget_megabytes: u64) -> Ask {
        let mut ask = Ask {
            phase: self.work.phase(policy).to_owned(), interactive: self.work.interactive,
            need_megabytes: self.need_megabytes, wanted_megabytes: self.wanted_megabytes, budget_megabytes,
            general_held_megabytes: 0, high_memory_held_megabytes: 0, interactive_held_megabytes: 0,
            high_memory_running: 0, running_total: 0, oldest_high_memory_wait_milliseconds: 0,
            waited_milliseconds: self.waited_milliseconds,
        };
        for holding in holdings {
            if holding.lent || holding.foreign || holding.work.id == self.work.id { continue; }
            ask.running_total += 1;
            let total = match holding.work.lane(policy) {
                Lane::General => &mut ask.general_held_megabytes,
                Lane::Interactive => &mut ask.interactive_held_megabytes,
                Lane::HighMemory => {
                    ask.high_memory_running += 1;
                    &mut ask.high_memory_held_megabytes
                }
            };
            *total = total.saturating_add(holding.held_megabytes);
        }
        ask.oldest_high_memory_wait_milliseconds = waiters.into_iter()
            .filter(|row| row.work.id != self.work.id && row.work.lane(policy) == Lane::HighMemory)
            .map(|row| now_ms.saturating_sub(row.arrived_at_ms)).max().unwrap_or_default();
        ask
    }
}
