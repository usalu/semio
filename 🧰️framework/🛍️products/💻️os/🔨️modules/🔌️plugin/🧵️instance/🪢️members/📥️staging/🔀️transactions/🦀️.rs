//! 🔀️ Transactions of the mounted artifact instance: the prepare and commit legs of a composed transaction. See [`super`].

use super::*;

/// 🔤️ The owner-form `mutation_id` of a payload that is the typed mutation's JSON value instead of its binary op.
pub const TRANSACTION_VALUE_PAYLOAD: &str = "application/json";

/// 🪪️ The owner-form `mutation_id` whose UTF-8 payload names a pristine document; it stages nothing to commit.
pub const TRANSACTION_DOCUMENT_IDENTITY: &str = "application/vnd.semio.document-identity";

impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static, X: InstanceExtension> MembersCtx<'ctx, A, M, X> {
    /// 🔀️ Decodes EITHER wire form (contract §2/§5.3): pre-planned (`prepared_ops`
    /// non-empty) carries its own `origin`; owner-mutation (`prepared_ops` empty)
    /// decodes the single `payload` op and has no origin on the wire — see the 🚧️ note below.
    ///
    /// An owner-mutation payload under `TRANSACTION_VALUE_PAYLOAD` is decoded from JSON, and its `txn_id` is
    /// applied at most once: a log that already holds it refuses with `transaction.already-applied`.
    ///
    /// 🚧️ The owner-mutation form carries no `origin` on the wire (contract §2/§5.3)
    /// — this member is by construction a foreign target of someone else's
    /// transaction, so the best available provenance is `Transaction` with an
    /// initiator identity the wire does not convey. Flagged in `📓️w1-b-report.md`
    /// as a contract gap for the coordinator/host lanes to close (e.g. by always
    /// preferring the pre-planned form, which does carry `origin`).
    pub async fn transaction_prepare(&mut self, txn_id: &str, mutation_id: &str, payload: &[u8], prepared_ops: &[Vec<u8>], prepared_child_ops: &[u8], origin: Option<protocol::MutationOrigin>) -> TransactionPrepareOutcome {
        if let Some(rejection) = X::transaction_refusal(&self.time_travel, &self.tool_runs, txn_id) {
            return TransactionPrepareOutcome { foreign: Vec::new(), rejection: Some(rejection) };
        }
        if self.txn.pending_transaction.is_some() {
            return TransactionPrepareOutcome { foreign: Vec::new(), rejection: Some(MediaTransfers::<A>::transaction_fault(FaultOrigin::Plugin, "transaction.instance-busy", "a transaction is already pending on this instance")) };
        }
        if prepared_ops.is_empty() && mutation_id == TRANSACTION_DOCUMENT_IDENTITY {
            let claimed = std::str::from_utf8(payload).is_ok_and(|id| !id.is_empty() && self.stores.store.claim_document_identity(id));
            let rejection = (!claimed).then(|| MediaTransfers::<A>::transaction_fault(FaultOrigin::Plugin, "transaction.identity-claimed", "only a pristine document takes a new identity"));
            return TransactionPrepareOutcome { foreign: Vec::new(), rejection };
        }
        let value_form = prepared_ops.is_empty() && mutation_id == TRANSACTION_VALUE_PAYLOAD;
        if value_form && (self.stores.store.envelope().vcs.edits.iter().any(|edit| edit.mutation_meta.iter().any(|meta| meta.transaction.as_ref().is_some_and(|transaction| transaction.id == txn_id))) || self.child_composition.children.entries_physical().any(|entry| entry.member.holds_transaction(txn_id))) {
            return TransactionPrepareOutcome { foreign: Vec::new(), rejection: Some(MediaTransfers::<A>::transaction_fault(FaultOrigin::Plugin, "transaction.already-applied", format!("transaction {txn_id:?} is already in this document's history"))) };
        }
        let value = match value_form.then(|| {
            std::str::from_utf8(payload)
                .map_err(|error| error.to_string())
                .and_then(|text| semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string()))
        }) {
            Some(Err(error)) => return TransactionPrepareOutcome { foreign: Vec::new(), rejection: Some(MediaTransfers::<A>::transaction_fault(FaultOrigin::Plugin, "transaction.unknown-mutation", format!("value payload is not JSON: {error}"))) },
            other => other.and_then(Result::ok),
        };
        if let Some((value, address)) = value.as_ref().and_then(|value| Some((value, value.get("mutation").and_then(semio_framework_value::DslValue::as_str).and_then(split_mutation_address_v1)?))) {
            return match self.prepare_member_value(address, value).await {
                Ok(child) => {
                    self.txn.pending_transaction = Some(PendingTransaction { txn_id: txn_id.to_string(), ops: Vec::new(), children: vec![child], origin: protocol::MutationOrigin::Transaction { initiator: protocol::ForeignTarget { artifact_id: String::new(), artifact_kind: String::new(), dialect: None } }, transaction: Some(protocol::TransactionRef { id: txn_id.to_string(), tool: protocol::TransactionRef::REQUESTED_TOOL.to_string() }), base_generation: self.stores.store.generation() });
                    TransactionPrepareOutcome { foreign: Vec::new(), rejection: None }
                }
                Err(rejection) => TransactionPrepareOutcome { foreign: Vec::new(), rejection: Some(rejection) },
            };
        }
        let children = match ChildEmit::decode_groups(prepared_child_ops) {
            Ok(children) => children,
            Err(fault) => return TransactionPrepareOutcome { foreign: Vec::new(), rejection: Some(fault) },
        };
        if let Some(missing) = children.iter().find(|child| !child.owner.is_empty() || self.child_composition.children.get(&(child.slot.clone(), child.child_id.clone())).is_none()) {
            return TransactionPrepareOutcome {
                foreign: Vec::new(),
                rejection: Some(MediaTransfers::<A>::transaction_fault(FaultOrigin::Plugin, "transaction.member-rejected", format!("owned child {:?} in slot {:?} is not held by this instance", missing.child_id, missing.slot))),
            };
        }
        let (ops, resolved_origin): (Vec<A::Mutation>, protocol::MutationOrigin) = if !prepared_ops.is_empty() || !children.is_empty() {
            let mut decoded = Vec::with_capacity(prepared_ops.len());
            for op_bytes in prepared_ops {
                match <A::Mutation as ::protocol::OpBinary>::decode_op(op_bytes) {
                    Ok(op) => decoded.push(op),
                    Err(error) => {
                        return TransactionPrepareOutcome {
                            foreign: Vec::new(),
                            rejection: Some(MediaTransfers::<A>::transaction_fault(FaultOrigin::Plugin, "transaction.unknown-mutation", format!("prepared op did not decode as a {} mutation: {error:?}", A::DOCUMENT_SCHEMA))),
                        };
                    }
                }
            }
            (decoded, origin.unwrap_or_default())
        } else if let Some(value) = value {
            let decoded = requested_mutation::<A::Snapshot, A::Mutation>(value).map_err(|error| error.to_string());
            match decoded {
                Ok(op) => (vec![op], protocol::MutationOrigin::Transaction { initiator: protocol::ForeignTarget { artifact_id: String::new(), artifact_kind: String::new(), dialect: None } }),
                Err(error) => {
                    return TransactionPrepareOutcome {
                        foreign: Vec::new(),
                        rejection: Some(MediaTransfers::<A>::transaction_fault(FaultOrigin::Plugin, "transaction.unknown-mutation", format!("value payload did not decode as a {} mutation: {error}", A::DOCUMENT_SCHEMA))),
                    };
                }
            }
        } else {
            match <A::Mutation as ::protocol::OpBinary>::decode_op(payload) {
                Ok(op) => (vec![op], protocol::MutationOrigin::Transaction { initiator: protocol::ForeignTarget { artifact_id: String::new(), artifact_kind: String::new(), dialect: None } }),
                Err(error) => {
                    return TransactionPrepareOutcome {
                        foreign: Vec::new(),
                        rejection: Some(MediaTransfers::<A>::transaction_fault(FaultOrigin::Plugin, "transaction.unknown-mutation", format!("owner-mutation payload did not decode as a {} mutation: {error:?}", A::DOCUMENT_SCHEMA))),
                    };
                }
            }
        };
        let mut running = match self.stores.store.snapshot() {
            Ok(snapshot) => snapshot,
            Err(error) => return TransactionPrepareOutcome { foreign: Vec::new(), rejection: Some(MediaTransfers::<A>::transaction_fault(FaultOrigin::Plugin, "transaction.member-rejected", format!("{error:?}"))) },
        };
        let foreign = Vec::new();
        for op in &ops {
            match op.foreign_step_source(&running, 0) { Ok(None) => {}, Ok(Some(_)) => return TransactionPrepareOutcome { foreign: Vec::new(), rejection: Some(plugin_sdk_fault("foreign transaction output awaits its original staged preparation recipient")) }, Err(error) => return TransactionPrepareOutcome { foreign: Vec::new(), rejection: Some(error.into_fault()) } }
            let outcome = store::ColdMutation::diff(op, &running);
            if !outcome.is_applicable(protocol::MergePolicy::default()) {
                return TransactionPrepareOutcome { foreign: Vec::new(), rejection: Some(MediaTransfers::<A>::transaction_fault(FaultOrigin::App, "transaction.member-rejected", format!("mutation outcome was rejected: {:?}", outcome.messages()))) };
            }
            running = match protocol::apply_diff_cold(outcome.diff(), &running) {
                Ok(next) => next,
                Err(error) => return TransactionPrepareOutcome { foreign: Vec::new(), rejection: Some(MediaTransfers::<A>::transaction_fault(FaultOrigin::App, "transaction.member-rejected", error.to_string())) },
            };
        }
        let base_generation = self.stores.store.generation();
        self.txn.pending_transaction = Some(PendingTransaction { txn_id: txn_id.to_string(), ops, children, origin: resolved_origin, transaction: value_form.then(|| protocol::TransactionRef { id: txn_id.to_string(), tool: protocol::TransactionRef::REQUESTED_TOOL.to_string() }), base_generation });
        TransactionPrepareOutcome { foreign, rejection: None }
    }

    /// 🔀️ Contract §5.8: reject commit when the base generation observed at prepare time no
    /// longer matches the current one — the pending state is restored (not discarded) so an
    /// explicit `TransactionRollback`/retry can still act on it.
    ///
    /// 🔀️ Contract §5.6: this member's prepared ops land as exactly ONE `Edit` — the
    /// one-edit-per-member invariant `CompositionCoordinator::undo_group`'s tail-based group
    /// undo depends on — stamped with `group_id = txn_id` and every `MutationMeta.origin`.
    pub async fn transaction_commit(&mut self, txn_id: &str, meta: &ActionMeta, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<String, Fault> {
        let pending = match self.txn.pending_transaction.take() {
            Some(pending) if pending.txn_id == txn_id => pending,
            Some(other) => {
                let message = format!("transaction_commit: txn_id {txn_id:?} does not match the pending transaction {:?}", other.txn_id);
                self.txn.pending_transaction = Some(other);
                return Err(MediaTransfers::<A>::transaction_fault(FaultOrigin::Plugin, "transaction.commit-failed", message));
            }
            None => return Err(MediaTransfers::<A>::transaction_fault(FaultOrigin::Plugin, "transaction.commit-failed", format!("transaction_commit: no transaction is pending (requested txn_id {txn_id:?})"))),
        };
        if pending.base_generation != self.stores.store.generation() {
            let message = format!("transaction {txn_id:?}'s base generation {} no longer matches the current generation {}", pending.base_generation, self.stores.store.generation());
            self.txn.pending_transaction = Some(pending);
            return Err(MediaTransfers::<A>::transaction_fault(FaultOrigin::Plugin, "transaction.generation-mismatch", message));
        }
        let PendingTransaction { txn_id, ops, children, origin, transaction, .. } = pending;
        if !children.is_empty() {
            return self.as_dispatch().commit_transaction_group(&txn_id, ops, children, origin, transaction, meta, identity).await;
        }
        let label = ops.first().map(|op| protocol::SemanticMutation::<A::Snapshot>::label(op));
        self.stores.store.dispatch(ArtifactCommand::Apply { mutations: ops, transaction }, identity).await.map_err(|error| MediaTransfers::<A>::transaction_fault(FaultOrigin::Plugin, "transaction.commit-failed", format!("{error:?}")))?;
        self.history.invalidate_cache();
        self.stores.store.stamp_tail_group_id(&txn_id).await.map_err(|error| MediaTransfers::<A>::transaction_fault(FaultOrigin::Plugin, "transaction.commit-failed", format!("{error:?}")))?;
        self.stores.store.stamp_tail_origin(origin).await.map_err(|error| MediaTransfers::<A>::transaction_fault(FaultOrigin::Plugin, "transaction.commit-failed", format!("{error:?}")))?;
        let edit_id = self.stores.store.envelope().vcs.edits.last().map(|edit| edit.id.clone()).unwrap_or_default();
        self.tools.record_command(&mut self.history, &format!("transaction:{txn_id}"), ActionKind::Mutation, label, Some(edit_id.clone()), Vec::new(), None);
        Ok(edit_id)
    }
}

