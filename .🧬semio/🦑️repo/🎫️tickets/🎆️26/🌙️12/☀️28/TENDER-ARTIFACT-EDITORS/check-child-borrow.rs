#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🪆️child/🔎️borrow/🦀️.rs"]
mod borrowed_owner;

#[test]
fn actual_source_borrows_without_cloning() {
    use std::{any::Any, sync::Arc};
    let value = Arc::new(42u64);
    let address = Arc::as_ptr(&value);
    let owner: Arc<dyn Any + Send + Sync> = value;
    assert!(borrowed_owner::local_owner_ref::<u64>(None).is_none());
    assert!(borrowed_owner::local_owner_ref::<String>(Some(&owner)).is_none());
    assert_eq!(borrowed_owner::local_owner_ref::<u64>(Some(&owner)).unwrap() as *const u64, address);
    assert_eq!(Arc::strong_count(&owner), 1);
}
