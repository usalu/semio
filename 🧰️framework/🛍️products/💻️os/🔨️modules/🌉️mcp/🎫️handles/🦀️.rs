//! 🎫️ Handle table + idempotency store (`📌️sol-P1b-packet.md` §2.2, `📋️master.md` §2.4) — every [Design notes](README.md#source-notes-1).

use semio_framework_value::DslValue;
use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
use semio_framework_value::ValueError;
use serde::Deserialize;
use serde::Serialize;
use std::collections::BTreeMap;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use crate::errors::{GatewayError, GatewayErrorCode};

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
    gone: Mutex<VecDeque<(String, SessionHandle)>>,
}

/// 📏️ The most live handles one table keeps; past it the handle that expires first leaves.
pub const HANDLE_CAPACITY: usize = 4096;

/// 🪦️ How many expired or evicted handles are remembered, so their owner hears `expired` instead of `unknown`.
pub const HANDLE_TOMBSTONES: usize = 1024;

/// ⌛️ The typed refusal of a handle whose lifetime ended or that made room for newer ones.
pub fn handle_expired_error(id: &str) -> GatewayError {
    GatewayError::new(GatewayErrorCode::NotFound, format!("handle expired: {id}"))
        .with_details(serde_json::json!({ "reason": "handleExpired" }))
        .described(("This handle expired or made room for newer ones.", "Dieses Handle ist abgelaufen oder wurde von neueren verdrängt."), ("Repeat the call that returned the handle and use the new one.", "Den Aufruf, der das Handle geliefert hat, wiederholen und das neue verwenden."))
}

