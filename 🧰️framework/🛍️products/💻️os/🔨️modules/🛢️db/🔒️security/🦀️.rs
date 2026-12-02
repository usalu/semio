//! 🗄️ `db_security` — the `db` family's security seam: multi-granularity authz (database/
//! document/command-kind/object/field/historical/preview), an injectable-`Signer`/
//! `SignatureVerifier` signing bridge (`protocol_core`'s crypto traits — this crate never picks a
//! concrete scheme), a bounded replay guard, token-bucket DoS budgets, structural field
//! redaction, tenant isolation, and audit event emission over `Emit`. Frozen contract:
//! `.🧬semio/🦑️repo/🎫️tickets/26/07/27/INTRODUCE-DB-PROTOCOL-COMMAND-LAYER-AND-VCS-SLIMMING/contract.md`
//! (`## db crate family`).
//!
//! 🎯️ Design choice: this crate sits BELOW `db_artifact` per the dependency table, so per the
//! contract's "command payloads are opaque ... below `db_artifact`" rule it never interprets
//! operation/diff *semantics*. It does read `protocol::MutationEnvelope`'s routing fields
//! (`mutation_id`/`document_id`/`actor`/`timestamp`) for replay/authz addressing — those are
//! envelope plumbing, not payload interpretation — and it walks a `serde_json::Value` payload
//! purely structurally (field paths in, redacted value out) for field-level redaction, never
//! reasoning about what the payload means. `serde_json` is added as a genuine dependency beyond
//! the contract's bare `db_core, protocol` table entry: `protocol_causal::ArtifactDiff.payload`
//! is already typed `serde_json::Value` (protocol's own generic-JSON choice, not a new format
//! this crate invents), and field redaction has no way to walk "the field named X" without
//! sharing that concrete type.
//!
//! 🎯️ `SecurityGate` is this crate's composition root: it is the piece `db_artifact`'s pipeline
//! ("admit → dedupe → base-resolve → authz → ...") is expected to call for the admit/dedupe/authz
//! stages. Every building block (`RoleBasedPolicy`, `ReplayGuard`, `BudgetRegistry`, signing
//! functions, `redact_fields`, `check_tenant`) is also usable standalone, since a deployment may
//! wire only a subset (e.g. no signing, no per-tenant budgets).
#![allow(async_fn_in_trait)]

use db_ids::{ActorId, ArtifactId, DbError};
use db_observe::{Emit, EmitEvent, EmitField, NullEmit};
/// 🏢️ A tenant's identity — the isolation unit `check_tenant` gates on. Kept as its own
/// newtype (distinct from `protocol::ActorId`/`ActorId`) since one tenant spans many
/// actors and a `Principal` always belongs to exactly one.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct TenantId(pub String);

impl std::fmt::Display for TenantId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<&str> for TenantId {
    fn from(value: &str) -> Self {
        TenantId(value.to_string())
    }
}

impl From<String> for TenantId {
    fn from(value: String) -> Self {
        TenantId(value)
    }
}

/// 🪪️ The authenticated caller a `SecurityGate` decision is made against: which actor,
/// which tenant they belong to, and which roles `RoleBasedPolicy` grants are matched against.
/// Deliberately carries `protocol::ActorId` (not `ActorId`) — see module doc: this crate
/// authorizes the same actor identity that flows through `protocol::MutationEnvelope`.
#[derive(Clone, Debug)]
pub struct Principal {
    pub actor: protocol::ActorId,
    pub tenant: TenantId,
    pub roles: Vec<String>,
}

impl Principal {
    /// 🆕️ Builds a principal from its three parts.
    pub fn new(actor: protocol::ActorId, tenant: TenantId, roles: Vec<String>) -> Self {
        Self { actor, tenant, roles }
    }

    /// 🔎️ True iff `self` holds `role` (exact string match — role names are this
    /// deployment's own vocabulary, not this crate's concern).
    pub fn has_role(&self, role: &str) -> bool {
        self.roles.iter().any(|r| r == role)
    }
}

