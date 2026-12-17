//! 📥️ Retains each transaction turn until the renderer has a settlement receipt.

use super::{gateway_transaction::GatewayTransaction, transaction_registry::{RetainedTransaction, TransactionKey}, TransactionTurn};

/// 📬️ Retains a detached cleanup owner and its fault until the shell reclaims both.
pub type GatewayCleanupCell = std::sync::Arc<std::sync::Mutex<Option<(GatewayTransactionOwner, Option<String>)>>>;

/// 🛟️ Returns the checked-out owner even if the detached cleanup future is cancelled.
pub struct GatewayCleanupGuard {
    owner: Option<GatewayTransactionOwner>,
    completion: GatewayCleanupCell,
}

impl GatewayCleanupGuard {
    /// ↩️ Drives one rollback and returns its retained owner and result to the shell.
    pub async fn run(mut self) {
        let error = self.owner.as_mut().expect("cleanup owner").rollback().await.err();
        self.finish(error);
    }

    fn finish(&mut self, error: Option<String>) {
        if let Some(owner) = self.owner.take() {
            let mut slot = self.completion.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            assert!(slot.is_none(), "cleanup completion already occupied");
            *slot = Some((owner, error));
        }
    }
}

impl Drop for GatewayCleanupGuard {
    fn drop(&mut self) { self.finish(Some("transaction cleanup was interrupted".into())); }
}

/// 🧺️ One exact transaction and its unconsumed renderer turn.
pub struct GatewayTransactionOwner {
    key: TransactionKey,
    transaction: GatewayTransaction,
    pending: Option<TransactionTurn>,
}

impl GatewayTransactionOwner {
    /// 🌱️ Starts ownership before any guest operation is admitted.
    pub fn new(key: TransactionKey, transaction: GatewayTransaction) -> Result<Self, GatewayTransaction> {
        if !key.valid() || !transaction.matches_owner(&key.plugin, key.instance, &key.artifact, &key.transaction) { return Err(transaction); }
        Ok(Self { key, transaction, pending: None })
    }

    /// 👁️ Observes the complete turn while its renderer settlement is outstanding.
    pub fn pending(&self) -> Option<&TransactionTurn> { self.pending.as_ref() }

    /// ↩️ Whether rollback can start without bypassing a pending renderer turn.
    pub fn can_rollback(&self) -> bool { self.pending.is_none() && self.transaction.can_rollback() }

    /// 🪹️ Closes an owner only when no guest transaction was admitted.
    pub fn close_unadmitted(&mut self) -> bool { self.pending.is_none() && self.transaction.close_unadmitted() }

    /// 🛟️ Transfers cleanup to a guard that returns ownership on completion or interruption.
    pub fn begin_cleanup(self, completion: GatewayCleanupCell) -> GatewayCleanupGuard {
        GatewayCleanupGuard { owner: Some(self), completion }
    }

    /// 🤝️ Retains the complete prepared turn instead of acknowledging it early.
    pub async fn prepare(&mut self, ops: Vec<Vec<u8>>, origin: Vec<u8>) -> Result<(), String> {
        if self.pending.is_some() { return Err("transaction turn awaits renderer settlement".into()); }
        self.pending = Some(self.transaction.prepare(ops, origin).await?);
        Ok(())
    }

    /// ✅️ Retains the complete committed turn until the renderer has settled it.
    pub async fn commit(&mut self) -> Result<(), String> {
        if self.pending.is_some() { return Err("transaction turn awaits renderer settlement".into()); }
        self.pending = Some(self.transaction.commit().await?);
        Ok(())
    }

    /// ↩️ Retains the complete rollback acknowledgement and its renderer effects.
    pub async fn rollback(&mut self) -> Result<(), String> {
        if self.pending.is_some() { return Err("transaction turn awaits renderer settlement".into()); }
        self.pending = Some(self.transaction.rollback().await?);
        Ok(())
    }
}

impl RetainedTransaction for GatewayTransactionOwner {
    fn matches_key(&self, key: &TransactionKey) -> bool { &self.key == key }
    fn is_terminal(&self) -> bool { self.transaction.is_finished() && self.pending.is_none() }
}
