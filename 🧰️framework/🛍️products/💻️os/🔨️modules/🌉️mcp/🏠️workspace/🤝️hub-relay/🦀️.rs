//! 🤝️ Installed artifact kinds, session document pairs and the hub relay with its inbound planning.

#[cfg(not(target_arch = "wasm32"))]
use std::sync::Arc;
use std::sync::Mutex;
use semio_os_mcp_port::channel_port::{AppCommand, Fault, HubRelayOutcome};
#[cfg(not(target_arch = "wasm32"))]
use crate::routing_and_shell_routed::PluginArtifactBinding;
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_port::channel_port::{AppFrame, HUB_EDIT_UNBOUND_FAULT_CODE, VIEWER_READ_ONLY_FAULT_CODE};

/// 🗂️ One artifact kind an installed plugin really declares — the row `artifact_create{kind}`
/// validates against and `artifact_export` routes through.
#[derive(Clone, Debug)]
pub struct InstalledArtifactKind {
    pub schema: String,
    pub artifact_kind: String,
    pub plugin_id: String,
    pub app_id: String,
    /// 🧭️ The owning app's exact dialect coordinate, `kind@standard/subset`.
    pub dialect: String,
    /// ⚔️ Another plugin publishes this app's kind and the evidence to prefer it is incomplete: a request for it is refused, never guessed.
    pub activation_conflict: bool,
    pub media_out_ports: Vec<String>,
    pub export_formats: Vec<String>,
}

/// 📦️ One document's authoritative binary pair — the exact `(pack, spr)` `store::os_store::text_format::print_document_pack`
/// writes and the hub's `active-checkpoint/pair` route serves. Held behind an `Arc` on a
/// [`PluginArtifactBinding`] so the ~80 KB of a real document is read from the hub ONCE per open and
/// then only ever cloned into the single archive load that seeds a guest with it.
#[derive(Debug, PartialEq, Eq)]
pub struct SessionDocumentPair {
    pub pack: Vec<u8>,
    pub spr: Vec<u8>,
}

/// 🗂️ One plugin-typed artifact's real ownership: the artifact kind its owning plugin declares [Design notes](README.md#source-notes-33).
#[derive(Default, Debug)]
pub struct HubRelay {
    pub state: Mutex<HubRelayState>,
    changed: std::sync::Condvar,
    journal: Mutex<HubJournal>,
}

/// 📚️ Every delivery since the newest baseline, in order, at absolute positions: each guest of the document reads it from its own position, so a second or restarted guest misses nothing. `choices` are the session's merge choices, which outlive any baseline.
#[derive(Default, Debug)]
struct HubJournal {
    base: u64,
    items: Vec<HubInbound>,
    bytes: usize,
    choices: Vec<GuestChoice>,
}

impl HubJournal {
    fn end(&self) -> u64 {
        self.base + self.items.len() as u64
    }

    fn push(&mut self, item: HubInbound) {
        self.bytes += item.size();
        self.items.push(item);
    }
}

/// 📏️ The most bytes of deliveries the journal keeps before the next command folds them into a new baseline.
pub const HUB_JOURNAL_LIMIT_BYTES: usize = 16 * 1024 * 1024;

/// 🗳️ A local merge choice of this session, which no document bytes carry and a fresh guest has to be told again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuestChoice {
    Policy(u8),
    Resolution { conflict_id: String, resolution: u8 },
}

impl GuestChoice {
    /// 🔎️ The choice `command` makes, if it makes one.
    pub fn of(command: &AppCommand) -> Option<Self> {
        match command {
            AppCommand::SetMergePolicy { policy } => Some(Self::Policy(*policy)),
            AppCommand::ResolveConflict { conflict_id, resolution } => Some(Self::Resolution { conflict_id: conflict_id.clone(), resolution: *resolution }),
            _ => None,
        }
    }

    /// 🗣️ The command that makes this choice again.
    pub fn command(&self) -> AppCommand {
        match self {
            Self::Policy(policy) => AppCommand::SetMergePolicy { policy: *policy },
            Self::Resolution { conflict_id, resolution } => AppCommand::ResolveConflict { conflict_id: conflict_id.clone(), resolution: *resolution },
        }
    }
}

/// 📥️ What a hub document's actor delivered FOR the guest, in the order it delivered it: the hub's
/// canonical baseline it installed (`ArtifactEvent::DocumentArchiveReplaced`) and every mutation batch
/// it received after it — the bootstrap tail and every other writer's live edits
/// (`ArtifactEvent::DocumentBackbone`). The guest is the only reader; see [`plan_hub_inbound`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HubInbound {
    Archive(Vec<u8>),
    Backbone(Vec<u8>),
    Choice(GuestChoice),
}

