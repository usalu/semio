//! 🛡️ The replay gate: every payload of every line is decoded against the schema before the projection applies it, and a line that fails becomes a typed warning instead of vanishing.
//!
//! @see ../🧬️schema/🔣️.json

use super::model::{ConfirmPayload, ReportPayload, ResolvePayload, Stamp, TriagePayload};
use super::origin::{valid_id, valid_origin};
use semio_framework_repo_events::{BLOCKER_CONFIRM, BLOCKER_REPORT, BLOCKER_RESOLVE, BLOCKER_TRIAGE};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use std::fmt;
use std::sync::OnceLock;

/// 🧬️ The schema text; the member sets of the payload gate and the closed vocabularies are read from it, never retyped.
pub const SCHEMA: &str = include_str!("../🧬️schema/🔣️.json");

fn definitions() -> &'static Value {
    static PARSED: OnceLock<Value> = OnceLock::new();
    PARSED.get_or_init(|| serde_json::from_str(SCHEMA).unwrap_or_default())
}

/// 📖️ The strings the schema declares for a definition: the property names or the required names.
pub fn declared(definition: &str, member: &str) -> Vec<&'static str> {
    let node = &definitions()["$defs"][definition][member];
    match node {
        Value::Object(properties) => properties.keys().map(String::as_str).collect(),
        Value::Array(names) => names.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    }
}

/// 🚨️ Why a replayed line was not applied. `key` is the stable English identifier, the message is English and German.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    UnknownKind(String),
    Malformed(String),
    UnknownField(String),
    MissingField(String),
    InvalidValue(String),
    InvalidId(String),
    OriginMismatch { stream: String, payload: String },
    ReportId { expected: String, found: String },
    AcceptedNeedsPriority,
    DuplicateNeedsTarget,
    TargetNeedsDuplicate,
    DuplicateOfSelf,
    UnknownBlocker(String),
    DuplicateCycle(String),
}

impl Problem {
    /// 🔖️ The stable English key of the problem.
    pub fn key(&self) -> &'static str {
        match self {
            Self::UnknownKind(_) => "unknown-kind",
            Self::Malformed(_) => "malformed",
            Self::UnknownField(_) => "unknown-field",
            Self::MissingField(_) => "missing-field",
            Self::InvalidValue(_) => "invalid-value",
            Self::InvalidId(_) => "invalid-id",
            Self::OriginMismatch { .. } => "origin-mismatch",
            Self::ReportId { .. } => "report-id",
            Self::AcceptedNeedsPriority => "accepted-needs-priority",
            Self::DuplicateNeedsTarget => "duplicate-needs-target",
            Self::TargetNeedsDuplicate => "target-needs-duplicate",
            Self::DuplicateOfSelf => "duplicate-of-self",
            Self::UnknownBlocker(_) => "unknown-blocker",
            Self::DuplicateCycle(_) => "duplicate-cycle",
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let key = self.key();
        match self {
            Self::UnknownKind(kind) => write!(formatter, "replay.{key}: unknown event kind {kind} / unbekannte Ereignisart {kind}"),
            Self::Malformed(detail) => write!(formatter, "replay.{key}: malformed payload ({detail}) / fehlerhafte Nutzdaten ({detail})"),
            Self::UnknownField(field) => write!(formatter, "replay.{key}: unknown member {field} / unbekanntes Feld {field}"),
            Self::MissingField(field) => write!(formatter, "replay.{key}: missing member {field} / fehlendes Feld {field}"),
            Self::InvalidValue(field) => write!(formatter, "replay.{key}: invalid value of {field} / ungültiger Wert von {field}"),
            Self::InvalidId(value) => write!(formatter, "replay.{key}: \"{value}\" is no blocker id / \"{value}\" ist keine Blocker-ID"),
            Self::OriginMismatch { stream, payload } => write!(formatter, "replay.{key}: payload origin {payload} is not the stream {stream} / Ursprung {payload} der Nutzdaten ist nicht der Strom {stream}"),
            Self::ReportId { expected, found } => write!(formatter, "replay.{key}: a report here has the id {expected}, not {found} / ein Bericht hat hier die ID {expected}, nicht {found}"),
            Self::AcceptedNeedsPriority => write!(formatter, "replay.{key}: an accepted triage needs a priority / eine angenommene Triage braucht eine Priorität"),
            Self::DuplicateNeedsTarget => write!(formatter, "replay.{key}: a duplicate triage needs duplicateOf / eine Duplikat-Triage braucht duplicateOf"),
            Self::TargetNeedsDuplicate => write!(formatter, "replay.{key}: only a duplicate triage carries duplicateOf / nur eine Duplikat-Triage trägt duplicateOf"),
            Self::DuplicateOfSelf => write!(formatter, "replay.{key}: a blocker cannot duplicate itself / ein Blocker kann nicht sein eigenes Duplikat sein"),
            Self::UnknownBlocker(id) => write!(formatter, "replay.{key}: blocker {id} is unknown / Blocker {id} ist unbekannt"),
            Self::DuplicateCycle(id) => write!(formatter, "replay.{key}: {id} would close a duplicate cycle / {id} würde einen Duplikat-Zyklus schließen"),
        }
    }
}

impl std::error::Error for Problem {}

/// ⚠️ One replayed line that was not applied, with where it is and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    pub origin: String,
    pub sequence: u64,
    pub kind: String,
    pub problem: Problem,
}

impl Warning {
    /// 🧾️ The `Warning` definition of the schema as a JSON row.
    pub fn row(&self) -> Value {
        json!({"origin": self.origin, "sequence": self.sequence, "kind": self.kind, "key": self.problem.key(), "message": self.problem.to_string()})
    }
}