/// 🏠️ The address of a composed child: its slot, followed by `:<child id>` only when the slot holds several.
pub fn member_address_v1(slot: &str, child_id: &str, in_slot: usize) -> String {
    if in_slot == 1 { slot.to_string() } else { format!("{slot}:{child_id}") }
}

/// 🧭️ `(slot, child id, mutation kind)` of a mutation name that addresses a composed child, `None` for the artifact's own.
pub fn split_mutation_address_v1(name: &str) -> Option<(&str, Option<&str>, &str)> {
    let (address, kind) = name.rsplit_once('/')?;
    let (slot, child_id) = address.split_once(':').map_or((address, None), |(slot, child_id)| (slot, Some(child_id)));
    Some((slot, child_id, kind))
}

impl<'ctx, A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static, X: InstanceExtension> MembersCtx<'ctx, A, M, X> {
    /// 🪆️ The one op a value payload addressed to a composed child stages, refused unless that child takes it.
    async fn prepare_member_value(&self, (slot, child_id, kind): (&str, Option<&str>, &str), value: &semio_framework_value::DslValue) -> Result<ChildEmit, Fault> {
        let refuse = |code: &'static str, message: String| MediaTransfers::<A>::transaction_fault(FaultOrigin::Plugin, code, message);
        let mut held = self.child_composition.children.keyed_entries().filter(|(key, _)| key.owner.is_empty() && key.slot == slot && child_id.is_none_or(|child_id| child_id == key.child_id));
        let (Some((key, entry)), None) = (held.next(), held.next()) else {
            return Err(refuse("transaction.member-rejected", format!("no single owned child answers to slot {slot:?}")));
        };
        let payload = semio_framework_value::DslValue::object(value.as_object().unwrap_or_default().iter().filter(|(key, _)| key.as_str() != "mutation").cloned());
        let op = entry.member.op_of_payload(kind, payload).map_err(|error| refuse("transaction.unknown-mutation", error))?;
        let messages = entry.member.preview_wire(std::slice::from_ref(&op)).await;
        if messages.iter().any(|message| protocol::MergePolicy::default().rejects(message.level)) {
            return Err(refuse("transaction.member-rejected", format!("mutation outcome was rejected: {messages:?}")));
        }
        let (descriptors, _) = entry.member.mutation_vocabulary();
        let display_name = descriptors.iter().find(|descriptor| descriptor.semantic_kind == kind).map_or(kind, |descriptor| descriptor.display_name);
        let mut child = ChildEmit::open(slot, key.child_id, 1);
        child.op_schema = semio_framework::kernel::SchemaId(kind.to_string());
        child.labels.push(protocol::LocalizedLabel::native(display_name, display_name));
        child.ops.push(op);
        Ok(child)
    }
}

/// 🔎️ The mutation a value payload names: by semantic kind with its arguments beside `mutation`, else the mutation's own
/// JSON form.
fn requested_mutation<P, Mu: protocol::SemanticMutation<P>>(value: semio_framework_value::DslValue) -> Result<Mu, semio_framework_value::ValueError> {
    let named = value.get("mutation").and_then(semio_framework_value::DslValue::as_str).and_then(|name| Mu::kinds().iter().find(|kind| kind.kind == name));
    match (named, value.as_object()) {
        (Some(kind), Some(entries)) => Mu::from_payload_value(kind.kind, semio_framework_value::DslValue::Object(entries.iter().filter(|(key, _)| key.as_str() != "mutation").map(|(key, value)| (key.to_string(), value.clone())).collect())),
        _ => <Mu as semio_framework_value::FromValue>::from_value(value),
    }
}
