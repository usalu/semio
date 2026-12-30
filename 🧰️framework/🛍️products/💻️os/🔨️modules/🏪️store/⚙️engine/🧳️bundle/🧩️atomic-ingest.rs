//! 🛬️ Prepares one verified remote edit and a private causal candidate for the Store merge.

use super::*;
use semio_os_spr::{MutationDag, MutationDagAppliedStep, MutationEnvelope, VerifiedAtomicEdit};
use semio_framework_value::paged::ByteReadSource;

pub enum AtomicStoreReceive {
    AwaitingDependencies,
    Finished(semio_os_spr::MergeReport),
}

/// 📥️ Resolves every causal row before offering one author edit to the existing history fold.
pub async fn ingest_verified_atomic_edit<P, M>(
    store: &mut StoreParts<'_, P, M>, incoming: &VerifiedAtomicEdit,
) -> Result<AtomicStoreReceive, VcsError>
where P: semio_os_spr::StoreState, M: semio_os_spr::StoreMutationFor<P> {
    prepare_verified_atomic_edit(store, incoming).await?.commit(store, incoming.edit_id()).await
}

enum AtomicStoreCandidate<M> {
    AwaitingDependencies,
    AlreadyApplied(semio_os_spr::MergeReport),
    KeptOut(semio_os_spr::MergeReport),
    Ready { dag: MutationDag, edits: Vec<Edit<M>>, transitions: Vec<MutationEnvelope>, clock: semio_os_spr::HybridLogicalTimestamp },
}

/// 🔏️ Owns the complete private replay candidate until the Store can commit its one authored edit.
pub struct AtomicStorePreparation<M>(AtomicStoreCandidate<M>);

impl<M> AtomicStorePreparation<M> {
    pub fn will_commit(&self) -> bool { matches!(self.0, AtomicStoreCandidate::Ready { .. }) }

