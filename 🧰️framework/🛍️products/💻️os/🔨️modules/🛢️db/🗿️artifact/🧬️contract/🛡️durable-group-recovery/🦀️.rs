//! 🛡️ Durable group recovery: the committed recovery operations, the decision from a transaction and the recovery target, driver and owner. See [`super`].

use super::*;

//#region 🔖️Ids
//#region 🔖️Receipt
impl<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation> ArtifactCommittedDurableGroupRecoveryV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>
where
    ParentP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    ParentMutation: store::StoreMutationFor<ParentP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
    DrawingP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    DrawingMutation: store::StoreMutationFor<DrawingP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
    ValueP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    ValueMutation: store::StoreMutationFor<ValueP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
{
    pub fn advance(&mut self, grant: store::os_store::one_item::ArtifactStoreOneItemGrant) -> ArtifactCommittedDurableGroupRecoveryAdvanceV1 {
        let Some(state) = self.state.take() else {
            return ArtifactCommittedDurableGroupRecoveryAdvanceV1::Fault(store::durable_group::DurableOwnedGroupDecisionError::InvalidOutcome);
        };
        match state {
            ArtifactCommittedDurableGroupRecoveryStateV1::Admitting { witness, admission, .. } => {
                let document = witness.document.clone();
                let receipt = witness.receipt();
                match admission.restore_untrusted_committed_record(&witness.record, receipt.clone()) {
                    Ok(store::durable_group::DurableOwnedMapRecoveryStartV1::Apply(host)) => {
                        let Some(phase) = host.phase() else {
                            *self.state = Some(ArtifactCommittedDurableGroupRecoveryStateV1::Recovering { document, receipt, host });
                            return ArtifactCommittedDurableGroupRecoveryAdvanceV1::Fault(store::durable_group::DurableOwnedGroupDecisionError::InvalidOutcome);
                        };
                        *self.state = Some(ArtifactCommittedDurableGroupRecoveryStateV1::Recovering { document, receipt, host });
                        ArtifactCommittedDurableGroupRecoveryAdvanceV1::Progress(phase)
                    }
                    Ok(store::durable_group::DurableOwnedMapRecoveryStartV1::AlreadyApplied(owners)) => {
                        *self.state = Some(ArtifactCommittedDurableGroupRecoveryStateV1::Complete { document, receipt, already_applied: true, owners });
                        ArtifactCommittedDurableGroupRecoveryAdvanceV1::Complete
                    }
                    Err(rejected) => {
                        let error = rejected.error.clone();
                        let admission = store::durable_group::DurableOwnedMapRecoveryAdmissionV1::new(rejected.parent, rejected.drawing, rejected.value);
                        *self.state = Some(ArtifactCommittedDurableGroupRecoveryStateV1::Admitting { witness, admission, last_error: Some(error.clone()) });
                        ArtifactCommittedDurableGroupRecoveryAdvanceV1::Fault(error)
                    }
                }
            }
            ArtifactCommittedDurableGroupRecoveryStateV1::Recovering { document, receipt, mut host } => match {
                let mut report_progress = |_| true;
                let mut receiving = store::MemberNativeDecodeControl::new(grant.maximum_capacity_bytes, &mut report_progress);
                host.advance(grant, &mut receiving)
            } {
                store::durable_group::DurableOwnedMapRecoveryAdvanceV1::Progress(phase) => {
                    *self.state = Some(ArtifactCommittedDurableGroupRecoveryStateV1::Recovering { document, receipt, host });
                    ArtifactCommittedDurableGroupRecoveryAdvanceV1::Progress(phase)
                                }
                store::durable_group::DurableOwnedMapRecoveryAdvanceV1::DiagnosticProgress(phase, progress) => {
                    *self.state = Some(ArtifactCommittedDurableGroupRecoveryStateV1::Recovering { document, receipt, host });
                    ArtifactCommittedDurableGroupRecoveryAdvanceV1::DiagnosticProgress(phase, progress)
}
                store::durable_group::DurableOwnedMapRecoveryAdvanceV1::Blocked => {
                    *self.state = Some(ArtifactCommittedDurableGroupRecoveryStateV1::Recovering { document, receipt, host });
                    ArtifactCommittedDurableGroupRecoveryAdvanceV1::Blocked
                }
                store::durable_group::DurableOwnedMapRecoveryAdvanceV1::Fault(error) => {
                    *self.state = Some(ArtifactCommittedDurableGroupRecoveryStateV1::Recovering { document, receipt, host });
                    ArtifactCommittedDurableGroupRecoveryAdvanceV1::Fault(error)
                }
                store::durable_group::DurableOwnedMapRecoveryAdvanceV1::AwaitingAcknowledgement => {
                    if !host.acknowledge_restoration(&receipt) {
                        *self.state = Some(ArtifactCommittedDurableGroupRecoveryStateV1::Recovering { document, receipt, host });
                        return ArtifactCommittedDurableGroupRecoveryAdvanceV1::Fault(store::durable_group::DurableOwnedGroupDecisionError::InvalidHash);
                    }
                    let Some(phase) = host.phase() else {
                        *self.state = Some(ArtifactCommittedDurableGroupRecoveryStateV1::Recovering { document, receipt, host });
                        return ArtifactCommittedDurableGroupRecoveryAdvanceV1::Fault(store::durable_group::DurableOwnedGroupDecisionError::InvalidOutcome);
                    };
                    *self.state = Some(ArtifactCommittedDurableGroupRecoveryStateV1::Recovering { document, receipt, host });
                    ArtifactCommittedDurableGroupRecoveryAdvanceV1::Progress(phase)
                }
                store::durable_group::DurableOwnedMapRecoveryAdvanceV1::Complete => {
                    let Some(owners) = host.take_terminal_owners() else {
                        *self.state = Some(ArtifactCommittedDurableGroupRecoveryStateV1::Recovering { document, receipt, host });
                        return ArtifactCommittedDurableGroupRecoveryAdvanceV1::Fault(store::durable_group::DurableOwnedGroupDecisionError::InvalidOutcome);
                    };
                    *self.state = Some(ArtifactCommittedDurableGroupRecoveryStateV1::Complete { document, receipt, already_applied: false, owners });
                    ArtifactCommittedDurableGroupRecoveryAdvanceV1::Complete
                }
            },
            complete @ ArtifactCommittedDurableGroupRecoveryStateV1::Complete { .. } => {
                *self.state = Some(complete);
                ArtifactCommittedDurableGroupRecoveryAdvanceV1::Complete
            }
        }
    }

    pub(crate) fn take_terminal(&mut self) -> Option<ArtifactCommittedDurableGroupRecoveryTerminalV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>> {
        let state = self.state.take()?;
        match state {
            ArtifactCommittedDurableGroupRecoveryStateV1::Complete { document, receipt, already_applied, owners } => Some(ArtifactCommittedDurableGroupRecoveryTerminalV1 { document, receipt, already_applied, owners }),
            state => {
                *self.state = Some(state);
                None
            }
        }
    }

    pub fn take_rejected_terminal(&mut self) -> Option<ArtifactCommittedDurableGroupRecoveryRejectedTerminalV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>> {
        let state = self.state.take()?;
        match state {
            ArtifactCommittedDurableGroupRecoveryStateV1::Admitting { witness, admission, last_error: Some(error) } => {
                let document = witness.document.clone();
                let receipt = witness.receipt();
                drop(witness);
                Some(ArtifactCommittedDurableGroupRecoveryRejectedTerminalV1 { document, receipt, error, owners: admission.into_owners() })
            }
            state => {
                *self.state = Some(state);
                None
            }
        }
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.state.is_none()
    }
}

