//! 📋️ Job registry of the wire crate: JSON-RPC and MCP wire types, registries, the backend port and the notification lane.

use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::OnceLock;
use crate::notify::{bind_job_to_active_scope, job_progress_changed, release_job_binding};
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use semio_os_mcp_foundation::handles::{HandleKind, mint_id};

//#region 🔖️Clock

/// 🕐️ Wall-clock milliseconds — same one-real-clock-read-site convention `🦀️.rs::now_ms`
/// and every other facet's own copy already follow (each facet stays independently testable).
fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

//#endregion 🔖️Clock

//#region 🔖️JobRegistry

/// 🔎️ The typed `NOT_FOUND` of an unknown job id. The registry is in-memory and per server process, so an
/// id minted by a process that has since exited (a reconnect starts a new one) is gone — the reply
/// says so in both languages instead of leaving the caller to suspect a lost job.
pub fn no_such_job_error(job_id: &str) -> GatewayError {
    GatewayError::new(GatewayErrorCode::NotFound, format!("no such job: {job_id}")).with_details(serde_json::json!({
        "jobId": job_id,
        "remedy": {
            "en": "Job ids live only in the server process that minted them; after a reconnect read the result of the call that returned the id instead.",
            "de": "Job-Ids gelten nur im Serverprozess, der sie vergeben hat; nach einem Neuverbinden das Ergebnis des Aufrufs lesen, der die Id geliefert hat.",
        },
    }))
}

/// 🚦 One plugin-agnostic job's lifecycle — `Pending` (registered, not yet started), `Running`
/// (progress may update), then exactly one terminal state.
// 🌱️ `rename_all = "SCREAMING_SNAKE_CASE"` has no `#[value(rename_all = …)]` equivalent — spelled
// out per-variant instead, same wire names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToValue, FromValue)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum JobStatus {
    #[value(rename = "PENDING")]
    Pending,
    #[value(rename = "RUNNING")]
    Running,
    #[value(rename = "AWAITING_APPROVAL")]
    AwaitingApproval,
    #[value(rename = "SUCCEEDED")]
    Succeeded,
    #[value(rename = "FAILED")]
    Failed,
    #[value(rename = "CANCELLED")]
    Cancelled,
}

impl JobStatus {
    fn is_terminal(self) -> bool {
        matches!(self, JobStatus::Succeeded | JobStatus::Failed | JobStatus::Cancelled)
    }
}

struct JobRecord {
    pub kind: String,
    pub status: JobStatus,
    pub progress: Option<f64>,
    pub message: Option<String>,
    pub result: Option<serde_json::Value>,
    pub partial: Option<serde_json::Value>,
    pub error: Option<GatewayError>,
    pub cancel_requested: bool,
    worker_owned: bool,
    proposal_offered: bool,
    commit_admitted: bool,
    on_cancel: Option<Box<dyn FnOnce() + Send>>,
    pub events: Vec<JobEvent>,
    next_ordinal: u64,
}

impl JobRecord {
    pub fn append(&mut self, kind: &str, progress: Option<f64>, message: Option<String>) {
        if self.events.len() == JOB_EVENT_JOURNAL_CAPACITY {
            self.events.remove(0);
        }
        self.next_ordinal += 1;
        self.events.push(JobEvent { ordinal: self.next_ordinal, kind: kind.to_string(), at_ms: now_ms(), progress, message });
    }
}

/// 🧾️ How many journal rows one job retains — the oldest row leaves first, and a reader behind the
/// window sees the gap in the returned rows' own `ordinal`s rather than a silently renumbered stream.
pub const JOB_EVENT_JOURNAL_CAPACITY: usize = 256;

/// 🗓️ One append-only lifecycle fact of one job, ordered by `ordinal`: `accepted`, `progress`,
/// `cancel-requested`, `awaiting-approval`, `approved`, and exactly one terminal `succeeded`/`failed`/
/// `cancelled` — plus whatever domain facts the job's own producer records. The journal is the job's
/// event stream; `JobSnapshot` is only its current fold.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobEvent {
    pub ordinal: u64,
    pub kind: String,
    pub at_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// 📃️ One cursor-paged read of a job's journal: every row after `after`, and the cursor to read on from.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobEventPage {
    pub events: Vec<JobEvent>,
    pub next_cursor: u64,
}

