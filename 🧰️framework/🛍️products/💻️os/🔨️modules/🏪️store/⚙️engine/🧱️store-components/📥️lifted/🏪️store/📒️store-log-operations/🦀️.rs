//! 📒️ Store log operations: the clock, envelope reads, authoring verb, open transaction, operation wire, conflicts, time travel reads, history shape admission and the event log payloads of the store log. See [`super`].

use super::*;

/// 🔓️ Where an edit authored on a checked-out checkpoint goes: the line it is tagged to, and the name and checkpoint of
/// that line when the edit starts it.
pub struct CheckoutRelease {
    pub line: Option<String>,
    pub branch: Option<(String, String)>,
}

/// 🧭️ Searches one Store’s committed-visible transition history for the same retained mutation ID.
/// A candidate key is not an acknowledgement; canonical payload equivalence must still be checked.
pub struct RetainedTransitionKeySearch<'a>{incoming:&'a semio_os_spr::MutationEnvelope,issuance:u64,authority:usize,revision:u64,cursor:semio_os_vcs::ArtifactHistoryReverseCursor,candidate:Option<ArtifactHistoryKey>,finished:bool}
impl RetainedTransitionKeySearch<'_>{
 pub fn candidate(&self)->Option<ArtifactHistoryKey>{self.candidate}
 pub fn finished(&self)->bool{self.finished}
 pub fn step_demands()->semio_framework_value::RetirementDemand{semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<Self>()+semio_os_vcs::ArtifactHistoryReverseCursor::copy_bytes(),depth:2,..Default::default()}}
}

/// 🧭️ Searches visible committed edits for one identity; a key alone proves no payload or archive coverage.
pub struct RetainedCommittedEditSearch{incoming:usize,issuance:u64,authority:usize,revision:u64,cursor:semio_os_vcs::ArtifactHistoryReverseCursor,current:Option<ArtifactHistoryKey>,operation:usize,metadata_dependency:Option<usize>,candidate:Option<(ArtifactHistoryKey,usize)>,ambiguous:bool,finished:bool}
impl RetainedCommittedEditSearch{
 pub fn matches(&self,incoming:&semio_os_spr::MutationEnvelope)->bool{self.incoming==incoming as *const _ as usize}
 pub fn candidate(&self)->Option<(ArtifactHistoryKey,usize)>{if self.finished&&!self.ambiguous{self.candidate}else{None}}
 pub fn finished(&self)->bool{self.finished}
 pub fn step_demands()->semio_framework_value::RetirementDemand{semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<Self>()+semio_os_vcs::ArtifactHistoryReverseCursor::copy_bytes(),depth:2,..Default::default()}}
}