impl HandleTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// 🆕️ Mints a fresh handle owned by `owner`, expiring at `now_ms + kind.default_ttl_ms()`.
    pub fn mint(&self, kind: HandleKind, owner: SessionHandle, bound_to: Attachment, payload: serde_json::Value, now_ms: u64) -> String {
        let id = mint_id(kind, now_ms);
        let record = HandleRecord { kind, owner, bound_to, expires_ms: now_ms.saturating_add(kind.default_ttl_ms()), payload };
        let mut records = self.records.lock().expect("handle table lock poisoned");
        self.sweep(&mut records, now_ms);
        while records.len() >= HANDLE_CAPACITY {
            let Some(oldest) = records.iter().filter(|(_, record)| record.kind != HandleKind::Session).min_by_key(|(_, record)| record.expires_ms).map(|(id, _)| id.clone()) else { break };
            if let Some(record) = records.remove(&oldest) {
                self.bury(oldest, record.owner);
            }
        }
        records.insert(id.clone(), record);
        id
    }

    fn sweep(&self, records: &mut BTreeMap<String, HandleRecord>, now_ms: u64) -> usize {
        let expired: Vec<String> = records.iter().filter(|(_, record)| record.expires_ms <= now_ms).map(|(id, _)| id.clone()).collect();
        for id in &expired {
            if let Some(record) = records.remove(id) {
                self.bury(id.clone(), record.owner);
            }
        }
        expired.len()
    }

    fn bury(&self, id: String, owner: SessionHandle) {
        let mut gone = self.gone.lock().expect("handle tombstone lock poisoned");
        if gone.len() == HANDLE_TOMBSTONES {
            gone.pop_front();
        }
        gone.push_back((id, owner));
    }

    /// 🔐️ Authorization boundary — see this module's doc. A missing OR expired handle is `NOT_FOUND`
    /// (never distinguishes "never existed" from "expired" to a caller who was never its owner); an
    /// existing, unexpired handle owned by someone else is `PERMISSION_DENIED`. A `Session`-kind
    /// handle's expiry slides forward on every successful resolve.
    pub fn resolve(&self, id: &str, requesting_session: &SessionHandle, now_ms: u64) -> Result<HandleRecord, GatewayError> {
        let mut records = self.records.lock().expect("handle table lock poisoned");
        let unknown = || GatewayError::new(GatewayErrorCode::NotFound, format!("unknown handle: {id}")).described(("This handle does not exist or was already used.", "Dieses Handle gibt es nicht oder es wurde bereits verwendet."), ("Repeat the call that creates the handle and use the new one.", "Den Aufruf, der das Handle erzeugt, wiederholen und das neue verwenden."));
        let Some(record) = records.get(id) else {
            let buried = self.gone.lock().expect("handle tombstone lock poisoned").iter().any(|(gone, owner)| gone == id && owner == requesting_session);
            return Err(if buried { handle_expired_error(id) } else { unknown() });
        };
        if record.expires_ms <= now_ms {
            let owned = &record.owner == requesting_session;
            if let Some(record) = records.remove(id) {
                self.bury(id.to_string(), record.owner);
            }
            return Err(if owned { handle_expired_error(id) } else { unknown() });
        }
        if &record.owner != requesting_session {
            return Err(GatewayError::new(GatewayErrorCode::PermissionDenied, format!("handle {id} is not owned by the requesting session")).described(("This handle belongs to another session.", "Dieses Handle gehört einer anderen Sitzung."), ("Use a handle this session received.", "Ein Handle verwenden, das diese Sitzung erhalten hat.")));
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

    /// 🔀️ Reads and rewrites the payload of a live handle of `requesting_session` in one step, so of two concurrent
    /// callers exactly one wins a state transition.
    pub fn transition<T>(&self, id: &str, requesting_session: &SessionHandle, now_ms: u64, change: impl FnOnce(&mut HandleRecord) -> Result<T, GatewayError>) -> Result<T, GatewayError> {
        self.resolve(id, requesting_session, now_ms)?;
        let mut records = self.records.lock().expect("handle table lock poisoned");
        let record = records.get_mut(id).ok_or_else(|| handle_expired_error(id))?;
        change(record)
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
            return Err(GatewayError::new(GatewayErrorCode::NotFound, format!("unknown handle: {id}")).described(("This handle does not exist or was already used.", "Dieses Handle gibt es nicht oder es wurde bereits verwendet."), ("Repeat the call that creates the handle and use the new one.", "Den Aufruf, der das Handle erzeugt, wiederholen und das neue verwenden.")));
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
        self.sweep(&mut records, now_ms)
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

/// 📏️ The most retained outcomes one store keeps; past it the one that expires first leaves.
pub const IDEMPOTENCY_CAPACITY: usize = 4096;

/// ⏲️ How often a caller waiting for a concurrent call with its key looks whether it was cancelled.
const IDEMPOTENCY_WAIT_SLICE: std::time::Duration = std::time::Duration::from_millis(25);

/// 🧬️ The identity of one request: the tool and its canonical arguments. The key itself and the approval handle that
/// decided a gate are not part of what the call does.
pub fn request_fingerprint(tool: &str, arguments: &serde_json::Value) -> String {
    let mut arguments = arguments.clone();
    if let Some(members) = arguments.as_object_mut() {
        members.remove("idempotencyKey");
        members.remove("approvalHandle");
    }
    let mut text = String::new();
    canonical(&serde_json::json!([tool, arguments]), &mut text);
    framework_hash::hash_bytes(text.as_bytes())
}

fn canonical(value: &serde_json::Value, text: &mut String) {
    match value {
        serde_json::Value::Object(members) => {
            let mut keys: Vec<&String> = members.keys().collect();
            keys.sort();
            text.push('{');
            for key in keys {
                text.push_str(&serde_json::Value::String(key.clone()).to_string());
                text.push(':');
                canonical(&members[key], text);
                text.push(',');
            }
            text.push('}');
        }
        serde_json::Value::Array(items) => {
            text.push('[');
            for item in items {
                canonical(item, text);
                text.push(',');
            }
            text.push(']');
        }
        other => text.push_str(&other.to_string()),
    }
}

/// 🏁️ Whether a failure settles what the call did: a half-compensated commit, or one whose effect is unknown.
/// Every other failure changed nothing, so the same key runs again.
pub fn is_definitive_failure(error: &GatewayError) -> bool {
    error.code == GatewayErrorCode::CompensationFailed || error.details["outcome"] == "unknown"
}

/// 🚫️ The typed refusal of a key that already names another request.
pub fn idempotency_key_reused_error() -> GatewayError {
    GatewayError::new(GatewayErrorCode::InputInvalid, "this idempotencyKey was already used for another tool or other arguments").with_details(serde_json::json!({
        "reason": "idempotencyKeyReused",
        "remedy": {
            "en": "Use a new idempotencyKey for a new request; repeat a key only to retry the identical call.",
            "de": "Für eine neue Anfrage einen neuen idempotencyKey verwenden; einen Schlüssel nur wiederholen, um denselben Aufruf erneut zu versuchen.",
        },
    }))
}

type Outcome = Result<serde_json::Value, GatewayError>;

#[derive(Default)]
struct Flight {
    outcome: Mutex<Option<Outcome>>,
    done: Condvar,
}

enum Slot {
    Running { fingerprint: String, flight: Arc<Flight> },
    Retained { fingerprint: String, outcome: Outcome, expires_ms: u64 },
}

/// ♻️ `(principal, idempotencyKey)` bound to one request fingerprint: concurrent calls with a key run once and share
/// the outcome, and only an outcome that settled something is replayed, for [`IDEMPOTENCY_TTL_MS`].
#[derive(Default)]
pub struct IdempotencyStore {
    slots: Mutex<BTreeMap<(String, String), Slot>>,
}

struct Running<'a> {
    store: &'a IdempotencyStore,
    key: (String, String),
    fingerprint: String,
    flight: Arc<Flight>,
    now_ms: u64,
    settled: bool,
}

impl Running<'_> {
    fn settle(&mut self, outcome: &Outcome) {
        self.settled = true;
        let retain = outcome.as_ref().map_or_else(is_definitive_failure, |_| true);
        let mut slots = self.store.slots.lock().expect("idempotency store lock poisoned");
        if retain {
            slots.insert(self.key.clone(), Slot::Retained { fingerprint: self.fingerprint.clone(), outcome: outcome.clone(), expires_ms: self.now_ms.saturating_add(IDEMPOTENCY_TTL_MS) });
        } else {
            slots.remove(&self.key);
        }
        drop(slots);
        *self.flight.outcome.lock().expect("idempotency flight lock poisoned") = Some(outcome.clone());
        self.flight.done.notify_all();
    }
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        if !self.settled {
            let error = GatewayError::new(GatewayErrorCode::Internal, "the call with this idempotencyKey ended without an outcome").with_details(serde_json::json!({ "outcome": "unknown" }));
            self.settle(&Err(error));
        }
    }
}

