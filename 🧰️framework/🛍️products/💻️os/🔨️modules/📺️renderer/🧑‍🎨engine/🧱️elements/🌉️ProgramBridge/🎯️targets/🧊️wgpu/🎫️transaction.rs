//! 🎫️ Retained ownership for a native gateway transaction.

use super::{ProgramBridgeEntry, TransactionPhase, TransactionTurn};
use crate::protocol::AppFrame;

const MAX_ID_BYTES: usize = 512;
const MAX_OPS: usize = 1024;
const MAX_BYTES: usize = 1_048_576;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase { New, Attempted, Prepared, Committing, Finished }

/// 🔐️ Keeps the program and exact instance that admitted the transaction through its terminal call.
pub struct GatewayTransaction {
    program: ProgramBridgeEntry,
    instance: u32,
    artifact: String,
    txn: String,
    phase: Phase,
    revision: Option<u64>,
}

fn valid_id(id: &str) -> bool { !id.is_empty() && id.len() <= MAX_ID_BYTES }

fn valid_plan(ops: &[Vec<u8>], origin: &[u8]) -> bool {
    ops.len() <= MAX_OPS && ops.iter().try_fold(origin.len(), |sum, op| sum.checked_add(op.len())).is_some_and(|size| size <= MAX_BYTES)
}

impl GatewayTransaction {
    /// 🏁️ Whether the original transaction reached an acknowledged terminal outcome.
    pub fn is_finished(&self) -> bool { self.phase == Phase::Finished }

    /// ↩️ Whether the retained owner may submit a rollback.
    pub fn can_rollback(&self) -> bool { matches!(self.phase, Phase::Attempted | Phase::Prepared) }

    /// 🎯️ Whether this transaction belongs to exactly this live document owner.
    pub fn matches_owner(&self, plugin: &str, instance: u32, artifact: &str, txn: &str) -> bool {
        self.program.plugin_id == plugin && self.instance == instance && self.artifact == artifact && self.txn == txn
    }

    /// 🪹️ Finishes a transaction that never reached the guest.
    pub fn close_unadmitted(&mut self) -> bool {
        let unadmitted = self.phase == Phase::New;
        if unadmitted { self.phase = Phase::Finished; }
        unadmitted
    }

    /// 🪪️ Creates one owner with bounded identity, without admitting anything to the guest.
    pub fn new(program: ProgramBridgeEntry, instance: u32, artifact: String, txn: String) -> Result<Self, String> {
        if !valid_id(&artifact) || !valid_id(&txn) { return Err("invalid transaction ownership".into()); }
        Ok(Self { program, instance, artifact, txn, phase: Phase::New, revision: None })
    }

    async fn check_owner(&self) -> Result<u64, String> {
        let identity = self.program.read_app_document_identity(self.instance).await.map_err(|error| error.to_string())?;
        if identity.app_instance_id != self.instance || identity.parent_document_id.as_deref() != Some(self.artifact.as_str()) { return Err("transaction owner changed".into()); }
        Ok(identity.base_revision)
    }

    /// 🤝️ Admits bounded planned operations and preserves the guest's complete prepared response.
    pub async fn prepare(&mut self, ops: Vec<Vec<u8>>, origin: Vec<u8>) -> Result<TransactionTurn, String> {
        if self.phase != Phase::New || !valid_plan(&ops, &origin) { return Err("transaction cannot be prepared".into()); }
        self.revision = Some(self.check_owner().await?);
        self.phase = Phase::Attempted;
        let turn = self.program.transaction_turn(self.instance, &self.txn, TransactionPhase::Prepare, ops, origin, Vec::new()).await.map_err(|error| error.to_string())?;
        if let Ok(index) = &turn.terminal { if let AppFrame::TransactionPrepared { foreign, rejection, .. } = &turn.outcome.frames[*index] { if foreign.is_empty() && rejection.is_empty() { self.phase = Phase::Prepared; } } }
        Ok(turn)
    }

    /// ✅️ Commits only the retained prepared owner and preserves its typed result.
    pub async fn commit(&mut self) -> Result<TransactionTurn, String> {
        if self.phase != Phase::Prepared { return Err("transaction is not prepared".into()); }
        if Some(self.check_owner().await?) != self.revision { return Err("transaction revision changed".into()); }
        self.phase = Phase::Committing;
        let turn = self.program.transaction_turn(self.instance, &self.txn, TransactionPhase::Commit, Vec::new(), Vec::new(), Vec::new()).await.map_err(|error| error.to_string())?;
        if let Ok(index) = &turn.terminal { match &turn.outcome.frames[*index] { AppFrame::TransactionCommitted { .. } => self.phase = Phase::Finished, AppFrame::Error { .. } => self.phase = Phase::Attempted, _ => {} } }
        Ok(turn)
    }

    /// ↩️ Closes a retained attempted or prepared transaction on the same document.
    pub async fn rollback(&mut self) -> Result<TransactionTurn, String> {
        if !matches!(self.phase, Phase::Attempted | Phase::Prepared) { return Err("transaction cannot be rolled back".into()); }
        self.check_owner().await?;
        let turn = self.program.transaction_turn(self.instance, &self.txn, TransactionPhase::Rollback, Vec::new(), Vec::new(), Vec::new()).await.map_err(|error| error.to_string())?;
        if let Ok(index) = &turn.terminal { if matches!(&turn.outcome.frames[*index], AppFrame::TransactionRolledBack { .. }) { self.phase = Phase::Finished; } }
        Ok(turn)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn portable_plan_bounds() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("transaction-cases.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let count = case["count"].as_u64().unwrap() as usize;
            let size = case["size"].as_u64().unwrap() as usize;
            let origin = case["origin"].as_u64().unwrap() as usize;
            assert_eq!(super::valid_plan(&vec![vec![0; size]; count], &vec![0; origin]), case["accepted"].as_bool().unwrap());
        }
    }
}
