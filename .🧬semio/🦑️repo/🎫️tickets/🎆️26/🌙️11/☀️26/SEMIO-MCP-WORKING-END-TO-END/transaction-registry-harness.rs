#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🗂️transaction-registry.rs"]
mod registry;

use registry::{RetainedTransaction, TransactionKey, TransactionRegistry};

#[derive(Debug)]
struct Owner(bool);
impl RetainedTransaction for Owner {
    fn matches_key(&self, _: &TransactionKey) -> bool { true }
    fn is_terminal(&self) -> bool { self.0 }
}

fn key(transaction: &str) -> TransactionKey {
    TransactionKey { connection: 1, instance: 2, plugin: "plugin".into(), window: "window".into(), artifact: "artifact".into(), transaction: transaction.into() }
}

fn main() {
    let mut registry = TransactionRegistry::default();
    let first = key("first");
    registry.insert(first.clone(), Owner(false)).unwrap();
    assert!(registry.get_mut(&first).is_some());
    let mut wrong = first.clone(); wrong.window = "other".into();
    assert!(registry.get_mut(&wrong).is_none());
    assert!(registry.insert(wrong, Owner(false)).is_err());
    assert_eq!(registry.disconnect(1), 1);
    assert!(registry.get_mut(&first).is_none());
    assert!(registry.take_terminal(&first).is_none());
    assert_eq!(registry.closing_keys(), vec![first.clone()]);
    let owner = registry.checkout_closing(&first).unwrap();
    assert!(registry.checkout_closing(&first).is_none());
    assert!(registry.take_terminal(&first).is_none());
    registry.restore_closing(&first, owner, None).unwrap();
    registry.closing_mut(&first).unwrap().0 = true;
    assert!(registry.take_terminal(&first).is_some());
    let old = key("old");
    let mut current = key("current"); current.connection = 2;
    registry.insert(old.clone(), Owner(false)).unwrap();
    registry.insert(current.clone(), Owner(false)).unwrap();
    assert_eq!(registry.disconnect_except(Some(2)), 1);
    assert!(registry.closing_mut(&old).is_some());
    assert!(registry.get_mut(&current).is_some());
    registry.closing_mut(&old).unwrap().0 = true;
    registry.get_mut(&current).unwrap().0 = true;
    assert!(registry.take_terminal(&old).is_some());
    assert!(registry.take_terminal(&current).is_some());
    let failed = key("failed");
    registry.insert(failed.clone(), Owner(false)).unwrap();
    registry.disconnect(1);
    let owner = registry.checkout_closing(&failed).unwrap();
    registry.restore_closing(&failed, owner, Some("uncertain".into())).unwrap();
    assert_eq!(registry.cleanup_error(&failed), Some("uncertain"));
    assert!(registry.checkout_closing(&failed).is_none());
    registry.closing_mut(&failed).unwrap().0 = true;
    assert!(registry.take_terminal(&failed).is_some());
    for index in 0..16 { registry.insert(key(&index.to_string()), Owner(false)).unwrap(); }
    assert!(registry.insert(key("overflow"), Owner(false)).is_err());
}