impl<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation> Drop for ArtifactCommittedDurableGroupRecoveryV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>
where
    ParentP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    ParentMutation: store::StoreMutationFor<ParentP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
    DrawingP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    DrawingMutation: store::StoreMutationFor<DrawingP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
    ValueP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    ValueMutation: store::StoreMutationFor<ValueP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
{
    fn drop(&mut self) {
        assert!(std::thread::panicking()||(self.state.is_none()), "committed WAL recovery reached Drop before exact three-Store terminal handoff");
    }
}

pub(crate) fn is_valid_member_wal_event(bytes: &db_wal_log::WalBytes, control: &mut db_wal_log::WalCursorControl) -> Result<bool, DbError> {
    let mut matched = 0;
    for fragment in bytes.fragments() {
        if matched == crate::MEMBER_EVENT_WAL_V1.len() { break }
        control.grant()?;
        let count = fragment.len().min(crate::MEMBER_EVENT_WAL_V1.len() - matched);
        if fragment[..count] != crate::MEMBER_EVENT_WAL_V1[matched..matched + count] { return Ok(false) }
        matched += count;
    }
    if matched != crate::MEMBER_EVENT_WAL_V1.len() { return Ok(false) }
    let mut reader = crate::MemberEventWalReader::new(bytes);
    while !reader.advance(control)? {}
    reader.view(db_io_core::DB_IO_MAX_READ_BYTES as usize).map_err(|_| DbError::Corrupt("invalid member WAL event".to_string()))?;
    Ok(true)
}