impl HubInbound {
    fn size(&self) -> usize {
        match self {
            Self::Archive(bytes) | Self::Backbone(bytes) => bytes.len(),
            Self::Choice(_) => 0,
        }
    }
}

/// 📥️ What one guest still has to take from its bound hub document: the baseline it must hold, whether the one it holds was replaced, the batches after its position and the position after them.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub(crate) struct HubInboundDelivery {
    pub(crate) document: Arc<SessionDocumentPair>,
    pub(crate) reseeded: bool,
    pub backbone: Vec<Vec<u8>>,
    pub(crate) choices: Vec<(usize, GuestChoice)>,
    pub(crate) end: u64,
}

/// 🧭️ What the guest still needs before its next command: a new baseline to reseed from, and the
/// actor's mutation batches after it, oldest first, with each merge choice after as many batches as preceded it.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct HubInboundPlan {
    pub reseed: Option<SessionDocumentPair>,
    pub backbone: Vec<Vec<u8>>,
    pub choices: Vec<(usize, GuestChoice)>,
}

/// 🧭️ Folds what the actor delivered against the pair the guest was seeded from. The NEWEST archive [Design notes](README.md#source-notes-88).
pub fn plan_hub_inbound(items: Vec<HubInbound>, seeded: &SessionDocumentPair) -> Result<HubInboundPlan, Fault> {
    let newest_archive = items.iter().rposition(|item| matches!(item, HubInbound::Archive(_)));
    let mut plan = HubInboundPlan::default();
    for (index, item) in items.into_iter().enumerate() {
        match item {
            HubInbound::Archive(bytes) if Some(index) == newest_archive => {
                let archive = ::semio_framework_async::poll::resolve_ready(store::decode_document_archive_bytes(&bytes)).map_err(|error| Fault { code: "channel.not-wired".to_string(), message: format!("the hub document actor delivered an undecodable baseline: {error}") })?;
                if !archive.members.is_empty() {
                    return Err(Fault { code: "channel.not-wired".to_string(), message: format!("the hub document actor delivered a baseline with {} owned member(s); a headless session document holds one root pair", archive.members.len()) });
                }
                let unchanged = archive.parent_pack == seeded.pack && archive.parent_spr == seeded.spr;
                plan.reseed = (!unchanged).then_some(SessionDocumentPair { pack: archive.parent_pack, spr: archive.parent_spr });
            }
            HubInbound::Archive(_) => {}
            HubInbound::Backbone(message) if newest_archive.is_none_or(|archive| index > archive) => plan.backbone.push(message),
            HubInbound::Backbone(_) => {}
            HubInbound::Choice(choice) if newest_archive.is_none_or(|archive| index > archive) => plan.choices.push((plan.backbone.len(), choice)),
            HubInbound::Choice(_) => {}
        }
    }
    Ok(plan)
}

/// 🧵️ Whether a guest may take the actor's inbound batches before `commands`: never while it finishes a
/// transaction (a commit or rollback runs against exactly the state its prepare saw), never on the
/// inference lane (its own guest never holds this document).
pub fn carries_hub_inbound(commands: &[AppCommand]) -> bool {
    !commands.iter().any(|command| matches!(command, AppCommand::TransactionCommit { .. } | AppCommand::TransactionRollback { .. } | AppCommand::Infer(_)))
}

#[derive(Default, Clone, Debug)]
pub(super) struct HubRelayState {
    pub version: u64,
    pub status: Option<store::sync::ArtifactSyncStatus>,
    pub fault: Option<String>,
    pub terminal: Option<String>,
    pub peers: Option<Vec<store::os_spr::PresencePeer>>,
    pub actor: Option<String>,
}

