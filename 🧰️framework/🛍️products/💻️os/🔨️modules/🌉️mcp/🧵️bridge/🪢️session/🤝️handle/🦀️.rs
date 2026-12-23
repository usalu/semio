//! 🤝️ Handle of the bridge session: the shared inner state, the bridge handle with its connection, outbox and agent inbox operations and the frame send helpers. See [`super`].

use super::*;

//#region 🔖️BridgeHandle
#[derive(Clone)]
struct AgentJobBinding {
    handles: Arc<semio_os_mcp_foundation::handles::HandleTable>,
    session: semio_os_mcp_foundation::handles::SessionHandle,
    recipients: std::collections::HashSet<ShellConnectionId>,
}

pub(crate) struct BridgeInner {
    agent_jobs: Mutex<HashMap<String, AgentJobBinding>>,
    pub next_id: AtomicU64,
    pub connections: Mutex<HashMap<ShellConnectionId, ConnectionEntry>>,
    pub(crate) asynchronous: Arc<BridgeAsyncAuthority>,
}

/// 🖇️ The seam a later packet reaches live `/bridge` connections through WITHOUT this facet [Design notes](README.md#source-notes-12).
#[derive(Clone)]
pub struct BridgeHandle {
    pub inner: Arc<BridgeInner>,
}

impl Default for BridgeHandle {
    fn default() -> Self {
        Self::new()
    }
}

impl BridgeHandle {
    pub fn new() -> Self {
        let cores = std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
        Self::with_pool(semio_framework_async::process_worker_pool(WorkerPoolConfig::new(ProcessKind::InteractiveNative, cores)))
    }

    pub fn with_pool(pool: WorkerPool) -> Self {
        Self { inner: Arc::new(BridgeInner { agent_jobs: Mutex::new(HashMap::new()), next_id: AtomicU64::new(0), connections: Mutex::new(HashMap::new()), asynchronous: BridgeAsyncAuthority::new(pool) }) }
    }

    pub fn register(&self) -> (ShellConnectionId, BridgeOutboxReceiver) {
        let id = ShellConnectionId(self.inner.next_id.fetch_add(1, Ordering::Relaxed));
        let outbox = Arc::new(BridgeOutbox::new(id.0));
        self.inner
            .connections
            .lock()
            .expect("bridge connections lock poisoned")
            .insert(id, ConnectionEntry { generation: id.0, outbox: Arc::clone(&outbox), flags: BridgeFlags::NONE, last_shell_state: None, last_instances: None, pending_shell_results: HashMap::new(), pending_app_frames: HashMap::new(), last_approval: None, agent_inbox: std::collections::VecDeque::new(), agent_notices: std::collections::VecDeque::new() });
        (id, BridgeOutboxReceiver(outbox))
    }

    /// 🚩️ Records the flags one shell declared in its `Hello`. `Hello` is handled inline by the
    /// read loop (it is the frame that mints the connection in the first place, so it can never
    /// reach [`BridgeHandle::record`]) — this is the one seam that carries its payload into the
    /// connection state instead of dropping it.
    pub fn record_hello(&self, id: ShellConnectionId, flags: BridgeFlags) {
        if let Some(entry) = self.inner.connections.lock().expect("bridge connections lock poisoned").get_mut(&id) {
            entry.flags = flags;
        }
    }

    pub fn unregister(&self, id: ShellConnectionId) {
        if let Some(entry) = self.inner.connections.lock().expect("bridge connections lock poisoned").remove(&id) {
            entry.outbox.close();
        }
    }