enum RecoveryEvent { Group(Vec<u8>), Member, Refused(DbError) }
fn group_recovery_bytes(event: RecoveryEvent) -> Result<Vec<u8>, DbError> {
    match event {
        RecoveryEvent::Group(bytes) => Ok(bytes),
        RecoveryEvent::Member => Err(DbError::Unavailable("member WAL recovery is not enabled".to_string())),
        RecoveryEvent::Refused(error) => Err(error),
    }
}
#[cfg(test)]
#[test]
fn member_wal_recovery_is_explicitly_gated() {
    assert!(matches!(group_recovery_bytes(RecoveryEvent::Member), Err(DbError::Unavailable(message)) if message == "member WAL recovery is not enabled"));
}

pub async fn committed_durable_group_decision_from_transaction<S: WalStorage>(document: &ArtifactId, mut transaction: db_wal_log::WalCommittedTransaction<'_, '_, S>) -> Result<Option<ArtifactCommittedDurableGroupDecisionV1>, DbError> {
    let transaction_id = transaction.transaction_id();
    let segment_index = transaction.segment_index();
    let record_count = transaction.record_count();
    let mut event = None;
    let mut mixed = false;
    loop {
        let is_event = match transaction.next_record_step()? {
            db_wal_log::WalCommittedRecordStep::Record(db_wal_log::WalRecord::Event(_)) => true,
            db_wal_log::WalCommittedRecordStep::Record(_) => false,
            db_wal_log::WalCommittedRecordStep::Yield => {
                transaction.replenish(std::time::Instant::now() + std::time::Duration::from_secs(2), 65_536)?;
                semio_framework_async::yield_once().await;
                continue;
            }
            db_wal_log::WalCommittedRecordStep::Done => break,
        };
        if is_event {
            if event.is_some() { mixed = true; } else {
                transaction.replenish(std::time::Instant::now() + std::time::Duration::from_secs(2), 65_536)?;
                let (record, control) = transaction.record_and_control()?;
                let db_wal_log::WalRecord::Event(bytes) = record else { unreachable!() };
                event = Some(match is_valid_member_wal_event(bytes, control) {
                    Ok(true) => RecoveryEvent::Member,
                    Ok(false) => {
                        let mut canonical_pack = Vec::with_capacity(bytes.len());
                        for fragment in bytes.fragments() { canonical_pack.extend_from_slice(fragment); }
                        RecoveryEvent::Group(canonical_pack)
                    }
                    Err(error) => RecoveryEvent::Refused(error),
                });
            }
        } else { mixed = event.is_some() || record_count > 1; }
        while transaction.close_record_step()? {
            transaction.replenish(std::time::Instant::now() + std::time::Duration::from_secs(2), 65_536)?;
            semio_framework_async::yield_once().await;
        }
    }
    transaction.finish()?;
    let Some(event) = event else { return Ok(None) };
    if mixed || record_count != 1 {
        return Err(DbError::Corrupt("durable group decision must be the sole committed transaction body".to_string()));
    }
    let canonical_pack = group_recovery_bytes(event)?;
    let record = store::durable_group::DurableOwnedGroupJournalRecordV1::admit_canonical(canonical_pack).map_err(|error| DbError::Corrupt(format!("committed durable group decision is invalid: {error}")))?;
    if record.document().artifact_id != document.0 {
        return Err(DbError::Corrupt("committed durable group decision targets a different replay document".to_string()));
    }
    Ok(Some(ArtifactCommittedDurableGroupDecisionV1 { document: document.clone(), transaction_id, segment_index, record }))
}