/// 🚧️ Tenant isolation: succeeds only if `principal` belongs to `resource_tenant`. Kept as
/// a standalone check (not folded into `RoleBasedPolicy`) since it is a hard boundary that must
/// hold regardless of any role grant — a policy misconfiguration must never leak across tenants.
pub fn check_tenant(principal: &Principal, resource_tenant: &TenantId) -> Result<(), DbError> {
    if &principal.tenant == resource_tenant {
        Ok(())
    } else {
        Err(DbError::Unauthorized(format!("tenant isolation: principal '{}' (tenant {}) may not act on resource tenant {}", principal.actor.0, principal.tenant.0, resource_tenant.0)))
    }
}
//#endregion 🔖️Identity

//#region 🔖️Scope
/// 🎯️ What action a scope check is being made for. Kept as one flat set applicable to
/// every `AuthzScope` variant (rather than a per-scope action vocabulary) — the resource
/// granularity already lives in `AuthzScope`, so `Action` only needs to answer "read, mutate, or
/// administer this resource".
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Action {
    Read,
    Write,
    Admin,
}

/// 🗺️ The seven authz granularities the contract names: whole database, one document, one
/// command kind within a document, one object, one field of one object, a document's historical
/// view, and a document's preview (speculative) view.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum AuthzScope {
    Database,
    Document { document: protocol::ArtifactId },
    CommandKind { document: protocol::ArtifactId, kind: String },
    Object { document: protocol::ArtifactId, object_id: String },
    Field { document: protocol::ArtifactId, object_id: String, field: String },
    Historical { document: protocol::ArtifactId },
    Preview { document: protocol::ArtifactId },
}

impl AuthzScope {
    /// 🧵️ Renders this scope as a canonical path-segment sequence, matched against
    /// `Grant::pattern` by `pattern_matches`. Every non-`Database` scope is nested under
    /// `["db", "document", <id>, ...]` so a `**` grant rooted at a document (e.g.
    /// `["db", "document", "doc-1", "**"]`) covers every scope kind under that one document.
    pub fn segments(&self) -> Vec<String> {
        match self {
            AuthzScope::Database => vec!["db".to_string()],
            AuthzScope::Document { document } => {
                vec!["db".to_string(), "document".to_string(), document.0.clone()]
            }
            AuthzScope::CommandKind { document, kind } => {
                vec!["db".to_string(), "document".to_string(), document.0.clone(), "kind".to_string(), kind.clone()]
            }
            AuthzScope::Object { document, object_id } => {
                vec!["db".to_string(), "document".to_string(), document.0.clone(), "object".to_string(), object_id.clone()]
            }
            AuthzScope::Field { document, object_id, field } => vec!["db".to_string(), "document".to_string(), document.0.clone(), "object".to_string(), object_id.clone(), "field".to_string(), field.clone()],
            AuthzScope::Historical { document } => {
                vec!["db".to_string(), "document".to_string(), document.0.clone(), "historical".to_string()]
            }
            AuthzScope::Preview { document } => {
                vec!["db".to_string(), "document".to_string(), document.0.clone(), "preview".to_string()]
            }
        }
    }

    /// 📄️ The document this scope is nested under, or `None` for `AuthzScope::Database`.
    pub async fn document(&self) -> Option<&protocol::ArtifactId> {
        match self {
            AuthzScope::Database => None,
            AuthzScope::Document { document } | AuthzScope::CommandKind { document, .. } | AuthzScope::Object { document, .. } | AuthzScope::Field { document, .. } | AuthzScope::Historical { document } | AuthzScope::Preview { document } => {
                Some(document)
            }
        }
    }
}
//#endregion 🔖️Scope

//#region 🔖️Policy
/// ⚖️ Whether a matching `Grant` permits or forbids the action.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effect {
    Allow,
    Deny,
}

/// 🧑️‍⚖️ The result of `RoleBasedPolicy::evaluate`: either the action is allowed, or it is
/// denied with a human-readable reason (surfaced to `DbError::Unauthorized` and to the audit
/// trail).
#[derive(Clone, PartialEq, Debug)]
pub enum Decision {
    Allow,
    Deny { reason: String },
}

impl Decision {
    pub fn is_allowed(&self) -> bool {
        matches!(self, Decision::Allow)
    }

