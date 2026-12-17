//! 📐️ The blocker vocabulary, the event payloads, the projection row, the requests and the errors.
//!
//! @see ../🧬️schema/🔣️.json

use semio_framework_repo_events::StoreError;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// ⚠️ Every way a blocker command or query can refuse; the message is English and German, `key` is the stable identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockerError {
    Required(&'static str),
    Unknown { field: &'static str, value: String, allowed: &'static [&'static str] },
    Origin(String),
    NotFound(String),
    AlreadyResolved(String),
    InvalidDuplicate(String),
    Cancelled,
    Store(StoreError),
}

impl BlockerError {
    /// 🔖️ The stable English key of the refusal.
    pub fn key(&self) -> &'static str {
        match self {
            Self::Required(_) => "required",
            Self::Unknown { .. } => "unknown",
            Self::Origin(_) => "invalid-origin",
            Self::NotFound(_) => "not-found",
            Self::AlreadyResolved(_) => "already-resolved",
            Self::InvalidDuplicate(_) => "invalid-duplicate",
            Self::Cancelled => "cancelled",
            Self::Store(_) => "store",
        }
    }
}

impl fmt::Display for BlockerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let key = self.key();
        match self {
            Self::Required(field) => write!(formatter, "blocker.{key}: {field} is required / {field} ist erforderlich"),
            Self::Unknown { field, value, allowed } => {
                let list = allowed.join(", ");
                write!(formatter, "blocker.{key}: unknown {field} \"{value}\", one of: {list} / unbekannter Wert \"{value}\" für {field}, erlaubt: {list}")
            }
            Self::Origin(value) => write!(formatter, "blocker.{key}: \"{value}\" is no origin, expected ^[a-z][a-z0-9-]{{0,63}}$ / \"{value}\" ist kein Ursprung, erwartet ^[a-z][a-z0-9-]{{0,63}}$"),
            Self::NotFound(value) => write!(formatter, "blocker.{key}: blocker {value} not found / Blocker {value} nicht gefunden"),
            Self::AlreadyResolved(value) => write!(formatter, "blocker.{key}: blocker {value} is already resolved / Blocker {value} ist bereits gelöst"),
            Self::InvalidDuplicate(value) => write!(formatter, "blocker.{key}: \"{value}\" cannot be the duplicate target (unknown, itself or a cycle) / \"{value}\" kann nicht das Duplikatziel sein (unbekannt, es selbst oder ein Zyklus)"),
            Self::Cancelled => write!(formatter, "blocker.{key}: cancelled / abgebrochen"),
            Self::Store(error) => write!(formatter, "blocker.{key}: {error}"),
        }
    }
}

impl std::error::Error for BlockerError {}

impl From<StoreError> for BlockerError {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::Cancelled => Self::Cancelled,
            other => Self::Store(other),
        }
    }
}

macro_rules! vocabulary {
    ($(#[$meta:meta])* $name:ident, $field:literal, [$($variant:ident => $text:literal),+ $(,)?]) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        pub enum $name {
            $(#[serde(rename = $text)] $variant),+
        }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];
            pub const NAMES: &'static [&'static str] = &[$($text),+];

            /// 🔤️ The wire string of the value.
            pub fn as_str(self) -> &'static str {
                match self {
                    $($name::$variant => $text),+
                }
            }
        }

        impl FromStr for $name {
            type Err = BlockerError;

            fn from_str(text: &str) -> Result<Self, BlockerError> {
                Self::ALL.iter().copied().find(|value| value.as_str() == text).ok_or_else(|| BlockerError::Unknown { field: $field, value: text.to_owned(), allowed: Self::NAMES })
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(self.as_str())
            }
        }
    };
}

vocabulary!(
    /// 🗂️ What kind of obstacle it was.
    Category, "category", [Build => "build", Test => "test", Tooling => "tooling", Dependency => "dependency", Replica => "replica", Capacity => "capacity", Network => "network", Permission => "permission", Documentation => "documentation", Instruction => "instruction", Flaky => "flaky", Performance => "performance", Design => "design", Other => "other"]
);
vocabulary!(
    /// 🌡️ How much it hurt: blocking, degrading or friction.
    Severity, "severity", [Blocking => "blocking", Degrading => "degrading", Friction => "friction"]
);
vocabulary!(
    /// 💡️ The shape of the proposed remedy.
    SuggestionKind, "suggestion.kind", [Fix => "fix", Feature => "feature", Refactor => "refactor", Configuration => "configuration", Documentation => "documentation", Process => "process"]
);
vocabulary!(
    /// 🔭️ Whether the remedy helps this machine or the whole fleet.
    SuggestionScope, "suggestion.scope", [Local => "local", Fleet => "fleet"]
);
vocabulary!(
    /// 🗳️ The verdict of a triage.
    Decision, "decision", [Accepted => "accepted", Rejected => "rejected", Duplicate => "duplicate", Deferred => "deferred"]
);
vocabulary!(
    /// 🥇️ The urgency of an accepted blocker, p0 first.
    Priority, "priority", [P0 => "p0", P1 => "p1", P2 => "p2", P3 => "p3"]
);
vocabulary!(
    /// 🚦️ The lifecycle position of a blocker, in list order.
    Status, "status", [Open => "open", Accepted => "accepted", Deferred => "deferred", Duplicate => "duplicate", Rejected => "rejected", Resolved => "resolved"]
);

impl Severity {
    /// 🏋️ The weight a severity contributes to the score.
    pub fn weight(self) -> f64 {
        match self {
            Self::Blocking => 9.0,
            Self::Degrading => 3.0,
            Self::Friction => 1.0,
        }
    }
}

