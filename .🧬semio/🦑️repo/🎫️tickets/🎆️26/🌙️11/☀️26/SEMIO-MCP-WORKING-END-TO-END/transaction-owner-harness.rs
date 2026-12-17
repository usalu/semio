#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🗂️transaction-registry.rs"]
mod transaction_registry;
#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/📥️transaction-owner.rs"]
mod transaction_owner;

pub struct TransactionTurn;
mod gateway_transaction {
    use super::TransactionTurn;
    pub struct GatewayTransaction { pub finished: bool, pub admitted: bool }
    impl GatewayTransaction {
        pub fn matches_owner(&self, plugin: &str, instance: u32, artifact: &str, txn: &str) -> bool { plugin == "plugin" && instance == 2 && artifact == "artifact" && txn == "txn" }
        pub fn is_finished(&self) -> bool { self.finished }
        pub fn can_rollback(&self) -> bool { self.admitted && !self.finished }
        pub fn close_unadmitted(&mut self) -> bool { if self.admitted { false } else { self.finished = true; true } }
        pub async fn prepare(&mut self, _: Vec<Vec<u8>>, _: Vec<u8>) -> Result<TransactionTurn, String> { self.admitted = true; Ok(TransactionTurn) }
        pub async fn commit(&mut self) -> Result<TransactionTurn, String> { self.finished = true; Ok(TransactionTurn) }
        pub async fn rollback(&mut self) -> Result<TransactionTurn, String> { self.finished = true; Ok(TransactionTurn) }
    }
}

fn ready<F: std::future::Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    match future.as_mut().poll(&mut context) { std::task::Poll::Ready(value) => value, std::task::Poll::Pending => panic!("fixture unexpectedly pending") }
}

fn main() {
    use transaction_registry::{RetainedTransaction, TransactionKey};
    let key = TransactionKey { connection: 1, instance: 2, plugin: "plugin".into(), window: "window".into(), artifact: "artifact".into(), transaction: "txn".into() };
    let owner = transaction_owner::GatewayTransactionOwner::new(key.clone(), gateway_transaction::GatewayTransaction { finished: false, admitted: true }).ok().unwrap();
    let mut wrong = key.clone(); wrong.window = "other".into();
    assert!(owner.matches_key(&key));
    assert!(!owner.matches_key(&wrong));
    let mut registry = transaction_registry::TransactionRegistry::default();
    let returned = registry.insert(wrong, owner).err().unwrap();
    let mut owner = returned;
    assert!(owner.can_rollback());
    ready(owner.rollback()).unwrap();
    assert!(owner.pending().is_some());
    assert!(!owner.is_terminal());
    assert!(!owner.can_rollback());
    assert!(ready(owner.rollback()).is_err());
    registry.insert(key.clone(), owner).ok().unwrap();
    assert_eq!(registry.disconnect(1), 1);
    assert!(registry.take_terminal(&key).is_none());
    assert!(registry.closing_mut(&key).unwrap().pending().is_some());
    let mut cleanup = transaction_registry::TransactionRegistry::default();
    let prepared = transaction_owner::GatewayTransactionOwner::new(key.clone(), gateway_transaction::GatewayTransaction { finished: false, admitted: true }).ok().unwrap();
    cleanup.insert(key.clone(), prepared).ok().unwrap();
    cleanup.disconnect(1);
    let mut detached = cleanup.checkout_closing(&key).unwrap();
    let mut other_key = key.clone(); other_key.window = "other".into();
    let wrong_owner = transaction_owner::GatewayTransactionOwner::new(other_key, gateway_transaction::GatewayTransaction { finished: false, admitted: true }).ok().unwrap();
    assert!(cleanup.restore_closing(&key, wrong_owner, None).is_err());
    ready(detached.rollback()).unwrap();
    cleanup.restore_closing(&key, detached, None).ok().unwrap();
    assert!(cleanup.take_terminal(&key).is_none());
    assert!(cleanup.closing_mut(&key).unwrap().pending().is_some());
    let interrupted = transaction_owner::GatewayTransactionOwner::new(key.clone(), gateway_transaction::GatewayTransaction { finished: false, admitted: true }).ok().unwrap();
    let cell: transaction_owner::GatewayCleanupCell = Default::default();
    drop(interrupted.begin_cleanup(cell.clone()));
    let (returned, error) = cell.lock().unwrap().take().unwrap();
    assert!(returned.can_rollback());
    assert_eq!(error.as_deref(), Some("transaction cleanup was interrupted"));
    let complete = transaction_owner::GatewayTransactionOwner::new(key.clone(), gateway_transaction::GatewayTransaction { finished: false, admitted: true }).ok().unwrap();
    ready(complete.begin_cleanup(cell.clone()).run());
    let (returned, error) = cell.lock().unwrap().take().unwrap();
    assert!(error.is_none());
    assert!(returned.pending().is_some());
    let mut unadmitted = transaction_owner::GatewayTransactionOwner::new(key, gateway_transaction::GatewayTransaction { finished: false, admitted: false }).ok().unwrap();
    assert!(unadmitted.close_unadmitted());
    assert!(unadmitted.is_terminal());
}