    /// 🔀️ Collapses the decision into the family's standard `Result` shape.
    pub async fn into_result(self) -> Result<(), DbError> {
        match self {
            Decision::Allow => Ok(()),
            Decision::Deny { reason } => Err(DbError::Unauthorized(reason)),
        }
    }
}

/// 📜️ One role-scoped rule: if `role` is among the principal's roles, `action` is in
/// `actions`, and `pattern` matches the scope's `segments()`, this grant applies with `effect`.
#[derive(Clone, Debug)]
pub struct Grant {
    pub role: String,
    pub pattern: Vec<String>,
    pub actions: std::collections::BTreeSet<Action>,
    pub effect: Effect,
}

impl Grant {
    /// ✅️ An allow rule. `pattern` segments may be `"*"` (matches exactly one segment) or
    /// a trailing `"**"` (matches the remainder, zero or more segments — see `pattern_matches`).
    pub fn allow(role: impl Into<String>, pattern: &[&str], actions: &[Action]) -> Self {
        Self { role: role.into(), pattern: pattern.iter().map(|s| s.to_string()).collect(), actions: actions.iter().copied().collect(), effect: Effect::Allow }
    }

    /// 🚫️ A deny rule — see `RoleBasedPolicy::evaluate`: any matching deny short-circuits
    /// to `Decision::Deny` regardless of any allow grant, matched or not yet evaluated.
    pub fn deny(role: impl Into<String>, pattern: &[&str], actions: &[Action]) -> Self {
        Self { role: role.into(), pattern: pattern.iter().map(|s| s.to_string()).collect(), actions: actions.iter().copied().collect(), effect: Effect::Deny }
    }
}

/// 🧩️ Matches a `Grant::pattern` against a scope's `segments()`. `"*"` matches exactly one
/// segment; `"**"` — only valid as the LAST pattern segment, this crate's own choice for a simple,
/// unambiguous matcher — matches every remaining segment (including zero). Any other pattern
/// segment must match the corresponding scope segment exactly.
fn pattern_matches(pattern: &[String], segments: &[String]) -> bool {
    for (index, part) in pattern.iter().enumerate() {
        if part == "**" {
            return index == pattern.len() - 1;
        }
        match segments.get(index) {
            Some(segment) if part == "*" || part == segment => continue,
            _ => return false,
        }
    }
    pattern.len() == segments.len()
}

/// 🛡️ A default-deny role-based policy engine: a scope/action is allowed only if at least
/// one `Grant` explicitly allows it and no `Grant` explicitly denies it (deny always wins).
#[derive(Clone, Debug, Default)]
pub struct RoleBasedPolicy {
    grants: Vec<Grant>,
}

impl RoleBasedPolicy {
    pub fn new() -> Self {
        Self::default()
    }

    /// ➕️ Adds one grant (builder-style).
    pub fn with_grant(mut self, grant: Grant) -> Self {
        self.grants.push(grant);
        self
    }

    /// ⚖️ Evaluates every grant whose `role` the principal holds and whose `actions`
    /// contains `action`, matching `pattern` against `scope.segments()`. A matching `Deny`
    /// short-circuits immediately; otherwise the result is `Allow` iff at least one matching
    /// `Allow` grant was found, `Deny` (default-deny) otherwise.
    pub async fn evaluate(&self, principal: &Principal, scope: &AuthzScope, action: Action) -> Decision {
        let segments = scope.segments();
        let mut allowed_by: Option<&Grant> = None;
        for grant in &self.grants {
            if !principal.has_role(&grant.role) || !grant.actions.contains(&action) || !pattern_matches(&grant.pattern, &segments) {
                continue;
            }
            match grant.effect {
                Effect::Deny => {
                    return Decision::Deny { reason: format!("denied by role '{}' grant {:?} for {action:?} on {segments:?}", grant.role, grant.pattern) };
                }
                Effect::Allow => allowed_by = allowed_by.or(Some(grant)),
            }
        }
        match allowed_by {
            Some(_) => Decision::Allow,
            None => Decision::Deny { reason: format!("no grant allows {action:?} on {segments:?} for roles {:?}", principal.roles) },
        }
    }
}
//#endregion 🔖️Policy

