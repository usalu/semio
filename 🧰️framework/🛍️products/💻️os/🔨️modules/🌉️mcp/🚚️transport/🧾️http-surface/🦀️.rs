//! 🧾️ The HTTP transport surface: admission, options, event log, state handle, terminal records and the run handle.

use semio_framework_async::{Job, ProcessKind, WorkerPoolConfig};
use semio_os_kernel::os_directory::client::LocalHubCredential;
use semio_os_mcp_bridge::session::BridgeHandle;
use semio_os_mcp_bridge::shell_command_dispatch::BridgeSlot;
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use semio_os_mcp_server::mcp_server::McpServer;
use semio_os_mcp_wire::notify::{NotificationSink, NotificationSlot, RequestAdmission, RequestAdmissions};
use semio_os_mcp_wire::protocol::{JsonRpcNotification, JsonRpcRequest, METHOD_NOTIFICATIONS_CANCELLED, method_has_scoped_cancellation};
use std::collections::VecDeque;
use std::net::{IpAddr, Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Condvar, Mutex};
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::time::{Duration, Instant};
use semio_os_mcp_foundation::rendezvous::mint_admission_proof;
#[cfg(test)]
use axum::Router;
#[cfg(test)]
use axum::routing::post;
#[cfg(test)]
use crate::bridge_server::bridge_router;
use super::http_authority::HttpTransportAuthority;
use super::http_transport_state::{BridgeWriteCursor, HttpTerminalPolicy, HttpTransportMode, HttpTransportState};
use super::origin_and_handlers::constant_time_eq;
#[cfg(test)]
use super::origin_and_handlers::{handle_get, handle_post};

//#region 🔖️HttpTransport

/// 🔢️ `HeaderMismatch` (Streamable HTTP, `MCP-Protocol-Version` header vs body `_meta` mismatch) —
/// transport-local because it is an HTTP-framing concern the stdio-only `🦀️🟪️protocol.rs` never needs.
pub const HEADER_MISMATCH: i64 = -32020;

/// 🪪️ Who may speak to `/mcp`: the protected process-entry credential. It admits nothing else; `/bridge` has its own
/// [`BridgeAdmission`].
#[derive(Clone)]
pub(crate) enum HttpAdmission {
    Credential(Arc<LocalHubCredential>),
    #[cfg(test)]
    Fixture(Arc<[u8]>),
}

impl std::fmt::Debug for HttpAdmission {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("<protected-http-admission>")
    }
}

impl HttpAdmission {
    pub(crate) fn authorizes_capability(&self, candidate: &str) -> bool {
        match self {
            Self::Credential(credential) => credential.authorizes_capability(candidate),
            #[cfg(test)]
            Self::Fixture(expected) => constant_time_eq(candidate.as_bytes(), expected),
        }
    }

    pub(super) fn authorizes_bearer_header(&self, header: &str) -> bool {
        header.strip_prefix("Bearer ").is_some_and(|candidate| self.authorizes_capability(candidate))
    }
}

/// ⌛️ How long a proof no shell has used stays valid before it is replaced.
pub const BRIDGE_PROOF_LIFETIME: Duration = Duration::from_secs(5 * 60);

struct BridgeProof {
    proof: String,
    spent: bool,
    held: bool,
    minted: Instant,
    #[cfg(test)]
    reusable: bool,
}

/// 🔑️ Who may dial `/bridge`: the holder of a per-process proof that is published only through the owner-only offer file
/// (`🛰️rendezvous`), never through an MCP message. A proof admits one connection; it is replaced when that connection
/// ends or when it outlives [`BRIDGE_PROOF_LIFETIME`] unused. Trust boundary: every process of the same OS user can read
/// the offer file, so this keeps out remote MCP clients and a second dialer beside an attached shell, not a local agent
/// that can read this user's files, or ask a browser shell's dev server for the offer, while no shell is attached.
#[derive(Clone)]
pub struct BridgeAdmission(Arc<Mutex<BridgeProof>>);

impl std::fmt::Debug for BridgeAdmission {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("<protected-bridge-admission>")
    }
}

impl BridgeAdmission {
    fn holding(proof: String) -> Self {
        Self(Arc::new(Mutex::new(BridgeProof {
            proof,
            spent: false,
            held: false,
            minted: Instant::now(),
            #[cfg(test)]
            reusable: false,
        })))
    }

    pub fn mint() -> Self {
        Self::holding(mint_admission_proof())
    }

    #[cfg(test)]
    pub fn fixture(capability: &str) -> Self {
        let admission = Self::holding(capability.to_owned());
        admission.state().reusable = true;
        admission
    }