/// 🚦️ Why a hub session's edit may not run, decided before any guest executes it — `None` when it may. In order: the [Design notes](README.md#source-notes-134).
#[cfg(not(target_arch = "wasm32"))]
pub fn hub_edit_refusal(role: Result<semio_os_kernel::os_directory::DirectorySpaceRole, String>, plugin_id: &str, bound: Option<(&str, &PluginArtifactBinding)>) -> Option<Fault> {
    use semio_os_kernel::os_directory::DirectorySpaceRole;
    if let Some(code) = bound.and_then(|(_, binding)| binding.relay.terminal()) {
        let artifact_id = bound.map_or("", |(artifact_id, _)| artifact_id);
        return Some(Fault { code: code.clone(), message: format!("`{artifact_id}`'s hub link is {code}: the hub takes no further edit from this session") });
    }
    match role {
        Ok(DirectorySpaceRole::Spectator) => {
            return Some(Fault { code: VIEWER_READ_ONLY_FAULT_CODE.to_string(), message: "this agent session is a spectator of its space (its delegation's audience is read): it reads documents and never edits them".to_string() });
        }
        Ok(DirectorySpaceRole::Author) => {}
        Err(detail) => return Some(Fault { code: "plugin.unavailable".to_string(), message: format!("the hub's authority for this session is not ready, so no edit may run: {detail}") }),
    }
    let Some((artifact_id, binding)) = bound else {
        return Some(Fault {
            code: HUB_EDIT_UNBOUND_FAULT_CODE.to_string(),
            message: format!("no single hub document of plugin `{plugin_id}` is open in this session — open exactly one with artifact_open; a hub session never edits a plugin's own genesis document"),
        });
    };
    if binding.backbone.is_none() {
        return Some(Fault {
            code: HUB_EDIT_UNBOUND_FAULT_CODE.to_string(),
            message: format!("`{artifact_id}` has no live link to the hub, so no edit of it could reach the hub: {}", binding.backbone_blocked_by.as_deref().unwrap_or("this document has no open document actor")),
        });
    }
    None
}

/// 📮️ A hub-bound exchange whose guest committed yet published nothing for the hub: the commit is not acknowledged,
/// so the invoke reverts it and never reports it as a write.
#[cfg(not(target_arch = "wasm32"))]
pub fn commits_with_nothing_relayed(frames: Vec<AppFrame>) -> Vec<AppFrame> {
    frames
        .into_iter()
        .map(|frame| match frame {
            AppFrame::TransactionCommitted { txn_id, edit_id, relay: None, output, follow_up } => {
                AppFrame::TransactionCommitted { txn_id, edit_id, relay: Some(HubRelayOutcome { acknowledged: false, detail: "the guest committed without publishing an envelope for the hub".to_string(), refused: None }), output, follow_up }
            }
            other => other,
        })
        .collect()
}

/// 🔗️ At most this many hub documents hold a live link — a document socket, one of the hub's bounded WAL writer slots
/// — for one agent session at once ([`hub_links_to_close`]); fixture `🧫️fixtures/🔗️hub-live-links.json`.
pub const HUB_SESSION_LIVE_LINK_LIMIT: usize = 8;

/// 🔗️ Why a session closes one of its live hub links before it links another document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HubLinkClose {
    /// ♻️ The document being opened again: its link expired and a fresh one replaces it.
    Relinked,
    /// 🔀️ Another document of the same app: the one being opened becomes the app's session document.
    Superseded,
    /// 📏️ The least recently used link past [`HUB_SESSION_LIVE_LINK_LIMIT`].
    Bounded,
}

/// 🔗️ The live hub links a session closes before `opening`, a document of `route` = (plugin, app), links — `live` =
/// (artifact, plugin, app, used) of every binding with a document actor: the opened document's own (expired) link, every
/// other live link of the same app, then the least recently used until the new link leaves at most `limit` live.
pub fn hub_links_to_close(live: &[(String, String, String, u64)], opening: &str, route: (&str, &str), limit: usize) -> Vec<(String, HubLinkClose)> {
    let mut closes = Vec::new();
    let mut kept = Vec::new();
    for (artifact_id, plugin_id, app_id, used) in live {
        if artifact_id == opening {
            closes.push((artifact_id.clone(), HubLinkClose::Relinked));
        } else if (plugin_id.as_str(), app_id.as_str()) == route {
            closes.push((artifact_id.clone(), HubLinkClose::Superseded));
        } else {
            kept.push((artifact_id, *used));
        }
    }
    kept.sort_by_key(|(_, used)| *used);
    let excess = (kept.len() + 1).saturating_sub(limit);
    closes.extend(kept.into_iter().take(excess).map(|(artifact_id, _)| (artifact_id.clone(), HubLinkClose::Bounded)));
    closes
}