//#region 🔖️Signing
/// ✍️ A detached signature over a 32-byte message, plus the scheme/key it was produced
/// with — the shape `protocol::Signer`/`protocol::SignatureVerifier` exchange, packaged so
/// callers don't have to carry the three fields separately.
#[derive(Clone, PartialEq, Debug)]
pub struct Signature {
    pub scheme: String,
    pub key_id: String,
    pub bytes: Vec<u8>,
}

/// 🔀️ Maps `protocol::ProtocolError` (the error type `Signer`/`SignatureVerifier` return)
/// onto the security gate's database categories, with signature refusal reported as unauthorized.
// 🚫️async: E4 fn-pointer slot
fn map_protocol_error(err: protocol::ProtocolError) -> DbError {
    match err {
        protocol::ProtocolError::LimitExceeded(what) => DbError::LimitExceeded(what),
        protocol::ProtocolError::Io(message) => DbError::Io(message),
        protocol::ProtocolError::SignatureInvalid { .. } | protocol::ProtocolError::VerifierRequired => DbError::Unauthorized(err.to_string()),
        other => DbError::Internal(other.to_string()),
    }
}

/// ✍️ Signs `message` (typically a commit/frontier `chain_hash`) with an injected
/// `Signer` — this crate never picks a concrete scheme, matching the contract's "signatures via
/// injected `Signer`/`Verifier` traits" wording.
// 🔀️ `signer: &impl protocol::Signer` (was `&dyn`) — `Signer` is an OPEN extension point (its own
// module doc: "zero impls in this family — supplied by the integration layer"), and its `async fn`
// methods make `dyn Signer` non-object-safe (R1). R11(a): parameter-position dyn erasure is
// trivially generic, so this is just a signature change, no design question.
pub async fn sign_message(signer: &impl protocol::Signer, message: &[u8; 32]) -> Result<Signature, DbError> {
    let bytes = signer.sign(message).await.map_err(map_protocol_error)?;
    Ok(Signature { scheme: signer.scheme().await.to_string(), key_id: signer.key_id().await.to_string(), bytes })
}

/// ✅️ Verifies `signature` over `message` with an injected `SignatureVerifier`. Distinct
/// from a raw `bool` return: a cryptographically-valid-but-false verification and a
/// verifier-internal error both surface as `Err`, but with different `DbError` variants, so a
/// caller can tell "rejected" from "verifier broken" without inspecting a string.
// 🔀️ `verifier: &impl protocol::SignatureVerifier` (was `&dyn`) — same rationale as `sign_message`.
pub async fn verify_signature(verifier: &impl protocol::SignatureVerifier, signature: &Signature, message: &[u8; 32]) -> Result<(), DbError> {
    let ok = verifier.verify(&signature.scheme, &signature.key_id, message, &signature.bytes).await.map_err(map_protocol_error)?;
    if ok {
        Ok(())
    } else {
        Err(DbError::Unauthorized(format!("signature verification failed for key '{}'", signature.key_id)))
    }
}
//#endregion 🔖️Signing

//#region 🔖️Replay
/// 🛣️ The exact journal within an authorized parent document.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum DocumentLane {
    Root { parent: protocol::ArtifactId },
    Member { parent: protocol::ArtifactId, owner: String, slot: String, child_id: String },
}

impl DocumentLane {
    /// ✅️ Validates the address and compares the envelope with the resolved member artifact.
    pub fn matches_document(&self, document: &protocol::ArtifactId, member_artifact: Option<&protocol::ArtifactId>) -> bool {
        if !self.is_well_formed() { return false; }
        match self {
            Self::Root { parent } => member_artifact.is_none() && parent == document,
            Self::Member { .. } => member_artifact.is_some_and(|expected| !expected.0.is_empty() && expected.0.len() <= 256 && expected == document),
        }
    }

    /// ✅️ Checks the lane shape without asserting composition ownership.
    pub fn is_well_formed(&self) -> bool {
        let valid = |value: &str, empty: bool| (empty || !value.is_empty()) && value.len() <= 256;
        match self {
            Self::Root { .. } => true,
            Self::Member { parent, owner, slot, child_id } => valid(&parent.0, false) && valid(owner, true) && valid(slot, false) && valid(child_id, false),
        }
    }

