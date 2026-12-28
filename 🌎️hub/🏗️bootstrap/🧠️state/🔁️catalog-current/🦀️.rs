//! 🔁️ Custody of the protected Hub catalog between HTTP admission and a durable write.

use std::{sync::Arc, time::Duration};
use tokio::sync::{watch, OwnedRwLockReadGuard, OwnedRwLockWriteGuard, RwLock};

use super::{DocumentOpenPlanLedgerV1, HubCatalogGenerationV1, SocketGrantLedgerV1};

const FENCE_WAIT: Duration = Duration::from_secs(2);

struct Ownership {
    current: watch::Sender<Arc<HubCatalogGenerationV1>>,
    publication: Arc<RwLock<()>>,
}

/// 📖️ Shares access to the current complete generation without giving requests publication authority.
#[derive(Clone)]
pub struct HubCatalogCurrentV1(Arc<Ownership>);

/// 🛡️ Keeps the generation current until the protected durable operation has completed.
pub struct HubCatalogReadLeaseV1 {
    _guard: OwnedRwLockReadGuard<()>,
}

/// 🔐️ The owner retained by the trusted generation publisher, separate from request state.
pub struct HubCatalogPublisherV1(Arc<Ownership>);

/// 📤️ The exclusive, already revalidated right to publish one prepared generation.
pub struct HubCatalogWriteLeaseV1 {
    owner: Arc<Ownership>,
    _guard: OwnedRwLockWriteGuard<()>,
}

impl HubCatalogCurrentV1 {
    /// 🧷️ Binds an initial snapshot and separates its reader from the only publisher.
    pub fn bind(generation: Arc<HubCatalogGenerationV1>) -> (Self, HubCatalogPublisherV1) {
        let (current, _) = watch::channel(generation);
        let owner = Arc::new(Ownership { current, publication: Arc::new(RwLock::new(())) });
        (Self(owner.clone()), HubCatalogPublisherV1(owner))
    }

    /// 📸️ Captures one complete generation for a fresh request.
    pub fn snapshot(&self) -> Arc<HubCatalogGenerationV1> {
        Arc::clone(&*self.0.current.borrow())
    }

    /// 🪪️ Checks the exact retained owner, including when a later publication repeats a generation ID.
    pub fn owns(&self, expected: &Arc<HubCatalogGenerationV1>) -> bool {
        Arc::ptr_eq(&*self.0.current.borrow(), expected)
    }

    /// 🚪️ Waits for the captured catalog to be replaced, including replacement before subscription.
    pub async fn changed_from(&self, expected: &Arc<HubCatalogGenerationV1>) {
        let mut current = self.0.current.subscribe();
        let _ = current.wait_for(|generation| !Arc::ptr_eq(generation, expected)).await;
    }

    /// ⚡️ Pins an exact current owner for a synchronous callback without waiting on publication.
    pub fn try_retain(&self, expected: &Arc<HubCatalogGenerationV1>) -> Option<HubCatalogReadLeaseV1> {
        let guard = self.0.publication.clone().try_read_owned().ok()?;
        self.owns(expected).then_some(HubCatalogReadLeaseV1 { _guard: guard })
    }

    /// 🗝️ Pins the expected owner across a protected commit with a bounded wait.
    pub async fn retain(&self, expected: &Arc<HubCatalogGenerationV1>) -> Option<HubCatalogReadLeaseV1> {
        let guard = tokio::time::timeout(FENCE_WAIT, self.0.publication.clone().read_owned()).await.ok()?;
        self.owns(expected).then_some(HubCatalogReadLeaseV1 { _guard: guard })
    }
}

impl HubCatalogPublisherV1 {
    /// 🧱️ Claims the write side after the trusted filesystem publication fence.
    pub async fn claim(&self, expected: &Arc<HubCatalogGenerationV1>) -> Option<HubCatalogWriteLeaseV1> {
        let guard = tokio::time::timeout(FENCE_WAIT, self.0.publication.clone().write_owned()).await.ok()?;
        Arc::ptr_eq(&*self.0.current.borrow(), expected).then_some(HubCatalogWriteLeaseV1 { owner: self.0.clone(), _guard: guard })
    }
}

impl HubCatalogWriteLeaseV1 {
    /// 🔃️ Publishes a fully prepared generation in one step and releases the write fence.
    pub fn publish(self, generation: Arc<HubCatalogGenerationV1>, plans: &DocumentOpenPlanLedgerV1, grants: &SocketGrantLedgerV1) {
        let Self { owner, _guard: guard } = self;
        plans.retire_catalog();
        grants.retire_document_plans();
        let previous = owner.current.send_replace(generation);
        drop(guard);
        drop(previous);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{future::{Future, poll_fn}, task::Poll};

    #[tokio::test]
    async fn catalog_replacement_waits_for_writes_and_retires_exact_owner() {
        let first = Arc::new(HubCatalogGenerationV1::default());
        let (current, publisher) = HubCatalogCurrentV1::bind(first.clone());
        let held = current.retain(&first).await.expect("first owner can publish");
        let mut writer = Box::pin(publisher.claim(&first));
        assert!(poll_fn(|context| Poll::Ready(writer.as_mut().poll(context).is_pending())).await);
        assert!(Arc::ptr_eq(&current.snapshot(), &first));
        drop(held);

        let replacement = Arc::new((*first).clone());
        let plans = DocumentOpenPlanLedgerV1::default();
        let grants = SocketGrantLedgerV1::default();
        let publication = writer.await.expect("writer follows existing durable operation");
        assert!(current.try_retain(&first).is_none());
        publication.publish(replacement.clone(), &plans, &grants);
        tokio::time::timeout(Duration::from_millis(100), current.changed_from(&first)).await.expect("late subscriber sees the replacement");
        assert!(current.retain(&first).await.is_none());
        assert!(publisher.claim(&first).await.is_none());
        assert!(current.retain(&replacement).await.is_some());
        assert!(current.try_retain(&replacement).is_some());
        assert!(Arc::ptr_eq(&current.snapshot(), &replacement));
    }
}