enum ArtifactDurableGroupRecoveryTargetStateV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>
where
    ParentP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    ParentMutation: store::StoreMutationFor<ParentP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
    DrawingP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    DrawingMutation: store::StoreMutationFor<DrawingP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
    ValueP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    ValueMutation: store::StoreMutationFor<ValueP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
{
    Admitting(store::durable_group::DurableOwnedMapRecoveryAdmissionV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>),
    Recovering { owner: ArtifactCommittedDurableGroupRecoveryV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>, checkpoint: ArtifactDurableGroupRecoveredCheckpointV1 },
    Complete(store::durable_group::DurableOwnedMapRecoveryOwnersV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>),
    Empty,
}

pub struct ArtifactDurableGroupRecoveryTargetSharedV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>
where
    ParentP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    ParentMutation: store::StoreMutationFor<ParentP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
    DrawingP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    DrawingMutation: store::StoreMutationFor<DrawingP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
    ValueP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    ValueMutation: store::StoreMutationFor<ValueP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
{
    pub document: ArtifactId,
    pub state: std::sync::Mutex<ArtifactDurableGroupRecoveryTargetStateV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>>,
    pub scan_complete: std::sync::atomic::AtomicBool,
    pub(super) recovered_checkpoint: std::sync::Mutex<Option<ArtifactDurableGroupRecoveredCheckpointV1>>,
}

pub trait ArtifactDurableGroupRecoveryDriverCoreV1: Send {
    fn document(&self) -> &ArtifactId;
    fn drive_recovery_step(&mut self) -> Result<bool, DbError>;
    fn accept(&mut self, witness: ArtifactCommittedDurableGroupDecisionV1) -> Result<(), DbError>;
    fn finish_scan(&mut self) -> Result<(), DbError>;
}

/// 🧭 Opaque actor-mailbox owner for one exact-three Store recovery scan.
pub struct ArtifactDurableGroupRecoveryDriverV1 {
    pub owner: Box<dyn ArtifactDurableGroupRecoveryDriverCoreV1>,
}

struct ArtifactDurableGroupRecoveryTargetDriverV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>
where
    ParentP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    ParentMutation: store::StoreMutationFor<ParentP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
    DrawingP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    DrawingMutation: store::StoreMutationFor<DrawingP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
    ValueP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    ValueMutation: store::StoreMutationFor<ValueP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
{
    pub shared: Arc<ArtifactDurableGroupRecoveryTargetSharedV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>>,
}