    fn state(&self) -> std::sync::MutexGuard<'_, BridgeProof> {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// 📤️ The proof that admits the next connection, for the offer publisher alone.
    pub fn proof(&self) -> String {
        self.state().proof.clone()
    }

    /// 🚪️ Admits `candidate` once.
    pub(crate) fn admit(&self, candidate: &str) -> bool {
        let mut state = self.state();
        let matches = constant_time_eq(candidate.as_bytes(), state.proof.as_bytes());
        #[cfg(test)]
        {
            if state.reusable {
                return matches;
            }
        }
        if !matches || state.spent || state.minted.elapsed() >= BRIDGE_PROOF_LIFETIME {
            return false;
        }
        state.spent = true;
        state.held = true;
        true
    }

    /// 🔚️ The admitted connection has ended.
    pub(crate) fn release(&self) {
        self.state().held = false;
    }

    /// 🔁️ A fresh proof once the current one is used up or has outlived `lifetime`; `None` while it still stands or its
    /// connection is open.
    pub fn renew_if_due(&self, lifetime: Duration) -> Option<String> {
        let mut state = self.state();
        if state.held || (!state.spent && state.minted.elapsed() < lifetime) {
            return None;
        }
        state.proof = mint_admission_proof();
        state.spent = false;
        state.minted = Instant::now();
        Some(state.proof.clone())
    }
}

/// ⚙️ The listener's address and its two separate admissions.
#[derive(Debug, Clone)]
pub struct HttpTransportOptions {
    pub bind_addr: SocketAddr,
    pub allowed_origins: Vec<String>,
    /// 🔓️ Serves `/mcp` on an address other hosts can reach although this transport has no TLS: the bearer token and
    /// every answer then cross the network in clear text.
    pub allow_plaintext_remote: bool,
    pub(crate) admission: Option<HttpAdmission>,
    pub(crate) bridge_admission: BridgeAdmission,
}

impl HttpTransportOptions {
    fn admitting(port: u16, admission: Option<HttpAdmission>, bridge_admission: BridgeAdmission) -> Self {
        Self { bind_addr: SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port), allowed_origins: Vec::new(), allow_plaintext_remote: false, admission, bridge_admission }
    }

    pub fn new(credential: Arc<LocalHubCredential>) -> Self {
        Self::admitting(6300, Some(HttpAdmission::Credential(credential)), BridgeAdmission::mint())
    }

    /// 🌉️ A listener that serves only `/bridge`, on an ephemeral loopback port — the shape `run_stdio` binds.
    pub fn bridge_only() -> Self {
        Self::admitting(0, None, BridgeAdmission::mint())
    }

    #[cfg(test)]
    pub fn fixture(capability: &str) -> Self {
        Self::admitting(6300, Some(HttpAdmission::Fixture(Arc::from(capability.as_bytes()))), BridgeAdmission::fixture(&format!("bridge-{capability}")))
    }

    pub fn bind_addr(mut self, addr: SocketAddr) -> Self {
        self.bind_addr = addr;
        self
    }

    pub fn allowed_origins(mut self, origins: Vec<String>) -> Self {
        self.allowed_origins = origins;
        self
    }

    pub fn allow_plaintext_remote(mut self, allow: bool) -> Self {
        self.allow_plaintext_remote = allow;
        self
    }
}

/// 🚧️ Why a `/mcp` listener other hosts can reach is refused without the explicit opt-in.
pub const PLAINTEXT_REMOTE_REFUSAL: (&str, &str) = (
    "This address is reachable from other hosts and the transport has no TLS. Bind a loopback address, or pass --allow-plaintext-remote to send the token and every answer in clear text.",
    "Diese Adresse ist von anderen Rechnern erreichbar und der Transport hat kein TLS. Eine Loopback-Adresse binden oder mit --allow-plaintext-remote Token und alle Antworten im Klartext senden.",
);

/// 🌊️ A bounded ring buffer of server-initiated notifications, each stamped with a monotonic id — the
/// resumption source for the legacy `GET` stream's `Last-Event-ID` support. Capacity-bounded so a
/// long-running gateway with no GET client attached never grows this without limit.
#[derive(Default)]
pub(crate) struct EventLog {
    next_id: u64,
    pub entries: VecDeque<(u64, JsonRpcNotification)>,
}

impl EventLog {
    const CAPACITY: usize = 256;