/// 📸️ `job_get`/`semio://job/{id}`'s answer shape — real fields only, never fabricated: `progress`/
/// `message`/`result`/`error` are `None` until the producer that owns this job id reports them.
#[derive(Debug, Clone)]
pub struct JobSnapshot {
    pub job_id: String,
    pub kind: String,
    pub status: JobStatus,
    pub progress: Option<f64>,
    pub message: Option<String>,
    pub result: Option<serde_json::Value>,
    /// 📶️ The newest intermediate value of an unfinished or stopped job; never its result.
    pub partial: Option<serde_json::Value>,
    pub error: Option<GatewayError>,
    pub cancel_requested: bool,
    pub proposal_offered: bool,
    pub commit_admitted: bool,
}

impl JobSnapshot {
    pub fn to_json(&self) -> serde_json::Value {
        let mut snapshot = serde_json::json!({
            "jobId": self.job_id,
            "kind": self.kind,
            "status": self.status,
            "progress": self.progress,
            "message": self.message,
            "result": self.result,
            "error": self.error.as_ref().map(GatewayError::to_tool_error_payload),
            "cancelRequested": self.cancel_requested,
        });
        if let Some(partial) = &self.partial {
            snapshot["partial"] = partial.clone();
        }
        snapshot
    }
}

/// 🧵️ The plugin-agnostic job seam `job_get`/`job_cancel` read/act through, and every job producer [Design notes](README.md#source-notes-132).
pub struct JobRegistry {
    jobs: Mutex<HashMap<String, JobRecord>>,
}

impl Default for JobRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl JobRegistry {
    pub fn new() -> Self {
        Self { jobs: Mutex::new(HashMap::new()) }
    }

    /// 🆕️ Mints a fresh `job_`-prefixed id (same `mint_id`/`HandleKind::Job` scheme `🎫️handles`
    /// already reserves for jobs) and registers it `Pending`.
    pub fn begin(&self, kind: &str) -> String {
        self.begin_with_id(mint_id(HandleKind::Job, now_ms()), kind)
    }

    /// 🆕️ Registers `job_id` `Pending` under an id the caller already minted elsewhere — the seam a [Design notes](README.md#source-notes-161).
    pub fn begin_with_id(&self, job_id: impl Into<String>, kind: &str) -> String {
        self.begin_owned_with_id(job_id, kind, false)
    }

    /// 🧵️ Reserves producer custody before publishing a job that will be handed to a worker.
    pub fn begin_worker_owned(&self, kind: &str) -> String {
        self.begin_owned_with_id(mint_id(HandleKind::Job, now_ms()), kind, true)
    }

    fn begin_owned_with_id(&self, job_id: impl Into<String>, kind: &str, worker_owned: bool) -> String {
        let job_id = job_id.into();
        let mut record = JobRecord { kind: kind.to_string(), status: JobStatus::Pending, progress: None, message: None, result: None, partial: None, error: None, cancel_requested: false, worker_owned, proposal_offered: false, commit_admitted: false, on_cancel: None, events: Vec::new(), next_ordinal: 0 };
        record.append("accepted", None, None);
        self.jobs.lock().expect("job registry lock poisoned").insert(job_id.clone(), record);
        bind_job_to_active_scope(&job_id);
        job_id
    }

    /// 📈️ Real progress from the job's own producer — a no-op (`false`) once the job is terminal.
    pub fn report_progress(&self, job_id: &str, progress: f64, message: Option<String>) -> bool {
        let mut jobs = self.jobs.lock().expect("job registry lock poisoned");
        let accepted = match jobs.get_mut(job_id) {
            Some(record) if !record.status.is_terminal() && record.status != JobStatus::AwaitingApproval => {
                record.status = JobStatus::Running;
                record.progress = Some(progress.clamp(0.0, 1.0));
                if message.is_some() {
                    record.message = message.clone();
                }
                record.append("progress", record.progress, message.clone());
                true
            }
            _ => false,
        };
        drop(jobs);
        if accepted {
            job_progress_changed(job_id, progress, message.as_deref());
        }
        accepted
    }

