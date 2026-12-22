//! 🎫️ Handle table + idempotency store (`📌️sol-P1b-packet.md` §2.2, `📋️master.md` §2.4) — every [Design notes](README.md#source-notes-1).

use semio_framework_value::DslValue;
use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
use semio_framework_value::ValueError;
use serde::Deserialize;
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use crate::errors::{GatewayError, GatewayErrorCode};
use crate::reports::InvocationReport;

//#region 🔖️HandleKind

/// 🏷️ The seven handle kinds this gateway mints — prefix + default TTL are the frozen source of
/// truth (`📌️sol-P1b-packet.md` §2.2's TTL table); `Session` alone is sliding (refreshed on every
/// successful [`HandleTable::resolve`]) rather than fixed-TTL.
// 🌱️ `rename_all = "SCREAMING_SNAKE_CASE"` has no `#[value(rename_all = …)]` equivalent — spelled
// out per-variant instead, same wire names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum HandleKind {
    #[value(rename = "SESSION")]
    Session,
    #[value(rename = "PREPARED")]
    Prepared,
    #[value(rename = "TRANSACTION")]
    Transaction,
    #[value(rename = "UNDO")]
    Undo,
    #[value(rename = "JOB")]
    Job,
    #[value(rename = "APPROVAL")]
    Approval,
    #[value(rename = "CONTINUATION")]
    Continuation,
}

impl HandleKind {
    /// 🔤️ The kind-prefixed id prefix (`sess_`, `prep_`, `txn_`, `undo_`, `job_`, `appr_`, `cont_`).
    pub fn prefix(self) -> &'static str {
        match self {
            HandleKind::Session => "sess_",
            HandleKind::Prepared => "prep_",
            HandleKind::Transaction => "txn_",
            HandleKind::Undo => "undo_",
            HandleKind::Job => "job_",
            HandleKind::Approval => "appr_",
            HandleKind::Continuation => "cont_",
        }
    }

    /// ⏳️ Default TTL in milliseconds at mint time — `Session`'s value is only ever used as the
    /// sliding-refresh window (see [`HandleTable::resolve`]), never a hard expiry from mint.
    pub fn default_ttl_ms(self) -> u64 {
        const MINUTE: u64 = 60_000;
        const HOUR: u64 = 60 * MINUTE;
        match self {
            HandleKind::Prepared => 10 * MINUTE,
            HandleKind::Transaction => 30 * MINUTE,
            HandleKind::Undo => 24 * HOUR,
            HandleKind::Job => HOUR,
            HandleKind::Approval => 10 * MINUTE,
            HandleKind::Continuation => 5 * MINUTE,
            HandleKind::Session => 30 * MINUTE,
        }
    }
}

//#endregion 🔖️HandleKind

//#region 🔖️SessionHandle

/// 🆔️ The owning session's `sess_`-prefixed id — a newtype (rather than a bare `String`) so
/// [`HandleTable::resolve`]'s owner comparison can never be accidentally satisfied by comparing the
/// wrong kind of string.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, ToValue, FromValue)]
#[value(transparent)]
pub struct SessionHandle(pub String);

impl SessionHandle {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

impl std::fmt::Display for SessionHandle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

//#endregion 🔖️SessionHandle

//#region 🔖️Attachment

/// 🔗️ What a handle is bound to — distinct from `AgentSession.attachment` (`📋️master.md` §2.4's
/// headless/shell workspace binding, a later packet's concern). `Other` is the escape hatch a later
/// packet's own payload-specific binding uses without growing this enum.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum Attachment {
    None,
    Capability { capability_id: String },
    Artifact { artifact_id: String },
    Other { label: String },
}

//#endregion 🔖️Attachment

//#region 🔖️HandleRecord

/// 🧾️ `HandleRecord{kind, owner, bound_to, expires_ms, payload}` — the one row shape every handle
/// kind shares; `payload` is the kind-specific structured body (a later packet's concern what goes in
/// it, e.g. a `PreparedActionReport` for `Prepared`).
/// 🌉️ `serde_json::Value` ↔ `DslValue` bridge for `HandleRecord::payload`, built on
/// `🌱️value/🦀️.rs`'s own infallible `From<&DslValue>`/`From<&serde_json::Value>` impls.
fn json_value_to_dsl(value: &serde_json::Value) -> DslValue {
    DslValue::from(value)
}