    /// 📝️ Records the effect of one received [`ShellToGateway`] frame against its connection — [Design notes](README.md#source-notes-68).
    pub fn record(&self, id: ShellConnectionId, frame: ShellToGateway) {
        if let ShellToGateway::AgentCancel { invocation_id } = &frame {
            let connections = self.inner.connections.lock().expect("bridge connections lock poisoned");
            if !connections.contains_key(&id) { return; }
            let binding = self.inner.agent_jobs.lock().expect("bridge agent jobs lock poisoned").get(invocation_id).filter(|binding| binding.recipients.contains(&id)).cloned();
            drop(connections);
            if let Some(binding) = binding {
                if let Ok(record) = binding.handles.resolve_job(invocation_id, &binding.session, bridge_wall_now_ms()) {
                    if matches!(&record.bound_to, semio_os_mcp_foundation::handles::Attachment::Other { label } if label == "conversation") && record.payload["version"] == 1 && record.payload["kind"] == "conversation" {
                        if let Some(job_id) = record.payload["jobId"].as_str() { let _ = job_registry().request_cancel(job_id); }
                    }
                }
            }
            return;
        }
        let mut inbox_grew = false;
        let chrome_changed = matches!(frame, ShellToGateway::ShellState { .. } | ShellToGateway::ShellStatePatch { .. });
        let mut connections = self.inner.connections.lock().expect("bridge connections lock poisoned");
        let Some(entry) = connections.get_mut(&id) else { return };
        match frame {
            ShellToGateway::ShellState { .. } | ShellToGateway::ShellStatePatch { .. } => entry.last_shell_state = Some(frame),
            ShellToGateway::Instances { entries } => entry.last_instances = Some(entries),
            ShellToGateway::ShellCommandResult { in_reply_to, ok, fault } => {
                if fault.as_ref().is_none_or(|value| value.len() <= BRIDGE_APP_FRAMES_MAX_BYTES) {
                    if let Some(pending) = entry.pending_shell_results.get_mut(&in_reply_to) {
                        if pending.is_none() {
                            *pending = Some((ok, fault));
                        }
                    }
                }
            }
            ShellToGateway::AppFrames { in_reply_to: 0, instance_id, frames } => {
                for (member, run) in frames.iter().filter_map(|frame| late_replacement(frame)) {
                    if entry.agent_notices.len() == BRIDGE_AGENT_INBOX_MAX_ITEMS {
                        entry.agent_notices.pop_front();
                    }
                    let mut notice = serde_json::json!({ "kind": "replacement-not-loaded", "instanceId": instance_id });
                    notice[member] = run.into();
                    entry.agent_notices.push_back(notice);
                    agent_messages_changed();
                }
            }
            ShellToGateway::AppFrames { in_reply_to, instance_id, frames } => {
                if frames.len() <= BRIDGE_APP_FRAMES_MAX_ITEMS && frames.iter().try_fold(0usize, |total, frame| total.checked_add(frame.len())).is_some_and(|total| total <= BRIDGE_APP_FRAMES_MAX_BYTES) {
                    if let Some(pending) = entry.pending_app_frames.get_mut(&in_reply_to) {
                        if pending.instance_id == instance_id && pending.frames.is_none() {
                            pending.frames = Some(frames);
                        }
                    }
                }
            }
            ShellToGateway::Approval { approval_id, decision, note } => entry.last_approval = Some((approval_id, decision, note)),
            ShellToGateway::AgentMessage { message_id, text } => {
                if entry.agent_inbox.len() == BRIDGE_AGENT_INBOX_MAX_ITEMS {
                    entry.agent_inbox.pop_front();
                }
                entry.agent_inbox.push_back(AgentInboxMessage { message_id, text, received_at_ms: bridge_wall_now_ms() });
                inbox_grew = true;
            }
            ShellToGateway::Hello { .. } | ShellToGateway::Ping | ShellToGateway::Bye | ShellToGateway::AgentCancel { .. } => {}
        }
        drop(connections);
        if inbox_grew {
            agent_messages_changed();
        }
        if chrome_changed {
            shell_state_changed();
        }
    }

    pub(crate) fn bind_agent_job(&self, handle: &str, handles: Arc<semio_os_mcp_foundation::handles::HandleTable>, session: semio_os_mcp_foundation::handles::SessionHandle) {
        let connections = self.inner.connections.lock().expect("bridge connections lock poisoned");
        let recipients = connections.keys().copied().collect();
        self.inner.agent_jobs.lock().expect("bridge agent jobs lock poisoned").insert(handle.to_string(), AgentJobBinding { handles, session, recipients });
    }

    pub(crate) fn unbind_agent_job(&self, handle: &str) {
        self.inner.agent_jobs.lock().expect("bridge agent jobs lock poisoned").remove(handle);
    }

