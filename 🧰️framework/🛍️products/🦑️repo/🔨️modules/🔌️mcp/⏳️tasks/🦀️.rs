//! ⏳️ Bounded task-augmented MCP calls and their result-retention lifecycle.

use super::*;
use std::hash::{BuildHasher, RandomState};
use std::sync::atomic::AtomicUsize;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const DEFAULT_TTL: u64 = 3_600_000;
const MAX_TTL: u64 = 86_400_000;
const POLL_INTERVAL: u64 = 2_000;
const RELATED: &str = "io.modelcontextprotocol/related-task";

type TaskOutcome = Result<CallToolResult, RpcError>;

/// 🗂️ Bounded server-owned tasks. An active worker never gets evicted.
pub(super) struct TaskStore {
    entries: Mutex<BTreeMap<String, Arc<TaskEntry>>>,
    workers: Arc<AtomicUsize>,
    sequence: AtomicU64,
    secret: (RandomState, RandomState),
    maximum: usize,
}

pub(super) struct TaskEntry {
    id: String,
    owner: u64,
    sequence: u64,
    created: String,
    ttl: u64,
    state: Mutex<TaskState>,
    changed: Condvar,
    context: Context,
}

struct TaskState {
    status: &'static str,
    message: String,
    updated: String,
    expires: Option<Instant>,
    result: Option<Result<J, RpcError>>,
    working: bool,
}

struct TaskWorker(Arc<AtomicUsize>);

impl Drop for TaskWorker {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

impl TaskStore {
    pub fn new(maximum: usize) -> Self {
        Self { entries: Mutex::default(), workers: Arc::default(), sequence: AtomicU64::default(), secret: (RandomState::new(), RandomState::new()), maximum }
    }

    fn reserve_worker(&self, maximum: usize) -> Result<TaskWorker, RpcError> {
        let mut active = self.workers.load(Ordering::Relaxed);
        while active < maximum {
            match self.workers.compare_exchange_weak(active, active + 1, Ordering::Relaxed, Ordering::Relaxed) {
                Ok(_) => return Ok(TaskWorker(Arc::clone(&self.workers))),
                Err(current) => active = current,
            }
        }
        Err(RpcError::new(CODE_SERVER_BUSY, "task worker pool full"))
    }

    fn entries(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, Arc<TaskEntry>>> {
        let mut entries = self.entries.lock().unwrap_or_else(|poison| poison.into_inner());
        let now = Instant::now();
        entries.retain(|_, entry| {
            let state = entry.lock();
            state.working || state.expires.is_none_or(|expires| expires >= now)
        });
        entries
    }

    fn create(&self, owner: u64, ttl: u64) -> Result<Arc<TaskEntry>, RpcError> {
        let mut entries = self.entries();
        if entries.len() >= self.maximum {
            let oldest = entries.values().filter(|entry| !entry.lock().working).min_by_key(|entry| entry.sequence).map(|entry| entry.id.clone());
            let Some(oldest) = oldest else { return Err(RpcError::new(CODE_SERVER_BUSY, "task store full")); };
            entries.remove(&oldest);
        }
        let sequence = self.sequence.fetch_add(1, Ordering::Relaxed);
        let id = format!("{:016x}{:016x}", self.secret.0.hash_one(sequence), self.secret.1.hash_one(sequence));
        let created = stamp();
        let entry = Arc::new(TaskEntry {
            id,
            owner,
            sequence,
            ttl,
            created: created.clone(),
            state: Mutex::new(TaskState { status: "working", message: "started".into(), updated: created, expires: None, result: None, working: true }),
            changed: Condvar::new(),
            context: Context::default(),
        });
        entries.insert(entry.id.clone(), Arc::clone(&entry));
        Ok(entry)
    }

    fn lookup(&self, id: &str) -> Option<Arc<TaskEntry>> {
        self.entries().get(id).cloned()
    }

    fn list(&self, owner: u64) -> Vec<Arc<TaskEntry>> {
        let mut tasks: Vec<_> = self.entries().values().filter(|task| task.owner == owner).cloned().collect();
        tasks.sort_unstable_by_key(|entry| entry.sequence);
        tasks
    }

    pub fn cancel_owner(&self, owner: u64) {
        let tasks: Vec<_> = self.entries().values().filter(|entry| entry.owner == owner).cloned().collect();
        for task in tasks { task.cancel(); }
    }
}

impl TaskEntry {
    fn lock(&self) -> std::sync::MutexGuard<'_, TaskState> {
        self.state.lock().unwrap_or_else(|poison| poison.into_inner())
    }