/// 🎞️ A decoded and validated event of one of the four kinds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Report(ReportPayload),
    Confirm(ConfirmPayload),
    Triage(TriagePayload),
    Resolve(ResolvePayload),
}

impl Event {
    /// 🧩️ The stamp every payload starts with.
    pub fn stamp(&self) -> &Stamp {
        match self {
            Self::Report(payload) => &payload.stamp,
            Self::Confirm(payload) => &payload.stamp,
            Self::Triage(payload) => &payload.stamp,
            Self::Resolve(payload) => &payload.stamp,
        }
    }
}

fn typed<T: DeserializeOwned>(data: &Value) -> Result<T, Problem> {
    serde_json::from_value(data.clone()).map_err(|error| Problem::Malformed(error.to_string()))
}

fn filled(field: &str, value: &str) -> Result<(), Problem> {
    if value.is_empty() { Err(Problem::InvalidValue(field.to_owned())) } else { Ok(()) }
}

fn identifier(value: &str) -> Result<(), Problem> {
    if valid_id(value) { Ok(()) } else { Err(Problem::InvalidId(value.to_owned())) }
}

fn stamped(stamp: &Stamp) -> Result<(), Problem> {
    if !valid_origin(&stamp.origin) {
        return Err(Problem::InvalidValue("origin".to_owned()));
    }
    filled("agent", &stamp.agent)?;
    [("client", &stamp.client), ("llm", &stamp.llm)].into_iter().try_for_each(|(field, value)| value.as_deref().map_or(Ok(()), |text| filled(field, text)))
}

fn fingerprinted(value: &str) -> Result<(), Problem> {
    if value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) { Ok(()) } else { Err(Problem::InvalidValue("fingerprint".to_owned())) }
}

fn triaged(payload: &TriagePayload) -> Result<(), Problem> {
    use super::model::Decision::{Accepted, Duplicate};
    match (payload.decision, &payload.duplicate_of) {
        (Accepted, _) if payload.priority.is_none() => return Err(Problem::AcceptedNeedsPriority),
        (Duplicate, None) => return Err(Problem::DuplicateNeedsTarget),
        (Duplicate, Some(target)) => {
            identifier(target)?;
            if *target == payload.blocker {
                return Err(Problem::DuplicateOfSelf);
            }
        }
        (_, Some(_)) => return Err(Problem::TargetNeedsDuplicate),
        _ => {}
    }
    Ok(())
}

/// 🔬️ Decodes one payload of a kind: only members the schema declares, every required member, the typed shape, the id and pattern constraints and the triage invariants.
pub fn decode(kind: &str, data: &Value) -> Result<Event, Problem> {
    let definition = match kind {
        BLOCKER_REPORT => "ReportPayload",
        BLOCKER_CONFIRM => "ConfirmPayload",
        BLOCKER_TRIAGE => "TriagePayload",
        BLOCKER_RESOLVE => "ResolvePayload",
        other => return Err(Problem::UnknownKind(other.to_owned())),
    };
    let object = data.as_object().ok_or_else(|| Problem::Malformed("payload is no object".to_owned()))?;
    let allowed = declared(definition, "properties");
    if let Some(key) = object.keys().find(|key| !allowed.contains(&key.as_str())) {
        return Err(Problem::UnknownField(key.clone()));
    }
    if let Some(key) = declared(definition, "required").into_iter().find(|key| !object.contains_key(*key)) {
        return Err(Problem::MissingField(key.to_owned()));
    }
    if let Some((key, _)) = object.iter().find(|(_, value)| value.is_null()) {
        return Err(Problem::InvalidValue(key.clone()));
    }
    match kind {
        BLOCKER_REPORT => {
            let payload: ReportPayload = typed(data)?;
            stamped(&payload.stamp).and_then(|()| identifier(&payload.blocker)).and_then(|()| filled("summary", &payload.summary)).and_then(|()| filled("suggestion.summary", &payload.suggestion.summary)).and_then(|()| fingerprinted(&payload.fingerprint))?;
            Ok(Event::Report(payload))
        }
        BLOCKER_CONFIRM => {
            let payload: ConfirmPayload = typed(data)?;
            stamped(&payload.stamp).and_then(|()| identifier(&payload.blocker))?;
            Ok(Event::Confirm(payload))
        }
        BLOCKER_TRIAGE => {
            let payload: TriagePayload = typed(data)?;
            stamped(&payload.stamp).and_then(|()| identifier(&payload.blocker)).and_then(|()| triaged(&payload))?;
            Ok(Event::Triage(payload))
        }
        _ => {
            let payload: ResolvePayload = typed(data)?;
            stamped(&payload.stamp).and_then(|()| identifier(&payload.blocker)).and_then(|()| filled("resolution", &payload.resolution))?;
            Ok(Event::Resolve(payload))
        }
    }
}

/// 🧭️ Decodes the payload of a line of the stream `origin` at `sequence`: the payload checks of [`decode`] plus the stream's own origin and the report id `<origin>-<sequence>`.
pub fn gate(origin: &str, sequence: u64, kind: &str, data: &Value) -> Result<Event, Problem> {
    let event = decode(kind, data)?;
    if event.stamp().origin != origin {
        return Err(Problem::OriginMismatch { stream: origin.to_owned(), payload: event.stamp().origin.clone() });
    }
    match &event {
        Event::Report(payload) if payload.blocker != format!("{origin}-{sequence}") => Err(Problem::ReportId { expected: format!("{origin}-{sequence}"), found: payload.blocker.clone() }),
        _ => Ok(event),
    }
}