    pub fn push(&mut self, notification: JsonRpcNotification) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        self.entries.push_back((id, notification));
        if self.entries.len() > Self::CAPACITY {
            self.entries.pop_front();
        }
        id
    }

    pub fn since(&self, last_id: Option<u64>) -> Vec<(u64, JsonRpcNotification)> {
        let floor = last_id.unwrap_or(0);
        self.entries.iter().filter(|(id, _)| *id > floor).cloned().collect()
    }
}

/// 📤️ A cloneable handle a test (or a future notification-emitting call site) uses to push a
/// server-initiated notification into the same [`EventLog`] the legacy GET handler reads from.
#[derive(Clone)]
pub struct HttpEventPublisher {
    pub(crate) events: Arc<Mutex<EventLog>>,
}

impl HttpEventPublisher {
    pub fn push(&self, notification: JsonRpcNotification) -> u64 {
        self.events.lock().expect("event log lock poisoned").push(notification)
    }
}

/// 📤️ The HTTP connection's server→client notification lane: the very [`EventLog`] the resumable
/// `GET` stream replays from, so `resources/updated`/`progress` reach an HTTP client through the one
/// mechanism this transport already had for server-initiated frames.
impl NotificationSink for HttpEventPublisher {
    fn publish(&self, notification: JsonRpcNotification) {
        self.push(notification);
    }
}

#[derive(Clone)]
pub(crate) struct HttpState {
    /// 🕳️ `None` on a bridge-only listener: that socket serves `/bridge` and answers 404 for `/mcp`.
    pub server: Option<Arc<Mutex<McpServer>>>,
    pub(crate) admission: Option<HttpAdmission>,
    pub(crate) bridge_admission: BridgeAdmission,
    pub(crate) requests: RequestAdmissions,
    pub allowed_origins: Arc<Vec<String>>,
    pub(crate) events: Arc<Mutex<EventLog>>,
}

pub(crate) enum HttpRequestAdmission {
    Notification,
    Request(RequestAdmission),
    Duplicate,
    Other,
}

impl HttpState {
    pub(crate) fn admit_request(&self, request: &JsonRpcRequest) -> HttpRequestAdmission {
        if !request.valid_jsonrpc_version() { return HttpRequestAdmission::Other; }
        if request.method == METHOD_NOTIFICATIONS_CANCELLED && request.id.is_none() {
            if let Some(id) = request.params.as_ref().and_then(|params| params.get("requestId")) { self.requests.cancel(id); }
            return HttpRequestAdmission::Notification;
        }
        if method_has_scoped_cancellation(&request.method) {
            if let Some(id) = request.id.as_ref() {
                let id = serde_json::to_value(id).expect("JSON-RPC ID serializes");
                return self.requests.admit(&id).map(HttpRequestAdmission::Request).unwrap_or(HttpRequestAdmission::Duplicate);
            }
        }
        HttpRequestAdmission::Other
    }
}

/// 🌐️ Streamable HTTP transport (`📌️sol-P1b-packet.md` §2.1) — a single `/mcp` endpoint: `POST` for [Design notes](README.md#source-notes-165).
pub struct HttpTransport {
    pub options: HttpTransportOptions,
    pub bridge_slot: Option<BridgeSlot>,
    pub notification_slot: Option<NotificationSlot>,
}

impl HttpTransport {
    pub fn new(options: HttpTransportOptions) -> Self {
        Self { options, bridge_slot: None, notification_slot: None }
    }

    /// 📤️ Publishes this transport's event log as the server→client notification sink, so an
    /// [`McpServer`] built with `publishing_notifications_into(slot)` reaches HTTP clients through
    /// the same resumable stream the `GET` handler replays. Filled on `start`, because the log the
    /// running transport uses does not exist until then.
    #[must_use]
    pub fn publishing_notifications_into(mut self, slot: NotificationSlot) -> Self {
        self.notification_slot = Some(slot);
        self
    }

    /// 🔌️ Publishes the `/bridge` handle this transport mints on `start` into `slot`, so the tool
    /// registry the caller already built (before this transport existed) resolves the live bridge
    /// from that same slot. The handle is minted from THIS transport's worker pool, which is why the
    /// caller cannot construct it up front and hand it in: doing so would spin a second pool.
    #[must_use]
    pub fn publishing_bridge_into(mut self, slot: BridgeSlot) -> Self {
        self.bridge_slot = Some(slot);
        self
    }

