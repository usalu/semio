//! 🪪️ Kernel process identity carried by a Run receipt.

use serde_json::{Value, json};
use std::sync::OnceLock;

/// 🧷️ A PID together with its kernel birth and boot epoch.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RunOwner {
    pub pid: u64,
    pub started_at_ms: u64,
    pub boot_at_ms: u64,
}

impl RunOwner {
    /// 🕰️ Samples an exact process identity using the native host observer.
    pub fn observe(pid: u64) -> Option<Self> {
        let observed = process_identity::observe(pid)?;
        (observed.boot_at_ms <= observed.start_ms).then_some(Self {
            pid: observed.pid,
            started_at_ms: observed.start_ms,
            boot_at_ms: observed.boot_at_ms,
        })
    }

    pub(super) fn record_value(self) -> Value {
        json!({"startedAtMs":self.started_at_ms,"bootAtMs":self.boot_at_ms})
    }
}

pub(super) fn current() -> Option<RunOwner> {
    static OWNER: OnceLock<RunOwner> = OnceLock::new();
    let pid = u64::from(std::process::id());
    if let Some(owner) = OWNER.get().copied().filter(|owner| owner.pid == pid) { return Some(owner); }
    let owner = RunOwner::observe(pid)?;
    let _ = OWNER.set(owner);
    Some(owner)
}

pub(super) fn from_record(record: &Value) -> Option<RunOwner> {
    let identity = record["ownerProcess"].as_object()?;
    if identity.len() != 2 { return None; }
    let pid = record["pid"].as_u64().filter(|pid| *pid > 0 && *pid <= u64::from(u32::MAX))?;
    let started_at_ms = identity.get("startedAtMs")?.as_u64()?;
    let boot_at_ms = identity.get("bootAtMs")?.as_u64()?;
    if boot_at_ms == 0 || boot_at_ms > started_at_ms || started_at_ms > record["startedAtMs"].as_u64()? {
        return None;
    }
    Some(RunOwner { pid, started_at_ms, boot_at_ms })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Run, Seen, abandon_reason};
    use semio_framework_agent_sessions::rows;

    #[test]
    fn exact_owner_lifetime_matches_neutral_vectors() {
        let cases: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/owner-birth.json")).unwrap();
        for row in rows(&cases) {
            let record = json!({
                "pid": 42, "startedAtMs":row["runStart"], "state":"running",
                "ownerProcess":{"startedAtMs":row["ownerStart"],"bootAtMs":row["ownerBoot"]},
            });
            let birth = match row["observedStart"].as_u64() {
                None => Seen::Unknown,
                Some(0) => Seen::Gone,
                Some(at) => Seen::Born(at),
            };
            assert_eq!(abandon_reason(&record, &|_| birth, row["observedBoot"].as_u64().unwrap()), row["expected"].as_str(), "{row}");
        }
    }

    #[test]
    fn native_run_publishes_the_current_kernel_identity_when_observable() {
        let dir = std::env::temp_dir().join(format!("rr-owner-{}-{}", std::process::id(), semio_framework_agent_sessions::now()));
        let env = |_: &str| None;
        let expected = current();
        let run = Run::start_build(&dir, &["tools".to_owned(), "list".to_owned()], &env).unwrap();
        let observed = from_record(&run.record);
        if expected.is_some() { assert_eq!(observed, expected); }
        let id = run.record["id"].as_str().unwrap();
        let receipt = crate::read_receipt(&dir, id, &env, &|| false).unwrap();
        assert_eq!(receipt.owner, observed);
        run.finish(0);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
