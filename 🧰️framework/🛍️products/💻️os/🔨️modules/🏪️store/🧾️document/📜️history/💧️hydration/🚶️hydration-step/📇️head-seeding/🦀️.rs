//! 📇️ Head seeding: the phase that stands in for the fold, and hands the replay the head's snapshot, when the saved pair
//! carried a current history head. See [`super`].

use super::*;
use semio_os_store_text_io::text_format::HistoryHeadState;

/// 📇️ A verified history head as hydration takes it: the settled position, how many edits its snapshot already holds and,
/// for a hydration that replays, that snapshot.
pub struct HydrationHead<P> {
    pub state: HistoryHeadState,
    pub edits: usize,
    pub snapshot: Option<P>,
}

/// 🪪️ A head was accepted, retained for cleanup, or left untouched for a later admission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeadOfferV1 { Accepted, Rejected, Pending }

impl<P, M> RetainedPersistedDocumentHydration<P, M>
where
    P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState,
    M: semio_os_spr::StoreMutationFor<P> + protocol::OpBinaryReceiving,
{
    /// 📐️ Quotes the inline source and destination slots before head custody moves.
    pub fn head_offer_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<HydrationHead<P>>>(), depth: 1, ..Default::default() }
    }

    /// 📐️ Quotes the original slots for moving a verified current snapshot.
    pub fn current_history_snapshot_offer_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<Option<P>>(), depth: 1, ..Default::default() }
    }

    /// 🧷️ Checks that the verified current snapshot covers this exact original history.
    pub fn can_offer_current_history_snapshot(&self, edits: usize) -> bool {
        self.target == PersistedDocumentHydrationTarget::Envelope
            && matches!(self.phase, Phase::ScanPack | Phase::DecodePack | Phase::Begin)
            && self.history.as_ref().is_some_and(|history| history.edits.len() == edits)
            && self.head.is_none() && self.head_snapshot.is_none() && self.head_cleanup_ready()
    }

    /// 📸️ Receives the typed snapshot of a verified head with no later records.
    pub fn offer_current_history_snapshot(
        &mut self, snapshot: &mut Option<P>, edits: usize, cx: &mut StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if snapshot.is_none() || !self.can_offer_current_history_snapshot(edits)
            || cx.should_yield() || cx.is_cancelled() || self.check_authority(cx).is_err()
        {
            return Ok(false);
        }
        let demand = Self::current_history_snapshot_offer_demand();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(cx.retained_grant(), demand)
            || !cx.charge_retained_item(demand.copy_bytes, 0, 0)?
        {
            return Ok(false);
        }
        *self.head_snapshot = snapshot.take();
        Ok(true)
    }

    /// 📇️ Transfers a suitable or rejected head only after its whole inline move is funded.
    pub fn offer_history_head(&mut self, source: &mut Option<HydrationHead<P>>, grant: RetainedCloneGrant) -> (HeadOfferV1, RetainedCloneProgress) {
        let empty = RetainedCloneProgress::default();
        let Some(head) = source.as_ref() else { return (HeadOfferV1::Pending, empty) };
        if self.head.is_some() || self.rejected_head.is_some() || self.head_state_retirement.is_some() || self.head_active.is_some() || self.head_snapshot.is_some() || grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, Self::head_offer_demand()) { return (HeadOfferV1::Pending, empty); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: Self::head_offer_demand().copy_bytes, ..empty };
        let history = self.history.as_ref().expect("decoded history remains retained");
        let follows = head.edits == history.edits.len() || head.edits < history.edits.len() && head.state.position.redo.is_empty() && history.viewer_checkpoint.is_none();
        if follows && matches!(self.phase, Phase::ScanPack | Phase::DecodePack | Phase::Begin) {
            self.head_suffix = Some((head.edits, 0));
            *self.head = source.take();
            (HeadOfferV1::Accepted, progress)
        } else {
            *self.rejected_head = source.take();
            (HeadOfferV1::Rejected, progress)
        }
    }

    /// 🔍️ Checks the original suffix in charged chunks before seeding replay from the head.
    pub(super) fn step_verify_head_suffix(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> PersistedDocumentHydrationStep<P, M> {
        let Some((index, offset)) = self.head_suffix else {
            let demand = Self::head_offer_demand();
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
                return PersistedDocumentHydrationStep::Pending(self.progress());
            }
            match cx.charge_retained_item(demand.copy_bytes, 0, 0) {
                Ok(true) => {
                    *self.rejected_head = self.head.take();
                    self.phase = Phase::Begin;
                }
                Ok(false) => {}
                Err(error) => {
                    *self.original_context_failure = Some(error.into());
                    return self.reject(MemberOpenDiagnostic::Capacity);
                }
            }
            return PersistedDocumentHydrationStep::Pending(self.progress());
        };
        let history = self.history.as_ref().expect("decoded history remains retained");
        let Some(edit) = history.edits.get(index) else {
            self.phase = Phase::SeedHead;
            return PersistedDocumentHydrationStep::Pending(self.progress());
        };
        let Some(line) = edit.line.as_deref() else {
            if cx.charge_work_unit() { self.head_suffix = Some((index + 1, 0)); }
            return PersistedDocumentHydrationStep::Pending(self.progress());
        };
        let alternative = self.head.as_ref().expect("the received head owns its position").state.position.alternative.as_deref();
        let byte_count = (line.len() - offset).min(256).min(usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX));
        if !cx.charge_work_units((byte_count as u64).max(1)) {
            return PersistedDocumentHydrationStep::Pending(self.progress());
        }
        let end = offset + byte_count;
        self.head_suffix = match alternative {
            Some(alternative) if alternative.len() == line.len() && alternative.as_bytes()[offset..end] == line.as_bytes()[offset..end] => {
                if end == line.len() { Some((index + 1, 0)) } else { Some((index, end)) }
            }
            _ => None,
        };
        PersistedDocumentHydrationStep::Pending(self.progress())
    }

    /// 📤️ Hands the exact snapshot and applied count to a ready envelope recipient.
    pub fn take_replacement_head(&mut self) -> Option<(usize, P)> {
        if self.target != PersistedDocumentHydrationTarget::Envelope || !self.head_cleanup_ready() { return None; }
        let count = self.head_applied?;
        let snapshot = self.head_snapshot.take()?;
        self.head_applied = None;
        Some((count, snapshot))
    }

    /// 📇️ Derives from the head what the fold job would have: the fold, the transitions, the conflicts and the identities
    /// left to replay.
    pub(super) fn step_seed_head(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> PersistedDocumentHydrationStep<P, M> {
        if self.target == PersistedDocumentHydrationTarget::Envelope {
            let copy = size_of::<Option<HydrationHead<P>>>()
                + size_of::<Option<HistoryHeadStateRetirement>>() + size_of::<Option<P>>();
            let demand = RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() };
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
                return PersistedDocumentHydrationStep::Pending(self.progress());
            }
            match cx.charge_retained_item(copy, 0, 0) {
                Ok(true) => {}
                Ok(false) => return PersistedDocumentHydrationStep::Pending(self.progress()),
                Err(error) => {
                    *self.original_context_failure = Some(error.into());
                    return self.reject(MemberOpenDiagnostic::Capacity);
                }
            }
            let Some(HydrationHead { state, snapshot, .. }) = self.head.take() else {
                return self.reject(MemberOpenDiagnostic::Replay);
            };
            self.head_applied = snapshot.as_ref().map(|_| state.applied_count());
            *self.head_state_retirement = Some(HistoryHeadStateRetirement::new(state));
            *self.head_snapshot = snapshot;
            self.head_suffix = None;
            self.phase = Phase::Begin;
            return PersistedDocumentHydrationStep::Pending(self.progress());
        }
        use semio_framework_artifact_reference::io::text::artifact_reference::ArtifactReferenceText as _;
        let Some(head) = self.head.as_ref() else { return self.reject(MemberOpenDiagnostic::Replay) };
        let history = self.history.as_ref().expect("decoded history remains retained");
        let later = history.edits.iter().skip(head.edits).map(|edit| edit.id.clone()).collect::<Vec<_>>();
        let mut applied = head.state.applied(history.edits.iter().map(|edit| edit.id.as_str()));
        applied.extend(later.iter().cloned());
        let mut transitions = history.transitions.iter().map(|record| record.to_envelope(&history.doc_id)).collect::<Vec<_>>();
        transitions.sort_by(|left, right| (left.timestamp.cmp_key(), left.mutation_id.0.as_str()).cmp(&(right.timestamp.cmp_key(), right.mutation_id.0.as_str())));
        let mut conflicts = Vec::with_capacity(history.conflicts.len());
        for conflict in &history.conflicts {
            match conflict_from_history_conflict(conflict.clone()) {
                Ok(conflict) => conflicts.push(conflict),
                Err(_) => return self.reject(MemberOpenDiagnostic::Replay),
            }
        }
        let HydrationHead { mut state, edits: _, snapshot } = self.head.take().expect("checked head remains retained");
        let mut position = std::mem::take(&mut state.position);
        state.position.except = std::mem::take(&mut position.except);
        state.position.then = std::mem::take(&mut position.then);
        *self.head_state_retirement = Some(HistoryHeadStateRetirement::new(state));
        let fold = semio_os_spr::HistoryFold {
            trunk: semio_os_spr::trunk_alternative_id(&semio_os_spr::ArtifactId(history.doc_id.clone())),
            applied,
            redo: position.redo,
            checkpoint: position.checkpoint,
            alternative: position.alternative,
            changes: position.changes.into_iter().map(|change| protocol::FoldChange { id: change.id, edit_ids: change.edit_ids, description: change.description, saved_at: change.saved_at }).collect(),
            checkpoints: position
                .checkpoints
                .into_iter()
                .map(|checkpoint| protocol::FoldCheckpoint {
                    id: checkpoint.id,
                    change_ids: checkpoint.change_ids,
                    parent_id: checkpoint.parent_id,
                    authors: checkpoint.authors.into_iter().map(|author| protocol::Author { id: author.id, name: author.name, avatar: author.avatar }).collect(),
                    message: checkpoint.message,
                    timestamp: checkpoint.timestamp,
                    pins: checkpoint.composition_pins.into_iter().map(|pin| protocol::TransitionPin { child_uri: pin.child_ref.to_uri(), checkpoint_id: pin.checkpoint_id }).collect(),
                })
                .collect(),
            alternatives: position.alternatives.into_iter().map(|alternative| protocol::FoldAlternative { id: alternative.id, name: alternative.name, checkpoint_ids: alternative.checkpoint_ids }).collect(),
            ..Default::default()
        };
        *self.fold = Some(fold);
        *self.normalized_transitions = Some(transitions.into());
        *self.normalized_conflicts = Some(conflicts);
        *self.replay_ids = Some(later);
        *self.head_snapshot = snapshot;
        *self.initialization_catalog = Some(semio_os_store_initialization_runtime::lifted_store::ArtifactStoreInitializationOwnerCatalog::empty());
        self.phase = Phase::AdmitInitializationCatalog;
        cx.consume_fuel(1);
        PersistedDocumentHydrationStep::Pending(self.progress())
    }
}
