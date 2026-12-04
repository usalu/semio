//! 📍️ Binds stdio repository access to the client's confirmed roots.
use super::{BTreeMap, Condvar, Context, GetPromptResult, HandlerError, Mutex, Progress, Repository, RepositoryResult, ResourceContent, Sink};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

const ID_PREFIX: &str = "repo-roots-";
const NEGOTIATION_LIMIT: Duration = Duration::from_secs(5);
const NO_ROOTS: &str = "Repository root unavailable: the MCP client did not advertise roots. Open a workspace or pass --repo. / Keine Repository-Wurzel: Der MCP-Client meldet keine Wurzeln.";
const INVALID_REPLY: &str = "MCP roots/list failed. Open a repository in the client or pass --repo. / MCP roots/list fehlgeschlagen.";
const ROOT_CHANGED: &str = "The MCP repository root changed. Reconnect using the intended workspace or --repo. / Die MCP-Repository-Wurzel hat sich geändert. Stelle die Verbindung erneut her.";
const TIMED_OUT: &str = "MCP roots/list timed out. Open a repository in the client or pass --repo. / Zeitüberschreitung für MCP roots/list.";

enum Binding {
    Setup,
    Pending { id: String, expires: Instant },
    Bound(PathBuf),
    Unavailable(String),
}

struct State {
    supports_roots: bool,
    sequence: u64,
    pinned: Option<PathBuf>,
    binding: Binding,
}

type Resolver = dyn Fn(Vec<String>) -> Result<PathBuf, String> + Send + Sync;

pub(super) struct ClientRoots {
    state: Mutex<State>,
    available: Condvar,
    resolve: Box<Resolver>,
}

impl ClientRoots {
    pub(super) fn new(resolve: impl Fn(Vec<String>) -> Result<PathBuf, String> + Send + Sync + 'static) -> Self {
        Self { state: Mutex::new(State { supports_roots: false, sequence: 0, pinned: None, binding: Binding::Setup }), available: Condvar::new(), resolve: Box::new(resolve) }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(super) fn initialized(&self, supports_roots: bool) {
        let mut state = self.lock();
        state.supports_roots = supports_roots;
        if !supports_roots {
            state.binding = Binding::Unavailable(NO_ROOTS.into());
            self.available.notify_all();
        }
    }

    pub(super) fn request(&self, sink: &Sink, changed: bool, revoke: impl FnOnce()) -> Result<bool, super::Error> {
        let id = {
            let mut state = self.lock();
            if !state.supports_roots || (!changed && !matches!(state.binding, Binding::Setup)) { return Ok(false); }
            state.sequence += 1;
            let id = format!("{ID_PREFIX}{}", state.sequence);
            state.binding = Binding::Pending { id: id.clone(), expires: Instant::now() + NEGOTIATION_LIMIT };
            id
        };
        if changed { revoke(); }
        let request = json!({"jsonrpc":"2.0","id":id,"method":"roots/list","params":{}});
        if let Err(error) = sink(request.to_string().as_bytes()) {
            self.close();
            return Err(error);
        }
        Ok(true)
    }

    pub(super) fn receive(&self, payload: &[u8], maximum_nesting: usize) -> bool {
        if self.lock().sequence == 0 { return false; }
        let Ok(value) = serde_json::from_slice::<Value>(payload) else { return false };
        let Some(id) = value.get("id").and_then(Value::as_str).filter(|id| id.starts_with(ID_PREFIX)) else { return false };
        if value.get("method").is_some() { return false; }
        {
            let state = self.lock();
            if !matches!(&state.binding, Binding::Pending { id: active, .. } if active == id) { return true; }
        }
        let root = value.get("result").and_then(|result| result.get("roots")).and_then(Value::as_array)
            .filter(|_| value["jsonrpc"] == "2.0" && value.get("error").is_none()
                && super::validate_nesting(payload, maximum_nesting).is_ok())
            .ok_or_else(|| INVALID_REPLY.to_owned())
            .and_then(|roots| (self.resolve)(roots.iter().filter_map(|row| row.get("uri").and_then(Value::as_str).map(str::to_owned)).collect()));
        let mut state = self.lock();
        if matches!(&state.binding, Binding::Pending { id: active, .. } if active == id) {
            state.binding = match root {
                Ok(root) if state.pinned.as_ref().is_none_or(|pinned| pinned == &root) => {
                    if state.pinned.is_none() { state.pinned = Some(root.clone()); }
                    Binding::Bound(root)
                }
                Ok(_) => Binding::Unavailable(ROOT_CHANGED.into()),
                Err(error) => Binding::Unavailable(error),
            };
            self.available.notify_all();
        }
        true
    }

    pub(super) fn close(&self) {
        let mut state = self.lock();
        if matches!(state.binding, Binding::Setup | Binding::Pending { .. }) {
            state.binding = Binding::Unavailable(INVALID_REPLY.into());
            self.available.notify_all();
        }
    }

    pub(super) fn root(&self, context: &Context) -> Result<PathBuf, HandlerError> {
        let mut state = self.lock();
        let deadline = Instant::now() + NEGOTIATION_LIMIT;
        loop {
            if context.is_cancelled() { return Err(HandlerError::tool("request cancelled")); }
            let expires = match &state.binding {
                Binding::Bound(path) => return Ok(path.clone()),
                Binding::Unavailable(error) => return Err(HandlerError::tool(error)),
                Binding::Setup => deadline,
                Binding::Pending { expires, .. } => *expires,
            };
            let wait = expires.min(deadline).saturating_duration_since(Instant::now());
            if wait.is_zero() { return Err(HandlerError::tool(TIMED_OUT)); }
            state = self.available.wait_timeout(state, wait.min(Duration::from_millis(100)))
                .unwrap_or_else(std::sync::PoisonError::into_inner).0;
        }
    }
}

pub(super) struct WorkspaceRepository<F> {
    pub(super) roots: Arc<ClientRoots>,
    pub(super) open: F,
}

impl<F, R> Repository for WorkspaceRepository<F>
where F: Fn(&Path) -> R + Send + Sync, R: Repository {
    fn call(&self, context: &Context, name: &str, arguments: &Value) -> Result<RepositoryResult, HandlerError> {
        (self.open)(&self.roots.root(context)?).call(context, name, arguments)
    }

    fn read(&self, context: &Context, uri: &str, budget: usize, progress: &Progress<'_>) -> Result<ResourceContent, HandlerError> {
        (self.open)(&self.roots.root(context)?).read(context, uri, budget, progress)
    }

    fn read_collection_page(&self, context: &Context, uri: &str, budget: usize, progress: &Progress<'_>) -> Result<ResourceContent, HandlerError> {
        (self.open)(&self.roots.root(context)?).read_collection_page(context, uri, budget, progress)
    }

    fn prompt(&self, context: &Context, name: &str, arguments: &BTreeMap<String, String>) -> Result<GetPromptResult, HandlerError> {
        (self.open)(&self.roots.root(context)?).prompt(context, name, arguments)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