    /// 📶️ Replaces the job's newest intermediate value; refused once the job is terminal.
    pub fn set_partial(&self, job_id: &str, partial: serde_json::Value) -> bool {
        let mut jobs = self.jobs.lock().expect("job registry lock poisoned");
        let Some(record) = jobs.get_mut(job_id).filter(|record| !record.status.is_terminal()) else { return false };
        record.partial = Some(partial);
        true
    }

    /// 📈️ A terminal transition pushes no progress row — the response (or `job_get`) is the terminal signal — and
    /// the binding is released so a long-lived stdio process never accumulates one entry per
    /// job it ever ran.
    pub fn finish(&self, job_id: &str, status: JobStatus, result: Option<serde_json::Value>, error: Option<GatewayError>) -> bool {
        let mut jobs = self.jobs.lock().expect("job registry lock poisoned");
        let accepted = match jobs.get_mut(job_id) {
            Some(record) if !record.status.is_terminal() => {
                let status = if record.worker_owned && record.cancel_requested { JobStatus::Cancelled } else { status };
                record.status = status;
                record.worker_owned = false;
                record.on_cancel = None;
                if status != JobStatus::Cancelled && result.is_some() {
                    record.result = result;
                }
                record.error = if status == JobStatus::Cancelled { None } else { error };
                if status == JobStatus::Succeeded {
                    record.partial = None;
                    record.progress = Some(1.0);
                }
                let kind = match status {
                    JobStatus::Succeeded => "succeeded",
                    JobStatus::Failed => "failed",
                    _ => "cancelled",
                };
                let message = record.error.as_ref().map(|error| error.message.clone());
                record.append(kind, record.progress, message);
                true
            }
            _ => false,
        };
        drop(jobs);
        if accepted {
            release_job_binding(job_id);
        }
        accepted
    }

    pub fn succeed(&self, job_id: &str, result: serde_json::Value) -> bool {
        self.finish(job_id, JobStatus::Succeeded, Some(result), None) && self.snapshot(job_id).is_some_and(|snapshot| snapshot.status == JobStatus::Succeeded)
    }

    pub fn fail(&self, job_id: &str, error: GatewayError) -> bool {
        self.finish(job_id, JobStatus::Failed, None, Some(error))
    }

    /// ✅️ Called by a job's own producer once its work loop has actually observed
    /// [`JobRegistry::is_cancel_requested`] and stopped — never called by `job_cancel` itself.
    pub fn mark_cancelled(&self, job_id: &str) -> bool {
        self.finish(job_id, JobStatus::Cancelled, None, None)
    }

    /// 🛑️ The cooperative cancellation flag a job's own producer polls from inside its work loop.
    pub fn is_cancel_requested(&self, job_id: &str) -> bool {
        self.jobs.lock().expect("job registry lock poisoned").get(job_id).map(|record| record.cancel_requested).unwrap_or(false)
    }

    /// 🔗️ Binds the producer's own interrupt to `job_id`: `request_cancel` fires it once, outside the
    /// registry lock, so a `job_cancel` or `notifications/cancelled` reaches work that is blocked in a
    /// guest instead of waiting for it to poll. A cancel that already landed fires it immediately.
    pub fn bind_cancel(&self, job_id: &str, hook: impl FnOnce() + Send + 'static) {
        let mut jobs = self.jobs.lock().expect("job registry lock poisoned");
        let Some(record) = jobs.get_mut(job_id) else { return };
        if record.cancel_requested {
            drop(jobs);
            hook();
            return;
        }
        if record.status.is_terminal() { return; }
        if !record.cancel_requested {
            record.on_cancel = Some(Box::new(hook));
            return;
        }
        drop(jobs);
        hook();
    }