/// 🧭️ A route's session document among the artifacts bound to it — (artifact, hub document?, used): the hub document the
/// agent opened or edited last, else the single folder artifact; two folder artifacts name none.
pub fn route_session_artifact<'a>(bound: impl IntoIterator<Item = (&'a str, bool, u64)>) -> Option<&'a str> {
    let (mut hub, mut folder, mut folders) = (None::<(&'a str, u64)>, None, 0_usize);
    for (artifact_id, hub_document, used) in bound {
        if !hub_document {
            folder = Some(artifact_id);
            folders += 1;
        } else if hub.is_none_or(|(_, latest)| used > latest) {
            hub = Some((artifact_id, used));
        }
    }
    hub.map(|(artifact_id, _)| artifact_id).or(folder.filter(|_| folders == 1))
}

/// 🕰️ The next tick of this process's hub-link clock — monotonic, so "opened or edited last" is a total order.
pub fn hub_link_tick() -> u64 {
    static CLOCK: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    CLOCK.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1
}

/// 🚫️ Whether a coded message the document actor raised ends its link for good — the hub withdrew access
/// (`access-revoked`) or a shortage outlived its bound (`link-expired`). A terminal link admits no local
/// edit and never relinks ([`store::sync::DocumentLink`]).
pub fn document_link_terminal_code(code: &str) -> bool {
    code == store::sync::DocumentLinkStatus::AccessRevoked.code() || code == store::sync::DocumentLinkStatus::LinkExpired.code()
}

/// ⏱️ How long a commit waits for the hub to acknowledge the envelopes it relayed before it is reverted and answers
/// `hub.relay-unacknowledged` ([`crate::actions::HUB_RELAY_UNACKNOWLEDGED_FAULT_CODE`]) instead of `relay:acknowledged`.
pub const HUB_RELAY_ACK_WAIT_MS: u64 = 10_000;

impl HubRelay {
    pub fn record(&self, status: Option<store::sync::ArtifactSyncStatus>, fault: Option<String>) {
        let mut state = self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        state.version += 1;
        if status.is_some() {
            state.status = status;
        }
        if fault.is_some() {
            state.fault = fault;
        }
        self.changed.notify_all();
    }

    /// 🚫️ Records that the actor's link turned terminal (`code`, `message`): no later edit of this session
    /// reaches the hub, and a commit waiting for its acknowledgement learns so at once.
    pub fn record_terminal(&self, code: &str, message: &str) {
        let mut state = self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        state.version += 1;
        state.fault = Some(format!("{code}: {message}"));
        state.terminal = Some(code.to_string());
        self.changed.notify_all();
    }

    /// 👥️ Replaces the latest presence roster.
    pub fn record_peers(&self, peers: Vec<store::os_spr::PresencePeer>) {
        self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).peers = Some(peers);
    }

    /// 👥️ The latest presence roster the hub sent, if it sent one.
    pub fn peers(&self) -> Option<Vec<store::os_spr::PresencePeer>> {
        self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).peers.clone()
    }

    /// 🚫️ The terminal link code, once the actor reported one.
    pub fn terminal(&self) -> Option<String> {
        self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).terminal.clone()
    }

    /// 🔢️ The status version a relay starts from.
    pub fn version(&self) -> u64 {
        self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).version
    }

    /// 🪪️ Records the actor the hub bound this session's document socket to.
    pub fn record_actor(&self, actor: String) {
        self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).actor = Some(actor);
    }

    /// 🪪️ The actor the hub assigned this session, once its socket reported it.
    pub fn actor(&self) -> Option<String> {
        self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).actor.clone()
    }

    fn journal(&self) -> std::sync::MutexGuard<'_, HubJournal> {
        self.journal.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// 📥️ Appends one delivery of the document actor, in arrival order; a new baseline supersedes every delivery before it, and the session's merge choices follow it.
    pub fn deliver(&self, item: HubInbound) {
        let mut journal = self.journal();
        if !matches!(item, HubInbound::Archive(_)) {
            journal.push(item);
            return;
        }
        journal.base = journal.end();
        journal.items.clear();
        journal.bytes = 0;
        journal.push(item);
        for choice in journal.choices.clone() {
            journal.push(HubInbound::Choice(choice));
        }
    }

    /// 📤️ Appends a batch one of this session's guests authored, for every other guest of the document, and answers its position.
    pub fn record_authored(&self, message: Vec<u8>) -> u64 {
        let mut journal = self.journal();
        journal.push(HubInbound::Backbone(message));
        journal.end() - 1
    }

    /// 🗳️ Keeps a merge choice one of this session's guests applied, at its place among the deliveries, and answers its position.
    pub fn record_choice(&self, choice: GuestChoice) -> u64 {
        let mut journal = self.journal();
        journal.choices.push(choice.clone());
        journal.push(HubInbound::Choice(choice));
        journal.end() - 1
    }

    /// 🗳️ Every merge choice of this session, oldest first.
    pub fn choices(&self) -> Vec<GuestChoice> {
        self.journal().choices.clone()
    }

    /// 📥️ Everything from `cursor` on, oldest first, and the position after it.
    pub fn inbound_since(&self, cursor: u64) -> (Vec<HubInbound>, u64) {
        let journal = self.journal();
        let start = usize::try_from(cursor.saturating_sub(journal.base)).unwrap_or(usize::MAX).min(journal.items.len());
        (journal.items[start..].to_vec(), journal.end())
    }

    /// 📏️ Whether the deliveries outgrew the limit and a guest at `cursor` holds all of them, so its document can become the new baseline.
    pub fn journal_overflowed(&self, cursor: u64) -> bool {
        let journal = self.journal();
        journal.bytes > HUB_JOURNAL_LIMIT_BYTES && cursor == journal.end()
    }

    /// 🗜️ Drops every delivery before `cursor`, which the new baseline holds; only the merge policy in force, which no document carries, stays ahead of the later ones.
    pub fn fold_journal(&self, cursor: u64) {
        let mut journal = self.journal();
        let folded = usize::try_from(cursor.saturating_sub(journal.base)).unwrap_or(usize::MAX).min(journal.items.len());
        let policy = journal.choices.iter().rev().find(|choice| matches!(choice, GuestChoice::Policy(_))).cloned().map(HubInbound::Choice);
        let policy_kept = policy.is_some() && folded > 0;
        let kept: Vec<HubInbound> = policy.filter(|_| policy_kept).into_iter().chain(journal.items.drain(folded..)).collect();
        journal.base = journal.base + folded as u64 - u64::from(policy_kept);
        journal.bytes = kept.iter().map(HubInbound::size).sum();
        journal.items = kept;
    }

    /// 🟢️ Waits, at most `wait_ms`, until the actor reports a live link — it reports `Live` only once its
    /// bootstrap and catch-up tail are installed, so every batch the hub owed this session at open is
    /// queued by then. Answers whether it got there.
    pub fn await_live(&self, wait_ms: u64) -> bool {
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(wait_ms);
        let mut state = self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        loop {
            if state.status.as_ref().is_some_and(|status| matches!(status.remote, store::sync::RemoteState::Live { .. })) {
                return true;
            }
            let now = std::time::Instant::now();
            if now >= deadline {
                return false;
            }
            state = self.changed.wait_timeout(state, deadline - now).unwrap_or_else(std::sync::PoisonError::into_inner).0;
        }
    }

    /// ✅️ Waits, at most `wait_ms`, for a status reported after `since` that says the hub holds every
    /// local mutation (live link, nothing pending, an acknowledged head). Answers the outcome either way,
    /// and at once with the refusal when the link is or turns terminal: the hub will never take the edit.
    pub fn await_acknowledged(&self, since: u64, wait_ms: u64) -> HubRelayOutcome {
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(wait_ms);
        let mut state = self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        loop {
            if let Some(code) = state.terminal.clone() {
                return HubRelayOutcome { acknowledged: false, detail: hub_relay_detail(&state), refused: Some(code) };
            }
            if state.version > since && state.status.as_ref().is_some_and(|status| status.pending_mutations == 0 && matches!(status.remote, store::sync::RemoteState::Live { .. }) && status.acknowledged_head.is_some()) {
                return HubRelayOutcome { acknowledged: true, detail: "the hub acknowledged every relayed envelope".to_string(), refused: None };
            }
            let now = std::time::Instant::now();
            if now >= deadline {
                return HubRelayOutcome { acknowledged: false, detail: hub_relay_detail(&state), refused: None };
            }
            state = self.changed.wait_timeout(state, deadline - now).unwrap_or_else(std::sync::PoisonError::into_inner).0;
        }
    }

    /// 🧾️ The sync fields `artifact_open` reports for a bound hub document.
    pub fn report(&self) -> serde_json::Value {
        let state = self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        let status = state.status.unwrap_or_default();
        serde_json::json!({ "remote": remote_state_word(&status.remote), "pendingMutations": status.pending_mutations, "acknowledged": status.acknowledged_head.is_some(), "lastFault": state.fault })
    }
}

fn remote_state_word(remote: &store::sync::RemoteState) -> String {
    match remote {
        store::sync::RemoteState::Detached => "detached".to_string(),
        store::sync::RemoteState::Connecting => "connecting".to_string(),
        store::sync::RemoteState::Live { .. } => "live".to_string(),
        store::sync::RemoteState::Backoff { retry_in_ms } => format!("backoff (retry in {retry_in_ms} ms)"),
    }
}

fn hub_relay_detail(state: &HubRelayState) -> String {
    let status = state.status.clone().unwrap_or_default();
    let fault = state.fault.as_deref().map(|fault| format!("; last fault: {fault}")).unwrap_or_default();
    format!("the hub has not acknowledged it yet: link {}, {} local mutation(s) pending{fault}", remote_state_word(&status.remote), status.pending_mutations)
}
