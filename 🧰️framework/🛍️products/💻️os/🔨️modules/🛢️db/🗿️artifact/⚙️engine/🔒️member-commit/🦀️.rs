//! 🔒️ Sealed same-parent member commit; no production capability issuer is wired.
use super::*;

pub(crate) struct MemberCommitCapability<'a> {
    parent: &'a CheckpointPublicationSnapshot,
    identity: db_artifact_contract::MemberEventIdentityRef<'a>,
}
impl<'a> MemberCommitCapability<'a> {
    #[cfg(test)]
    pub(crate) fn fixture(parent: &'a CheckpointPublicationSnapshot, identity: db_artifact_contract::MemberEventIdentityRef<'a>) -> Self { Self { parent, identity } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MemberCommitPhase { Ready, Uncertain, Committed }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MemberCommitDecision { Stale, Committed { transaction_id: u64, segment_index: u64 } }

/// 🧺️ Holds the exact event owner through refusal, uncertain I/O and terminal handback.
pub(crate) struct MemberCommitOwner<'a> {
    capability: MemberCommitCapability<'a>,
    records: db_wal_log::WalRecordBatch,
    phase: MemberCommitPhase,
}
impl<'a> MemberCommitOwner<'a> {
    #[cfg(test)]
    pub(crate) fn fixture(capability: MemberCommitCapability<'a>, bytes: db_wal_log::WalBytes) -> Self {
        let mut records = db_wal_log::WalRecordBatch::new();
        assert!(records.push(db_wal_log::WalRecord::Event(bytes)).is_ok());
        Self { capability, records, phase: MemberCommitPhase::Ready }
    }
    pub(crate) fn phase(&self) -> MemberCommitPhase { self.phase }
    /// 📓️ Compares under exclusive engine ownership, then submits one forced-Fsync event.
    pub(crate) async fn submit(&mut self, engine: &mut ArtifactEngine, control: &mut db_wal_log::WalCursorControl, now_ms: u64) -> Result<MemberCommitDecision, DbError> {
        if self.phase != MemberCommitPhase::Ready { return Err(DbError::Closed) }
        let current = engine.checkpoint_publication_snapshot().await;
        let Some(db_wal_log::WalRecord::Event(bytes)) = self.records.iter().next() else { return Err(DbError::Closed) };
        let mut reader = db_artifact_contract::MemberEventWalReader::new(bytes);
        while !reader.advance(control)? {}
        let view = reader.view(db_io_core::DB_IO_MAX_READ_BYTES as usize).map_err(|_| DbError::Corrupt("invalid member WAL event".into()))?;
        if !view.parent.matches(self.capability.parent) || !view.parent.matches(&current) || view.identity != self.capability.identity { return Ok(MemberCommitDecision::Stale) }
        engine.wal.preflight_submit(&[], &self.records)?;
        self.phase = MemberCommitPhase::Uncertain;
        let wal = engine.storage.wal().await;
        let result = engine.wal.submit(&wal, &[], &self.records, DurabilityClass::Fsync, now_ms).await;
        drop(wal);
        let receipt = result?;
        if !receipt.committed { return Err(DbError::Internal("member WAL Fsync did not commit".into())) }
        self.phase = MemberCommitPhase::Committed;
        Ok(MemberCommitDecision::Committed { transaction_id: receipt.tx_id, segment_index: receipt.segment_index })
    }
    /// 🧹️ Retires one retained page or owner shell per explicit grant.
    pub(crate) fn close_step(&mut self, control: &mut db_wal_log::WalCursorControl) -> Result<bool, DbError> {
        control.grant()?;
        self.records.close_step()
    }
}
