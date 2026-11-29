//! 📮️ Spawn acknowledgement: the guest marks a job as current only in intent. The host owns whether the `Effect::SpawnJob` that carried it was admitted, refused or dropped with its batch, and answers with an event naming the job: the job's admission is the acknowledgement, a typed refusal (`Event::JobCompleted` with an error for a job that never started) is the refusal. The unacknowledged state in [`SpawnAck`] stays the source of truth; each refusal re-issues the spawn exactly once, a bounded number of times, and the last one ends in a coded, visible refusal.

use std::cell::RefCell;

/// 📮️ Refusals one spawn may take before it ends in a coded refusal.
pub const SPAWN_REFUSAL_LIMIT: u32 = 3;

/// 🏷️ The code a spawn that exhausted its refusals ends with.
pub const SPAWN_REFUSED_CODE: &str = "job.spawn-refused";

/// 📮️ What one refusal event obliges the guest to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnRefusal {
    /// 🔁️ Re-issue the very same spawn once.
    Repeat,
    /// 🛑️ The bound is spent: report [`SPAWN_REFUSED_CODE`] and stop.
    Exhausted,
    /// ✅️ The job was already admitted: a later failure is the job's own, not a refusal.
    Ignored,
}

/// 📮️ One emitted spawn: acknowledged by the job's admission, or owed a repeat per refusal event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpawnAck {
    acknowledged: bool,
    refusals: u32,
    repeat: bool,
    exhausted: bool,
    reported: bool,
    replaces: Option<u64>,
}

impl SpawnAck {
    /// 📮️ A spawn just emitted and not yet acknowledged.
    pub const fn emitted() -> Self {
        Self::emitted_replacing(None)
    }

    /// 📮️ A spawn emitted in one batch with the cancel of the job it replaces: the cancel is repeated with every repeat of the spawn until the spawn is acknowledged, because a cancel lost with its batch leaves the old job running in its close stage forever.
    pub const fn emitted_replacing(replaces: Option<u64>) -> Self {
        Self { acknowledged: false, refusals: 0, repeat: false, exhausted: false, reported: false, replaces }
    }

    /// ✅️ The replaced job ended by itself or by a delivered cancel: a repeat must not cancel it again, a cancel of an already ended job being a host fault.
    pub fn forget_replaced(&mut self, job: u64) {
        if self.replaces == Some(job) {
            self.replaces = None;
        }
    }

    /// 🛑️ The job whose cancel still travels with this spawn; none once the spawn is acknowledged.
    pub const fn replaces(&self) -> Option<u64> {
        if self.acknowledged { None } else { self.replaces }
    }

    /// ✅️ The host admitted the job; no refusal can concern it any more.
    pub fn acknowledge(&mut self) {
        self.acknowledged = true;
        self.repeat = false;
    }

    pub const fn is_acknowledged(&self) -> bool {
        self.acknowledged
    }

    pub const fn is_exhausted(&self) -> bool {
        self.exhausted
    }

    /// 🚫️ The host refused or dropped the spawn: arms exactly one repeat until the bound is spent.
    pub fn refuse(&mut self) -> SpawnRefusal {
        if self.acknowledged || self.exhausted {
            return SpawnRefusal::Ignored;
        }
        self.refusals += 1;
        if self.refusals >= SPAWN_REFUSAL_LIMIT {
            self.exhausted = true;
            self.repeat = false;
            return SpawnRefusal::Exhausted;
        }
        self.repeat = true;
        SpawnRefusal::Repeat
    }

    /// 🛑️ True exactly once after the bound was spent: the guest reports [`SPAWN_REFUSED_CODE`] then.
    pub fn take_exhausted_notice(&mut self) -> bool {
        self.exhausted && !std::mem::replace(&mut self.reported, true)
    }

    /// 🔁️ Consumes the armed repeat: true exactly once per refusal.
    pub fn take_repeat(&mut self) -> bool {
        std::mem::take(&mut self.repeat)
    }
}

/// 🚫️ A refusal observer: the guest app that owns jobs of a kind answers the refusal of one of them.
pub type SpawnRefusalObserver = fn(job: u64, reason: &[u8]);

thread_local! {
    static OBSERVERS: RefCell<Vec<SpawnRefusalObserver>> = const { RefCell::new(Vec::new()) };
}

/// 🚫️ Registers one observer once; registering the same function again changes nothing.
pub fn register_spawn_refusal_observer(observer: SpawnRefusalObserver) {
    OBSERVERS.with(|observers| {
        let mut observers = observers.borrow_mut();
        if !observers.iter().any(|known| *known as usize == observer as usize) {
            observers.push(observer);
        }
    });
}

/// 🚫️ Delivers the host's refusal event of `job` to every observer; observers ignore jobs they do not own or already run.
pub fn notify_spawn_refused(job: u64, reason: &[u8]) {
    let observers = OBSERVERS.with(|observers| observers.borrow().clone());
    for observer in observers {
        observer(job, reason);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 📮️ LAW: over the language-agnostic vectors, every refusal event arms exactly one repeat until the bound, the bound ends in the coded refusal, and an acknowledged spawn ignores refusals.
    #[test]
    fn refusal_events_drive_the_spawn_over_the_language_agnostic_vectors() {
        let vectors: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("vectors parse");
        assert_eq!(vectors["refusalLimit"].as_u64(), Some(u64::from(SPAWN_REFUSAL_LIMIT)));
        assert_eq!(vectors["code"].as_str(), Some(SPAWN_REFUSED_CODE));
        for case in vectors["cases"].as_array().expect("cases") {
            let mut ack = SpawnAck::emitted_replacing(Some(7));
            let mut trace = Vec::new();
            for step in case["steps"].as_array().expect("steps") {
                match step.as_str().expect("step") {
                    "acknowledge" => ack.acknowledge(),
                    "refuse" => trace.push(format!("{:?}", ack.refuse()).to_lowercase()),
                    "take" => trace.push(ack.take_repeat().to_string()),
                    "forget" => ack.forget_replaced(7),
                    "replaces" => trace.push(format!("{:?}", ack.replaces())),
                    other => panic!("unknown step {other}"),
                }
            }
            let expected: Vec<String> = case["trace"].as_array().expect("trace").iter().map(|value| value.as_str().expect("text").to_owned()).collect();
            assert_eq!(trace, expected, "{}", case["name"]);
        }
    }
}