    fn snapshot(&self) -> J {
        let state = self.lock();
        J::object(vec![
            ("taskId", Some(J::Str(self.id.clone()))),
            ("status", Some(J::Str(state.status.into()))),
            ("statusMessage", Some(J::Str(state.message.clone()))),
            ("createdAt", Some(J::Str(self.created.clone()))),
            ("lastUpdatedAt", Some(J::Str(state.updated.clone()))),
            ("ttl", Some(J::UInt(self.ttl))),
            ("pollInterval", Some(J::UInt(POLL_INTERVAL))),
        ])
    }

    pub fn message(&self, message: &str) {
        if message.is_empty() { return; }
        let mut state = self.lock();
        if state.result.is_none() {
            state.message = message.into();
            state.updated = stamp();
        }
    }

    fn settle(&self, state: &mut TaskState, status: &'static str, result: TaskOutcome) {
        state.status = status;
        state.updated = stamp();
        state.message = status.into();
        state.expires = Some(Instant::now() + Duration::from_millis(self.ttl));
        state.result = Some(result.map(CallToolResult::into_json));
        self.changed.notify_all();
    }

    fn finish(&self, result: TaskOutcome) -> bool {
        let mut state = self.lock();
        state.working = false;
        if state.result.is_some() { return false; }
        let status = if result.as_ref().is_ok_and(|result| !result.is_error) { "completed" } else { "failed" };
        self.settle(&mut state, status, result);
        true
    }

    fn cancel(&self) -> bool {
        let mut state = self.lock();
        if state.result.is_some() { return false; }
        self.context.cancel();
        self.settle(&mut state, "cancelled", Err(RpcError::new(CODE_REQUEST_CANCELLED, "task cancelled")));
        true
    }