    pub fn discard<P>(self, store: &mut StoreParts<'_, P, M>) -> Result<(), VcsError>
    where P: semio_os_spr::StoreState, M: semio_os_spr::StoreMutationFor<P> {
        if let AtomicStoreCandidate::Ready { dag, edits, transitions, .. } = self.0 {
            retire_scratch_edits::<P, M>(edits);
            retire_uncommitted(store, dag, transitions)?;
        }
        Ok(())
    }

    pub async fn commit<P>(self, store: &mut StoreParts<'_, P, M>, authored: &str) -> Result<AtomicStoreReceive, VcsError>
    where P: semio_os_spr::StoreState, M: semio_os_spr::StoreMutationFor<P> {
        match self.0 {
            AtomicStoreCandidate::AwaitingDependencies => Ok(AtomicStoreReceive::AwaitingDependencies),
            AtomicStoreCandidate::AlreadyApplied(report) | AtomicStoreCandidate::KeptOut(report) => Ok(AtomicStoreReceive::Finished(report)),
            AtomicStoreCandidate::Ready { dag, edits, transitions, clock } => {
                let report = commit_ready_remote_batch(store, dag, edits, transitions, Some(authored)).await?;
                if report.accepted { store.log.clock = clock; }
                Ok(AtomicStoreReceive::Finished(report))
            }
        }
    }
}

/// 🧩️ Checks the entire causal group before changing a live transaction or publishing history.
pub async fn prepare_verified_atomic_edit<P, M>(
    store: &mut StoreParts<'_, P, M>, incoming: &VerifiedAtomicEdit,
) -> Result<AtomicStorePreparation<M>, VcsError>
where P: semio_os_spr::StoreState, M: semio_os_spr::StoreMutationFor<P> {
    ensure_durable_group_idle(store)?;
    let events = incoming.events();
    if events.is_empty() || events.iter().any(|event| {
        event.document_id.0 != store.log.envelope.id || event.diff.schema.0 != store.log.envelope.schema ||
            event.inverse.schema.0 != store.log.envelope.schema || semio_os_spr::is_history_transition(event) ||
            event.line != events[0].line || event.verb != events[0].verb
    }) {
        return Err(refused("atomic remote edit does not belong to this document, schema, and lane"));
    }

    if let Some(previous) = store.log.envelope.vcs.edits.find_near(|edit| edit.id == incoming.edit_id()) {
        let established = store.log.operation_envelopes(previous)?;
        if established.len() != events.len() {
            return Err(refused("atomic remote edit reuses an established edit with different operations"));
        }
        for (old, next) in established.iter().zip(events) {
            if !same_event(old, next) {
                return Err(refused("atomic remote edit reuses an established edit with different operations"));
            }
        }
        return Ok(AtomicStorePreparation(AtomicStoreCandidate::AlreadyApplied(semio_os_spr::MergeReport {
            policy: store.log.merge_policy, accepted: true, insertion_index: store.log.applied_edit_ids.len() as u32,
            replayed: Vec::new(), worst: None, conflict: None,
        })));
    }

    if !store.log.peer_operations_fit(events) {
        if store.log.dag.note_peer_refused() {
            bump(store)?;
        }
        return Ok(AtomicStorePreparation(AtomicStoreCandidate::KeptOut(semio_os_spr::MergeReport {
            policy: store.log.merge_policy, accepted: false, insertion_index: store.log.applied_edit_ids.len() as u32,
            replayed: Vec::new(), worst: Some(semio_framework_diagnostic::Severity::Error), conflict: None,
        })));
    }

    let mut candidate = (*store.log.dag).clone();
    let proposed: std::collections::HashSet<_> = events.iter().map(|event| event.mutation_id.clone()).collect();
    let mut remaining = proposed.clone();
    for event in events {
        match candidate.insert(event.clone()) {
            Ok(semio_os_spr::InsertResult::AlreadyApplied(displaced)) => {
                retire_uncommitted(store, candidate, [displaced])?;
                return Err(refused("atomic remote edit overlaps an established operation"));
            }
            Ok(_) => {}
            Err(rejected) => {
                let reason = VcsError::Backbone(rejected.error.to_string());
                retire_uncommitted(store, candidate, [rejected.envelope])?;
                return Err(reason);
            }
        }
    }
    let mut ready = Vec::new();
    let mut transitions = Vec::new();
    while let Some(event) = take_ready(&mut candidate) {
        remaining.remove(&event.mutation_id);
        if semio_os_spr::is_history_transition(&event) { transitions.push(event); }
        else { ready.push(event); }
    }
    if !remaining.is_empty() {
        retire_uncommitted(store, candidate, ready.into_iter().chain(transitions))?;
        return Ok(AtomicStorePreparation(AtomicStoreCandidate::AwaitingDependencies));
    }

    let edit = match prepare_edit::<P, M>(incoming).await {
        Ok(edit) => edit,
        Err(error) => {
            retire_uncommitted(store, candidate, ready.into_iter().chain(transitions))?;
            return Err(error);
        }
    };
    let mut batch = vec![edit];
    let mut clock = store.log.clock;
    for event in &ready {
        clock.merge(&event.timestamp);
        if proposed.contains(&event.mutation_id) { continue; }
        let decoded = match edit_from_operation_envelope_cold::<M>(event).await {
            Ok(mut edit) => { stamp_edit_semantics::<P, M>(&mut edit, &store.log.envelope.schema); edit }
            Err(error) => {
                retire_scratch_edits::<P, M>(batch);
                retire_uncommitted(store, candidate, ready.into_iter().chain(transitions))?;
                return Err(error);
            }
        };
        batch.push(decoded);
    }
    retire_redundant(store, ready)?;
    Ok(AtomicStorePreparation(AtomicStoreCandidate::Ready { dag: candidate, edits: batch, transitions, clock }))
}

async fn prepare_edit<P, M>(incoming: &VerifiedAtomicEdit) -> Result<Edit<M>, VcsError>
where P: semio_os_spr::StoreState, M: semio_os_spr::StoreMutationFor<P> {
    let mut events = incoming.events().iter();
    let first = events.next().ok_or_else(|| refused("atomic empty edit"))?;
    let mut original = edit_from_operation_envelope_cold(first).await?;
    original.id = incoming.edit_id().into();
    for event in events {
        let mut item = match edit_from_operation_envelope_cold::<M>(event).await {
            Ok(value) => value,
            Err(error) => { retire_scratch_edits::<P, M>([original]); return Err(error); }
        };
        original.forwards.append(&mut item.forwards);
        original.mutation_meta.append(&mut item.mutation_meta);
        original.inverse.extend(std::mem::take(&mut *item.inverse));
        retire_scratch_edits::<P, M>([item]);
    }
    stamp_edit_semantics::<P, M>(&mut original, &first.diff.schema.0);
    Ok(original)
}

fn same_event(old: &MutationEnvelope, next: &MutationEnvelope) -> bool {
    old.mutation_id == next.mutation_id && old.document_id == next.document_id && old.actor == next.actor &&
        old.dependencies == next.dependencies && old.diff == next.diff &&
        old.timestamp == next.timestamp && old.transaction == next.transaction && old.verb == next.verb && old.line == next.line
}

#[cfg(test)]
mod requested_event_tests {
    use super::*;

    #[test]
    fn requested_transaction_does_not_replace_event_equivalence() {
        for line in include_str!("atomic-requested-event-law.txt").lines() {
            let f: Vec<_> = line.split('|').collect();
            let byte = |s: &str| u8::from_str_radix(s, 16).unwrap();
            let payload = |b| semio_os_spr::CausalPayload::try_from_slice(&[b]).unwrap();
            let schema = || semio_os_spr::SchemaId("demo/v1".into());
            let old = MutationEnvelope {
                mutation_id: semio_os_spr::MutationId("mutation".into()), document_id: semio_os_spr::ArtifactId("document".into()), actor: semio_os_spr::ActorId("actor".into()),
                dependencies: Vec::new(), observed: None, target: Vec::new(),
                diff: semio_os_spr::ArtifactDiff { schema: schema(), payload: payload(byte(f[1])) },
                inverse: semio_os_spr::InverseMutation { schema: schema(), payload: payload(0) },
                timestamp: semio_os_spr::HybridLogicalTimestamp { actor: 1, physical_ms: 2, logical: 3 },
                transaction: Some(semio_os_spr::TransactionRef { id: "request".into(), tool: semio_os_spr::TransactionRef::REQUESTED_TOOL.into() }),
                verb: None, line: None, references: None,
            };
            let mut next = old.clone(); next.diff.payload = payload(byte(f[2])); next.actor = semio_os_spr::ActorId(f[3].into());
            assert_eq!(same_event(&old, &next), f[4] == "true", "{}", f[0]);
        }
    }
}

fn take_ready(candidate: &mut MutationDag) -> Option<MutationEnvelope> {
    loop {
        match candidate.take_next_applied() {
            MutationDagAppliedStep::Envelope(event) => return Some(event),
            MutationDagAppliedStep::SeededIdentity => continue,
            MutationDagAppliedStep::Complete => return None,
        }
    }
}

fn retire_uncommitted<P, M>(
    store: &mut StoreParts<'_, P, M>, dag: MutationDag, events: impl IntoIterator<Item = MutationEnvelope>,
) -> Result<(), VcsError>
where P: semio_os_spr::StoreState, M: semio_os_spr::StoreMutationFor<P> {
    store.owners.displaced_retirements.reserve(1)?;
    store.owners.displaced_retirements.push_reserved(Box::new(ArtifactStoreMutationDagRetirement::new(dag)));
    retire_redundant(store, events)
}

fn retire_redundant<P, M>(
    store: &mut StoreParts<'_, P, M>, events: impl IntoIterator<Item = MutationEnvelope>,
) -> Result<(), VcsError>
where P: semio_os_spr::StoreState, M: semio_os_spr::StoreMutationFor<P> {
    for event in events {
        store.owners.displaced_retirements.reserve(1)?;
        store.owners.displaced_retirements.push_reserved(Box::new(ArtifactStoreConflictRetirement::causal_envelope(event)));
    }
    Ok(())
}

fn refused(reason: &'static str) -> VcsError { VcsError::ValidationFailed(reason.into()) }
