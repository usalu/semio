//! 🎟️ `socket_grants` — the socket grant ledger and live-lease authority.
//!
//! Carved out of `🏗️bootstrap/🦀️.rs`; mounted from its root with `#[path]`.

use directory::os_directory::access_policy::directory_access_permits;
use futures::StreamExt;
use semio_hub_artifact_authority::chunk_cas::ArtifactChunkCasStorage;
use semio_hub_artifact_creation::ArtifactCreationCommitAuthorityV1;
use directory::os_directory::access_policy::{DirectoryAccessActionV1, DirectoryAccessRoleV1};
use semio_hub_directory_contract::model::{AuthSessionKind, DirectoryPrincipalV1, SocketSessionBindingStatus, SocketShareBindingStatus, SpaceRole};
use directory::os_directory::DocumentScope;
use semio_hub_directory_dispatch::HubDirectories;
use semio_hub_directory::{AuthSessionDirectory, ShareTokenDirectory};
use semio_hub_directory_contract::SocketGrantCapability;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use crate::open_plan::DocumentOpenPlanAuthorityV1;
use crate::guard::session_access_roles;
use db::storage::PayloadStorage as _;
use server::storage::SessionStore as _;

//#region 🔖️State
pub const SOCKET_GRANT_TTL_MS: i64 = 30_000;

pub const SOCKET_GRANT_LEDGER_CAPACITY: usize = 4_096;

pub const SOCKET_GRANT_BINDING_PENDING_CAPACITY: usize = 64;

pub const SOCKET_PROTOCOL_V1: &str = "semio.socket.v1";