    /// 🏠️ Returns the parent document whose authority covers this lane.
    pub fn parent(&self) -> &protocol::ArtifactId {
        match self { Self::Root { parent } | Self::Member { parent, .. } => parent }
    }
}

/// 🩹️ A bounded per-actor replay guard over exact document lanes and mutation IDs.
#[derive(Clone, Debug)]
pub struct ReplayGuard {
    window_ms: u64,
    capacity_per_actor: usize,
    order: std::collections::HashMap<protocol::ActorId, std::collections::VecDeque<((DocumentLane, Option<protocol::ArtifactId>, protocol::MutationId), u64)>>,
    pub seen: std::collections::HashMap<protocol::ActorId, std::collections::HashSet<(DocumentLane, Option<protocol::ArtifactId>, protocol::MutationId)>>,
}

impl ReplayGuard {
    pub fn new(window_ms: u64, capacity_per_actor: usize) -> Self {
        Self { window_ms, capacity_per_actor, order: std::collections::HashMap::new(), seen: std::collections::HashMap::new() }
    }

    /// 🔍️ Checks committed operations in the lane without recording an admission.
    pub fn check(&mut self, lane: &DocumentLane, member_artifact: Option<&protocol::ArtifactId>, actor: &protocol::ActorId, mutation_id: &protocol::MutationId, physical_ms: u64) -> Result<(), DbError> {
        let deque = self.order.entry(actor.clone()).or_default();
        let set = self.seen.entry(actor.clone()).or_default();
        while deque.front().is_some_and(|(_, timestamp)| physical_ms.saturating_sub(*timestamp) > self.window_ms) {
            if let Some((expired_id, _)) = deque.pop_front() { set.remove(&expired_id); }
        }
        if set.contains(&(lane.clone(), member_artifact.cloned(), mutation_id.clone())) {
            return Err(DbError::Conflict(format!("replayed operation '{}' by actor '{}' within {}ms window", mutation_id.0, actor.0, self.window_ms)));
        }
        Ok(())
    }

    /// 📌️ Tracks a committed operation, evicting the oldest across all lanes of its actor.
    pub fn record(&mut self, lane: &DocumentLane, member_artifact: Option<&protocol::ArtifactId>, actor: &protocol::ActorId, mutation_id: &protocol::MutationId, physical_ms: u64) {
        let deque = self.order.entry(actor.clone()).or_default();
        let set = self.seen.entry(actor.clone()).or_default();
        let key = (lane.clone(), member_artifact.cloned(), mutation_id.clone());
        if set.contains(&key) || self.capacity_per_actor == 0 { return; }
        if deque.len() >= self.capacity_per_actor {
            if let Some((evicted_id, _)) = deque.pop_front() { set.remove(&evicted_id); }
        }
        deque.push_back((key.clone(), physical_ms));
        set.insert(key);
    }
}
//#endregion 🔖️Replay

//#region 🔖️Budget
/// 🪙️ A single token bucket: `capacity` tokens, refilling at `refill_per_sec` tokens/sec,
/// lazily caught up to `now_ms` on every `try_consume` call (no background timer needed).
#[derive(Clone, Debug)]
struct TokenBucket {
    capacity: f64,
    tokens: f64,
    refill_per_ms: f64,
    last_refill_ms: u64,
}

impl TokenBucket {
    fn new(capacity: u32, refill_per_sec: u32, now_ms: u64) -> Self {
        Self { capacity: capacity as f64, tokens: capacity as f64, refill_per_ms: refill_per_sec as f64 / 1000.0, last_refill_ms: now_ms }
    }

    fn try_consume(&mut self, cost: u32, now_ms: u64) -> bool {
        let elapsed_ms = now_ms.saturating_sub(self.last_refill_ms) as f64;
        self.tokens = (self.tokens + elapsed_ms * self.refill_per_ms).min(self.capacity);
        self.last_refill_ms = now_ms;
        if self.tokens >= cost as f64 {
            self.tokens -= cost as f64;
            true
        } else {
            false
        }
    }
}