    /// 📤️ Pushes one frame to exactly one live connection — `false` if that connection no longer
    /// exists or its outbox is closed (the connection's own task will unregister it shortly after).
    pub fn send_to(&self, id: ShellConnectionId, frame: GatewayToShell) -> bool {
        self.try_send_to(id, frame).is_ok()
    }

    /// 📦️ Fixed-credit bridge admission with exact rejected-frame handback.
    pub fn try_send_to(&self, id: ShellConnectionId, frame: GatewayToShell) -> Result<(), GatewayToShell> {
        let connections = self.inner.connections.lock().expect("bridge connections lock poisoned");
        match connections.get(&id) {
            Some(entry) => try_send_bridge_frame(entry, frame),
            None => Err(frame),
        }
    }

    /// 📢️ Atomically admits one shared encoded frame to every live connection.
    pub fn broadcast(&self, frame: GatewayToShell) -> Result<usize, GatewayToShell> {
        let Some(bytes) = frame.encoded_len() else { return Err(frame) };
        let connections = self.inner.connections.lock().expect("bridge connections lock poisoned");
        let recipients = connections.len();
        if recipients > BRIDGE_BROADCAST_MAX_RECIPIENTS || bytes.checked_mul(recipients).map_or(true, |total| total > BRIDGE_BROADCAST_MAX_BYTES) {
            return Err(frame);
        }
        if recipients == 0 {
            return Ok(0);
        }
        if self.inner.asynchronous.reserve_broadcast().is_err() {
            return Err(frame);
        }
        let retirement = match self.inner.asynchronous.reserve_retirement() {
            Ok(grant) => grant,
            Err(()) => {
                self.inner.asynchronous.cancel_broadcast_reservation();
                return Err(frame);
            }
        };
        let mut recipient_ids: [Option<ShellConnectionId>; BRIDGE_BROADCAST_MAX_RECIPIENTS] = [None; BRIDGE_BROADCAST_MAX_RECIPIENTS];
        for (index, id) in connections.keys().copied().enumerate() {
            recipient_ids[index] = Some(id);
        }
        recipient_ids[..recipients].sort_unstable();
        let mut recipients_state: [Option<BridgeRecipientState>; BRIDGE_BROADCAST_MAX_RECIPIENTS] = std::array::from_fn(|_| None);
        let mut admitted = 0;
        for id in recipient_ids[..recipients].iter().flatten().copied() {
            let entry = connections.get(&id).expect("stable bridge recipient disappeared under admission lock");
            let grant = match entry.outbox.claim(bytes) {
                Ok(grant) if grant.generation == entry.generation => grant,
                Ok(grant) => {
                    entry.outbox.cancel(grant);
                    for state in recipients_state[..admitted].iter_mut().filter_map(Option::take) {
                        if let BridgeRecipientState::Claimed { outbox, grant, .. } = state {
                            outbox.cancel(grant);
                        }
                    }
                    self.inner.asynchronous.cancel_retirement(retirement);
                    self.inner.asynchronous.cancel_broadcast_reservation();
                    return Err(frame);
                }
                Err(()) => {
                    for state in recipients_state[..admitted].iter_mut().filter_map(Option::take) {
                        if let BridgeRecipientState::Claimed { outbox, grant, .. } = state {
                            outbox.cancel(grant);
                        }
                    }
                    self.inner.asynchronous.cancel_retirement(retirement);
                    self.inner.asynchronous.cancel_broadcast_reservation();
                    return Err(frame);
                }
            };
            recipients_state[admitted] = Some(BridgeRecipientState::Claimed { id, outbox: Arc::clone(&entry.outbox), grant });
            admitted += 1;
        }
        let cursor = BridgeBroadcastCursor {
            frame: Some(frame),
            expected: bytes,
            offset: 0,
            encoded: BridgeEncodedFrame::empty(bytes, Some((Arc::clone(&self.inner.asynchronous), retirement))),
            shared: None,
            recipients_state,
            recipients,
            recipient_cursor: 0,
            delivered: 0,
            recipient_closed: 0,
        };
        drop(connections);
        self.inner.asynchronous.enqueue_broadcast(cursor);
        Ok(recipients)
    }

    pub fn take_broadcast_completion(&self) -> Option<BridgeBroadcastCompletion> {
        self.inner.asynchronous.take_broadcast_completion()
    }