//#region 🔖️EphemeralLanes
//#region 🔖️Backbone
//#region 🔖️Backbone
//#region 🔖️Authority
//#region 🔖️EphemeralLanes
//#region 🔖️Text
//#region 🔖️Pack
//#region 🔖️CodecRegistry
//#region 🔖️TextFormat
//#region 🔖️History
//#region 🔖️ArtifactStore
//#region 🔖️ArtifactStore
impl<P, Mutation> StoreLog<P, Mutation>
where
    P: ToValue + Send + Sync + 'static,
    Mutation: ToValue + FromValue + super::Mutation<P> + OpBinary + OpText + Send + 'static,
{
    /// ⏰️ Reads this Store's hybrid logical clock without suspension, so a server that mints a
    /// stamped publication clock can make it strictly after the document's own last edit instead of
    /// guessing from its wall clock.
    pub fn clock_now(&self) -> HybridLogicalTimestamp {
        self.clock
    }

    pub fn envelope(&self) -> &ArtifactEnvelope<P, Mutation> {
        &self.envelope
    }

    /// 👁️ Read-only envelope view — prefer this over mutating through public fields.
    pub fn envelope_view(&self) -> ArtifactEnvelopeView<'_, P, Mutation> {
        ArtifactEnvelopeView { envelope: &self.envelope }
    }

    /// 🧭️ The checkpoint new commits currently parent onto (defaults to the latest checkpoint
    /// on construction/`set_state`; advances on commit/checkout/switch).
    pub fn current_checkpoint_id(&self) -> Option<&str> {
        self.current_checkpoint_id.as_deref()
    }

    /// 🖋️ The local actor id used to distinguish this store's own edits from ingested ones.
    /// The constructor supplies this authority; replay and history authors preserve it.
    pub fn local_actor_id(&self) -> &ActorId {
        &self.local_actor_id
    }

    /// 🖋️ Binds the opened runtime instance actor explicitly; mutation authors remain durable edit metadata.

    /// 🏷️ The verb id the next locally minted edit is stamped with (see {@link set_authoring_verb}).
    pub fn authoring_verb(&self) -> Option<&str> {
        self.authoring_verb.as_deref()
    }

    /// 🏷️ Names the action or command whose `Apply` the caller dispatches next, so the edit it mints carries a
    /// locale-neutral label source every reload and peer resolves the same way; the caller clears it after dispatch.
    pub fn set_authoring_verb(&mut self, verb: Option<String>) {
        self.authoring_verb = verb.filter(|value| !value.is_empty());
    }

    /// 🎞️ The tool transaction open on this store, if any ([`ArtifactCommand::AppendTransaction`]).
    pub fn open_transaction(&self) -> Option<&OpenToolTransaction> {
        self.envelope.open_transaction.as_ref()
    }

    /// 🔧️ The most recently created/amended edit's `(forwards, inverse, per-operation meta)`.
    /// Used right after `dispatch(Apply{..})`/`AppendTransaction` to build a `KernelMutation`/`InvocationResult`
    /// with a true inverse from the just-recorded `Edit.inverse`.
    pub fn edit_mutations(&self) -> Option<(&[Mutation], &semio_framework_value_persistent::list::PagedList<Mutation, {usize::MAX}>, &[MutationMeta])> {
        self.envelope.vcs.edits.last().map(|edit| (edit.forwards.as_slice(), &*edit.inverse, edit.mutation_meta.as_slice()))
    }

    /// 📜️ Ancestor-graph rows for this store's checkpoint history. See {@link build_history_columns}.
    pub async fn history_columns(&self) -> Vec<HistoryColumn> {
        build_history_columns(&self.envelope).await
    }

    /// 🎟️ Borrows the exact physical history cursor frame allocation before any owner transfers.
    pub fn history_read_retirement_birth_bytes()->usize {history_read_admission::history_read_retirement_birth_bytes::<P,Mutation>()}

    /// 🪪️ Installs a richer-than-catalog operation wire (the SDK's document stores carry the `(entity, kind)` schema pair), once, before the catalog.
    pub fn install_operation_wire(&mut self, wire: ArtifactOperationWire<Mutation>) {
        assert!(self.operation_wire.is_none(), "a store installs its canonical operation wire exactly once");
        self.operation_wire = Some(wire);
    }

    /// 🪪️ The canonical operation wire this store authors with, when one is installed.
    pub fn operation_wire(&self) -> Option<ArtifactOperationWire<Mutation>> {
        self.operation_wire
    }

    fn take_string_at_retained(target: &mut std::mem::ManuallyDrop<semio_os_vcs::HistoryPageStack<String>>, position: usize) -> String {
        target.remove(position)
    }

    /// ♻️ Retires one snapshot alias a client held beside the store (a tool run's base or overlay, a folded intermediate):
    /// the last alias hands its snapshot to the exact owned-value retirement the store's own returned reads use, any other
    /// alias only drops its count. A client never drops an alias plainly — a snapshot whose roots must be retired (an
    /// `OrderedMap`) panics on a plain drop of its last owner.
    /// 📏️ Borrows the exact snapshot alias retirement frame before original ownership transfers.
    pub fn snapshot_alias_retirement_birth_bytes()->usize {ReturnedSnapshotReadRetirement::<P>::constructor_capacity_bytes()}

    /// 🎯️ MEDIUM-3 (`26/08/16/MUTATION-OUTCOMES-MERGE-POLICIES-AND-FIRST-CLASS-CONFLICTS` J1
    /// robustness pass): `envelope.conflicts` used to be appended on every rejection/degradation and
    /// truncated only incidentally (`resolve_conflict`'s `Quarantined`+`Accept` arm discarding the
    /// re-ingest's own transient conflicts). A peer that keeps sending a batch this replica keeps
    /// quarantining — `ingest_remote`'s dag never advances on quarantine, so the SAME envelope is
    /// eligible for redelivery forever — grows this list, and the persisted `.spr`, without bound.
    /// Two named caps, two different failure modes because `Open`/resolved conflicts carry different
    /// weight: a resolved (`Accepted`/`Discarded`) conflict is a closed historical fact a UI no
    /// longer needs enumerated, so it is PRUNABLE — `prune_resolved_conflicts` evicts the oldest
    /// (lowest push-index, i.e. first non-`Open` entry found scanning from the front) resolved
    /// conflicts once the total exceeds [`Self::RESOLVED_CONFLICT_CAP`]. An `Open` conflict is a
    /// pending decision a human/authority has not yet acted on — silently dropping one would erase
    /// unresolved history, so it is never evicted; instead [`Self::ensure_open_conflict_capacity`]
    /// is checked BEFORE any state mutation in every call site that might mint one, and refuses with
    /// a loud, typed `VcsError` (atomic — nothing applied) once open conflicts would exceed
    /// [`Self::OPEN_CONFLICT_CAP`], forcing existing ones to be resolved before backlog can grow
    /// further. `edit_messages` (the durable per-edit message ledger) was reviewed for the same
    /// pattern and deliberately gets NO cap: unlike `conflicts`, it only grows once per edit that
    /// ever reaches `committed_ids` (`record_edit_messages`/`replace_edit_messages` are never called
    /// for a quarantined id — its entry is explicitly cleared instead), so its size tracks genuine
    /// applied-history growth, not redelivery-of-rejected-content amplification; capping it would
    /// mean silently losing a still-applied edit's own diagnostic record, which is strictly worse.
    pub const OPEN_CONFLICT_CAP: usize = 256;

    /// 🎯️ MEDIUM-3: refuses to mint `additional_open` more `Open` conflicts once doing so would push
    /// this envelope past [`Self::OPEN_CONFLICT_CAP`]. Callers check this BEFORE mutating any store
    /// field for the call, so a refusal is atomic — see the const's own doc for why open conflicts
    /// are capped-but-never-silently-dropped rather than pruned like resolved ones.
    pub fn ensure_open_conflict_capacity(&self, additional_open: usize) -> Result<(), VcsError> {
        if additional_open == 0 {
            return Ok(());
        }
        let open_now = self.envelope.conflicts.iter().filter(|conflict| conflict.status == semio_os_spr::ConflictStatus::Open).count();
        if open_now + additional_open > Self::OPEN_CONFLICT_CAP {
            return Err(VcsError::ValidationFailed(format!(
                "open conflict backlog is at capacity ({open_now} of {} open, {additional_open} more pending) — resolve existing open conflicts before this artifact can record another",
                Self::OPEN_CONFLICT_CAP
            )));
        }
        Ok(())
    }

    /// ⚔️ Every conflict this store has ever raised (`Open`, `Accepted`, and `Discarded`
    /// alike) — see {@link conflicts} field doc.
    pub fn conflicts(&self) -> &[semio_os_spr::Conflict] {
        &self.envelope.conflicts
    }

    /// ⚔️ The subset of {@link conflicts} still `Open` — what a UI's Conflicts panel lists.
    pub fn open_conflicts(&self) -> impl Iterator<Item = &semio_os_spr::Conflict> {
        self.envelope.conflicts.iter().filter(|conflict| conflict.status == semio_os_spr::ConflictStatus::Open)
    }

    /// ⚖️ This store's local `crate::os_spr::MergePolicy` (see the field doc).
    pub fn merge_policy(&self) -> semio_os_spr::MergePolicy {
        self.merge_policy
    }

    /// ⚖️ Sets this store's local `crate::os_spr::MergePolicy`. Local/authority state only —
    /// never wire-carried, never part of shared history; takes effect starting with the NEXT
    /// `dispatch`/`ingest_remote` call.
    pub fn set_merge_policy(&mut self, policy: semio_os_spr::MergePolicy) {
        self.merge_policy = policy;
    }

    /// 📒️ Every `crate::os_spr::MutationMessage` `edit_id`'s own replay raised — empty for an
    /// edit that raised none (including an unknown `edit_id`), never an error (see the field doc).
    pub fn messages_for_edit(&self, edit_id: &str) -> &[semio_os_spr::MutationMessage] {
        self.envelope.edit_messages.get_by_id(edit_id).map_or(&[], |entry| entry.messages.as_slice())
    }

    //#region 🔖️TimeTravelReads
    /// 🌳️ The id of this document's trunk — the implicit root line. It is never a row of
    /// `envelope().vcs.alternatives`, which holds named alternatives only; presentations list it first with an empty name the UI localizes.
    pub fn trunk_alternative_id(&self) -> String {
        semio_os_spr::trunk_alternative_id(&ArtifactId(self.envelope.id.clone()))
    }

    /// 🚉️ The line the document is on: the active branched alternative, or the trunk while none is.
    pub fn active_line_id(&self) -> String {
        self.envelope.active_alternative_id.clone().unwrap_or_else(|| self.trunk_alternative_id())
    }

    /// 🔖️ `alternative_id` as a `Checkout` names it: `None` for the trunk (the log never names it), the id otherwise.
    pub fn branched_alternative(&self, alternative_id: String) -> Option<String> {
        (alternative_id != self.trunk_alternative_id()).then_some(alternative_id)
    }

    /// 🔓️ How an edit authored now leaves the checkpoint this replica checked out, or `None` while it looks at a line's tip.
    /// With nothing after that checkpoint on its line the same line continues; otherwise the edit starts a new line from
    /// the checkpoint and the old line stays as it is.
    pub fn checkout_release(&self) -> Result<Option<CheckoutRelease>, VcsError> {
        let Some(checkpoint_id) = self.envelope.viewer_checkpoint_id.clone() else {
            return Ok(None);
        };
        let tip = self.prospective_fold_at(&[], &semio_os_spr::ViewerHead { line_id: self.active_line_id(), checkpoint_id: None })?;
        if tip.applied == *self.applied_edit_ids {
            return Ok(Some(CheckoutRelease { line: self.envelope.active_alternative_id.clone(), branch: None }));
        }
        let mut allow = |_: semio_framework_value::native_encoding::NativeEncodeProgress| true;
        let mut control = semio_framework_value::NativeEncodeControl::new(1 << 16, &mut allow);
        let mut ordinal = self.envelope.vcs.alternatives.len();
        loop {
            ordinal += 1;
            let name = format!("↳ {ordinal}");
            let alternative_id = mint_alternative_id(&name, std::slice::from_ref(&checkpoint_id), &mut control)?;
            if !self.envelope.vcs.alternatives.iter().any(|alternative| alternative.id == alternative_id) {
                return Ok(Some(CheckoutRelease { line: Some(alternative_id), branch: Some((name, checkpoint_id)) }));
            }
        }
    }

    /// 🏷️ The line an edit authored now is tagged to.
    pub fn authoring_line(&self) -> Result<Option<String>, VcsError> {
        Ok(match self.checkout_release()? {
            Some(release) => release.line,
            None => self.envelope.active_alternative_id.clone(),
        })
    }

    /// ✅️ Refuses to report `edit_id` as made while this replica's head does not show it.
    pub fn ensure_edit_shown(&self, edit_id: &str) -> Result<(), VcsError> {
        let shown = self.envelope.viewer_checkpoint_id.is_none()
            && self.applied_edit_ids.iter().any(|applied| applied == edit_id)
            && self.envelope.vcs.edits.iter().any(|edit| edit.id == edit_id && edit.line == self.envelope.active_alternative_id);
        if shown { Ok(()) } else { Err(VcsError::EditNotApplied { edit_id: edit_id.to_string() }) }
    }

    /// 📖️ The edits a replay from {@link begin_report_replay} steps against.
    pub fn replay_edits(&self) -> &ArtifactHistoryLedger<Edit<Mutation>> {
        &self.envelope.vcs.edits
    }

    //#endregion 🔖️TimeTravelReads
    //#region 📬️OneItemPublication
    /// 🎥️ The edit a batch appends to instead of minting a ledger slot: the open edit of the tool transaction it carries
    /// (design §15). Outside a transaction every batch is its own edit.
    pub fn batch_amend_target_ref(&self, transaction: Option<&protocol::TransactionRef>) -> Option<&str> {
        self.envelope.open_transaction.as_ref().filter(|open| transaction.is_some_and(|transaction| open.transaction.id == transaction.id) && self.applied_edit_ids.last() == Some(&open.edit_id)).map(|open| open.edit_id.as_str())
    }

    pub fn batch_amend_target(&self, transaction: Option<&protocol::TransactionRef>) -> Option<String> {
        self.envelope.open_transaction.as_ref().filter(|open| transaction.is_some_and(|transaction| open.transaction.id == transaction.id) && self.applied_edit_ids.last() == Some(&open.edit_id)).map(|open| open.edit_id.clone())
    }

    pub fn cancel_apply_batch(&mut self, publication: &mut ArtifactStoreBatchPublication<P, Mutation>) -> bool {
        if matches!(publication.phase, ArtifactStoreOneItemPublicationPhase::Complete | ArtifactStoreOneItemPublicationPhase::Closing) {
            return false;
        }
        publication.cancel_requested = true;
        publication.begin_close();
        true
    }

    //#endregion 📬️OneItemPublication
    //#region 🔖️EventSourcedHistory
    /// 🪪️ The wire operations `edit_id` owns — the replica-neutral identity transitions name.
    pub fn edit_mutation_ids(&self, edit_id: &str) -> Result<Vec<MutationId>, VcsError> {
        let edit = self.envelope.vcs.edits.find_near(|edit| edit.id == edit_id).ok_or_else(|| VcsError::UnknownEdit(edit_id.to_string()))?;
        Ok(semio_os_spr::mutation_ids_for_edit::<P, Mutation>(edit))
    }

    /// 🌱️ The transition that brought `checkpoint_id` into being — a `Commit`, or the
    /// `Repin` that re-identified it — so a transition naming the checkpoint depends on it causally.
    pub fn checkpoint_origin(&self, checkpoint_id: &str) -> Option<MutationId> {
        self.envelope
            .transitions
            .iter()
            .rev()
            .find(|envelope| match semio_os_spr::history_transition_from_envelope(envelope) {
                Ok(Some(semio_os_spr::HistoryTransition::Commit(checkpoint))) => checkpoint.checkpoint_id == checkpoint_id,
                Ok(Some(semio_os_spr::HistoryTransition::Repin { pinned_checkpoint_id, .. })) => pinned_checkpoint_id == checkpoint_id,
                _ => false,
            })
            .map(|envelope| envelope.mutation_id.clone())
    }

    /// 🫚️ The `Branch` transition that registered `alternative_id` — so a commit on that line depends on it causally and no
    /// replica folds the commit before it lists the line. The trunk has no registration.
    fn alternative_origin(&self, alternative_id: &str) -> Option<MutationId> {
        self.envelope
            .transitions
            .iter()
            .rev()
            .find(|envelope| matches!(semio_os_spr::history_transition_from_envelope(envelope), Ok(Some(semio_os_spr::HistoryTransition::Branch { alternative_id: registered, .. })) if registered == alternative_id))
            .map(|envelope| envelope.mutation_id.clone())
    }

    /// ✉️ `edit`'s operations as causal wire envelopes — one per forward operation.
    pub fn operation_envelopes(&self, edit: &Edit<Mutation>) -> Result<Vec<semio_os_spr::MutationEnvelope>, VcsError> {
        self.operation_envelopes_since(edit, 0)
    }

    /// ✂️ The envelopes of `edit`'s operations from position `from` on: the range an amend appended.
    pub fn operation_envelopes_since(&self, edit: &Edit<Mutation>, from: usize) -> Result<Vec<semio_os_spr::MutationEnvelope>, VcsError> {
        semio_os_spr::mutation_envelopes_from_edit_since::<P, Mutation>(edit, from, &ArtifactId(self.envelope.id.clone()), &SchemaId(self.envelope.schema.clone())).map_err(|error| VcsError::Serialize(error.to_string()))
    }

    /// 👁️ The newest operation of an author other than `actor` this replica has applied — how far
    /// an operation `actor` authors now has seen the other authors' work. Remote edits join the ledger in
    /// arrival order, which is the hub's commit order; an undone edit was seen all the same.
    pub fn observed_foreign_operation(&self, actor: &str) -> Option<MutationId> {
        let edit = self.envelope.vcs.edits.iter().rev().find(|edit| edit.actor.as_deref().is_some_and(|author| author != actor))?;
        semio_os_spr::mutation_ids_for_edit::<P, Mutation>(edit).pop()
    }

    /// 🌾️ Marks every recorded event applied in the causal graph, so a peer's later events that
    /// depend on them are never held back — whatever path (load, batched publication) recorded them.
    pub fn seed_known_events(&mut self) -> Result<(), VcsError> {
        let mut identities: Vec<MutationId> = self.envelope.transitions.iter().map(|transition| transition.mutation_id.clone()).collect();
        for edit in &self.envelope.vcs.edits {
            identities.extend(semio_os_spr::mutation_ids_for_edit::<P, Mutation>(edit));
        }
        for identity in identities {
            match self.dag.seed_applied(identity) {
                Ok(()) => {}
                Err(rejected) if matches!(rejected.error, semio_os_spr::MutationDagError::Duplicate | semio_os_spr::MutationDagError::Capacity) => {}
                Err(rejected) => return Err(VcsError::ValidationFailed(rejected.error.to_string())),
            }
        }
        Ok(())
    }

    /// 🗂️ Refuses the first of `envelopes` whose transition this store's [`crate::os_spr::HistoryShape`] does not hold —
    /// with `HistoryShape` — or that does not decode, before any of them is recorded.
    pub fn admit_history_shape(&self, envelopes: &[semio_os_spr::MutationEnvelope]) -> Result<(), VcsError> {
        let shape = self.envelope.history_shape;
        for envelope in envelopes {
            if let Some(kind) = semio_os_spr::history_transition_from_envelope(envelope).map_err(|error| VcsError::Deserialize(error.to_string()))?.map(|transition| transition.kind()).filter(|kind| !shape.admits(*kind)) {
                return Err(VcsError::HistoryShape { shape, kind });
            }
        }
        Ok(())
    }

    /// 🚧️ Refuses, before anything is recorded, `count` history transitions authored here that the history could not hold. A peer's
    /// transitions are never asked: what does not fit is judged before it is folded, and one already held replays.
    pub fn admit_transition_room(&self, count: usize) -> Result<(), VcsError> {
        self.admit_identity_room(count, 0)
    }

    /// 🚧️ Refuses, before anything is recorded, one edit of `operations` that the history could not hold beside the reserve.
    pub fn admit_edit_room(&self, operations: usize) -> Result<(), VcsError> {
        self.admit_append_room(None, operations)
    }

    /// 🧵️ Like [`Self::admit_edit_room`] for `operations` appended to the edit `open` of a running gesture.
    pub fn admit_append_room(&self, open: Option<&str>, operations: usize) -> Result<(), VcsError> {
        if operations == 0 {
            return Ok(());
        }
        let held = open.and_then(|id| self.envelope.vcs.edits.find_near(|edit| edit.id == id)).map_or(0, |edit| edit.forwards.len());
        let identities = |count: usize| if count == 0 { 0 } else { semio_os_spr::MutationDag::history_identities([count], 0) };
        self.admit_identity_room(identities(held.saturating_add(operations)) - identities(held), self.dag.history_verb_reserve())
    }

    /// 🚪️ Whether the operations of one peer change are already held here or still fit, the reserve included.
    pub fn peer_operations_fit(&self, unit: &[semio_os_spr::MutationEnvelope]) -> bool {
        let mut fresh = 0usize;
        for envelope in unit {
            match self.dag.validate_seed(&envelope.mutation_id.0) {
                Err(semio_os_spr::MutationDagError::Duplicate) => {}
                Err(semio_os_spr::MutationDagError::Capacity) => return false,
                _ => fresh += 1,
            }
        }
        fresh == 0 || self.dag.admits_identities(self.held_identities(), semio_os_spr::MutationDag::history_identities([fresh], 0), 0)
    }

    /// 🔒️ Whether the document holds more history than can be edited here: it stays open to view, save and export, and every new change is refused.
    pub fn history_read_only(&self) -> bool {
        !self.dag.admits_identities(self.held_identities(), 0, 0)
    }

    /// 📊️ How full the room for edits is, in percent.
    pub fn history_full_percent(&self) -> u32 {
        self.dag.history_fill_percent(self.held_identities())
    }

    fn held_identities(&self) -> usize {
        semio_os_spr::MutationDag::history_identities(self.envelope.vcs.edits.iter().map(|edit| edit.forwards.len()), self.envelope.transitions.iter().count()).saturating_add(self.dag.lifted_identities())
    }

    fn admit_identity_room(&self, more: usize, reserve: usize) -> Result<(), VcsError> {
        if self.dag.admits_identities(self.held_identities(), more, reserve) { Ok(()) } else { Err(VcsError::HistoryFull { capacity: self.envelope.vcs.edits.len() }) }
    }

    /// 🖊️ The actor this replica authors its history transitions as.
    pub fn transition_actor(&self) -> ActorId {
        (*self.local_actor_id).clone()
    }

    /// 📧️ The envelope of one locally authored transition at `timestamp`, declaring `target` as the address it writes.
    pub fn transition_envelope(&self, transition: &semio_os_spr::HistoryTransition, dependencies: Vec<MutationId>, target: Vec<String>, timestamp: HybridLogicalTimestamp) -> semio_os_spr::MutationEnvelope {
        let actor = self.transition_actor();
        let mut envelope = semio_os_spr::history_transition_envelope(transition, &ArtifactId(self.envelope.id.clone()), &actor, dependencies, timestamp);
        if matches!(transition, semio_os_spr::HistoryTransition::Supersede(_)) {
            envelope.observed = self.observed_foreign_operation(&actor.0);
        }
        envelope.target = target;
        envelope
    }

    /// 🧮️ The full fold of the event log at this replica's head ([`fold_envelope_history`]) — O(history), so never on the
    /// path of a local edit that joins the fold as its tail ([`Self::folded_tail`]).
    pub fn fold_live_log(&self) -> Result<semio_os_spr::HistoryFold, VcsError> {
        #[cfg(test)]
        hot_path_census::count(|census| census.folds += 1);
        fold_envelope_history(&self.envelope)
    }

    /// 🧭️ The greatest `(hlc)` key of every event in the log: the transitions are kept in key order, the edits are not.
    pub fn event_frontier(&self) -> (u64, u64, u64) {
        let transitions = self.envelope.transitions.last().map(|transition| transition.timestamp.cmp_key());
        self.envelope.vcs.edits.iter().map(|edit| edit_timestamp(edit).cmp_key()).chain(transitions).max().unwrap_or_default()
    }

    //#endregion 🔖️EventSourcedHistory
    //#region 🔖️ToolTransactions
    /// 🧿️ The open tool transaction when `transaction_id` names it, else `UnknownTransaction`.
    pub fn open_transaction_named(&self, transaction_id: &str) -> Result<OpenToolTransaction, VcsError> {
        self.envelope.open_transaction.clone().filter(|open| open.transaction.id == transaction_id).ok_or_else(|| VcsError::UnknownTransaction(transaction_id.to_string()))
    }

    //#endregion 🔖️ToolTransactions
    //#region 🔖️DeferredReprojection
    /// 🪐️ The history fold of the event log with a waiting change joined — its remote transitions, and its local step's
    /// transitions at the head that step moves to — touching nothing.
    pub fn pending_fold(&self, pending: &PendingReprojection<P, Mutation>) -> Result<semio_os_spr::HistoryFold, VcsError> {
        let local = pending.local.as_ref();
        let candidates: Vec<semio_os_spr::MutationEnvelope> = pending.transitions.iter().chain(local.map_or(&[][..], |local| local.envelopes.as_slice())).cloned().collect();
        let head = local.map_or_else(|| envelope_viewer_head(&self.envelope), |local| self.viewer_head(&local.head));
        self.prospective_fold_at(&candidates, &head)
    }

    //#endregion 🔖️DeferredReprojection
    //#region 🔖️Supersede
    /// 🪴️ Authors into `envelopes` the commit of every pending edit (a baseline checkpoint over the current head when none is pending and no checkpoint exists) and a
    /// `Branch` of `name` at the resulting head, answering the new alternative's id.
    pub async fn author_head_alternative(&self, name: String, clock: &mut HybridLogicalTimestamp, envelopes: &mut Vec<semio_os_spr::MutationEnvelope>, identity: &mut EntityIdentityAuthority<'_>) -> Result<String, VcsError> {
        let pending = uncommitted_edit_ids(&self.envelope, &*self.applied_edit_ids).await;
        let checkpoint_id = if !pending.is_empty() || self.envelope.vcs.checkpoints.is_empty() {
            let (transition, dependencies, checkpoint_id) = if pending.is_empty() { self.baseline_checkpoint_transition(None, Vec::new(), identity)? } else { self.pending_checkpoint_transition(None, Vec::new(), identity).await? };
            clock.tick(now_ms());
            envelopes.push(self.transition_envelope(&transition, dependencies, Vec::new(), *clock));
            checkpoint_id
        } else {
            (*self.current_checkpoint_id).clone().or_else(|| self.envelope.vcs.checkpoints.last().map(|checkpoint| checkpoint.id.clone())).ok_or(VcsError::NoCheckpoint)?
        };
        let alternative_id = identity.encode(|control|mint_alternative_id(&name, std::slice::from_ref(&checkpoint_id), control))?;
        if self.envelope.vcs.alternatives.iter().any(|alternative| alternative.id == alternative_id) {
            return Err(VcsError::ValidationFailed(format!("alternative {alternative_id} already exists")));
        }
        let dependencies = match envelopes.last() {
            Some(commit) => vec![commit.mutation_id.clone()],
            None => self.checkpoint_origin(&checkpoint_id).into_iter().collect(),
        };
        clock.tick(now_ms());
        envelopes.push(self.transition_envelope(&semio_os_spr::HistoryTransition::Branch { alternative_id: alternative_id.clone(), name, checkpoint_id }, dependencies, Vec::new(), *clock));
        Ok(alternative_id)
    }

    /// 🔮️ The history fold of the event log with `candidates` joined, touching nothing.
    pub fn prospective_fold(&self, candidates: &[semio_os_spr::MutationEnvelope]) -> Result<semio_os_spr::HistoryFold, VcsError> {
        self.prospective_fold_at(candidates, &envelope_viewer_head(&self.envelope))
    }

    /// 🧐️ [`Self::prospective_fold`] for `head` instead of this replica's head.
    pub fn prospective_fold_at(&self, candidates: &[semio_os_spr::MutationEnvelope], head: &semio_os_spr::ViewerHead) -> Result<semio_os_spr::HistoryFold, VcsError> {
        let mut transitions:Vec<_> = self.envelope.transitions.iter().cloned().collect();
        transitions.extend(candidates.iter().cloned());
        fold_event_log::<P, Mutation>(&self.envelope.id, &self.envelope.vcs.edits.iter().collect::<Vec<_>>(), &transitions, &self.envelope.conflicts, head)
    }

    //#endregion 🔖️Supersede
    //#region 🔖️HistoryLane
    /// 🛤️ The lane `edit_id` was recorded under. Absence from `envelope.lanes` means
    /// `Document` by construction — `apply_command` below only ever inserts a map
    /// entry for a NON-`Document` lane, so an ordinary document edit (and every edit that predates
    /// this field) never gets one. `HistoryLane` is `Copy`, so this returns by value like
    /// `edit_is_local` returns `bool`.
    pub fn edit_lane(&self, edit_id: &str) -> HistoryLane {
        self.envelope.lanes.get(edit_id).copied().unwrap_or_default()
    }

    /// 🛤️ Nearest-to-top redo entry this actor authored whose lane satisfies `lane`. Another
    /// actor's reverted edit sits on the shared redo stack too, but only its author may reinstate it.
    pub fn redo_position(&self, lane: impl Fn(HistoryLane) -> bool) -> Option<usize> {
        self.redo_edit_ids.iter().rposition(|id| self.edit_is_local(id) && lane(self.edit_lane(id)))
    }

    /// 👀️ This replica's head `(line, checkpoint)` as the envelope holds it.
    pub fn viewer_head_now(&self) -> (Option<String>, Option<String>) {
        (self.envelope.active_alternative_id.clone(), self.envelope.viewer_checkpoint_id.clone())
    }

    /// 🧿️ The fold head of `(line, checkpoint)`: an absent line (or the trunk's id) is the trunk.
    pub fn viewer_head(&self, (line, checkpoint): &(Option<String>, Option<String>)) -> semio_os_spr::ViewerHead {
        let trunk = self.trunk_alternative_id();
        semio_os_spr::ViewerHead { line_id: line.clone().filter(|line| *line != trunk).unwrap_or(trunk), checkpoint_id: checkpoint.clone() }
    }

    /// 🚩️ The `Commit` transition (with its dependencies and new checkpoint id) grouping every applied-but-uncommitted edit.
    pub async fn pending_checkpoint_transition(&self, message: Option<String>, authors: Vec<Author>, identity: &mut EntityIdentityAuthority<'_>) -> Result<(semio_os_spr::HistoryTransition, Vec<MutationId>, String), VcsError> {
        let pending = uncommitted_edit_ids(&self.envelope, &*self.applied_edit_ids).await;
        if pending.is_empty() {
            return Err(VcsError::ValidationFailed(EMPTY_CHECKPOINT_MESSAGE.to_string()));
        }
        self.checkpoint_transition_of(pending, message, authors, identity)
    }

    /// 🏁️ The `Commit` transition of a baseline checkpoint over the current head with no pending edit: the history position an alternative of a document that has no checkpoint yet branches from, or the one a composed checkpoint pins an unchanged document at.
    pub fn baseline_checkpoint_transition(&self, message: Option<String>, authors: Vec<Author>, identity: &mut EntityIdentityAuthority<'_>) -> Result<(semio_os_spr::HistoryTransition, Vec<MutationId>, String), VcsError> {
        self.checkpoint_transition_of(Vec::new(), message, authors, identity)
    }

    fn checkpoint_transition_of(&self, pending: Vec<String>, message: Option<String>, authors: Vec<Author>, identity: &mut EntityIdentityAuthority<'_>) -> Result<(semio_os_spr::HistoryTransition, Vec<MutationId>, String), VcsError> {
        let parent = self.current_checkpoint_id.as_ref().and_then(|id| self.envelope.vcs.checkpoints.iter().find(|checkpoint| checkpoint.id == *id));
        let baseline = parent.filter(|_| pending.is_empty()).map(|checkpoint| vec![checkpoint.id.clone()]);
        let change_id = identity.encode(|control|mint_change_id(baseline.as_ref().unwrap_or(&pending), message.as_deref(), control))?;
        let saved_at = now_iso();
        let mut change_ids = parent.map(|checkpoint| checkpoint.change_ids.clone()).unwrap_or_default();
        let parent_id = parent.map(|checkpoint| checkpoint.id.clone());
        change_ids.push(change_id.clone());
        let timestamp = now_iso();
        let checkpoint_id = content_addressed_checkpoint_id_with_pending_change(parent_id.as_deref(), &change_ids, &self.envelope.vcs.changes, &change_id, &pending, message.as_deref(), &saved_at, message.as_deref(), &authors, &timestamp, &[]);
        let mut mutation_ids = Vec::new();
        for edit_id in &pending {
            mutation_ids.extend(self.edit_mutation_ids(edit_id)?);
        }
        let mut dependencies = mutation_ids.clone();
        dependencies.extend(parent_id.as_deref().and_then(|parent_id| self.checkpoint_origin(parent_id)));
        dependencies.extend(self.envelope.active_alternative_id.as_deref().and_then(|line_id| self.alternative_origin(line_id)));
        let authors = authors.into_iter().map(|author| semio_os_spr::Author { id: author.id, name: author.name, avatar: author.avatar }).collect();
        let checkpoint =
            semio_os_spr::TransitionCheckpoint { checkpoint_id: checkpoint_id.clone(), parent_id, change_id, mutation_ids, description: message.clone(), saved_at, authors, message, timestamp, line_id: self.envelope.active_alternative_id.clone() };
        Ok((semio_os_spr::HistoryTransition::Commit(checkpoint), dependencies, checkpoint_id))
    }

    //#endregion 🔖️HistoryLane
    /// 📦️ Serializes the full document envelope (snapshot + VCS history) as JSON over the
    /// first-party `ToValue` bridge. `capture_read()` stays fallible (a group-visibility
    /// consistency check); the resulting `ArtifactEnvelopeRead` is then infallibly convertible —
    /// see its own `impl ToValue` docstring.
    pub fn envelope_json(&self) -> Result<String, VcsError>
    where
        P: ToValue,
        Mutation: ToValue,
    {
        let read = self.envelope.capture_read().map_err(|e| VcsError::Serialize(e.to_string()))?;
        Ok(semio_framework_pack_json::to_json_string(&read))
    }

    /// 📜️ Every event of this replica's log as causal envelopes: each edit's operations in
    /// ledger order, then every history transition in HLC order. An open tool transaction's edit is not in the shared log
    /// before its commit.
    pub fn event_log(&self) -> Result<Vec<semio_os_spr::MutationEnvelope>, VcsError> {
        let mut events = Vec::new();
        for edit in self.envelope.vcs.edits.iter().filter(|edit| self.envelope.holds_committed_edit(&edit.id)) {
            events.extend(self.operation_envelopes(edit)?);
        }
        events.extend(self.envelope.transitions.iter().cloned());
        Ok(events)
    }

    /// 📦️ This replica's whole event log as ONE encoded envelope payload. A composed member has
    /// no transport of its own, so its composing parent announces this on the member's behalf under the
    /// member's `(slot, child_id)` lane the moment the parent attaches a backbone.
    pub fn event_log_payload(&self) -> Result<Vec<u8>, VcsError> {
        Ok(semio_os_spr::encode_envelopes(&self.event_log()?))
    }

    /// 📤️ Seeds this replica's TAIL edit into its own causal dag and hands back exactly the
    /// envelopes {@link flush_apply_outbound} would have sent, for a caller that owns the transport —
    /// the composed-member half of outbound announcement. Empty when nothing has ever been applied.
    pub fn announce_tail_edit_payload(&mut self) -> Result<Vec<u8>, VcsError> {
        let Some(edit) = self.envelope.vcs.edits.last().filter(|edit| self.envelope.holds_committed_edit(&edit.id)) else { return Ok(Vec::new()) };
        let document_id = ArtifactId(self.envelope.id.clone());
        let schema = SchemaId(self.envelope.schema.clone());
        let op_envelopes = semio_os_spr::mutation_envelope_from_edit::<P, Mutation>(edit, &document_id, &schema).map_err(|error| VcsError::Serialize(error.to_string()))?;
        for op_envelope in &op_envelopes {
            match self.dag.seed_applied(op_envelope.mutation_id.clone()) {
                Ok(()) => {}
                Err(rejected) if rejected.error == semio_os_spr::MutationDagError::Duplicate => {}
                Err(rejected) => return Err(VcsError::ValidationFailed(rejected.error.to_string())),
            }
        }
        Ok(semio_os_spr::encode_envelopes(&op_envelopes))
    }

    pub fn backbone_ref(&self) -> Option<&ArtifactBackboneRef> {
        self.envelope.backbone.as_ref()
    }

    pub fn assert_equivalent_remote_envelope(&self, existing: &Edit<Mutation>, incoming: &semio_os_spr::MutationEnvelope) -> Result<(), VcsError> {
        let document_id = ArtifactId(self.envelope.id.clone());
        let schema = SchemaId(self.envelope.schema.clone());
        let established = semio_os_spr::mutation_envelope_from_edit::<P, Mutation>(existing, &document_id, &schema).map_err(|error| VcsError::Serialize(error.to_string()))?;
        if established.len() == 1 && established.first().is_some_and(|candidate| Self::same_operation_identity_and_payload(candidate, incoming)) {
            return Ok(());
        }
        Err(VcsError::ValidationFailed(format!("remote mutation id {} conflicts with its established payload", incoming.mutation_id.0)))
    }

    /// 📐️ Quotes a retained candidate search without cloning the incoming identity.
    pub fn transition_key_search_demands()->semio_framework_value::RetirementDemand{semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<RetainedTransitionKeySearch<'static>>()+std::mem::size_of::<Option<RetainedTransitionKeySearch<'static>>>(),depth:1,..Default::default()}}
    /// 🎟️ Binds a search to this Store’s original transition ledger and the borrowed incoming row.
    pub fn begin_transition_key_search<'a>(&self,incoming:&'a semio_os_spr::MutationEnvelope,revision:u64,grant:RetainedCloneGrant,fuel:u64)->semio_framework_value::RetainedWorkOutcome<(Option<RetainedTransitionKeySearch<'a>>,RetainedCloneProgress)>{
        let d=Self::transition_key_search_demands();let left=incoming.document_id.0.as_bytes();let right=self.envelope.id.as_bytes();let work=2u64.saturating_add(if left.len()==right.len(){left.len() as u64}else{0});if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d)||fuel<work{return semio_framework_value::RetainedWorkOutcome{result:Ok((None,Default::default())),work:0}}
        if left.len()>semio_os_spr::causal::MUTATION_DAG_IDENTIFIER_BYTES||right.len()>semio_os_spr::causal::MUTATION_DAG_IDENTIFIER_BYTES||incoming.mutation_id.0.len()>semio_os_spr::causal::MUTATION_DAG_IDENTIFIER_BYTES{return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"member search identity exceeds its bound")),work:2}}
        let mut mismatch=left.len()!=right.len();if !mismatch{for(a,b)in left.iter().zip(right){mismatch|=a!=b}}if mismatch{return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"member row names another Store document")),work:u128::from(work)}}
        let search=RetainedTransitionKeySearch{incoming,issuance:self.envelope.transitions.retained_issuance(),authority:self.envelope.transitions.authority(),revision,cursor:semio_os_vcs::ArtifactHistoryReverseCursor::new(),candidate:None,finished:false};semio_framework_value::RetainedWorkOutcome{result:Ok((Some(search),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})),work:u128::from(work)}
    }
    /// 🔎️ Inspects at most one visible transition and returns a candidate key, never a commit receipt.
    pub fn advance_transition_key_search(&self,search:&mut RetainedTransitionKeySearch<'_>,revision:u64,grant:RetainedCloneGrant,fuel:u64)->semio_framework_value::RetainedWorkOutcome<(Option<ArtifactHistoryKey>,RetainedCloneProgress)>{
        let ledger=&self.envelope.transitions;if search.issuance!=ledger.retained_issuance()||search.authority!=ledger.authority()||search.revision!=revision{return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::invariant("transition search Store authority or revision changed")),work:0}}if search.finished{return semio_framework_value::RetainedWorkOutcome{result:Ok((search.candidate,Default::default())),work:0}}
        let d=RetainedTransitionKeySearch::step_demands();let left=search.incoming.document_id.0.as_bytes();let right=self.envelope.id.as_bytes();let document_work=1u64.saturating_add(if left.len()==right.len(){left.len() as u64}else{0});let reserve=1u64+semio_os_spr::causal::MUTATION_DAG_IDENTIFIER_BYTES as u64;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d)||fuel<document_work.saturating_add(reserve){return semio_framework_value::RetainedWorkOutcome{result:Ok((None,Default::default())),work:0}}
        let mut mismatch=left.len()!=right.len();if !mismatch{for(a,b)in left.iter().zip(right){mismatch|=a!=b}}if mismatch{return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::invariant("transition search Store document changed")),work:u128::from(document_work)}}
        let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-std::mem::size_of::<RetainedTransitionKeySearch<'_>>(),maximum_depth:grant.maximum_depth-1,..grant};let turn=search.cursor.advance(ledger,revision,child,fuel-document_work-reserve);let (entry,mut progress)=match turn.result{Ok(value)=>value,Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(error),work:u128::from(document_work)+turn.work}};let mut work=u128::from(document_work)+turn.work;
        if let Some((key,known))=entry{let left=search.incoming.mutation_id.0.as_bytes();let right=known.mutation_id.0.as_bytes();work+=1;let mut mismatch=left.len()!=right.len();if !mismatch{for(a,b)in left.iter().zip(right){mismatch|=a!=b}work+=left.len() as u128}if !mismatch{search.candidate=Some(key);search.finished=true}}
        if search.cursor.complete(){search.finished=true}if progress!=Default::default(){progress.copied_bytes+=std::mem::size_of::<RetainedTransitionKeySearch<'_>>()}semio_framework_value::RetainedWorkOutcome{result:Ok((search.candidate,progress)),work}
    }

    /// 📐️ Quotes the search state without cloning the incoming envelope.
    pub fn committed_edit_search_demands()->semio_framework_value::RetirementDemand{semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<RetainedCommittedEditSearch>()+std::mem::size_of::<Option<RetainedCommittedEditSearch>>(),depth:1,..Default::default()}}
    /// 🎟️ Binds one exact document and schema to its current visible edit ledger.
    pub fn begin_committed_edit_search(&self,incoming:&semio_os_spr::MutationEnvelope,revision:u64,grant:RetainedCloneGrant,fuel:u64)->semio_framework_value::RetainedWorkOutcome<(Option<RetainedCommittedEditSearch>,RetainedCloneProgress)>{
        let d=Self::committed_edit_search_demands();let bound=semio_os_spr::causal::MUTATION_DAG_IDENTIFIER_BYTES;let fields=[incoming.document_id.0.as_str(),self.envelope.id.as_str(),incoming.diff.schema.0.as_str(),self.envelope.schema.as_str(),incoming.mutation_id.0.as_str()];let work=1u64.saturating_add(fields.iter().fold(0u64,|sum,value|sum.saturating_add(value.len() as u64)));
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d)||fuel<work{return semio_framework_value::RetainedWorkOutcome{result:Ok((None,Default::default())),work:0}}
        if fields.iter().any(|value|value.is_empty()||value.len()>bound)||incoming.document_id.0!=self.envelope.id||incoming.diff.schema.0!=self.envelope.schema||self.envelope.open_transaction.is_some()||self.envelope.owner.is_some()||!self.envelope.conflicts.is_empty()||self.envelope.vcs.edits.group_visibility().is_some(){return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"committed edit search scope or transaction is unavailable")),work:u128::from(work)}}
        let ledger=&self.envelope.vcs.edits;let search=RetainedCommittedEditSearch{incoming:incoming as *const _ as usize,issuance:ledger.retained_issuance(),authority:ledger.authority(),revision,cursor:semio_os_vcs::ArtifactHistoryReverseCursor::new(),current:None,operation:0,metadata_dependency:None,candidate:None,ambiguous:false,finished:false};semio_framework_value::RetainedWorkOutcome{result:Ok((Some(search),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})),work:u128::from(work)}
    }
    /// 🔎️ Examines one visible row or one operation identity per funded turn.
    pub fn advance_committed_edit_search(&self,search:&mut RetainedCommittedEditSearch,incoming:&semio_os_spr::MutationEnvelope,revision:u64,grant:RetainedCloneGrant,fuel:u64)->semio_framework_value::RetainedWorkOutcome<(Option<(ArtifactHistoryKey,usize)>,RetainedCloneProgress)>{
        let ledger=&self.envelope.vcs.edits;let invalid=||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"committed edit search owner or visibility changed");
        if !search.matches(incoming)||search.issuance!=ledger.retained_issuance()||search.authority!=ledger.authority()||search.revision!=revision||self.envelope.open_transaction.is_some()||self.envelope.owner.is_some()||!self.envelope.conflicts.is_empty()||ledger.group_visibility().is_some()||search.cursor.validate_source(ledger,revision).is_err(){return semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:0}}
        if search.finished{return semio_framework_value::RetainedWorkOutcome{result:Ok((search.candidate(),Default::default())),work:0}}
        let d=RetainedCommittedEditSearch::step_demands();if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return semio_framework_value::RetainedWorkOutcome{result:Ok((None,Default::default())),work:0}}
        if let Some(key)=search.current{
            let lookup=ledger.retained_key_lookup_work(key);let bound=semio_os_spr::causal::MUTATION_DAG_IDENTIFIER_BYTES;
            if fuel<lookup.saturating_add(1){return semio_framework_value::RetainedWorkOutcome{result:Ok((None,Default::default())),work:0}}
            let Some(edit)=ledger.get_key(key)else{return semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:u128::from(lookup+1)}};
            if edit.mutation_meta.len()!=edit.forwards.len(){return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"committed edit metadata is incomplete")),work:u128::from(lookup+1)}}
            if search.operation==edit.forwards.len(){search.current=None;search.operation=0;if search.cursor.complete(){search.finished=true}return semio_framework_value::RetainedWorkOutcome{result:Ok((search.candidate(),RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<RetainedCommittedEditSearch>(),..Default::default()})),work:u128::from(lookup+1)}}
            let meta=&edit.mutation_meta[search.operation];
            if let Some(index)=search.metadata_dependency{
                if index==meta.dependencies.len(){if search.candidate.is_some(){search.ambiguous=true}else{search.candidate=Some((key,search.operation))}search.metadata_dependency=None;search.operation+=1;return semio_framework_value::RetainedWorkOutcome{result:Ok((None,RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<RetainedCommittedEditSearch>(),..Default::default()})),work:u128::from(lookup+1)}}
                let left=&meta.dependencies[index].0;let right=&incoming.dependencies[index].0;let work=lookup.saturating_add(1).saturating_add(left.len().max(right.len()) as u64);if left.len()>bound||right.len()>bound{return semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:u128::from(lookup+1)}}if fuel<work{return semio_framework_value::RetainedWorkOutcome{result:Ok((None,Default::default())),work:u128::from(lookup+1)}}if left!=right{return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"committed edit dependency differs")),work:u128::from(work)}}search.metadata_dependency=Some(index+1);return semio_framework_value::RetainedWorkOutcome{result:Ok((None,RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<RetainedCommittedEditSearch>(),..Default::default()})),work:u128::from(work)}
            }
            let Some(id)=meta.mutation_id.as_ref()else{return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"committed edit operation has no identity")),work:u128::from(lookup+1)}};
            if id.0.is_empty()||id.0.len()>bound{return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"committed edit identity exceeds its bound")),work:u128::from(lookup+1)}}
            let mut work=lookup.saturating_add(1).saturating_add(id.0.len().max(incoming.mutation_id.0.len()) as u64);if fuel<work{return semio_framework_value::RetainedWorkOutcome{result:Ok((None,Default::default())),work:u128::from(lookup+1)}}
            if id.0==incoming.mutation_id.0{
                if fuel<work.saturating_add(10){return semio_framework_value::RetainedWorkOutcome{result:Ok((None,Default::default())),work:u128::from(work)}}work=work.saturating_add(10);
                let actor=meta.author_id.as_ref().map(|value|value.0.as_str()).or_else(||edit.actor.as_deref());let fields=[actor,Some(incoming.actor.0.as_str()),edit.verb.as_deref(),incoming.verb.as_deref(),edit.line.as_deref(),incoming.line.as_deref(),meta.transaction.as_ref().map(|value|value.id.as_str()),incoming.transaction.as_ref().map(|value|value.id.as_str()),meta.transaction.as_ref().map(|value|value.tool.as_str()),incoming.transaction.as_ref().map(|value|value.tool.as_str())];
                if fields.iter().flatten().any(|field|field.len()>bound){return semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:u128::from(work)}}let compared=work;work=work.saturating_add(fields.iter().flatten().fold(0u64,|sum,field|sum.saturating_add(field.len() as u64)));if fuel<work{return semio_framework_value::RetainedWorkOutcome{result:Ok((None,Default::default())),work:u128::from(compared)}}
                if meta.group_id.is_some()||actor!=Some(incoming.actor.0.as_str())||meta.timestamp!=incoming.timestamp||meta.dependencies.len()!=incoming.dependencies.len()||meta.transaction!=incoming.transaction||edit.verb!=incoming.verb||edit.line!=incoming.line{return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"committed edit metadata differs")),work:u128::from(work)}}search.metadata_dependency=Some(0);
            }else{search.operation+=1}
            return semio_framework_value::RetainedWorkOutcome{result:Ok((None,RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<RetainedCommittedEditSearch>(),..Default::default()})),work:u128::from(work)}
        }
        let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-std::mem::size_of::<RetainedCommittedEditSearch>(),maximum_depth:grant.maximum_depth-1,..grant};let turn=search.cursor.advance(ledger,revision,child,fuel);let(entry,mut progress)=match turn.result{Ok(value)=>value,Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(error),work:turn.work}};if let Some((key,_))=entry{search.current=Some(key)}else if search.cursor.complete(){search.finished=true}if progress!=Default::default(){progress.copied_bytes+=std::mem::size_of::<RetainedCommittedEditSearch>()}semio_framework_value::RetainedWorkOutcome{result:Ok((search.candidate(),progress)),work:turn.work}
    }

    /// 🗝️ Issues the original read key only for a completed unambiguous search on this unchanged ledger.
    pub fn committed_edit_read_key(&self,search:&RetainedCommittedEditSearch,incoming:&semio_os_spr::MutationEnvelope,revision:u64,grant:RetainedCloneGrant,fuel:u64)->semio_framework_value::RetainedWorkOutcome<(Option<(semio_os_vcs::ArtifactHistoryReadKey,usize)>,RetainedCloneProgress)>{
        let ledger=&self.envelope.vcs.edits;let invalid=||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"committed edit read key owner or visibility changed");
        if !search.matches(incoming)||search.issuance!=ledger.retained_issuance()||search.authority!=ledger.authority()||search.revision!=revision||self.envelope.open_transaction.is_some()||self.envelope.owner.is_some()||!self.envelope.conflicts.is_empty()||ledger.group_visibility().is_some()||search.cursor.validate_source(ledger,revision).is_err(){return semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:0}}
        let Some((key,index))=search.candidate()else{return semio_framework_value::RetainedWorkOutcome{result:Ok((None,Default::default())),work:0}};
        let demand=semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<semio_os_vcs::ArtifactHistoryReadKey>()+std::mem::size_of::<usize>(),depth:1,..Default::default()};let work=ledger.retained_key_lookup_work(key).saturating_mul(2).saturating_add(1);
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand)||fuel<work{return semio_framework_value::RetainedWorkOutcome{result:Ok((None,Default::default())),work:0}}
        let Some(read)=ledger.retained_read_key(key)else{return semio_framework_value::RetainedWorkOutcome{result:Err(invalid()),work:u128::from(work)}};
        semio_framework_value::RetainedWorkOutcome{result:Ok((Some((read,index)),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:u128::from(work)}
    }

    /// ⛽️ Quotes the scoped, settled causal duplicate lookup.
    pub fn duplicate_readiness_work()->u64 { semio_os_spr::causal::MutationDag::duplicate_readiness_work()+1+2*semio_os_spr::causal::MUTATION_DAG_IDENTIFIER_BYTES as u64 }
    /// 🧭️ Checks whether this exact parent Store already knows the admitted mutation identity.
    pub fn duplicate_readiness(&self,incoming:&semio_os_spr::MutationEnvelope,fuel:u64)->semio_framework_value::RetainedWorkOutcome<Option<bool>> { self.duplicate_readiness_scoped(&incoming.document_id.0,&incoming.mutation_id.0,fuel) }
    /// 🧭️ Rechecks bounded retained identities after the original row has been retired.
    pub fn duplicate_readiness_scoped(&self,document:&str,mutation:&str,fuel:u64)->semio_framework_value::RetainedWorkOutcome<Option<bool>> {
        let work=Self::duplicate_readiness_work();if fuel<work{return semio_framework_value::RetainedWorkOutcome{result:Ok(None),work:0}}
        let left=document;let right=self.envelope.id.as_str();let bound=semio_os_spr::causal::MUTATION_DAG_IDENTIFIER_BYTES;
        if left.is_empty()||left.len()>bound||right.len()>bound||left!=right||self.envelope.owner.is_some()||self.envelope.open_transaction.is_some()||!self.envelope.conflicts.is_empty()||self.envelope.vcs.edits.group_visibility().is_some(){return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"duplicate readiness Store scope or visibility is unavailable")),work:u128::from(work)}}
        let turn=self.dag.duplicate_readiness(mutation,fuel-(1+2*bound as u64));semio_framework_value::RetainedWorkOutcome{result:turn.result,work:u128::from(work)}
    }

    /// 📐️ Quotes a bounded causal identity observation borrowing this exact Store and incoming row.
    pub fn causal_identity_observation_demands()->semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { copy_bytes:std::mem::size_of::<semio_os_spr::causal::RetainedDagObservation<'static>>() + std::mem::size_of::<Option<semio_os_spr::causal::RetainedDagObservation<'static>>>(), depth:1, ..Default::default() } }
    /// 🧭️ Lends this Store’s causal DAG after checking the incoming row names this exact document.
    pub fn causal_identity_observation<'a>(&'a self,incoming:&'a semio_os_spr::MutationEnvelope,grant:RetainedCloneGrant,fuel:u64)->semio_framework_value::RetainedWorkOutcome<(Option<semio_os_spr::causal::RetainedDagObservation<'a>>,RetainedCloneProgress)> {
        let demand=Self::causal_identity_observation_demands();let left=incoming.document_id.0.as_bytes();let right=self.envelope.id.as_bytes();let work=2u64.saturating_add(if left.len()==right.len(){left.len() as u64}else{0});
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand)||fuel<work{return semio_framework_value::RetainedWorkOutcome{result:Ok((None,Default::default())),work:0}}
        if left.len()>semio_os_spr::causal::MUTATION_DAG_IDENTIFIER_BYTES||right.len()>semio_os_spr::causal::MUTATION_DAG_IDENTIFIER_BYTES{return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"member document identity exceeds its bound")),work:2}}
        let mut mismatch=left.len()!=right.len();if !mismatch{for (a,b) in left.iter().zip(right){mismatch|=a!=b}}if mismatch{return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"member row names another Store document")),work:u128::from(work)}}
        match semio_os_spr::causal::RetainedDagObservation::new(&self.dag,&incoming.mutation_id.0){Ok(cursor)=>semio_framework_value::RetainedWorkOutcome{result:Ok((Some(cursor),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:u128::from(work)},Err(error)=>semio_framework_value::RetainedWorkOutcome{result:Err(error),work:u128::from(work)}}
    }

    /// 📐️ Quotes one borrowed comparison birth against this Store’s exact visible transition slot.
    pub fn committed_transition_comparison_demands()->semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes:std::mem::size_of::<semio_os_spr::causal::RetainedMutationPayloadComparison<'static>>() + std::mem::size_of::<Option<semio_os_spr::causal::RetainedMutationPayloadComparison<'static>>>(), depth:1, ..Default::default() }
    }
    /// 🔎️ Borrows this Store and an exact visible transition while comparing the retained incoming row.
    pub fn committed_transition_comparison<'a>(&'a self,incoming:&'a semio_os_spr::MutationEnvelope,key:ArtifactHistoryKey,grant:RetainedCloneGrant,fuel:u64)->semio_framework_value::RetainedWorkOutcome<(Option<semio_os_spr::causal::RetainedMutationPayloadComparison<'a>>,RetainedCloneProgress)> {
        let demand=Self::committed_transition_comparison_demands();let lookup=if (key.index as usize)<self.envelope.transitions.retained_terminal_slot_count(){self.envelope.transitions.retained_key_lookup_work(key)}else{0};let work=lookup.saturating_add(1);
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand)||fuel<work{return semio_framework_value::RetainedWorkOutcome{result:Ok((None,Default::default())),work:0}}
        let Some(established)=self.envelope.transitions.get_key(key)else{return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"transition key is stale, absent or not committed")),work:u128::from(work)}};
        let cursor=semio_os_spr::causal::RetainedMutationPayloadComparison::new(incoming,established,&self.envelope.id);
        semio_framework_value::RetainedWorkOutcome{result:Ok((Some(cursor),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:u128::from(work)}
    }

    pub fn assert_equivalent_remote_mutation(&self, incoming: &semio_os_spr::MutationEnvelope) -> Result<(), VcsError> {
        if semio_os_spr::is_history_transition(incoming) {
            return match self.envelope.transitions.iter().find(|known| known.mutation_id == incoming.mutation_id) {
                Some(known) if Self::same_operation_identity_and_payload(known, incoming) => Ok(()),
                Some(_) => Err(VcsError::ValidationFailed(format!("remote transition {} conflicts with its established payload", incoming.mutation_id.0))),
                None => Err(VcsError::ValidationFailed(format!("remote transition {} was marked applied without an established payload", incoming.mutation_id.0))),
            };
        }
        let document_id = ArtifactId(self.envelope.id.clone());
        let schema = SchemaId(self.envelope.schema.clone());
        for edit in &self.envelope.vcs.edits {
            for established in semio_os_spr::mutation_envelope_from_edit::<P, Mutation>(edit, &document_id, &schema).map_err(|error| VcsError::Serialize(error.to_string()))? {
                if established.mutation_id == incoming.mutation_id {
                    return if Self::same_operation_identity_and_payload(&established, incoming) { Ok(()) } else { Err(VcsError::ValidationFailed(format!("remote mutation id {} conflicts with its established payload", incoming.mutation_id.0))) };
                }
            }
        }
        Err(VcsError::ValidationFailed(format!("remote mutation id {} was marked applied without an established payload", incoming.mutation_id.0)))
    }

    /// 🚫️async: E1 pure field comparison, consumed only through `is_some_and`/`Iterator::all`
    /// sync closures — see R9. The origin `document_id` is replica-local naming (each replica re-derives its
    /// established envelopes under its own id), so operation identity is the mutation id, schema and payload — and the
    /// mutation id alone for a requested transaction (`TransactionRef::requested_edit_id`), whose request names the change.
    pub fn same_operation_identity_and_payload(left: &semio_os_spr::MutationEnvelope, right: &semio_os_spr::MutationEnvelope) -> bool {
        let requested = left.transaction == right.transaction && left.transaction.as_ref().and_then(|transaction| transaction.requested_edit_id()).is_some();
        left.mutation_id == right.mutation_id && (requested || left.diff.schema == right.diff.schema && Self::same_operation_payload(&left.diff.payload.to_vec_owner(), &right.diff.payload.to_vec_owner()))
    }

    /// ⚖️ Whether two payloads carry the same operation. The bytes decide first; where they differ, both are read and written
    /// once more, because an operation read back from a stored history spells a whole float as an integer.
    pub fn same_operation_payload(left: &[u8], right: &[u8]) -> bool {
        let canonical = |payload: &[u8]| {
            let operation = Mutation::decode_op(payload).ok()?;
            let written = operation.encode_op().ok();
            retire_scratch_operations::<P, Mutation>([operation]);
            written
        };
        left == right || canonical(left).is_some_and(|written| canonical(right).as_ref() == Some(&written))
    }

    fn take_candidate_envelope(&mut self) -> ArtifactEnvelope<P, Mutation> {
        assert!(!self.envelope_detached, "resolution candidate envelope authority was already detached");
        self.envelope_detached = true;
        unsafe { std::mem::ManuallyDrop::take(&mut self.envelope) }
    }

    /// 🧬️ A peer's `Genesis` must name this document's own initial snapshot: replicas of one
    /// document share their genesis, so a mismatch is a different document, never something to merge.
    pub fn verify_genesis(&self, pack: &[u8]) -> Result<(), VcsError> {
        if *semio_framework_hash::hash(pack).as_bytes() != self.initial_digest {
            return Err(VcsError::ValidationFailed("backbone genesis names a different initial snapshot; replicas of one document share their genesis".into()));
        }
        Ok(())
    }

    /// 🖋️ Whether `edit_id` was authored by the person of this opened actor, in this session or an earlier one.
    pub fn edit_is_local(&self, edit_id: &str) -> bool {
        self.envelope.vcs.edits.find_near(|edit| edit.id == edit_id).is_some_and(|edit| edit.actor.as_deref().is_some_and(|actor| protocol::actor_person(actor) == protocol::actor_person(self.local_actor_id().0.as_str())))
    }
}
//#endregion 🔖️ArtifactStore
//#endregion 🔖️ArtifactStore
//#endregion 🔖️History
//#endregion 🔖️TextFormat
//#endregion 🔖️CodecRegistry
//#endregion 🔖️Pack
//#endregion 🔖️Text
//#endregion 🔖️EphemeralLanes
//#endregion 🔖️Authority
//#endregion 🔖️Backbone
//#endregion 🔖️Backbone
//#endregion 🔖️EphemeralLanes