/// 🛡️ DoS budgets: one token bucket per string key (actor id, tenant id, command kind —
/// whatever granularity the caller wants to rate-limit at; this crate is deliberately
/// key-agnostic). Every unseen key gets a fresh bucket at full `capacity` on first use.
#[derive(Clone, Debug)]
pub struct BudgetRegistry {
    pub capacity: u32,
    refill_per_sec: u32,
    buckets: std::collections::HashMap<String, TokenBucket>,
}

impl BudgetRegistry {
    pub fn new(capacity: u32, refill_per_sec: u32) -> Self {
        Self { capacity, refill_per_sec, buckets: std::collections::HashMap::new() }
    }

    /// 🎟️ Attempts to consume `cost` tokens from `key`'s bucket at `now_ms`. Returns
    /// `DbError::LimitExceeded` if the bucket doesn't have enough tokens yet.
    pub fn try_consume(&mut self, key: &str, cost: u32, now_ms: u64) -> Result<(), DbError> {
        let (capacity, refill_per_sec) = (self.capacity, self.refill_per_sec);
        let bucket = self.buckets.entry(key.to_string()).or_insert_with(|| TokenBucket::new(capacity, refill_per_sec, now_ms));
        if bucket.try_consume(cost, now_ms) {
            Ok(())
        } else {
            Err(DbError::LimitExceeded("dos budget exceeded"))
        }
    }
}
//#endregion 🔖️Budget

//#region 🔖️Redaction
/// 🛡️ A depth ceiling for `redact_fields`'s recursion. Not a contract number — this
/// crate's own hardening choice, mirroring `check_len`'s "validate before allocating"
/// spirit for the recursive case: an adversarially-deep JSON payload could otherwise blow the
/// stack before any redaction decision is even made, so depth beyond the ceiling is redacted
/// outright (deny-by-default) rather than passed through unredacted or allowed to recurse further.
const MAX_REDACT_DEPTH: usize = 64;

/// 🕳️ The marker `redact_fields` substitutes for a denied subtree — an object tagged
/// `{"$redacted": true}` rather than `null`, so a caller can tell "hidden" from "genuinely null".
async fn redacted_marker() -> serde_json::Value {
    let mut object = serde_json::Map::new();
    object.insert("$redacted".to_string(), serde_json::Value::Bool(true));
    serde_json::Value::Object(object)
}

/// 🫥️ Structurally walks `value` (an object's JSON payload — e.g.
/// `protocol::ArtifactDiff.payload`), replacing every dotted field path the `policy` denies
/// `Action::Read` on (scoped as `AuthzScope::Field { document, object_id, field: <path> }`) with
/// `redacted_marker()`. Only walks JSON objects (arrays are left as opaque leaves — this crate's
/// own scope choice: array-element-level redaction would need array-index-stable paths, which is
/// payload-schema knowledge this crate must not depend on per the module doc). A denied subtree
/// is never recursed into further — its whole value is replaced, so nested fields under a denied
/// field are never separately evaluated (and can't leak).
pub async fn redact_fields(policy: &RoleBasedPolicy, principal: &Principal, document: &protocol::ArtifactId, object_id: &str, value: &serde_json::Value) -> serde_json::Value {
    redact_fields_at(policy, principal, document, object_id, "", value, 0).await
}

async fn redact_fields_at(policy: &RoleBasedPolicy, principal: &Principal, document: &protocol::ArtifactId, object_id: &str, path: &str, value: &serde_json::Value, depth: usize) -> serde_json::Value {
    if depth > MAX_REDACT_DEPTH {
        return redacted_marker().await;
    }
    if !path.is_empty() {
        let scope = AuthzScope::Field { document: document.clone(), object_id: object_id.to_string(), field: path.to_string() };
        if !policy.evaluate(principal, &scope, Action::Read).await.is_allowed() {
            return redacted_marker().await;
        }
    }
    match value {
        serde_json::Value::Object(map) => {
            let mut out = serde_json::Map::with_capacity(map.len());
            for (key, child) in map {
                let child_path = if path.is_empty() { key.clone() } else { format!("{path}.{key}") };
                out.insert(key.clone(), Box::pin(redact_fields_at(policy, principal, document, object_id, &child_path, child, depth + 1)).await);
            }
            serde_json::Value::Object(out)
        }
        other => other.clone(),
    }
}
//#endregion 🔖️Redaction

