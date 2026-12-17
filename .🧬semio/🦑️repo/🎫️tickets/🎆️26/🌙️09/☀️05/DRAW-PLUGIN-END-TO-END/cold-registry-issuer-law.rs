use crate::requests::ActivationLease;
use std::rc::Rc;
use std::sync::Arc;
struct Seal;
struct Issuer { seal: Arc<Seal>, activation: ActivationLease, operation: u64 }
struct Installed { seal: Arc<Seal>, activation: ActivationLease, operation: u64 }
struct Transfer<'a> { issuer: &'a Issuer }
impl Issuer {
    fn new(resident: ActivationLease, operation: u64) -> Self {
        Self { seal: Arc::new(Seal), activation: resident, operation }
    }
    fn install(&self) -> Installed {
        Installed { seal: self.seal.clone(), activation: self.activation.clone(), operation: self.operation }
    }
}
struct Registry<T> { slot: Rc<T>, issuer: Issuer }
impl<T> Registry<T> {
    fn with_transfer<R>(&self, candidate: &Rc<T>, resident: &ActivationLease, apply: impl for<'a> FnOnce(Transfer<'a>) -> R) -> Option<R> {
        if !Rc::ptr_eq(&self.slot, candidate) || !self.issuer.activation.matches(resident) { return None; }
        Some(apply(Transfer { issuer: &self.issuer }))
    }
}
impl Installed {
    fn accepts(&self, transfer: &Transfer<'_>, resident: &ActivationLease, operation: u64) -> bool {
        Arc::ptr_eq(&self.seal, &transfer.issuer.seal) && self.activation.matches(resident)
            && transfer.issuer.activation.matches(resident) && self.operation == operation
            && transfer.issuer.operation == operation
    }
}
#[test]
fn cold_registry_issuer_exact_owner_law() {
    use std::sync::atomic::{AtomicBool, Ordering};
    struct Resident(AtomicBool);
    impl crate::requests::ActivationOwner for Resident {
        fn activation_is_live(&self) -> bool { self.0.load(Ordering::SeqCst) }
    }
    let resident = Arc::new(Resident(AtomicBool::new(true)));
    let other = Arc::new(Resident(AtomicBool::new(true)));
    let lease = ActivationLease::from_owner(&resident);
    let other_lease = ActivationLease::from_owner(&other);
    let slot = Rc::new(7_u64);
    let same_value = Rc::new(7_u64);
    let mut registry = Registry { slot: slot.clone(), issuer: Issuer::new(lease.clone(), 42) };
    let installed = registry.issuer.install();
    let forged = Registry { slot: slot.clone(), issuer: Issuer::new(lease.clone(), 42) };
    assert!(registry.with_transfer(&same_value, &lease, |_| ()).is_none());
    assert!(registry.with_transfer(&slot, &other_lease, |_| ()).is_none());
    registry.with_transfer(&slot, &lease, |transfer| {
        assert!(installed.accepts(&transfer, &lease, 42));
        assert!(!installed.accepts(&transfer, &lease, 43));
        assert!(!installed.accepts(&transfer, &other_lease, 42));
    }).unwrap();
    forged.with_transfer(&slot, &lease, |transfer| assert!(!installed.accepts(&transfer, &lease, 42))).unwrap();
    registry.slot = same_value.clone();
    assert!(registry.with_transfer(&slot, &lease, |_| ()).is_none());
    resident.0.store(false, Ordering::SeqCst);
    assert!(registry.with_transfer(&same_value, &lease, |_| ()).is_none());
}