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

impl<P, M> RetainedPersistedDocumentHydration<P, M>
where
    P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState,
    M: semio_os_spr::StoreMutationFor<P> + protocol::OpBinaryReceiving,
{
    /// 📇️ Offers the head of the history this hydration decodes, before its first step. It is used only when the edits
    /// after it can simply be replayed on it; otherwise hydration folds and replays as without one. Answers whether it is.
    pub fn open_from_head(&mut self, head: HydrationHead<P>) -> bool {
        let history = self.history.as_ref().expect("decoded history remains retained");
        let tip = history.viewer_checkpoint.is_none() && history.edits.iter().skip(head.edits).all(|edit| edit.line.is_none() || edit.line == head.state.position.alternative);
        let follows = head.edits == history.edits.len() || head.edits < history.edits.len() && head.state.position.redo.is_empty() && tip;
        let used = follows && matches!(self.phase, Phase::ScanPack | Phase::DecodePack | Phase::Begin);
        if used {
            self.head = Some(head);
        }
        used
    }

    /// 📇️ Derives from the head what the fold job would have: the fold, the transitions, the conflicts and the identities
    /// left to replay.
    pub(super) fn step_seed_head(&mut self, cx: &mut StepContext<'_>) -> PersistedDocumentHydrationStep<P, M> {
        use semio_framework_artifact_reference::io::text::artifact_reference::ArtifactReferenceText as _;
        let Some(HydrationHead { state, edits, snapshot }) = self.head.take() else { return self.reject(MemberOpenDiagnostic::Replay) };
        let history = self.history.as_ref().expect("decoded history remains retained");
        let later = history.edits.iter().skip(edits).map(|edit| edit.id.clone()).collect::<Vec<_>>();
        let mut applied = state.applied(history.edits.iter().map(|edit| edit.id.as_str()));
        applied.extend(later.iter().cloned());
        let position = state.position;
        let mut transitions = history.transitions.iter().map(|record| record.to_envelope(&history.doc_id)).collect::<Vec<_>>();
        transitions.sort_by(|left, right| (left.timestamp.cmp_key(), left.mutation_id.0.as_str()).cmp(&(right.timestamp.cmp_key(), right.mutation_id.0.as_str())));
        let mut conflicts = Vec::with_capacity(history.conflicts.len());
        for conflict in &history.conflicts {
            match conflict_from_history_conflict(conflict.clone()) {
                Ok(conflict) => conflicts.push(conflict),
                Err(_) => return self.reject(MemberOpenDiagnostic::Replay),
            }
        }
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
        self.replay_base = snapshot.map(std::sync::Arc::new);
        if self.target == PersistedDocumentHydrationTarget::Envelope {
            self.phase = Phase::BindGenesis;
        } else {
            *self.initialization_catalog = Some(semio_os_store_initialization_runtime::lifted_store::ArtifactStoreInitializationOwnerCatalog::empty());
            self.phase = Phase::AdmitInitializationCatalog;
        }
        cx.consume_fuel(1);
        PersistedDocumentHydrationStep::Pending(self.progress())
    }
}