//#region 🔖️Audit
/// 📣️ Emits a `security.authz_allowed`/`security.authz_denied` `EmitEvent` for
/// one policy decision, via the family's shared `Emit` seam (see `Emit`'s doc for why this crate
/// stays generic over `E: Emit` rather than depending on `db_observe` directly — dedyn-emit-runtime,
/// O1/R11(a): a caller-supplied, stored implementation is trivially generic).
pub async fn audit_decision<E: Emit>(emit: &E, principal: &Principal, scope: &AuthzScope, action: Action, decision: &Decision) {
    let name = if decision.is_allowed() { "security.authz_allowed" } else { "security.authz_denied" };
    let mut event = EmitEvent::new(name)
        .field("actor", EmitField::Text(principal.actor.0.as_str().to_owned()))
        .field("tenant", EmitField::Text(principal.tenant.0.clone()))
        .field("action", EmitField::Text(format!("{action:?}")))
        .field("scope", EmitField::Text(scope.segments().join("/")));
    if let Some(document) = scope.document().await {
        event = event.with_document(ArtifactId::from(document.0.clone()));
    }
    if let Decision::Deny { reason } = decision {
        event = event.field("reason", EmitField::Text(reason.clone()));
    }
    emit.emit(event).await;
}

/// 📣️ Emits a `security.replay_rejected` event — `SecurityGate::admit_commands` calls this
/// when `ReplayGuard` rejects an operation, so a replay attempt is auditable even though it never
/// reaches a `Decision`.
pub async fn audit_replay_rejected<E: Emit>(emit: &E, actor: &protocol::ActorId, mutation_id: &protocol::MutationId, document: &protocol::ArtifactId) {
    emit.emit(EmitEvent::new("security.replay_rejected").with_document(ArtifactId::from(document.0.clone())).field("actor", EmitField::Text(actor.0.as_str().to_owned())).field("mutation_id", EmitField::Text(mutation_id.0.clone()))).await;
}

/// 📣️ Emits a `security.budget_exceeded` event — `SecurityGate::admit_commands` calls this
/// when `BudgetRegistry` rejects a submission.
pub async fn audit_budget_exceeded<E: Emit>(emit: &E, key: &str, document: &protocol::ArtifactId) {
    emit.emit(EmitEvent::new("security.budget_exceeded").with_document(ArtifactId::from(document.0.clone())).field("key", EmitField::Text(key.to_string()))).await;
}
//#endregion 🔖️Audit

//#region 🔖️Gate
/// 🔓️ Recovers a `Mutex`'s inner value even if a prior holder panicked while holding it —
/// mirrors `db_observe`'s `lock` helper: a security check must never itself become a source of
/// panic-under-panic for the actor code that calls into it, often mid-crash-handling.
// 🚫️async: E1 pure accessor (no suspension) — see R9
fn lock<T>(mutex: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// 🚪️ The composition root: everything `db_artifact`'s pipeline needs from this crate for
/// its "admit → dedupe → ... → authz" stages, bundled behind one type. Every piece
/// (`RoleBasedPolicy`, `ReplayGuard`, `BudgetRegistry`, `Emit`) is independently usable —
/// `SecurityGate` is a convenience, not the only entry point.
///
/// 🔀️ dedyn-emit-runtime, O1/R11(a): generic over `E: Emit` (default `NullEmit`) rather than
/// `Arc<dyn Emit>` — this crate's own tests supply `RecordingEmit` to assert audit events fire,
/// while every production wiring (`db_artifact`, `db_engine`, `🌎️hub`) uses the default `NullEmit`
/// and never writes the type parameter out, so this is source-compatible everywhere unparameterized.
pub struct SecurityGate<E: Emit + 'static = NullEmit> {
    pub policy: RoleBasedPolicy,
    pub replay: std::sync::Mutex<ReplayGuard>,
    budgets: std::sync::Mutex<BudgetRegistry>,
    pub emit: std::sync::Arc<E>,
}