impl<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation> ArtifactDurableGroupRecoveryDriverCoreV1 for ArtifactDurableGroupRecoveryTargetDriverV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>
where
    ParentP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    ParentMutation: store::StoreMutationFor<ParentP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
    DrawingP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    DrawingMutation: store::StoreMutationFor<DrawingP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
    ValueP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    ValueMutation: store::StoreMutationFor<ValueP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
{
    fn document(&self) -> &ArtifactId {
        &self.shared.document
    }

    fn drive_recovery_step(&mut self) -> Result<bool, DbError> {
        let mut state = self.shared.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let current = std::mem::replace(&mut *state, ArtifactDurableGroupRecoveryTargetStateV1::Empty);
        let ArtifactDurableGroupRecoveryTargetStateV1::Recovering { owner: mut recovery, checkpoint } = current else {
            *state = current;
            return Ok(true);
        };
        match recovery.advance(store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: store::durable_group::DURABLE_OWNED_GROUP_EVENT_MAX_BYTES, maximum_capacity_bytes: store::durable_group::DURABLE_OWNED_GROUP_EVENT_MAX_BYTES, maximum_release_bytes: store::durable_group::DURABLE_OWNED_GROUP_EVENT_MAX_BYTES, maximum_depth: 64 }) {
            ArtifactCommittedDurableGroupRecoveryAdvanceV1::Progress(_) | ArtifactCommittedDurableGroupRecoveryAdvanceV1::DiagnosticProgress(_, _) | ArtifactCommittedDurableGroupRecoveryAdvanceV1::Blocked => {
                *state = ArtifactDurableGroupRecoveryTargetStateV1::Recovering { owner: recovery, checkpoint };
                Ok(false)
            }
            ArtifactCommittedDurableGroupRecoveryAdvanceV1::Fault(error) => {
                *state = ArtifactDurableGroupRecoveryTargetStateV1::Recovering { owner: recovery, checkpoint };
                Err(DbError::Unavailable(format!("committed durable group recovery retained a fault: {error:?}")))
            }
            ArtifactCommittedDurableGroupRecoveryAdvanceV1::Complete => {
                let Some(terminal) = recovery.take_terminal() else {
                    *state = ArtifactDurableGroupRecoveryTargetStateV1::Recovering { owner: recovery, checkpoint };
                    return Err(DbError::Internal("committed durable group recovery completed without exact Store owners".to_string()));
                };
                drop(recovery);
                if terminal.document != self.shared.document {
                    *state = ArtifactDurableGroupRecoveryTargetStateV1::Admitting(store::durable_group::DurableOwnedMapRecoveryAdmissionV1::new(terminal.owners.parent, terminal.owners.drawing, terminal.owners.value));
                    return Err(DbError::Corrupt("committed durable group recovery returned a different document".to_string()));
                }
                if terminal.receipt != *checkpoint.receipt() {
                    *state = ArtifactDurableGroupRecoveryTargetStateV1::Admitting(store::durable_group::DurableOwnedMapRecoveryAdmissionV1::new(terminal.owners.parent, terminal.owners.drawing, terminal.owners.value));
                    return Err(DbError::Corrupt("committed durable group recovery returned a different receipt".to_string()));
                }
                let mut checkpoint = checkpoint;
                checkpoint.already_applied = terminal.already_applied;
                *self.shared.recovered_checkpoint.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(checkpoint);
                *state = ArtifactDurableGroupRecoveryTargetStateV1::Admitting(store::durable_group::DurableOwnedMapRecoveryAdmissionV1::new(terminal.owners.parent, terminal.owners.drawing, terminal.owners.value));
                Ok(true)
            }
        }
    }

    fn accept(&mut self, witness: ArtifactCommittedDurableGroupDecisionV1) -> Result<(), DbError> {
        if witness.document() != &self.shared.document {
            return Err(DbError::Corrupt("committed durable group recovery witness targets a different document".to_string()));
        }
        let mut state = self.shared.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let current = std::mem::replace(&mut *state, ArtifactDurableGroupRecoveryTargetStateV1::Empty);
        let ArtifactDurableGroupRecoveryTargetStateV1::Admitting(admission) = current else {
            *state = current;
            return Err(DbError::Conflict("committed durable group recovery target is not ready for another witness".to_string()));
        };
        let checkpoint = witness.recovered_checkpoint();
        *state = ArtifactDurableGroupRecoveryTargetStateV1::Recovering { owner: witness.into_store_owned_recovery(admission), checkpoint };
        Ok(())
    }

    fn finish_scan(&mut self) -> Result<(), DbError> {
        let mut state = self.shared.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let current = std::mem::replace(&mut *state, ArtifactDurableGroupRecoveryTargetStateV1::Empty);
        match current {
            ArtifactDurableGroupRecoveryTargetStateV1::Admitting(admission) => {
                *state = ArtifactDurableGroupRecoveryTargetStateV1::Complete(admission.into_owners());
                self.shared.scan_complete.store(true, std::sync::atomic::Ordering::Release);
                Ok(())
            }
            current @ ArtifactDurableGroupRecoveryTargetStateV1::Complete(_) => {
                *state = current;
                Ok(())
            }
            current => {
                *state = current;
                Err(DbError::Conflict("committed durable group recovery scan ended with an active witness".to_string()))
            }
        }
    }
}