    /// 🧪️ Builds the real axum [`Router`] WITHOUT binding a socket — the foreground, deterministic [Design notes](README.md#source-notes-204).
    #[cfg(test)]
    pub(crate) fn router(&self, server: McpServer) -> (Router, HttpEventPublisher, BridgeHandle) {
        let events = Arc::new(Mutex::new(EventLog::default()));
        let state = HttpState { server: Some(Arc::new(Mutex::new(server))), admission: self.options.admission.clone(), bridge_admission: self.options.bridge_admission.clone(), allowed_origins: Arc::new(self.options.allowed_origins.clone()), events: events.clone(), requests: RequestAdmissions::default() };
        let mcp_router = Router::new().route("/mcp", post(handle_post).get(handle_get)).with_state(state);
        let (bridge_router, bridge_handle) = bridge_router(self.options.bridge_admission.clone(), self.options.allowed_origins.clone());
        let router = mcp_router.merge(bridge_router);
        (router, HttpEventPublisher { events }, bridge_handle)
    }

    /// ▶️ Binds a nonblocking listener and transfers it into one retained I/O-lane authority. The
    /// returned run is the only live owner; a process entry may wait on it, cancel it, or retrieve a
    /// terminal connection without exposing a socket/runtime-specific type.
    pub fn start(&mut self, server: McpServer) -> Result<HttpTransportRun, GatewayError> {
        self.start_with(Some(server))
    }

    /// 🌉️ Binds the SAME loopback listener, serving `/bridge` only — no `McpServer`, so `/mcp` [Design notes](README.md#source-notes-227).
    pub fn start_bridge_only(&mut self) -> Result<HttpTransportRun, GatewayError> {
        let run = self.start_with(None)?;
        run.inner.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).terminal_policy = HttpTerminalPolicy::Close;
        run.inner.request_schedule();
        Ok(run)
    }

    fn start_with(&mut self, server: Option<McpServer>) -> Result<HttpTransportRun, GatewayError> {
        if server.is_some() && !self.options.allow_plaintext_remote && !self.options.bind_addr.ip().to_canonical().is_loopback() {
            return Err(GatewayError::new(GatewayErrorCode::InputInvalid, format!("refusing to serve /mcp on {}: {}", self.options.bind_addr, PLAINTEXT_REMOTE_REFUSAL.0))
                .with_details(serde_json::json!({ "remedy": { "en": PLAINTEXT_REMOTE_REFUSAL.0, "de": PLAINTEXT_REMOTE_REFUSAL.1 } })));
        }
        let listener = TcpListener::bind(self.options.bind_addr).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, format!("cannot bind {}: {error}", self.options.bind_addr)))?;
        let local_addr = listener.local_addr().map_err(|error| GatewayError::new(GatewayErrorCode::Internal, format!("cannot read the bound address of {}: {error}", self.options.bind_addr)))?;
        listener.set_nonblocking(true).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, format!("cannot make {} nonblocking: {error}", self.options.bind_addr)))?;
        let cores = std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
        let pool = semio_framework_async::process_worker_pool(WorkerPoolConfig::new(ProcessKind::InteractiveNative, cores));
        let events = Arc::new(Mutex::new(EventLog::default()));
        if let Some(slot) = self.notification_slot.as_ref() {
            let _ = slot.set(Arc::new(HttpEventPublisher { events: events.clone() }));
        }
        let bridge = BridgeHandle::with_pool(pool.clone());
        if let Some(slot) = self.bridge_slot.as_ref() {
            let _ = slot.set(Arc::new(bridge.clone()));
        }
        let state = HttpTransportState::new(listener, server, &self.options, events, bridge.clone())?;
        let inner = Arc::new(HttpTransportAuthority {
            pool,
            state: Mutex::new(state),
            scheduled: AtomicBool::new(false),
            wake_requested: AtomicBool::new(false),
            retry_armed: AtomicBool::new(false),
            readiness_armed: AtomicBool::new(false),
            retry_generation: AtomicU64::new(0),
            readiness_generation: AtomicU64::new(0),
            retry_job: Mutex::new(None),
            terminal_job: Mutex::new(None),
            completion: (Mutex::new(None), Condvar::new()),
        });
        inner.request_schedule();
        Ok(HttpTransportRun { inner, bridge, bridge_admission: self.options.bridge_admission.clone(), local_addr })
    }
}

/// 🧭️ Stable generation key for one accepted connection slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HttpConnectionKey {
    pub slot: u16,
    pub generation: u64,
}

/// 🧯️ Why an exact connection owner left the live transport authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HttpTerminalReason {
    Cancelled,
    ClosedByPeer,
    Interrupted,
    Malformed,
    Capacity,
    Unsupported,
    Io,
}