pub const SESSION_PROTOCOL_V1: &str = "semio.session.v1";

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SocketBindingKeyV1 {
    User(String),
    Session(String),
    DirectorySpaceAuthority { space_id: String },
    Membership { user_id: String, space_id: String },
    Share(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SocketAudienceV1 {
    Document(DocumentScope),
    Directory { auth_session_id: String, authorization_generation: u64 },
    DirectoryScoped(DocumentScope),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SocketSubjectV1 {
    Session {
        session_id: String,
        user_id: String,
        authorization_generation: u64,
        role: Option<SpaceRole>,
        expires_at_ms: i64,
        session_kind: AuthSessionKind,
        /// 🤖️ The session's own device instance. For an `AuthSessionKind::Agent` session this is
        /// the **delegation id** `post_agent_session` minted it from, which is how socket admission
        /// finds the agent's own label without a second authentication.
        device_instance_id: String,
    },
    Share { share_id: String, selector: String, scope: DocumentScope, expires_at_ms: i64 },
}

impl SocketSubjectV1 {
    pub fn binding(&self) -> SocketBindingKeyV1 {
        match self {
            Self::Session { session_id, .. } => SocketBindingKeyV1::Session(session_id.clone()),
            Self::Share { share_id, .. } => SocketBindingKeyV1::Share(share_id.clone()),
        }
    }

    /// 🎚️ Who a session subject asks every space-role question as; a share asks none.
    pub fn principal(&self) -> Option<DirectoryPrincipalV1<'_>> {
        match self {
            Self::Session { user_id, session_kind, device_instance_id, .. } => Some(DirectoryPrincipalV1 { user_id, session_kind: *session_kind, device_instance_id }),
            Self::Share { .. } => None,
        }
    }

    /// 🎭️ The roles this socket subject holds under the declared access policy.
    pub fn access_roles(&self) -> Vec<DirectoryAccessRoleV1> {
        match self {
            Self::Session { role, session_kind, .. } => session_access_roles(*session_kind, *role),
            Self::Share { .. } => vec![DirectoryAccessRoleV1::Share],
        }
    }

    /// ✍️ Whether this subject is issued a writable surface. The plan decides it from roles alone; the
    /// space-kind-limited denies (an archive) are enforced where each write is admitted.
    pub fn surface_writable(&self) -> bool {
        directory_access_permits(&self.access_roles(), DirectoryAccessActionV1::DocumentWrite, None)
    }

    fn admission_bindings(&self) -> Vec<SocketBindingKeyV1> {
        match self {
            Self::Session { session_id, user_id, .. } => vec![SocketBindingKeyV1::User(user_id.clone()), SocketBindingKeyV1::Session(session_id.clone())],
            Self::Share { share_id, .. } => vec![SocketBindingKeyV1::Share(share_id.clone())],
        }
    }

    /// 👤️ How this subject is named in a trace record. A share is deliberately reported by
    /// its share id rather than by whoever redeemed it: the hub does not know that person, and
    /// inventing an identity for an observability field would be the worst possible place to.
    pub fn trace_principal(&self) -> String {
        match self {
            Self::Session { user_id, .. } => format!("user:{user_id}"),
            Self::Share { share_id, .. } => format!("share:{share_id}"),
        }
    }

    pub async fn revalidate(&self, directory: &HubDirectories, audience: &SocketAudienceV1, at_ms: i64) -> SocketBindingValidityV1 {
        match (self, audience) {
            (Self::Session { session_id, user_id, authorization_generation, role, expires_at_ms, .. }, SocketAudienceV1::Document(scope)) => {
                match directory.socket_session_binding(session_id, user_id, *authorization_generation, Some(&scope.space_id), at_ms).await {
                    Ok(SocketSessionBindingStatus::Active { role: current, expires_at_ms: current_expiry, .. }) if current == *role && current_expiry == *expires_at_ms => SocketBindingValidityV1::Active,
                    Ok(SocketSessionBindingStatus::Unavailable) | Err(_) => SocketBindingValidityV1::Unavailable,
                    _ => SocketBindingValidityV1::Unauthorized,
                }
            }
            (Self::Session { session_id, user_id, authorization_generation, expires_at_ms, .. }, SocketAudienceV1::Directory { auth_session_id, authorization_generation: audience_generation })
                if session_id == auth_session_id && authorization_generation == audience_generation =>
            {
                match directory.socket_session_binding(session_id, user_id, *authorization_generation, None, at_ms).await {
                    Ok(SocketSessionBindingStatus::Active { role: None, expires_at_ms: current_expiry, .. }) if current_expiry == *expires_at_ms => SocketBindingValidityV1::Active,
                    Ok(SocketSessionBindingStatus::Unavailable) | Err(_) => SocketBindingValidityV1::Unavailable,
                    _ => SocketBindingValidityV1::Unauthorized,
                }
            }
            (Self::Session { session_id, user_id, authorization_generation, expires_at_ms, .. }, SocketAudienceV1::DirectoryScoped(scope)) => {
                match directory.socket_session_binding(session_id, user_id, *authorization_generation, Some(&scope.space_id), at_ms).await {
                    Ok(SocketSessionBindingStatus::Active { role: Some(_), expires_at_ms: current_expiry, .. }) if current_expiry == *expires_at_ms => SocketBindingValidityV1::Active,
                    Ok(SocketSessionBindingStatus::Unavailable) | Err(_) => SocketBindingValidityV1::Unavailable,
                    _ => SocketBindingValidityV1::Unauthorized,
                }
            }
            (Self::Share { share_id, selector, scope, expires_at_ms }, SocketAudienceV1::Document(audience_scope)) if scope == audience_scope => match directory.socket_share_binding(share_id, selector, scope, at_ms).await {
                Ok(SocketShareBindingStatus::Active { expires_at_ms: current_expiry }) if current_expiry == *expires_at_ms => SocketBindingValidityV1::Active,
                Ok(SocketShareBindingStatus::Unavailable) | Err(_) => SocketBindingValidityV1::Unavailable,
                _ => SocketBindingValidityV1::Unauthorized,
            },
            _ => SocketBindingValidityV1::Unauthorized,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketBindingValidityV1 {
    Active,
    Unauthorized,
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketGrantStateV1 {
    Pending,
    Consumed,
    CatalogRetired,
}

/// 🔑 What a pending socket record answers to: a directory socket's one-use capability digest,
/// or — for a document socket — only the credential binding its upgrade re-authenticates. A document
/// socket is admitted by its session or share credential, so no secret is ever minted for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketGrantKeyV1 {
    Capability([u8; 32]),
    CredentialBinding,
}

#[derive(Clone)]
pub struct SocketGrantRecordV1 {
    pub selector: String,
    pub key: SocketGrantKeyV1,
    pub audience: SocketAudienceV1,
    pub actor_id: String,
    pub subject: SocketSubjectV1,
    pub document_plan: Option<Arc<DocumentOpenPlanAuthorityV1>>,
    pub issued_at_ms: i64,
    pub expires_at_ms: i64,
    pub state: SocketGrantStateV1,
}

pub(crate) fn socket_record_bindings(subject: &SocketSubjectV1, audience: &SocketAudienceV1) -> Vec<SocketBindingKeyV1> {
    let mut bindings = subject.admission_bindings();
    if let SocketAudienceV1::Document(scope) | SocketAudienceV1::DirectoryScoped(scope) = audience {
        bindings.push(SocketBindingKeyV1::DirectorySpaceAuthority { space_id: scope.space_id.clone() });
        if let SocketSubjectV1::Session { user_id, .. } = subject {
            bindings.push(SocketBindingKeyV1::Membership { user_id: user_id.clone(), space_id: scope.space_id.clone() });
        }
    }
    bindings.sort();
    bindings.dedup();
    bindings
}

impl SocketGrantRecordV1 {
    pub fn bindings(&self) -> Vec<SocketBindingKeyV1> {
        socket_record_bindings(&self.subject, &self.audience)
    }
}

pub struct SocketGrantAdmissionV1 {
    pub record: SocketGrantRecordV1,
}

#[derive(Default)]
pub(crate) struct SocketGrantLedgerInnerV1 {
    pub records: BTreeMap<String, SocketGrantRecordV1>,
    pending_by_binding: BTreeMap<SocketBindingKeyV1, BTreeSet<String>>,
    live_by_binding: BTreeMap<SocketBindingKeyV1, BTreeMap<String, (String, Arc<tokio::sync::Notify>)>>,
}

#[derive(Default)]
pub struct SocketGrantLedgerV1 {
    pub inner: Mutex<SocketGrantLedgerInnerV1>,
}

/// 🔐️ How one caller holds an authority binding. Everything that USES an authority — a socket
/// frame, a directory message delivery, an open plan, a creation — holds it `Shared`, so a user's
/// sockets, every socket of a space and a running creation never wait on each other. Only what
/// CHANGES the authority — a membership or space transition, a revocation, an administrator effect —
/// holds it `Exclusive`, and waits for the uses already admitted to finish, then fences new ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SocketBindingModeV1 {
    Shared,
    Exclusive,
}

/// 🎟️ One held authority binding (see [`SocketBindingModeV1`]); dropping it releases the binding.
pub enum SocketBindingGuardV1 {
    Shared(#[allow(dead_code)] tokio::sync::OwnedRwLockReadGuard<()>),
    Exclusive(#[allow(dead_code)] tokio::sync::OwnedRwLockWriteGuard<()>),
}

/// 🚦️ The hub's authority gates: one reader-writer gate per authority binding, and one writer
/// gate per document, which serializes the writes of every writer of that document.
#[derive(Default)]
pub struct SocketBindingGatesV1 {
    pub(crate) inner: Mutex<BTreeMap<SocketBindingKeyV1, std::sync::Weak<tokio::sync::RwLock<()>>>>,
    document_writes: Mutex<BTreeMap<DocumentScope, std::sync::Weak<tokio::sync::Mutex<()>>>>,
}

impl SocketBindingGatesV1 {
    pub fn gate(&self, binding: SocketBindingKeyV1) -> Arc<tokio::sync::RwLock<()>> {
        let mut inner = self.inner.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        inner.retain(|_, gate| gate.strong_count() > 0);
        if let Some(gate) = inner.get(&binding).and_then(std::sync::Weak::upgrade) {
            return gate;
        }
        let gate = Arc::new(tokio::sync::RwLock::new(()));
        inner.insert(binding, Arc::downgrade(&gate));
        gate
    }

    /// ✍️ The one writer gate of `scope`'s document.
    pub fn document_write(&self, scope: &DocumentScope) -> Arc<tokio::sync::Mutex<()>> {
        let mut writes = self.document_writes.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        writes.retain(|_, gate| gate.strong_count() > 0);
        if let Some(gate) = writes.get(scope).and_then(std::sync::Weak::upgrade) {
            return gate;
        }
        let gate = Arc::new(tokio::sync::Mutex::new(()));
        writes.insert(scope.clone(), Arc::downgrade(&gate));
        gate
    }

    pub async fn share_record(&self, subject: &SocketSubjectV1, audience: &SocketAudienceV1) -> Vec<SocketBindingGuardV1> {
        self.share_bindings(socket_record_bindings(subject, audience)).await
    }

    pub async fn share_bindings(&self, bindings: Vec<SocketBindingKeyV1>) -> Vec<SocketBindingGuardV1> {
        self.acquire(bindings.into_iter().map(|binding| (binding, SocketBindingModeV1::Shared)).collect()).await
    }

    /// 🔗️ Holds every binding in one global key order, a binding named twice in its strongest mode,
    /// so no two callers can wait on each other's gates.
    pub async fn acquire(&self, mut bindings: Vec<(SocketBindingKeyV1, SocketBindingModeV1)>) -> Vec<SocketBindingGuardV1> {
        bindings.sort_by(|left, right| left.0.cmp(&right.0).then(right.1.cmp(&left.1)));
        bindings.dedup_by(|later, earlier| later.0 == earlier.0);
        let mut admissions = Vec::with_capacity(bindings.len());
        for (binding, mode) in bindings {
            let gate = self.gate(binding);
            admissions.push(match mode {
                SocketBindingModeV1::Shared => SocketBindingGuardV1::Shared(gate.read_owned().await),
                SocketBindingModeV1::Exclusive => SocketBindingGuardV1::Exclusive(gate.write_owned().await),
            });
        }
        admissions
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketGrantLedgerErrorV1 {
    Rejected,
    Capacity,
    CatalogRetired,
}

impl SocketGrantLedgerV1 {
    fn remove_pending_indexes(inner: &mut SocketGrantLedgerInnerV1, record: &SocketGrantRecordV1) {
        for binding in record.bindings() {
            let empty = if let Some(selectors) = inner.pending_by_binding.get_mut(&binding) {
                selectors.remove(&record.selector);
                selectors.is_empty()
            } else {
                false
            };
            if empty {
                inner.pending_by_binding.remove(&binding);
            }
        }
    }

    fn remove_live_indexes(inner: &mut SocketGrantLedgerInnerV1, record: &SocketGrantRecordV1, live_id: &str) {
        for binding in record.bindings() {
            let empty = if let Some(live) = inner.live_by_binding.get_mut(&binding) {
                live.remove(live_id);
                live.is_empty()
            } else {
                false
            };
            if empty {
                inner.live_by_binding.remove(&binding);
            }
        }
    }

    pub(crate) fn sweep_expired(inner: &mut SocketGrantLedgerInnerV1, at_ms: i64) {
        let live_selectors = inner.live_by_binding.values().flat_map(BTreeMap::values).map(|(selector, _)| selector.clone()).collect::<BTreeSet<_>>();
        let expired: Vec<String> = inner.records.iter().filter_map(|(selector, record)| (record.expires_at_ms <= at_ms && (record.state == SocketGrantStateV1::Pending || !live_selectors.contains(selector))).then(|| selector.clone())).collect();
        for selector in expired {
            if let Some(record) = inner.records.remove(&selector) {
                Self::remove_pending_indexes(inner, &record);
            }
        }
    }

    /// 🎫️ A directory socket's pending grant, answering only to `capability`. Document audiences are
    /// refused: they are admitted by credential binding through [`Self::admit_document`].
    pub fn issue(&self, capability: &SocketGrantCapability, audience: SocketAudienceV1, actor_id: String, subject: SocketSubjectV1, issued_at_ms: i64, expires_at_ms: i64) -> Result<(), SocketGrantLedgerErrorV1> {
        if matches!(audience, SocketAudienceV1::Document(_)) {
            return Err(SocketGrantLedgerErrorV1::Rejected);
        }
        self.insert_pending(capability.selector().to_string(), SocketGrantKeyV1::Capability(capability.secret_digest()), audience, actor_id, subject, issued_at_ms, expires_at_ms, None)
    }

    /// 📝️ A document socket's pending admission: keyed by nothing but its credential binding, consumed
    /// by the upgrade that re-authenticates that credential. Returns the ledger selector.
    pub fn admit_document(&self, audience: SocketAudienceV1, actor_id: String, subject: SocketSubjectV1, issued_at_ms: i64, expires_at_ms: i64, document_plan: Arc<DocumentOpenPlanAuthorityV1>) -> Result<String, SocketGrantLedgerErrorV1> {
        if !matches!(audience, SocketAudienceV1::Document(_)) {
            return Err(SocketGrantLedgerErrorV1::Rejected);
        }
        let selector = directory::os_identity::time_ordered_id();
        self.insert_pending(selector.clone(), SocketGrantKeyV1::CredentialBinding, audience, actor_id, subject, issued_at_ms, expires_at_ms, Some(document_plan))?;
        Ok(selector)
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn admit_document_without_plan_for_test(&self, audience: SocketAudienceV1, actor_id: String, subject: SocketSubjectV1, issued_at_ms: i64, expires_at_ms: i64) -> Result<String, SocketGrantLedgerErrorV1> {
        if !matches!(audience, SocketAudienceV1::Document(_)) {
            return Err(SocketGrantLedgerErrorV1::Rejected);
        }
        let selector = directory::os_identity::time_ordered_id();
        self.insert_pending(selector.clone(), SocketGrantKeyV1::CredentialBinding, audience, actor_id, subject, issued_at_ms, expires_at_ms, None)?;
        Ok(selector)
    }

    #[allow(clippy::too_many_arguments)]
    fn insert_pending(
        &self,
        selector: String,
        key: SocketGrantKeyV1,
        audience: SocketAudienceV1,
        actor_id: String,
        subject: SocketSubjectV1,
        issued_at_ms: i64,
        expires_at_ms: i64,
        document_plan: Option<Arc<DocumentOpenPlanAuthorityV1>>,
    ) -> Result<(), SocketGrantLedgerErrorV1> {
        let mut inner = self.inner.lock().map_err(|_| SocketGrantLedgerErrorV1::Rejected)?;
        Self::sweep_expired(&mut inner, issued_at_ms);
        let bindings = socket_record_bindings(&subject, &audience);
        if bindings.iter().filter(|binding| !matches!(binding, SocketBindingKeyV1::DirectorySpaceAuthority { .. })).any(|binding| inner.pending_by_binding.get(binding).map_or(0, BTreeSet::len) >= SOCKET_GRANT_BINDING_PENDING_CAPACITY)
        {
            return Err(SocketGrantLedgerErrorV1::Capacity);
        }
        if inner.records.contains_key(&selector) {
            return Err(SocketGrantLedgerErrorV1::Rejected);
        }
        if inner.records.len() >= SOCKET_GRANT_LEDGER_CAPACITY {
            let replaced = inner.records.values().filter(|record| record.state == SocketGrantStateV1::CatalogRetired)
                .min_by(|left, right| (left.expires_at_ms, &left.selector).cmp(&(right.expires_at_ms, &right.selector)))
                .map(|record| record.selector.clone()).ok_or(SocketGrantLedgerErrorV1::Capacity)?;
            inner.records.remove(&replaced);
        }
        for binding in bindings {
            inner.pending_by_binding.entry(binding).or_default().insert(selector.clone());
        }
        inner.records.insert(selector.clone(), SocketGrantRecordV1 { selector, key, audience, actor_id, subject, document_plan, issued_at_ms, expires_at_ms, state: SocketGrantStateV1::Pending });
        Ok(())
    }

    fn capability_matches(record: &SocketGrantRecordV1, capability: &SocketGrantCapability) -> bool {
        matches!(record.key, SocketGrantKeyV1::Capability(digest) if semio_hub_directory_contract::constant_time_digest_eq(&digest, &capability.secret_digest()))
    }

    pub fn pending(&self, capability: &SocketGrantCapability, audience: &SocketAudienceV1, at_ms: i64) -> Result<SocketGrantRecordV1, SocketGrantLedgerErrorV1> {
        let mut inner = self.inner.lock().map_err(|_| SocketGrantLedgerErrorV1::Rejected)?;
        Self::sweep_expired(&mut inner, at_ms);
        let record = inner.records.get(capability.selector()).ok_or(SocketGrantLedgerErrorV1::Rejected)?;
        if record.state != SocketGrantStateV1::Pending || record.audience != *audience || !Self::capability_matches(record, capability) {
            return Err(SocketGrantLedgerErrorV1::Rejected);
        }
        Ok(record.clone())
    }

    pub fn pending_directory(&self, capability: &SocketGrantCapability, at_ms: i64) -> Result<SocketGrantRecordV1, SocketGrantLedgerErrorV1> {
        let mut inner = self.inner.lock().map_err(|_| SocketGrantLedgerErrorV1::Rejected)?;
        Self::sweep_expired(&mut inner, at_ms);
        let record = inner.records.get(capability.selector()).ok_or(SocketGrantLedgerErrorV1::Rejected)?;
        if record.state != SocketGrantStateV1::Pending || !matches!(record.audience, SocketAudienceV1::Directory { .. }) || !Self::capability_matches(record, capability) {
            return Err(SocketGrantLedgerErrorV1::Rejected);
        }
        Ok(record.clone())
    }

    /// 🧭️ The oldest pending document grant issued to this session or share binding for exactly this
    /// audience; its actor is the one the upgrade is admitted as.
    pub fn pending_document_binding(&self, audience: &SocketAudienceV1, binding: &SocketBindingKeyV1, at_ms: i64) -> Result<SocketGrantRecordV1, SocketGrantLedgerErrorV1> {
        let mut inner = self.inner.lock().map_err(|_| SocketGrantLedgerErrorV1::Rejected)?;
        Self::sweep_expired(&mut inner, at_ms);
        let mut records = inner.records.values().filter(|record| record.key == SocketGrantKeyV1::CredentialBinding && record.audience == *audience && record.subject.binding() == *binding);
        if let Some(record) = records.clone().filter(|record| record.state == SocketGrantStateV1::Pending)
            .min_by(|left, right| (left.issued_at_ms, &left.selector).cmp(&(right.issued_at_ms, &right.selector))) {
            return Ok(record.clone());
        }
        let retired = records.any(|record| record.state == SocketGrantStateV1::CatalogRetired);
        Err(if retired { SocketGrantLedgerErrorV1::CatalogRetired } else { SocketGrantLedgerErrorV1::Rejected })
    }

    pub fn consume(&self, candidate: &SocketGrantRecordV1, at_ms: i64) -> Result<SocketGrantRecordV1, SocketGrantLedgerErrorV1> {
        let mut inner = self.inner.lock().map_err(|_| SocketGrantLedgerErrorV1::Rejected)?;
        Self::sweep_expired(&mut inner, at_ms);
        let bindings = candidate.bindings();
        if !bindings.iter().all(|binding| inner.pending_by_binding.get(binding).is_some_and(|selectors| selectors.contains(&candidate.selector))) {
            return Err(SocketGrantLedgerErrorV1::Rejected);
        }
        let record = inner.records.get_mut(&candidate.selector).ok_or(SocketGrantLedgerErrorV1::Rejected)?;
        if record.state != SocketGrantStateV1::Pending
            || record.audience != candidate.audience
            || record.actor_id != candidate.actor_id
            || record.subject != candidate.subject
            || record.document_plan != candidate.document_plan
            || record.key != candidate.key
            || record.issued_at_ms != candidate.issued_at_ms
            || record.expires_at_ms <= at_ms
        {
            return Err(SocketGrantLedgerErrorV1::Rejected);
        }
        record.state = SocketGrantStateV1::Consumed;
        let consumed = record.clone();
        Self::remove_pending_indexes(&mut inner, &consumed);
        Ok(consumed)
    }

    pub fn register_live(&self, record: &SocketGrantRecordV1) -> Result<(String, Arc<tokio::sync::Notify>), SocketGrantLedgerErrorV1> {
        let id = directory::os_identity::time_ordered_id();
        let notify = Arc::new(tokio::sync::Notify::new());
        let mut inner = self.inner.lock().map_err(|_| SocketGrantLedgerErrorV1::Rejected)?;
        let stored = inner.records.get(&record.selector).ok_or(SocketGrantLedgerErrorV1::Rejected)?;
        if stored.state != SocketGrantStateV1::Consumed || stored.key != record.key || stored.audience != record.audience || stored.actor_id != record.actor_id || stored.subject != record.subject || stored.document_plan != record.document_plan {
            return Err(SocketGrantLedgerErrorV1::Rejected);
        }
        for binding in record.bindings() {
            inner.live_by_binding.entry(binding).or_default().insert(id.clone(), (record.selector.clone(), notify.clone()));
        }
        Ok((id, notify))
    }

    pub fn unregister_live(&self, record: &SocketGrantRecordV1, live_id: &str) {
        let Ok(mut inner) = self.inner.lock() else { return };
        Self::remove_live_indexes(&mut inner, record, live_id);
        inner.records.remove(&record.selector);
    }

    pub fn is_live(&self, record: &SocketGrantRecordV1, live_id: &str) -> bool {
        let Ok(inner) = self.inner.lock() else { return false };
        inner.records.get(&record.selector).is_some_and(|stored| {
            stored.state == SocketGrantStateV1::Consumed
                && stored.key == record.key
                && stored.audience == record.audience
                && stored.actor_id == record.actor_id
                && stored.subject == record.subject
                && stored.document_plan == record.document_plan
                && record.bindings().iter().all(|binding| inner.live_by_binding.get(binding).and_then(|live| live.get(live_id)).is_some_and(|(selector, _)| selector == &record.selector))
        })
    }

    pub fn invalidate_binding(&self, binding: SocketBindingKeyV1) {
        let notifiers = {
            let Ok(mut inner) = self.inner.lock() else { return };
            let pending = inner.pending_by_binding.get(&binding).cloned().unwrap_or_default();
            for selector in pending {
                if let Some(record) = inner.records.remove(&selector) {
                    Self::remove_pending_indexes(&mut inner, &record);
                }
            }
            let live = inner.live_by_binding.get(&binding).cloned().unwrap_or_default();
            let mut notifiers = Vec::with_capacity(live.len());
            for (live_id, (selector, notify)) in live {
                if let Some(record) = inner.records.remove(&selector) {
                    Self::remove_pending_indexes(&mut inner, &record);
                    Self::remove_live_indexes(&mut inner, &record, &live_id);
                }
                notifiers.push(notify);
            }
            notifiers
        };
        for notify in notifiers {
            notify.notify_one();
        }
    }

    /// 🧹️ Retires pending document plans while preserving a bounded re-plan response.
    pub fn retire_document_plans(&self) {
        let Ok(mut inner) = self.inner.lock() else { return };
        let selectors: Vec<_> = inner.records.values().filter(|record| record.state == SocketGrantStateV1::Pending && record.document_plan.is_some()).map(|record| record.selector.clone()).collect();
        for selector in selectors {
            if let Some(record) = inner.records.get_mut(&selector) {
                record.state = SocketGrantStateV1::CatalogRetired;
                let retired = record.clone();
                Self::remove_pending_indexes(&mut inner, &retired);
            }
        }
    }

    pub fn reject_pending(&self, selector: &str) {
        let Ok(mut inner) = self.inner.lock() else { return };
        let Some(record) = inner.records.get(selector) else { return };
        if record.state != SocketGrantStateV1::Pending {
            return;
        }
        if let Some(record) = inner.records.remove(selector) {
            Self::remove_pending_indexes(&mut inner, &record);
        }
    }
}

pub struct SocketLiveLeaseV1 {
    pub ledger: Arc<SocketGrantLedgerV1>,
    pub record: SocketGrantRecordV1,
    pub id: String,
    pub notify: Arc<tokio::sync::Notify>,
}

/// 👁️ A non-owning observation of the exact registered socket; only its lease can mint one.
pub struct SocketLiveObservationV1 {
    ledger: Arc<SocketGrantLedgerV1>,
    record: SocketGrantRecordV1,
    id: String,
}

impl SocketLiveLeaseV1 {
    /// 🎟️ Captures a revocable observation without extending socket registration.
    pub fn observe(&self) -> SocketLiveObservationV1 {
        SocketLiveObservationV1 { ledger: Arc::clone(&self.ledger), record: self.record.clone(), id: self.id.clone() }
    }
}

impl SocketLiveObservationV1 {
    /// 🔎️ Rechecks the original record and live registration against its ledger.
    pub fn is_live(&self) -> bool { self.ledger.is_live(&self.record, &self.id) }
    /// 🪪️ Borrows the immutable record bound to this observation.
    pub fn record(&self) -> &SocketGrantRecordV1 { &self.record }
    /// 🏦️ Confirms that this observation came from the selected ledger.
    pub fn belongs_to(&self, ledger: &Arc<SocketGrantLedgerV1>) -> bool { Arc::ptr_eq(&self.ledger, ledger) }
    /// 🔗️ Rechecks the exact registration and immutable grant held by the supplied live lease.
    pub fn is_same_live_lease(&self, lease: &SocketLiveLeaseV1) -> bool {
        let a = &self.record;
        let b = &lease.record;
        Arc::ptr_eq(&self.ledger, &lease.ledger) && self.id == lease.id
            && a.selector == b.selector && a.key == b.key && a.audience == b.audience
            && a.actor_id == b.actor_id && a.subject == b.subject && a.document_plan == b.document_plan
            && a.issued_at_ms == b.issued_at_ms && a.expires_at_ms == b.expires_at_ms && a.state == b.state
            && self.is_live()
    }
}

#[cfg(test)]
mod live_actor_tests {
    use super::*;

    #[test]
    fn socket_observation_is_revoked_without_owning_the_lease() {
        fn assert_send_static<T: Send + 'static>() {}
        assert_send_static::<SocketLiveObservationV1>();
        let rows: serde_json::Value = serde_json::from_str(include_str!("live-observation-cases.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let scope = DocumentScope::new("space", "doc");
            let record = SocketGrantRecordV1 { selector: "selector".into(), key: SocketGrantKeyV1::CredentialBinding, audience: SocketAudienceV1::Document(scope.clone()), actor_id: "actor-a".into(), subject: SocketSubjectV1::Share { share_id: "share".into(), selector: "share-selector".into(), scope, expires_at_ms: 100 }, document_plan: None, issued_at_ms: 0, expires_at_ms: 100, state: SocketGrantStateV1::Consumed };
            let ledger = Arc::new(SocketGrantLedgerV1::default());
            ledger.inner.lock().unwrap().records.insert(record.selector.clone(), record.clone());
            let (id, notify) = ledger.register_live(&record).unwrap();
            let mut lease = Some(SocketLiveLeaseV1 { ledger: Arc::clone(&ledger), record: record.clone(), id, notify });
            let mut observation = lease.as_ref().unwrap().observe();
            match row["action"].as_str().unwrap() {
                "live" => {},
                "actor" => observation.record.actor_id = "actor-b".into(),
                "disconnect" => { drop(lease.take()); },
                "invalidate" => ledger.invalidate_binding(record.subject.binding()),
                "reregister" => {
                    drop(lease.take());
                    ledger.inner.lock().unwrap().records.insert(record.selector.clone(), record.clone());
                    let (id, notify) = ledger.register_live(&record).unwrap();
                    lease = Some(SocketLiveLeaseV1 { ledger: Arc::clone(&ledger), record: record.clone(), id, notify });
                    assert!(lease.as_ref().unwrap().observe().is_live());
                },
                _ => panic!("unknown observation case"),
            }
            assert_eq!(observation.is_live(), row["expected"].as_bool().unwrap(), "{}", row["id"]);
            assert_eq!(lease.as_ref().is_some_and(|lease| observation.is_same_live_lease(lease)), row["sameLease"].as_bool().unwrap(), "{}", row["id"]);
        }
    }

    #[test]
    fn worker_observation_does_not_keep_disconnected_socket_live() {
        let scope = DocumentScope::new("space", "doc");
        let record = SocketGrantRecordV1 { selector: "selector".into(), key: SocketGrantKeyV1::CredentialBinding, audience: SocketAudienceV1::Document(scope.clone()), actor_id: "actor-a".into(), subject: SocketSubjectV1::Share { share_id: "share".into(), selector: "share-selector".into(), scope, expires_at_ms: 100 }, document_plan: None, issued_at_ms: 0, expires_at_ms: 100, state: SocketGrantStateV1::Consumed };
        let ledger = Arc::new(SocketGrantLedgerV1::default());
        ledger.inner.lock().unwrap().records.insert(record.selector.clone(), record.clone());
        let (id, notify) = ledger.register_live(&record).unwrap();
        let lease = SocketLiveLeaseV1 { ledger, record, id, notify };
        let observation = lease.observe();
        let (go, wait) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || { wait.recv().unwrap(); observation.is_live() });
        drop(lease);
        go.send(()).unwrap();
        assert!(!worker.join().unwrap());
    }

    #[test]
    fn live_socket_requires_the_exact_registered_actor() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("live-actor-cases.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let scope = DocumentScope::new("space", "doc");
            let record = SocketGrantRecordV1 { selector: "selector".into(), key: SocketGrantKeyV1::CredentialBinding, audience: SocketAudienceV1::Document(scope.clone()), actor_id: "actor-a".into(), subject: SocketSubjectV1::Share { share_id: "share".into(), selector: "share-selector".into(), scope, expires_at_ms: 100 }, document_plan: None, issued_at_ms: 0, expires_at_ms: 100, state: SocketGrantStateV1::Consumed };
            let ledger = SocketGrantLedgerV1::default();
            ledger.inner.lock().unwrap().records.insert(record.selector.clone(), record.clone());
            let mut candidate = record.clone();
            if row["changedActor"].as_bool().unwrap() { candidate.actor_id = "actor-b".into(); }
            let attempted = ledger.register_live(&candidate);
            assert_eq!(attempted.is_ok(), row["register"].as_bool().unwrap());
            let (id, _) = ledger.register_live(&record).unwrap();
            if row["revoked"].as_bool().unwrap() { ledger.invalidate_binding(record.subject.binding()); }
            assert_eq!(ledger.is_live(&candidate, &id), row["live"].as_bool().unwrap());
        }
    }
}

impl Drop for SocketLiveLeaseV1 {
    fn drop(&mut self) {
        self.ledger.unregister_live(&self.record, &self.id);
    }
}

//#endregion 🔖️State