/// 🧰 Retains one actor scan and the exact three Stores across caller cancellation and retry.
#[must_use = "durable group recovery must return its exact three Store owners"]
pub struct ArtifactDurableGroupRecoveryOwnerV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>
where
    ParentP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    ParentMutation: store::StoreMutationFor<ParentP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
    DrawingP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    DrawingMutation: store::StoreMutationFor<DrawingP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
    ValueP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    ValueMutation: store::StoreMutationFor<ValueP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
{
    pub shared: Arc<ArtifactDurableGroupRecoveryTargetSharedV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>>,
    pub request: Option<Pin<Box<db_actor::AskFuture<ArtifactMessage, Result<(), DbError>>>>>,
}

impl<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation> ArtifactDurableGroupRecoveryOwnerV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>
where
    ParentP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    ParentMutation: store::StoreMutationFor<ParentP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
    DrawingP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    DrawingMutation: store::StoreMutationFor<DrawingP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
    ValueP: store::StoreState + pack::snapshot::ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot,
    ValueMutation: store::StoreMutationFor<ValueP> + store::os_store::serialization::ArtifactCanonicalJsonTree,
{
    pub fn new(document: ArtifactId, admission: store::durable_group::DurableOwnedMapRecoveryAdmissionV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>) -> (Self, ArtifactDurableGroupRecoveryDriverV1) {
        let shared = Arc::new(ArtifactDurableGroupRecoveryTargetSharedV1 {
            document,
            state: std::sync::Mutex::new(ArtifactDurableGroupRecoveryTargetStateV1::Admitting(admission)),
            scan_complete: std::sync::atomic::AtomicBool::new(false),
            recovered_checkpoint: std::sync::Mutex::new(None),
        });
        let driver = ArtifactDurableGroupRecoveryDriverV1 { owner: Box::new(ArtifactDurableGroupRecoveryTargetDriverV1 { shared: shared.clone() }) };
        (Self { shared, request: None }, driver)
    }

    pub fn driver(&self) -> ArtifactDurableGroupRecoveryDriverV1 {
        ArtifactDurableGroupRecoveryDriverV1 { owner: Box::new(ArtifactDurableGroupRecoveryTargetDriverV1 { shared: self.shared.clone() }) }
    }

    pub async fn advance(&mut self) -> Result<bool, DbError> {
        let Some(request) = self.request.as_mut() else {
            return Ok(self.shared.scan_complete.load(std::sync::atomic::Ordering::Acquire));
        };
        let result = request.as_mut().await;
        self.request = None;
        result??;
        Ok(self.shared.scan_complete.load(std::sync::atomic::Ordering::Acquire))
    }

    pub fn take_terminal_owners(&mut self) -> Option<store::durable_group::DurableOwnedMapRecoveryOwnersV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>> {
        if self.request.is_some() || !self.shared.scan_complete.load(std::sync::atomic::Ordering::Acquire) {
            return None;
        }
        let mut state = self.shared.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let current = std::mem::replace(&mut *state, ArtifactDurableGroupRecoveryTargetStateV1::Empty);
        match current {
            ArtifactDurableGroupRecoveryTargetStateV1::Complete(owners) => Some(owners),
            current => {
                *state = current;
                None
            }
        }
    }

    /// 🧹 Returns exact Stores only when a failed scan has no accepted committed witness in
    /// flight. Once a witness is accepted, recovery is non-cancellable and must be resumed.
    pub fn take_idle_owners(&mut self) -> Option<store::durable_group::DurableOwnedMapRecoveryOwnersV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>> {
        if self.request.is_some() {
            return None;
        }
        let mut state = self.shared.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let current = std::mem::replace(&mut *state, ArtifactDurableGroupRecoveryTargetStateV1::Empty);
        match current {
            ArtifactDurableGroupRecoveryTargetStateV1::Admitting(admission) => Some(admission.into_owners()),
            current => {
                *state = current;
                None
            }
        }
    }

    pub fn scan_is_active(&self) -> bool {
        self.request.is_some()
    }

    /// 📍️ Returns the last fully restored committed Event projection without exposing its WAL witness.
    pub fn recovered_checkpoint(&self) -> Option<ArtifactDurableGroupRecoveredCheckpointV1> {
        self.shared.recovered_checkpoint.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }

    pub fn terminal_is_empty(&self) -> bool {
        matches!(&*self.shared.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner), ArtifactDurableGroupRecoveryTargetStateV1::Empty)
    }
}
//#endregion 🔖️Receipt
//#endregion 🔖️Ids
