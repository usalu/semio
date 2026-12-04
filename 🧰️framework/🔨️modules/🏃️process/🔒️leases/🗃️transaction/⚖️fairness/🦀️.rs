//! ⚖️ Decides queue turns from predecessor facts admitted by the lease transaction.

use super::LeaseTransactionError;
use serde_json::Value;
use std::ffi::OsStr;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LeaseMode { Shared, Exclusive }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum QueuePriority { Interactive, Agent, Background }

/// 🫴️ Carries the mode and lineage verified for this transaction's request.
#[derive(Clone, Copy)]
pub(crate) struct Request {
    pub(crate) mode: LeaseMode,
    pub(crate) shared_cohort: bool,
    pub(crate) yielding: bool,
    pub(crate) holds_shared: bool,
}

/// 🎟️ Carries the fairness-relevant facts from one earlier ticket.
#[derive(Clone, Copy)]
pub(crate) struct Predecessor {
    mode: LeaseMode,
    shared_cohort: bool,
    yielding: bool,
    arrived_at_ms: i128,
}

static PRIORITY_ADVANCES: LazyLock<Result<[i64; 3], LeaseTransactionError>> = LazyLock::new(|| {
    let schema = json(include_str!("../../📈️standing/🧬️schema/🔣️.json"))?;
    let classes = schema["definitions"]["Policy"]["const"]["priority"]["classes"].as_array().ok_or(LeaseTransactionError::Invalid)?;
    let advance = |id| {
        classes.iter().find(|row| row["id"].as_str() == Some(id))
            .and_then(|row| row["advanceMilliseconds"].as_i64()).ok_or(LeaseTransactionError::Invalid)
    };
    Ok([advance("interactive")?, advance("agent")?, advance("background")?])
});

impl Predecessor {
    /// ⏱️ Recovers the actual writer clock from a priority-adjusted ticket name.
    pub(crate) fn observed(mode: LeaseMode, shared_cohort: bool, yielding: bool, filed_at_ms: u64, priority: QueuePriority) -> Result<Self, LeaseTransactionError> {
        let [interactive, agent, background] = (*PRIORITY_ADVANCES)?;
        let advance = match priority {
            QueuePriority::Interactive => interactive,
            QueuePriority::Agent => agent,
            QueuePriority::Background => background,
        };
        Ok(Self { mode, shared_cohort, yielding, arrived_at_ms: i128::from(filed_at_ms) + i128::from(advance) })
    }