/// 📦️ Exact terminal socket plus every admitted ingress/egress byte still owned by it. Socket
/// internals remain private; a caller may inspect identity/bytes and close the owner explicitly.
pub struct HttpTerminalConnection {
    pub key: HttpConnectionKey,
    pub(crate) peer: SocketAddr,
    pub(crate) stream: Option<TcpStream>,
    pub(crate) ingress: Vec<u8>,
    pub(crate) egress: Vec<u8>,
    pub(crate) bridge_egress: Option<BridgeWriteCursor>,
    pub(crate) reason: HttpTerminalReason,
}

impl HttpTerminalConnection {
    pub fn key(&self) -> HttpConnectionKey {
        self.key
    }

    pub fn peer(&self) -> SocketAddr {
        self.peer
    }

    pub fn ingress(&self) -> &[u8] {
        &self.ingress
    }

    pub fn egress(&self) -> &[u8] {
        &self.egress
    }

    pub fn retained_egress_bytes(&self) -> usize {
        self.egress.len() + self.bridge_egress.as_ref().map_or(0, BridgeWriteCursor::remaining)
    }

    pub fn reason(&self) -> HttpTerminalReason {
        self.reason
    }

    pub fn close(mut self) {
        if let Some(stream) = self.stream.take() {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }
}

/// 🏁️ A waitable view of one run's completion, see [`HttpTransportRun::completion`].
pub struct HttpTransportCompletion {
    inner: Arc<HttpTransportAuthority>,
}

impl HttpTransportCompletion {
    /// ⏲️ Waits at most `timeout`; answers whether the run has completed.
    pub fn wait_for(&self, timeout: Duration) -> bool {
        let (lock, wake) = &self.inner.completion;
        let completion = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        wake.wait_timeout_while(completion, timeout, |completion| completion.is_none()).unwrap_or_else(std::sync::PoisonError::into_inner).0.is_some()
    }

    pub fn wait(&self) {
        let (lock, wake) = &self.inner.completion;
        let mut completion = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        while completion.is_none() {
            completion = wake.wait(completion).unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }
}

/// 🕹️ Opaque owner returned by [`HttpTransport::start`]. Waiting is permitted only at the process
/// entry boundary; every socket operation itself remains a finite `Lane::Io` pool turn.
pub struct HttpTransportRun {
    inner: Arc<HttpTransportAuthority>,
    pub bridge: BridgeHandle,
    bridge_admission: BridgeAdmission,
    pub local_addr: SocketAddr,
}

impl HttpTransportRun {
    pub fn bridge(&self) -> BridgeHandle {
        self.bridge.clone()
    }

    /// 📍️ The address this run actually bound — the caller that asked for an ephemeral port (`:0`,
    /// how `run_stdio` binds its bridge-only listener) learns the real port only here, and only then
    /// can publish a dialable `ws://` url into its rendezvous offer.
    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    pub fn bridge_admission(&self) -> BridgeAdmission {
        self.bridge_admission.clone()
    }

    pub fn cancel(&self) {
        self.bridge.cancel_broadcasts();
        let mut state = self.inner.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        state.mode = HttpTransportMode::Closing;
        state.run_generation = state.run_generation.wrapping_add(1).max(1);
        drop(state);
        self.inner.request_schedule();
    }

    /// 🏁️ Blocks until this run has completed (cancelled, closed or failed) without consuming it or
    /// changing how it treats terminal connections — for a caller that must act when the listener
    /// can no longer serve, e.g. withdraw the rendezvous offer that points at it.
    pub fn completion(&self) -> HttpTransportCompletion {
        HttpTransportCompletion { inner: Arc::clone(&self.inner) }
    }

    pub fn take_terminal_connection(&self) -> Option<HttpTerminalConnection> {
        let owner = self.inner.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).terminal.pop_front();
        if owner.is_some() {
            self.inner.clear_readiness();
            self.inner.request_schedule();
        }
        owner
    }

    pub fn take_terminal_job(&self) -> Option<Job> {
        self.inner.terminal_job.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take()
    }

    pub fn wait(self) -> Result<(), GatewayError> {
        {
            let mut state = self.inner.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            state.terminal_policy = HttpTerminalPolicy::Close;
        }
        self.inner.clear_readiness();
        self.inner.request_schedule();
        let (lock, wake) = &self.inner.completion;
        let mut completion = lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        loop {
            if let Some(result) = completion.take() {
                return result;
            }
            completion = wake.wait(completion).unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }
}
//#endregion 🔖️HttpTransport