    pub fn close_one_terminal_broadcast_claim(&self) -> bool {
        self.inner.asynchronous.close_one_terminal_broadcast_claim()
    }

    pub fn cancel_broadcasts(&self) {
        self.inner.asynchronous.cancel();
    }

    pub(crate) fn take_terminal_broadcast_job(&self) -> Option<(WorkerSubmitErrorKind, Job)> {
        self.inner.asynchronous.take_terminal_job()
    }

    pub fn close_one_terminal_retired_page(&self) -> bool {
        self.inner.asynchronous.close_one_terminal_retired_page()
    }

    pub fn connections(&self) -> Vec<ShellConnectionId> {
        self.inner.connections.lock().expect("bridge connections lock poisoned").keys().copied().collect()
    }

    /// 🧭️ The last `ShellState`/`ShellStatePatch` frame received on this connection. Applying a patch
    /// onto a base state is `💻️os/🔨️modules/🖥️shell`'s reducer's job, not this facet's — a caller that
    /// needs the merged/canonical state feeds whatever this returns through that reducer.
    pub fn last_shell_state(&self, id: ShellConnectionId) -> Option<ShellToGateway> {
        self.inner.connections.lock().expect("bridge connections lock poisoned").get(&id).and_then(|entry| entry.last_shell_state.clone())
    }

    pub fn last_instances(&self, id: ShellConnectionId) -> Option<Vec<BridgeInstanceRef>> {
        self.inner.connections.lock().expect("bridge connections lock poisoned").get(&id).and_then(|entry| entry.last_instances.clone())
    }

    /// 🚩️ The flags the shell on `id` declared in its `Hello` — `BridgeFlags::NONE` for a
    /// connection that no longer exists, which is the same answer as "claims nothing".
    pub fn shell_flags(&self, id: ShellConnectionId) -> BridgeFlags {
        self.inner.connections.lock().expect("bridge connections lock poisoned").get(&id).map_or(BridgeFlags::NONE, |entry| entry.flags)
    }

    /// 📥️ Reserves one bounded, correlation-specific reply before dispatch. Dropping the waiter releases it.
    pub fn register_app_frames(&self, id: ShellConnectionId, seq: u64, instance_id: &str) -> Option<AppFramesWaiter> {
        if instance_id.len() > BRIDGE_APP_FRAMES_MAX_BYTES {
            return None;
        }
        let mut connections = self.inner.connections.lock().expect("bridge connections lock poisoned");
        let entry = connections.get_mut(&id)?;
        if entry.pending_app_frames.len() >= BRIDGE_PENDING_APP_FRAMES_MAX || entry.pending_app_frames.contains_key(&seq) {
            return None;
        }
        entry.pending_app_frames.insert(seq, PendingAppFrames { instance_id: instance_id.to_owned(), frames: None });
        Some(AppFramesWaiter { inner: Arc::clone(&self.inner), id, seq, active: true })
    }

    /// 📥️ Reserves one bounded shell command result before dispatch.
    pub fn register_shell_command_result(&self, id: ShellConnectionId, seq: u64) -> Option<ShellCommandResultWaiter> {
        let mut connections = self.inner.connections.lock().expect("bridge connections lock poisoned");
        let entry = connections.get_mut(&id)?;
        if entry.pending_shell_results.len() >= BRIDGE_PENDING_SHELL_RESULTS_MAX || entry.pending_shell_results.contains_key(&seq) {
            return None;
        }
        entry.pending_shell_results.insert(seq, None);
        Some(ShellCommandResultWaiter { inner: Arc::clone(&self.inner), id, seq, active: true })
    }

    pub fn last_approval(&self, id: ShellConnectionId) -> Option<(String, ApprovalDecision, Option<String>)> {
        self.inner.connections.lock().expect("bridge connections lock poisoned").get(&id).and_then(|entry| entry.last_approval.clone())
    }