/// 🌉️ See [`json_value_to_dsl`] — the `FromValue` direction, infallible.
fn dsl_to_json_value(value: DslValue) -> Result<serde_json::Value, ValueError> {
    Ok(serde_json::Value::from(value))
}

#[derive(Debug, Clone, Serialize, Deserialize, ToValue, FromValue)]
pub struct HandleRecord {
    pub kind: HandleKind,
    pub owner: SessionHandle,
    pub bound_to: Attachment,
    pub expires_ms: u64,
    #[value(serialize_with = "json_value_to_dsl", deserialize_with = "dsl_to_json_value")]
    pub payload: serde_json::Value,
}

//#endregion 🔖️HandleRecord

//#region 🔖️IdGeneration

static ID_COUNTER: AtomicU64 = AtomicU64::new(0);

/// 🎲️ ULID-ish (time + monotonic counter + process-local entropy, blake3-mixed) id generation — no
/// new external dependency (`uuid`/etc): `📌️sol-P1b-packet.md` §2.2 explicitly allows "a small
/// internal monotonic+random scheme" instead, and `blake3` is already this crate's dependency.
pub fn mint_id(kind: HandleKind, now_ms: u64) -> String {
    let counter = ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    let entropy_marker = Box::new(counter);
    let entropy = format!("{now_ms}:{counter}:{:p}", entropy_marker.as_ref());
    let digest = framework_hash::hash_bytes(entropy.as_bytes());
    format!("{}{}", kind.prefix(), &digest[..26])
}

//#endregion 🔖️IdGeneration

//#region 🔖️HandleTable

/// 🗃️ In-memory handle table — mint/resolve/revoke/GC. A later packet (P6/P7) wires a real
/// `GatewayBackend` implementation against one shared instance; `NullBackend` has none yet.
#[derive(Default)]
pub struct HandleTable {
    pub(crate) records: Mutex<BTreeMap<String, HandleRecord>>,
}