    /// ⛔️ Gives an unreadable but still present predecessor the ordinary young-writer treatment.
    pub(crate) fn unreadable(now_ms: u64) -> Self {
        Self { mode: LeaseMode::Exclusive, shared_cohort: false, yielding: false, arrived_at_ms: i128::from(now_ms) }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum WriterPreference {
    Unbounded,
    Window(u64),
    Cycle { stand_aside: u64, block: u64 },
}

impl WriterPreference {
    fn defers(self, elapsed: i128) -> bool {
        match self {
            Self::Unbounded => false,
            Self::Window(window) => elapsed >= i128::from(window),
            Self::Cycle { stand_aside, block } => {
                let stand_aside = i128::from(stand_aside);
                elapsed % (stand_aside + i128::from(block)) < stand_aside
            }
        }
    }
}

/// 📚️ Carries the authored defaults and resource-specific writer preferences.
pub(crate) struct FairnessPolicy {
    pub(crate) queued_with_resource_leases: bool,
    reentrant_shared: bool,
    default: WriterPreference,
    prefixes: Vec<(String, WriterPreference)>,
}

static AUTHORED: LazyLock<Result<FairnessPolicy, LeaseTransactionError>> = LazyLock::new(|| {
    let authored = json(include_str!("../../🧭️order/🔣️policy.json"))?;
    let schema = json(include_str!("../../🧭️order/🧬️schema/🔣️.json"))?;
    read_policy(&authored["fairness"], &schema["definitions"]["Policy"]["properties"]["fairness"]["properties"])
});

impl FairnessPolicy {
    /// 🔐️ Selects the authored policy for requests whose caller has no file override.
    pub(crate) fn authored(override_path: Option<&OsStr>) -> Result<&'static Self, LeaseTransactionError> {
        if override_path.is_some_and(|path| !path.is_empty()) { return Err(LeaseTransactionError::Unavailable); }
        AUTHORED.as_ref().map_err(|error| *error)
    }

    fn preference(&self, resource: &str) -> WriterPreference {
        let mut found = None;
        for (prefix, preference) in &self.prefixes {
            if resource.starts_with(prefix) && found.is_none_or(|(length, _)| prefix.len() > length) {
                found = Some((prefix.len(), *preference));
            }
        }
        found.map_or(self.default, |(_, preference)| preference)
    }
}

fn json(text: &str) -> Result<Value, LeaseTransactionError> {
    serde_json::from_str(text).map_err(|_| LeaseTransactionError::Invalid)
}

fn bound(value: &Value, schema: &Value) -> Result<u64, LeaseTransactionError> {
    let lower = schema["minimum"].as_u64().ok_or(LeaseTransactionError::Invalid)?;
    let upper = schema["maximum"].as_u64().ok_or(LeaseTransactionError::Invalid)?;
    value.as_u64().filter(|value| (lower..=upper).contains(value)).ok_or(LeaseTransactionError::Invalid)
}

fn window(value: Option<&Value>, schema: &Value) -> Result<WriterPreference, LeaseTransactionError> {
    value.map_or(Ok(WriterPreference::Unbounded), |value| bound(value, schema).map(WriterPreference::Window))
}

fn read_policy(value: &Value, schema: &Value) -> Result<FairnessPolicy, LeaseTransactionError> {
    let queued_with_resource_leases = value["queuedWithResourceLeases"].as_bool().ok_or(LeaseTransactionError::Invalid)?;
    let reentrant_shared = value.get("reentrantShared").map_or(Some(true), Value::as_bool).ok_or(LeaseTransactionError::Invalid)?;
    let default = window(value.get("writerPreferenceMilliseconds"), &schema["writerPreferenceMilliseconds"])?;
    let mut prefixes = Vec::new();
    if let Some(rows) = value.get("writerPreferenceByPrefix") {
        let shape = &schema["writerPreferenceByPrefix"]["items"]["properties"];
        for row in rows.as_array().ok_or(LeaseTransactionError::Invalid)? {
            let prefix = row["prefix"].as_str().filter(|prefix| !prefix.is_empty()).ok_or(LeaseTransactionError::Invalid)?;
            let millis = window(row.get("milliseconds"), &shape["milliseconds"])?;
            let preference = if let Some(cycle) = row.get("cycle") {
                let shape = &shape["cycle"]["properties"];
                WriterPreference::Cycle {
                    stand_aside: bound(&cycle["standAsideMilliseconds"], &shape["standAsideMilliseconds"])?,
                    block: bound(&cycle["blockMilliseconds"], &shape["blockMilliseconds"])?,
                }
            } else {
                millis
            };
            prefixes.push((prefix.to_owned(), preference));
        }
    }
    Ok(FairnessPolicy { queued_with_resource_leases, reentrant_shared, default, prefixes })
}

fn ticket_defers(request: Request, ahead: Predecessor, now_ms: u64, preference: WriterPreference) -> bool {
    if ahead.mode != LeaseMode::Exclusive { return false; }
    match request.mode {
        LeaseMode::Shared => ahead.yielding || preference.defers(i128::from(now_ms) - ahead.arrived_at_ms),
        LeaseMode::Exclusive => ahead.yielding && !request.yielding,
    }
}

/// 🚦️ Reports if the current request may try the kernel lease under the verified queue order.
pub(crate) fn may_proceed(
    request: Request,
    ahead: &[Predecessor],
    now_ms: u64,
    resource: &str,
    policy: &FairnessPolicy,
    cancelled: &dyn Fn() -> bool,
) -> Result<bool, LeaseTransactionError> {
    if cancelled() { return Err(LeaseTransactionError::Cancelled); }
    if request.mode == LeaseMode::Shared && request.holds_shared && policy.reentrant_shared { return Ok(true); }
    let preference = policy.preference(resource);
    for (index, predecessor) in ahead.iter().copied().enumerate() {
        if index % 64 == 0 && cancelled() { return Err(LeaseTransactionError::Cancelled); }
        if ticket_defers(request, predecessor, now_ms, preference) { continue; }
        if !request.shared_cohort || predecessor.mode != LeaseMode::Shared || !predecessor.shared_cohort {
            return Ok(false);
        }
    }
    if cancelled() { Err(LeaseTransactionError::Cancelled) } else { Ok(true) }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