impl<E: Emit + 'static> SecurityGate<E> {
    pub fn new(policy: RoleBasedPolicy, replay: ReplayGuard, budgets: BudgetRegistry, emit: std::sync::Arc<E>) -> Self {
        Self { policy, replay: std::sync::Mutex::new(replay), budgets: std::sync::Mutex::new(budgets), emit }
    }

    /// ⚖️ Evaluates `scope`/`action` against the gate's policy, audits the decision, and
    /// collapses it into a `Result` — the single authz entry point every scope granularity (db,
    /// document, command-kind, object, field, historical, preview) shares.
    pub async fn authorize(&self, principal: &Principal, scope: &AuthzScope, action: Action) -> Result<(), DbError> {
        let decision = self.policy.evaluate(principal, scope, action).await;
        audit_decision(self.emit.as_ref(), principal, scope, action, &decision).await;
        decision.into_result().await
    }

    /// ✅️ The admit/dedupe/authz stages for one command batch of `principal`: tenant
    /// isolation, then `Action::Write` authz on `AuthzScope::CommandKind`, then the DoS budget (keyed
    /// by `principal.actor`, charged one token per command for the whole batch at once — never
    /// partially — so a budget whose capacity is at least a declared-legal batch never refuses one
    /// on a full bucket), then replay-guard dedupe of every `(lane, resolved member artifact, envelope actor, operation id)` against
    /// committed operations and against the batch itself (an envelope's actor may differ from
    /// `principal.actor` under delegated/service submission). Admission records nothing:
    /// [`Self::record_committed`] tracks the operations once their batch committed. An exhausted
    /// budget is `DbError::Unavailable` (retry later), a replay `DbError::Conflict`. Member callers
    /// must separately prove the tuple belongs to the authorized parent composition.
    #[allow(clippy::too_many_arguments)]
    pub async fn admit_commands(&self, principal: &Principal, resource_tenant: &TenantId, document: &protocol::ArtifactId, lane: &DocumentLane, member_artifact: Option<&protocol::ArtifactId>, kind: &str, commands: &[(&protocol::ActorId, &protocol::MutationId)], physical_ms: u64) -> Result<(), DbError> {
        check_tenant(principal, resource_tenant)?;
        if lane.parent() != document || !lane.matches_document(member_artifact.unwrap_or(document), member_artifact) { return Err(DbError::Unauthorized("invalid lane for authorized document".to_string())); }
        self.authorize(principal, &AuthzScope::CommandKind { document: document.clone(), kind: kind.to_string() }, Action::Write).await?;
        let cost = u32::try_from(commands.len()).map_err(|_| DbError::LimitExceeded("dos budget batch cost"))?;
        if lock(&self.budgets).try_consume(&principal.actor.0, cost, physical_ms).is_err() {
            audit_budget_exceeded(self.emit.as_ref(), &principal.actor.0, document).await;
            return Err(DbError::Unavailable("dos budget exceeded".to_string()));
        }
        let mut batch = std::collections::HashSet::with_capacity(commands.len());
        for &(envelope_actor, mutation_id) in commands {
            let replayed = !batch.insert((envelope_actor, mutation_id)) || lock(&self.replay).check(lane, member_artifact, envelope_actor, mutation_id, physical_ms).is_err();
            if replayed {
                audit_replay_rejected(self.emit.as_ref(), envelope_actor, mutation_id, document).await;
                return Err(DbError::Conflict(format!("replayed operation '{}' by actor '{}'", mutation_id.0, envelope_actor.0)));
            }
        }
        Ok(())
    }

    /// 📌️ Tracks `commands` in the replay guard as committed at `physical_ms` — called once
    /// their batch committed, never at admission.
    pub fn record_committed(&self, lane: &DocumentLane, member_artifact: Option<&protocol::ArtifactId>, commands: &[(&protocol::ActorId, &protocol::MutationId)], physical_ms: u64) {
        let mut replay = lock(&self.replay);
        for &(envelope_actor, mutation_id) in commands {
            replay.record(lane, member_artifact, envelope_actor, mutation_id, physical_ms);
        }
    }

    /// 🫥️ Convenience forward to the free `redact_fields` function using the gate's own
    /// policy.
    pub async fn redact(&self, principal: &Principal, document: &protocol::ArtifactId, object_id: &str, value: &serde_json::Value) -> serde_json::Value {
        redact_fields(&self.policy, principal, document, object_id, value).await
    }
}
//#endregion 🔖️Gate

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