    fn result(&self, context: &Context, reader_closed: impl Fn() -> bool) -> Result<J, RpcError> {
        let mut state = self.lock();
        loop {
            if context.is_cancelled() || reader_closed() { return Err(RpcError::new(CODE_REQUEST_CANCELLED, "request cancelled")); }
            if let Some(result) = &state.result {
                let result = result.as_ref().map_err(Clone::clone)?;
                let J::Obj(mut fields) = result.clone() else { return Err(RpcError::new(CODE_INTERNAL_ERROR, "invalid task result")); };
                fields.push(("_meta".into(), J::object(vec![(RELATED, Some(J::object(vec![("taskId", Some(J::Str(self.id.clone())))])))])));
                return Ok(J::Obj(fields));
            }
            state = self.changed.wait_timeout(state, Duration::from_millis(40)).unwrap_or_else(|poison| poison.into_inner()).0;
        }
    }
}

fn retention(task: &serde_json::Value) -> Result<u64, RpcError> {
    let invalid = || RpcError::new(CODE_INVALID_PARAMS, "invalid tool params");
    let params = task.as_object().ok_or_else(invalid)?;
    let ttl = match params.get("ttl") {
        None | Some(serde_json::Value::Null) => 0,
        Some(ttl) => ttl.as_i64().ok_or_else(invalid)?,
    };
    Ok(if ttl > 0 { (ttl as u64).min(MAX_TTL) } else { DEFAULT_TTL })
}

impl Session {
    pub(super) fn start_task(&self, params: CallToolParams, task: &serde_json::Value) -> Result<J, RpcError> {
        let ttl = retention(task)?;
        let session = self.self_ref.upgrade().ok_or_else(|| RpcError::new(CODE_STALE_SESSION, "session closed"))?;
        let (entry, permit) = {
            let mut state = self.lock();
            if state.phase >= Phase::Closing || self.task_intake_closed.load(Ordering::SeqCst) {
                return Err(RpcError::new(CODE_STALE_SESSION, "session closed"));
            }
            let permit = self.server.tasks.reserve_worker(self.server.config.limits.max_handlers)?;
            let entry = self.server.tasks.create(self.generation, ttl)?;
            state.running += 1;
            (entry, permit)
        };
        let snapshot = entry.snapshot();
        let work = Arc::clone(&entry);
        let worker = std::thread::Builder::new().name("repo-mcp-task".into()).spawn(move || {
            let result = if work.context.is_cancelled() {
                Err(RpcError::new(CODE_REQUEST_CANCELLED, "task cancelled"))
            } else {
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let handler = &session.server.tools[&params.name].handler;
                    let progress = Progress { session: &session, token: params.progress_token.clone(), task: Some(&work) };
                    handler(&work.context, &params, &progress)
                }));
                match outcome {
                    Ok(result) => result.map_err(|error| super::routing::handler_rpc_error(&work.context, &error)),
                    Err(_) => Err(RpcError::new(CODE_INTERNAL_ERROR, "internal error")),
                }
            };
            if work.finish(result) { session.announce_task(&work); }
            drop(permit);
            session.finish_task();
        });
        if worker.is_err() {
            entry.finish(Err(RpcError::new(CODE_SERVER_BUSY, "task worker unavailable")));
            self.finish_task();
            return Err(RpcError::new(CODE_SERVER_BUSY, "task worker unavailable"));
        }
        Ok(J::object(vec![("task", Some(snapshot))]))
    }

    pub(super) fn announce_task(&self, entry: &TaskEntry) {
        let _ = self.notify("notifications/tasks/status", entry.snapshot());
    }

    fn task_of(&self, params: &serde_json::Value) -> Result<Arc<TaskEntry>, RpcError> {
        let invalid = || RpcError::new(CODE_INVALID_PARAMS, "invalid task params");
        let id = decode_params(params).map_err(|_| invalid())?.get("taskId").and_then(serde_json::Value::as_str).filter(|id| !id.is_empty()).ok_or_else(invalid)?;
        self.server.tasks.lookup(id).filter(|entry| entry.owner == self.generation).ok_or_else(|| RpcError::new(CODE_INVALID_PARAMS, "task not found"))
    }

    pub(super) fn route_task(&self, context: &Context, request: &Request) -> Result<J, RpcError> {
        if request.method == "tasks/list" {
            return self.list(&request.params, "tasks", || self.server.tasks.list(self.generation).into_iter(), |task| task.snapshot());
        }
        let task = self.task_of(&request.params)?;
        match request.method.as_str() {
            "tasks/get" => Ok(task.snapshot()),
            "tasks/result" => task.result(context, || self.task_intake_closed.load(Ordering::SeqCst)),
            "tasks/cancel" => {
                if !task.cancel() {
                    return Err(RpcError::new(CODE_INVALID_PARAMS, &format!("task already finished: {}", task.lock().status)));
                }
                self.announce_task(&task);
                Ok(task.snapshot())
            }
            _ => Err(RpcError::new(CODE_METHOD_NOT_FOUND, "method not found")),
        }
    }
}

fn stamp() -> String { format_time(SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default()) }

fn format_time(elapsed: Duration) -> String {
    let seconds = elapsed.as_secs();
    let days = (seconds / 86_400) as i64 + 719_468;
    let era = days / 146_097;
    let day_of_era = days % 146_097;
    let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = (month_from_march + 2) % 12 + 1;
    let year = year_of_era + era * 400 + i64::from(month < 3);
    let (hour, minute, second) = (seconds / 3_600 % 24, seconds / 60 % 60, seconds % 60);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{:03}Z", elapsed.subsec_millis())
}

#[cfg(test)]
#[test]
fn task_timestamps_follow_shared_utc_vector() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/⏳️tasks.json")).unwrap();
    assert_eq!(format_time(Duration::from_millis(vectors["epochMs"].as_u64().unwrap())), vectors["task"]["createdAt"].as_str().unwrap());
}