    /// 🛑️ `job_cancel`'s real effect: flips the cooperative flag and fires the producer's bound
    /// interrupt; a still-`Pending` job (nothing running yet to interrupt) finishes as `Cancelled`
    /// immediately, a `Running` one waits for its producer to call [`JobRegistry::mark_cancelled`].
    /// `NOT_FOUND`/`PRECONDITION_FAILED` for an unknown or already-terminal id — never a silent no-op.
    pub fn request_cancel(&self, job_id: &str) -> Result<JobSnapshot, GatewayError> {
        let mut jobs = self.jobs.lock().expect("job registry lock poisoned");
        let record = jobs.get_mut(job_id).ok_or_else(|| no_such_job_error(job_id))?;
        if record.status.is_terminal() {
            return Err(GatewayError::new(GatewayErrorCode::PreconditionFailed, format!("job {job_id} already finished as {:?} — nothing to cancel", record.status)));
        }
        if record.commit_admitted {
            return Err(GatewayError::new(GatewayErrorCode::PreconditionFailed, format!("job {job_id} has admitted its approved commit — cancellation is no longer available")));
        }
        record.cancel_requested = true;
        record.append("cancel-requested", None, None);
        let terminal = record.status == JobStatus::AwaitingApproval || (record.status == JobStatus::Pending && !record.worker_owned);
        if terminal {
            record.status = JobStatus::Cancelled;
            record.append("cancelled", None, None);
        }
        let hook = record.on_cancel.take();
        let snapshot = record_snapshot(job_id, record);
        drop(jobs);
        if terminal { release_job_binding(job_id); }
        if let Some(hook) = hook {
            hook();
        }
        Ok(snapshot)
    }

    pub fn snapshot(&self, job_id: &str) -> Option<JobSnapshot> {
        let jobs = self.jobs.lock().expect("job registry lock poisoned");
        jobs.get(job_id).map(|record| record_snapshot(job_id, record))
    }

    /// ⏸️ The producer's work is done and its effect waits on an explicit approval: the job parks,
    /// non-terminal, with the proposal as its result. A cancel now withdraws the proposal and ends
    /// the job; [`Self::resume_approved`] hands it back to its producer to commit.
    pub fn await_approval(&self, job_id: &str, proposal: serde_json::Value) -> bool {
        let mut jobs = self.jobs.lock().expect("job registry lock poisoned");
        let Some(record) = jobs.get_mut(job_id).filter(|record| !record.status.is_terminal() && !record.cancel_requested) else { return false };
        record.worker_owned = false;
        record.on_cancel = None;
        record.proposal_offered = true;
        record.status = JobStatus::AwaitingApproval;
        record.progress = Some(1.0);
        record.result = Some(proposal);
        record.append("awaiting-approval", record.progress, None);
        true
    }

    /// ▶️ Consumes a parked approval exactly once: `true` only for a job still `AwaitingApproval`,
    /// which is `Running` again when this returns, so two approvals of one proposal can never both
    /// commit.
    pub fn resume_approved(&self, job_id: &str) -> bool {
        let mut jobs = self.jobs.lock().expect("job registry lock poisoned");
        let Some(record) = jobs.get_mut(job_id).filter(|record| record.status == JobStatus::AwaitingApproval) else { return false };
        record.status = JobStatus::Running;
        record.commit_admitted = true;
        record.append("approved", record.progress, None);
        true
    }

    /// 🗓️ Records one producer-owned domain fact in the job's journal; refused once the job is terminal.
    pub fn record_event(&self, job_id: &str, kind: &str, message: Option<String>) -> bool {
        let mut jobs = self.jobs.lock().expect("job registry lock poisoned");
        let Some(record) = jobs.get_mut(job_id).filter(|record| !record.status.is_terminal()) else { return false };
        record.append(kind, None, message);
        true
    }

    /// 📃️ Every journal row after `after`, oldest first, at most `limit` of them.
    pub fn events(&self, job_id: &str, after: u64, limit: usize) -> Option<JobEventPage> {
        let jobs = self.jobs.lock().expect("job registry lock poisoned");
        let record = jobs.get(job_id)?;
        let events: Vec<JobEvent> = record.events.iter().filter(|event| event.ordinal > after).take(limit).cloned().collect();
        let next_cursor = events.last().map_or(after, |last| last.ordinal);
        Some(JobEventPage { events, next_cursor })
    }
}

fn record_snapshot(job_id: &str, record: &JobRecord) -> JobSnapshot {
    JobSnapshot { job_id: job_id.to_string(), kind: record.kind.clone(), status: record.status, progress: record.progress, message: record.message.clone(), result: record.result.clone(), partial: record.partial.clone(), error: record.error.clone(), cancel_requested: record.cancel_requested, proposal_offered: record.proposal_offered, commit_admitted: record.commit_admitted }
}

static JOB_REGISTRY: OnceLock<JobRegistry> = OnceLock::new();