impl From<Decision> for Status {
    fn from(decision: Decision) -> Self {
        match decision {
            Decision::Accepted => Self::Accepted,
            Decision::Rejected => Self::Rejected,
            Decision::Duplicate => Self::Duplicate,
            Decision::Deferred => Self::Deferred,
        }
    }
}

/// 📝️ What the reporter proposes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Suggestion {
    pub summary: String,
    pub kind: SuggestionKind,
    pub scope: SuggestionScope,
}

/// 🧩️ The members every payload starts with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stamp {
    pub at: u64,
    pub origin: String,
    pub agent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub llm: Option<String>,
}

/// 📣️ The data of a `blocker.report` event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportPayload {
    #[serde(flatten)]
    pub stamp: Stamp,
    pub blocker: String,
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    pub category: Category,
    pub severity: Severity,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<String>,
    pub suggestion: Suggestion,
    pub evidence: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<String>,
    pub fingerprint: String,
}

/// 🔁️ The data of a `blocker.confirm` event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmPayload {
    #[serde(flatten)]
    pub stamp: Stamp,
    pub blocker: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
}

/// ⚖️ The data of a `blocker.triage` event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TriagePayload {
    #[serde(flatten)]
    pub stamp: Stamp,
    pub blocker: String,
    pub decision: Decision,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<Priority>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duplicate_of: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// ✅️ The data of a `blocker.resolve` event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvePayload {
    #[serde(flatten)]
    pub stamp: Stamp,
    pub blocker: String,
    pub resolution: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
}

/// 📋️ The projection row a query folds out of every origin stream.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Blocker {
    pub id: String,
    pub status: Status,
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    pub category: Category,
    pub severity: Severity,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<String>,
    pub suggestion: Suggestion,
    pub evidence: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<String>,
    pub fingerprint: String,
    pub reporters: Vec<String>,
    pub origins: Vec<String>,
    pub confirmations: u64,
    pub first_at: u64,
    pub last_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision: Option<Decision>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<Priority>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duplicate_of: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub triage_ticket: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
    pub score: f64,
}

/// 📚️ The ranked answer of a list.
pub type BlockerList = Vec<Blocker>;

/// 🆘️ A new blocker, or another occurrence of a known one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportRequest {
    pub agent: String,
    pub client: Option<String>,
    pub llm: Option<String>,
    pub at: Option<u64>,
    pub summary: String,
    pub detail: Option<String>,
    pub category: Category,
    pub severity: Severity,
    pub area: Option<String>,
    pub suggestion: Suggestion,
    pub evidence: Vec<String>,
    pub ticket: Option<String>,
    pub goal: Option<String>,
}

impl ReportRequest {
    /// 🆕️ A request with the required members and nothing optional.
    pub fn new(agent: &str, summary: &str, category: Category, severity: Severity, suggestion: Suggestion) -> Self {
        Self { agent: agent.to_owned(), client: None, llm: None, at: None, summary: summary.to_owned(), detail: None, category, severity, area: None, suggestion, evidence: Vec::new(), ticket: None, goal: None }
    }
}

/// 🤝️ Another occurrence of a known blocker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmRequest {
    pub agent: String,
    pub client: Option<String>,
    pub llm: Option<String>,
    pub at: Option<u64>,
    pub blocker: String,
    pub note: Option<String>,
    pub ticket: Option<String>,
}

impl ConfirmRequest {
    /// 🌱️ A request with the required members and nothing optional.
    pub fn new(agent: &str, blocker: &str) -> Self {
        Self { agent: agent.to_owned(), client: None, llm: None, at: None, blocker: blocker.to_owned(), note: None, ticket: None }
    }
}

/// 🏛️ The coordinator's decision about a blocker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriageRequest {
    pub agent: String,
    pub client: Option<String>,
    pub llm: Option<String>,
    pub at: Option<u64>,
    pub blocker: String,
    pub decision: Decision,
    pub priority: Option<Priority>,
    pub duplicate_of: Option<String>,
    pub ticket: Option<String>,
    pub note: Option<String>,
}

impl TriageRequest {
    /// 🌿️ A request with the required members and nothing optional.
    pub fn new(agent: &str, blocker: &str, decision: Decision) -> Self {
        Self { agent: agent.to_owned(), client: None, llm: None, at: None, blocker: blocker.to_owned(), decision, priority: None, duplicate_of: None, ticket: None, note: None }
    }
}

/// 🔧️ The statement that a blocker is fixed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolveRequest {
    pub agent: String,
    pub client: Option<String>,
    pub llm: Option<String>,
    pub at: Option<u64>,
    pub blocker: String,
    pub resolution: String,
    pub ticket: Option<String>,
}

impl ResolveRequest {
    /// 🍃️ A request with the required members and nothing optional.
    pub fn new(agent: &str, blocker: &str, resolution: &str) -> Self {
        Self { agent: agent.to_owned(), client: None, llm: None, at: None, blocker: blocker.to_owned(), resolution: resolution.to_owned(), ticket: None }
    }
}

/// 🎯️ What a report did: the blocker it created or confirmed and the similar open ones.
#[derive(Debug, Clone, PartialEq)]
pub struct ReportOutcome {
    pub blocker: Blocker,
    pub confirmed_existing: bool,
    pub similar: Vec<Blocker>,
}

/// 🔎️ The filter of a list; every member left out means no restriction (no status filter lists every status).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListQuery {
    pub status: Option<Vec<Status>>,
    pub category: Option<Category>,
    pub origin: Option<String>,
    pub limit: Option<usize>,
}

/// 🧾️ The answer of a list: the ranked rows and the warnings of the lines the replay did not apply.
#[derive(Debug, Clone, PartialEq)]
pub struct Listing {
    pub blockers: Vec<Blocker>,
    pub warnings: Vec<crate::Warning>,
}
