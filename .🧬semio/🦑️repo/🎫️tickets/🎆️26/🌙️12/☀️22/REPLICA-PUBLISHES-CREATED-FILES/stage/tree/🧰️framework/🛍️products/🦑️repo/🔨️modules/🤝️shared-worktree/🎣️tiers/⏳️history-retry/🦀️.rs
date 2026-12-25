//! ⏳️ When a put that waits for the committed history asks git again, and when its wait is reported (twin of `🟦️.ts`).
//! @see ./🧬️schema/🔣️.json `HistoryRetryPolicy` (vectors `🧪️tests/🧫️fixtures/🔣️.json`)

use serde_json::Value;
use std::sync::LazyLock;

static POLICY: LazyLock<[u64; 4]> = LazyLock::new(|| {
    let schema: Value = serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("history retry schema");
    ["firstMilliseconds", "factor", "maximumMilliseconds", "reportAttempts"].map(|key| schema["definitions"]["HistoryRetryPolicy"]["const"][key].as_u64().expect("history retry policy"))
});

/// ⏳️ The failed questions about one path (schema `HistoryRetry`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HistoryRetry { pub attempts: u64, pub since_ms: u64, pub next_ms: u64 }

/// ⏰️ Whether git is asked about a path at `now`: nothing failed yet, the pause is over, or the clock was set back by more than the longest pause.
pub fn history_due(row: Option<&HistoryRetry>, now: u64) -> bool { row.is_none_or(|row| now >= row.next_ms || row.next_ms - now > POLICY[2]) }

/// 📈️ What is remembered after a question at `now` that git did not decide.
pub fn history_failed(row: Option<&HistoryRetry>, now: u64) -> HistoryRetry {
    let [first, factor, maximum, _] = *POLICY;
    let attempts = row.map_or(0, |row| row.attempts) + 1;
    let pause = (1..attempts).try_fold(first, |pause, _| pause.checked_mul(factor).filter(|pause| *pause < maximum)).unwrap_or(maximum);
    HistoryRetry { attempts, since_ms: row.map_or(now, |row| row.since_ms), next_ms: now.saturating_add(pause) }
}

/// 📣️ Whether the wait of a path belongs to the `history-unreadable` finding.
pub fn history_reported(row: &HistoryRetry) -> bool { row.attempts >= POLICY[3] }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