/// 🌍️ The one process-wide [`JobRegistry`] `job_get`/`job_cancel`/`semio://job/{id}` and every job
/// producer share — a process-global singleton (mirroring `🧵️bridge::BridgeHandle`'s own one-per-
/// process shape) rather than a constructor argument, so a future job-producing facet (W5) needs
/// only this function, never a change to `register_ui_tools`'s/`read_ui_resource`'s signatures.
pub fn job_registry() -> &'static JobRegistry {
    JOB_REGISTRY.get_or_init(JobRegistry::new)
}

//#endregion 🔖️JobRegistry

#[cfg(test)]
mod cancellation_laws {
    use super::*;

    #[test]
    fn cancel_preserves_worker_custody_and_prevents_late_offer_or_success() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("cancellation-cases.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let jobs = JobRegistry::new();
            let id = if row["owned"].as_bool().unwrap() { jobs.begin_worker_owned("test") } else { jobs.begin("test") };
            if row["progress"].as_bool().unwrap() { assert!(jobs.report_progress(&id, 0.1, None)); }
            assert_eq!(jobs.snapshot(&id).unwrap().to_json()["status"], row["before"]);
            let cancelled = jobs.request_cancel(&id).unwrap();
            assert_eq!(cancelled.to_json()["status"], row["after"]);
            assert_eq!(jobs.await_approval(&id, serde_json::json!({"proposal":"private"})), row["offer"].as_bool().unwrap());
            if row["owned"].as_bool().unwrap() { assert!(!jobs.succeed(&id, serde_json::json!("must-not-publish"))); }
            let final_state = jobs.snapshot(&id).unwrap();
            assert_eq!(final_state.to_json()["status"], row["finish"]);
            assert!(!final_state.proposal_offered && final_state.result.is_none());
        }
    }

    #[test]
    fn cancellation_and_approval_have_one_winner_and_admitted_commit_cannot_be_cancelled() {
        let jobs = JobRegistry::new();
        let id = jobs.begin_worker_owned("test");
        assert!(jobs.await_approval(&id, serde_json::json!({"proposal":"p"})));
        assert!(jobs.resume_approved(&id));
        assert_eq!(jobs.request_cancel(&id).unwrap_err().code, GatewayErrorCode::PreconditionFailed);
        assert!(jobs.succeed(&id, serde_json::json!("committed")));
        assert_eq!(jobs.snapshot(&id).unwrap().status, JobStatus::Succeeded);
    }

    #[test]
    fn cancellation_keeps_active_worker_and_retires_parked_hook() {
        use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
        let rows: serde_json::Value = serde_json::from_str(include_str!("cancel-disposition-cases.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let jobs = JobRegistry::new();
            let id = jobs.begin_worker_owned("test");
            let fired = Arc::new(AtomicBool::new(false));
            let hook = fired.clone();
            jobs.bind_cancel(&id, move || { hook.store(true, Ordering::SeqCst); });
            match row["phase"].as_str().unwrap() {
                "running-worker" => assert!(jobs.report_progress(&id, 0.1, None)),
                "parked" => assert!(jobs.await_approval(&id, serde_json::json!({"proposal":"p"}))),
                "pending-worker" => (),
                _ => unreachable!(),
            }
            let snapshot = jobs.request_cancel(&id).unwrap();
            assert_eq!(snapshot.to_json()["status"], row["status"]);
            assert_eq!(fired.load(Ordering::SeqCst), row["hook"].as_bool().unwrap());
            if snapshot.status != JobStatus::Cancelled {
                assert!(jobs.mark_cancelled(&id));
                assert_eq!(jobs.snapshot(&id).unwrap().status, JobStatus::Cancelled);
            }
        }
    }

    #[test]
    fn immediate_cancel_releases_request_binding_and_late_hook_observes_cancel() {
        use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
        let id = serde_json::json!("wire-job-cancel-binding-law");
        let _scope = crate::notify::enter_request_scope(Some(&id));
        let jobs = JobRegistry::new();
        let job = jobs.begin("test");
        assert!(crate::notify::jobs_for_request(&id).contains(&job));
        jobs.request_cancel(&job).unwrap();
        assert!(!crate::notify::jobs_for_request(&id).contains(&job));
        let fired = Arc::new(AtomicBool::new(false));
        let notify = fired.clone();
        jobs.bind_cancel(&job, move || { notify.store(true, Ordering::SeqCst); });
        assert!(fired.load(Ordering::SeqCst));
    }
}