impl IdempotencyStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// ↩️ Runs `compute` once for `key`, and answers its outcome together with whether it was replayed.
    pub fn run(&self, principal: &str, idempotency_key: &str, fingerprint: &str, now_ms: u64, cancelled: &dyn Fn() -> bool, compute: impl FnOnce() -> Outcome) -> Result<(serde_json::Value, bool), GatewayError> {
        let key = (principal.to_string(), idempotency_key.to_string());
        let mut slots = self.slots.lock().expect("idempotency store lock poisoned");
        slots.retain(|_, slot| !matches!(slot, Slot::Retained { expires_ms, .. } if *expires_ms <= now_ms));
        match slots.get(&key) {
            Some(Slot::Running { fingerprint: known, .. } | Slot::Retained { fingerprint: known, .. }) if known != fingerprint => Err(idempotency_key_reused_error()),
            Some(Slot::Retained { outcome, .. }) => outcome.clone().map(|value| (value, true)),
            Some(Slot::Running { flight, .. }) => {
                let flight = Arc::clone(flight);
                drop(slots);
                let mut outcome = flight.outcome.lock().expect("idempotency flight lock poisoned");
                loop {
                    if let Some(outcome) = outcome.as_ref() {
                        return outcome.clone().map(|value| (value, true));
                    }
                    if cancelled() {
                        return Err(GatewayError::new(GatewayErrorCode::Cancelled, "cancelled while another call with this idempotencyKey was running"));
                    }
                    outcome = flight.done.wait_timeout(outcome, IDEMPOTENCY_WAIT_SLICE).expect("idempotency flight lock poisoned").0;
                }
            }
            None => {
                while slots.len() >= IDEMPOTENCY_CAPACITY {
                    let Some(oldest) = slots.iter().filter_map(|(key, slot)| match slot { Slot::Retained { expires_ms, .. } => Some((*expires_ms, key.clone())), Slot::Running { .. } => None }).min().map(|(_, key)| key) else { break };
                    slots.remove(&oldest);
                }
                let flight = Arc::new(Flight::default());
                slots.insert(key.clone(), Slot::Running { fingerprint: fingerprint.to_string(), flight: Arc::clone(&flight) });
                drop(slots);
                let mut running = Running { store: self, key, fingerprint: fingerprint.to_string(), flight, now_ms, settled: false };
                let outcome = compute();
                running.settle(&outcome);
                outcome.map(|value| (value, false))
            }
        }
    }

    /// 🔢️ Retained and running keys.
    pub fn len(&self) -> usize {
        self.slots.lock().expect("idempotency store lock poisoned").len()
    }

    /// 🫙️ Whether no key is retained or running.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

//#endregion 🔖️IdempotencyStore

//#region 🧪️Tests
//#endregion 🧪️Tests
