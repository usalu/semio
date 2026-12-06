//! 🛤️ Host capacity lane admission shared by native scheduler consumers.

#[derive(Debug)]
#[cfg_attr(test, derive(serde::Deserialize), serde(rename_all = "camelCase"))]
pub struct Policy {
    pub interactive_reserve_megabytes: u64,
    pub high_memory_phases: Vec<String>,
    pub high_memory_concurrent: u64,
    pub starve_milliseconds: u64,
    pub alone_milliseconds: u64,
    pub poll_milliseconds: u64,
}

#[derive(Debug)]
#[cfg_attr(test, derive(serde::Deserialize), serde(rename_all = "camelCase"))]
pub struct Ask {
    pub phase: String,
    pub interactive: bool,
    pub need_megabytes: u64,
    pub wanted_megabytes: u64,
    pub budget_megabytes: u64,
    pub general_held_megabytes: u64,
    pub high_memory_held_megabytes: u64,
    pub high_memory_running: u64,
    pub interactive_held_megabytes: u64,
    pub running_total: u64,
    pub oldest_high_memory_wait_milliseconds: u64,
    pub waited_milliseconds: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(serde::Serialize), serde(rename_all = "camelCase"))]
pub enum Lane { Interactive, HighMemory, General }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(serde::Serialize), serde(rename_all = "lowercase"))]
pub enum Verdict { Admit, Wait, Alone, Refuse }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(serde::Serialize), serde(rename_all = "kebab-case"))]
pub enum Reason { Fits, NoRoom, HighMemoryBusy, StarvedHighMemoryDrain, AloneFits, ExceedsBudget }

#[derive(Debug, PartialEq, Eq)]
#[cfg_attr(test, derive(serde::Serialize), serde(rename_all = "camelCase"))]
pub struct Decision {
    pub lane: Lane,
    pub verdict: Verdict,
    pub reason: Reason,
    pub grant_megabytes: u64,
    pub retry_milliseconds: u64,
    pub room_megabytes: u64,
}

#[path = "🚪️admission/🦀️.rs"]
mod admission;
pub use admission::{Holding, Request, Waiting, Work};

impl Policy {
    fn lane(&self, phase: &str, interactive: bool) -> Lane {
        if interactive { Lane::Interactive }
        else if self.high_memory_phases.iter().any(|value| value == phase) { Lane::HighMemory }
        else { Lane::General }
    }
}

/// 🧮 Decides one request against the measured occupancy and the authored lane policy.
pub fn decide(policy: &Policy, ask: &Ask) -> Decision {
    let lane = policy.lane(&ask.phase, ask.interactive);
    let reserve = policy.interactive_reserve_megabytes.min(ask.budget_megabytes);
    let shared = (ask.budget_megabytes - reserve)
        .saturating_sub(ask.general_held_megabytes)
        .saturating_sub(ask.high_memory_held_megabytes)
        .saturating_sub(ask.interactive_held_megabytes.saturating_sub(reserve));
    let room = if ask.interactive { shared + reserve.saturating_sub(ask.interactive_held_megabytes) } else { shared };
    let answer = |verdict, reason, grant_megabytes, retry_milliseconds| Decision {
        lane, verdict, reason, grant_megabytes, retry_milliseconds, room_megabytes: room,
    };
    if ask.need_megabytes > ask.budget_megabytes {
        return answer(Verdict::Refuse, Reason::ExceedsBudget, 0, 0);
    }
    let reason = match lane {
        Lane::HighMemory if ask.high_memory_running >= policy.high_memory_concurrent => Reason::HighMemoryBusy,
        Lane::General if ask.oldest_high_memory_wait_milliseconds >= policy.starve_milliseconds => Reason::StarvedHighMemoryDrain,
        _ if room < ask.need_megabytes => Reason::NoRoom,
        _ => return answer(Verdict::Admit, Reason::Fits, ask.wanted_megabytes.max(ask.need_megabytes).min(room), 0),
    };
    if ask.waited_milliseconds >= policy.alone_milliseconds && ask.running_total == 0 {
        answer(Verdict::Alone, Reason::AloneFits, ask.need_megabytes, 0)
    } else {
        answer(Verdict::Wait, reason, 0, policy.poll_milliseconds)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
