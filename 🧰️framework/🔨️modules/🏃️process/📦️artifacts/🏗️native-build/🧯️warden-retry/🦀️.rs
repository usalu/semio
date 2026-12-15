//! 🧯️ The classification of a host warden cancellation of a Cargo pass: which cancel records belong to this still-owned attempt, and which failed passes and stages may be entered again.

/// 🧯️ A warden cancel record of a process and its ancestors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CancelRecord { pub pid: u64, pub ancestors: Vec<u64>, pub at_ms: i64 }

/// 🪪️ A warden cancel record of one exact process incarnation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartRecord { pub pid: u64, pub start: String, pub at_ms: i64 }

/// 🪪️ The observed Cargo child: its pid and its start stamp.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Child { pub pid: u64, pub start: String }

/// 🧯️ Selects only cancellations of this failed, still-owned Cargo attempt.
pub fn cargo_warden_cancels(pid: u64, started_ms: i64, status: i64, aborted: bool, records: &[CancelRecord]) -> Vec<CancelRecord> {
    if status == 0 || aborted { return Vec::new(); }
    records.iter().filter(|record| record.at_ms >= started_ms && (record.pid == pid || record.ancestors.contains(&pid))).cloned().collect()
}

/// 🪪️ Selects only the Warden cancellation of the exact observed planning process.
pub fn cargo_planning_warden_cancels(child: Option<&Child>, started_ms: i64, signal: Option<&str>, aborted: bool, records: &[StartRecord]) -> Vec<StartRecord> {
    match child {
        Some(child) if !child.start.is_empty() && signal == Some("SIGTERM") && !aborted => records.iter().filter(|record| record.pid == child.pid && record.start == child.start && record.at_ms >= started_ms).cloned().collect(),
        _ => Vec::new(),
    }
}

/// 🔐️ Authenticates the exact signalled Cargo child of an unpublished warm pass.
pub fn component_pass_warden_cancel(child: Option<&Child>, started_ms: i64, ended_ms: i64, signal: Option<&str>, aborted: bool, eligible: bool, record: Option<&StartRecord>) -> bool {
    let (Some(child), Some(record)) = (child, record) else { return false };
    !child.start.is_empty() && matches!(signal, Some("SIGTERM" | "SIGKILL")) && !aborted && eligible && record.pid == child.pid && record.start == child.start && record.at_ms >= started_ms && record.at_ms <= ended_ms
}

/// 🧾️ One stage of a failed pass: its component, its name and whether it finished.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageRow { pub component: String, pub stage: String, pub ok: bool }

/// 🧾️ Accepts only completed bookkeeping for the failed unlinked pass.
pub fn component_pass_replay_stages(pass: &str, stages: &[StageRow]) -> bool {
    stages.iter().all(|row| row.component == pass && row.ok && (row.stage == "provenance" || row.stage == "reclaim"))
}

/// 🔪️ Whether a failed stage ended because a process it ran was killed by a signal, from the messages of its failure and of the causes below it (at most eight deep).
pub fn stage_killed_by_signal(messages: &[String]) -> bool {
    messages.iter().take(8).any(|message| {
        ["signal SIGKILL", "signal SIGTERM"].iter().any(|needle| message.match_indices(needle).any(|(at, _)| {
            let word = |character: Option<char>| character.is_some_and(|character| character.is_ascii_alphanumeric() || character == '_');
            !word(message[..at].chars().next_back()) && !word(message[at + needle.len()..].chars().next())
        }))
    })
}

/// 🧾️ Whether no component of the failed driver run published a browser product yet, so the whole pass can be entered again.
pub fn component_stage_replay(stages: &[(String, bool)]) -> bool {
    stages.iter().all(|(stage, ok)| !*ok || (stage != "browser" && stage != "complete"))
}

/// 🔁️ The other failures of a component build besides its failed passes: cancelled, driver, stage or job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TempfailOthers { pub cancelled: bool, pub driver_failed: bool, pub stage_failed: bool, pub job_failed: bool }

/// 🔁️ Whether a failed component build ended only on passes that waited too long for compiler admission or memory (one flag per failed pass) and nothing else failed; the twin of `componentPassTempfailOnlyV1`.
/// @see ../🧪️tests/component-tempfail.json
pub fn component_pass_tempfail_only(failed: &[bool], others: &TempfailOthers) -> bool {
    !failed.is_empty() && failed.iter().all(|flag| *flag) && !others.cancelled && !others.driver_failed && !others.stage_failed && !others.job_failed
}