    /// 📥️ The human turns this connection holds, oldest first, after `after` when that turn is still held. Reading never
    /// removes a turn: each reader keeps its own cursor, and the inbox is bounded by [`BRIDGE_AGENT_INBOX_MAX_ITEMS`].
    pub fn agent_messages(&self, id: ShellConnectionId, after: Option<&str>) -> Vec<AgentInboxMessage> {
        let connections = self.inner.connections.lock().expect("bridge connections lock poisoned");
        let Some(entry) = connections.get(&id) else { return Vec::new() };
        let seen = after.and_then(|after| entry.agent_inbox.iter().position(|message| message.message_id == after)).map_or(0, |position| position + 1);
        entry.agent_inbox.iter().skip(seen).cloned().collect()
    }

    /// 📣️ Drains what happened after a tool answered, such as a replacement held too late for the answer. Read-once.
    pub fn take_agent_notices(&self, id: ShellConnectionId) -> Vec<serde_json::Value> {
        let mut connections = self.inner.connections.lock().expect("bridge connections lock poisoned");
        connections.get_mut(&id).map_or_else(Vec::new, |entry| entry.agent_notices.drain(..).collect())
    }

    /// 👀️ How many human turns this connection is holding.
    pub fn pending_agent_message_count(&self, id: ShellConnectionId) -> usize {
        self.inner.connections.lock().expect("bridge connections lock poisoned").get(&id).map(|entry| entry.agent_inbox.len()).unwrap_or(0)
    }
}

/// 📬️ Owns one registered application reply until it is consumed or abandoned.
pub struct AppFramesWaiter {
    inner: Arc<BridgeInner>,
    id: ShellConnectionId,
    seq: u64,
    active: bool,
}

impl AppFramesWaiter {
    /// 📥️ Consumes the matching reply once and releases its reservation.
    pub fn take(&mut self) -> Option<Vec<Vec<u8>>> {
        if !self.active {
            return None;
        }
        let mut connections = self.inner.connections.lock().expect("bridge connections lock poisoned");
        let pending = connections.get_mut(&self.id)?.pending_app_frames.get_mut(&self.seq)?;
        let frames = pending.frames.take()?;
        connections.get_mut(&self.id)?.pending_app_frames.remove(&self.seq);
        self.active = false;
        Some(frames)
    }
}

impl Drop for AppFramesWaiter {
    fn drop(&mut self) {
        if self.active {
            if let Some(entry) = self.inner.connections.lock().expect("bridge connections lock poisoned").get_mut(&self.id) {
                entry.pending_app_frames.remove(&self.seq);
            }
        }
    }
}

/// 📬️ Owns one registered shell command result until consumed or abandoned.
pub struct ShellCommandResultWaiter {
    inner: Arc<BridgeInner>,
    id: ShellConnectionId,
    seq: u64,
    active: bool,
}

impl ShellCommandResultWaiter {
    /// 📥️ Consumes the matching result once and releases its reservation.
    pub fn take(&mut self) -> Option<(bool, Option<String>)> {
        if !self.active {
            return None;
        }
        let mut connections = self.inner.connections.lock().expect("bridge connections lock poisoned");
        let entry = connections.get_mut(&self.id)?;
        let result = entry.pending_shell_results.get_mut(&self.seq)?.take()?;
        entry.pending_shell_results.remove(&self.seq);
        self.active = false;
        Some(result)
    }
}

impl Drop for ShellCommandResultWaiter {
    fn drop(&mut self) {
        if self.active {
            if let Some(entry) = self.inner.connections.lock().expect("bridge connections lock poisoned").get_mut(&self.id) {
                entry.pending_shell_results.remove(&self.seq);
            }
        }
    }
}

/// 🕐️ Wall-clock milliseconds — this facet's own single clock read site, same convention every
/// other facet in this crate restates rather than sharing a private helper across module roots.
pub(super) fn bridge_wall_now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

fn try_send_bridge_frame(entry: &ConnectionEntry, frame: GatewayToShell) -> Result<(), GatewayToShell> {
    entry.outbox.try_send(frame)
}
//#endregion 🔖️BridgeHandle

/// 📣️ The run one unrequested frame says was not loaded after all: its transaction, or the verb of a run that is none.
fn late_replacement(frame: &[u8]) -> Option<(&'static str, String)> {
    let frame = serde_json::from_slice::<serde_json::Value>(frame).ok()?;
    ["txnId", "verb"].into_iter().find_map(|member| Some((member, frame["state"]["lateReplacement"][member].as_str()?.to_string())))
}