impl HandleTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// 🆕️ Mints a fresh handle owned by `owner`, expiring at `now_ms + kind.default_ttl_ms()`.
    pub fn mint(&self, kind: HandleKind, owner: SessionHandle, bound_to: Attachment, payload: serde_json::Value, now_ms: u64) -> String {
        let id = mint_id(kind, now_ms);
        let record = HandleRecord { kind, owner, bound_to, expires_ms: now_ms.saturating_add(kind.default_ttl_ms()), payload };
        self.records.lock().expect("handle table lock poisoned").insert(id.clone(), record);
        id
    }

    /// 🔐️ Authorization boundary — see this module's doc. A missing OR expired handle is `NOT_FOUND`
    /// (never distinguishes "never existed" from "expired" to a caller who was never its owner); an
    /// existing, unexpired handle owned by someone else is `PERMISSION_DENIED`. A `Session`-kind
    /// handle's expiry slides forward on every successful resolve.
    pub fn resolve(&self, id: &str, requesting_session: &SessionHandle, now_ms: u64) -> Result<HandleRecord, GatewayError> {
        let mut records = self.records.lock().expect("handle table lock poisoned");
        let Some(record) = records.get(id) else {
            return Err(GatewayError::new(GatewayErrorCode::NotFound, format!("unknown handle: {id}")));
        };
        if record.expires_ms <= now_ms {
            records.remove(id);
            return Err(GatewayError::new(GatewayErrorCode::NotFound, format!("handle expired: {id}")));
        }
        if &record.owner != requesting_session {
            return Err(GatewayError::new(GatewayErrorCode::PermissionDenied, format!("handle {id} is not owned by the requesting session")));
        }
        let mut record = record.clone();
        if record.kind == HandleKind::Session {
            record.expires_ms = now_ms.saturating_add(HandleKind::Session.default_ttl_ms());
            records.insert(id.to_string(), record.clone());
        }
        Ok(record)
    }

    /// 🎫️ Resolves a live job only for the session that minted it.
    pub fn resolve_job(&self, id: &str, requesting_session: &SessionHandle, now_ms: u64) -> Result<HandleRecord, GatewayError> {
        let record = self.resolve(id, requesting_session, now_ms)?;
        if record.kind != HandleKind::Job {
            return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "handle is not a job handle"));
        }
        Ok(record)
    }

    /// 🗑️ Unconditional removal (no ownership check — callers that already resolved successfully use
    /// this to drop a one-shot handle, e.g. a consumed `prep_`).
    pub fn revoke(&self, id: &str) -> bool {
        self.records.lock().expect("handle table lock poisoned").remove(id).is_some()
    }

    /// 🏁️ `job_` handles expire `terminal + 1h` rather than at mint time — a later packet calls this
    /// once a `JobStatus.state` becomes terminal (`Succeeded`/`Failed`/`Cancelled`).
    pub fn mark_terminal(&self, id: &str, now_ms: u64) -> Result<(), GatewayError> {
        let mut records = self.records.lock().expect("handle table lock poisoned");
        let Some(record) = records.get_mut(id) else {
            return Err(GatewayError::new(GatewayErrorCode::NotFound, format!("unknown handle: {id}")));
        };
        if record.kind != HandleKind::Job {
            return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "mark_terminal only applies to Job handles"));
        }
        record.expires_ms = now_ms.saturating_add(HandleKind::Job.default_ttl_ms());
        Ok(())
    }

    /// ⏳️ Keeps the handles of the still-running job `job_id` alive: they expire one job lifetime after the last call.
    pub fn renew_job(&self, job_id: &str, now_ms: u64) {
        let mut records = self.records.lock().expect("handle table lock poisoned");
        for record in records.values_mut().filter(|record| record.kind == HandleKind::Job && record.payload.get("jobId").and_then(serde_json::Value::as_str) == Some(job_id)) {
            record.expires_ms = now_ms.saturating_add(HandleKind::Job.default_ttl_ms());
        }
    }

    /// 🧹️ Sweeps every expired record, returning the count removed — a later packet schedules this
    /// periodically; it is also exercised directly by [`resolve`](Self::resolve)'s own lazy expiry.
    pub fn gc_expired(&self, now_ms: u64) -> usize {
        let mut records = self.records.lock().expect("handle table lock poisoned");
        let before = records.len();
        records.retain(|_, record| record.expires_ms > now_ms);
        before - records.len()
    }

    pub fn len(&self) -> usize {
        self.records.lock().expect("handle table lock poisoned").len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

//#endregion 🔖️HandleTable

//#region 🔖️IdempotencyStore

/// ⏱️ 24h TTL (`📋️master.md` §3.3 "Idempotency") — `📌️sol-P1b-packet.md` §2.2's frozen window.
pub const IDEMPOTENCY_TTL_MS: u64 = 24 * 60 * 60_000;

/// ♻️ `(principal, idempotencyKey) -> InvocationReport`, 24h TTL, `replayed: true` on a cache hit —
/// the seam `action.invoke{idempotencyKey}` (a later packet) reads through.
#[derive(Default)]
pub struct IdempotencyStore {
    pub entries: Mutex<BTreeMap<(String, String), (InvocationReport, u64)>>,
}

impl IdempotencyStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// ↩️ Returns the cached report with `replayed` forced to `true` on a hit inside the TTL window;
    /// otherwise calls `compute` exactly once, stores the result (`replayed` as `compute` produced it,
    /// normally `false`), and returns it.
    pub fn get_or_insert_with(&self, principal: &str, idempotency_key: &str, now_ms: u64, compute: impl FnOnce() -> InvocationReport) -> InvocationReport {
        let cache_key = (principal.to_string(), idempotency_key.to_string());
        {
            let mut entries = self.entries.lock().expect("idempotency store lock poisoned");
            if let Some((report, expires_ms)) = entries.get(&cache_key) {
                if *expires_ms > now_ms {
                    let mut replayed = report.clone();
                    replayed.replayed = true;
                    return replayed;
                }
                entries.remove(&cache_key);
            }
        }
        let report = compute();
        self.entries.lock().expect("idempotency store lock poisoned").insert(cache_key, (report.clone(), now_ms.saturating_add(IDEMPOTENCY_TTL_MS)));
        report
    }

    pub fn len(&self) -> usize {
        self.entries.lock().expect("idempotency store lock poisoned").len()
    }
}

//#endregion 🔖️IdempotencyStore

//#region 🧪️Tests
//#endregion 🧪️Tests
