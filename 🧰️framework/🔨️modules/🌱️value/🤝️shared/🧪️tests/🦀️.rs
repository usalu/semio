//! 🧪️ Sharing, copy on write and unchanged persisted forms.
use super::*;

#[derive(Clone, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned)]
struct Node {
    name: u64,
    children: SharedList<Node>,
}

fn leaf(name: u64) -> Node { Node { name, children: SharedList::new() } }
fn tree() -> SharedList<Node> { [Node { name: 1, children: [leaf(2), leaf(3)].into_iter().collect() }, leaf(4)].into_iter().collect() }

#[test]
fn a_clone_shares_every_row_and_an_edit_copies_only_the_way_down() {
    let original = tree();
    let mut edited = original.clone();
    assert!((0..original.len()).all(|at| edited.row(at).unwrap().same(original.row(at).unwrap())));
    edited.get_mut(0).unwrap().children.get_mut(1).unwrap().name = 30;
    assert_eq!(original.get(0).unwrap().children.get(1).unwrap().name, 3, "the other holder sees no edit");
    assert!(!edited.row(0).unwrap().same(original.row(0).unwrap()), "the group on the way is copied");
    assert!(edited.row(1).unwrap().same(original.row(1).unwrap()), "a sibling of the group stays shared");
    assert!(edited.get(0).unwrap().children.row(0).unwrap().same(original.get(0).unwrap().children.row(0).unwrap()), "a sibling inside the group stays shared");
}

#[test]
fn equality_looks_at_the_handle_first_and_then_at_the_value() {
    let shared = Shared::new(f64::NAN);
    assert!(shared == shared.clone(), "the same handle is equal without reading");
    assert!(Shared::new(f64::NAN) != Shared::new(f64::NAN));
    assert_eq!(Shared::new(7), Shared::new(7));
}

#[test]
fn a_shared_list_has_the_value_form_of_a_paged_list() {
    let shared: SharedList<u64> = [3, 5, 8].into_iter().collect();
    let plain: PagedList<u64, { usize::MAX }> = [3, 5, 8].into_iter().collect();
    assert_eq!(ToValue::to_value(&shared), ToValue::to_value(&plain));
    assert_eq!(<SharedList<u64> as FromValue>::from_value(ToValue::to_value(&plain)).unwrap(), shared);
}

#[test]
fn a_quote_over_one_holder_of_a_shared_value_releases_nothing() {
    let value = Shared::new(9u64);
    let other = value.clone();
    assert_eq!(value.retirement_cold_bytes(), Some(0));
    drop(other);
    assert!(value.retirement_cold_bytes().is_some_and(|bytes| bytes > 0));
}

#[test]
fn a_shared_value_is_counted_once_and_subtracted_after_its_last_holder() {
    let mut ledger = Ledger::new();
    let first = Shared::new(5u64);
    let second = first.clone();
    assert!(ledger.enter(&first, |_| 8));
    assert!(!ledger.enter(&second, |_| 8));
    assert_eq!(ledger.bytes(), 8);
    drop(first);
    ledger.settle(usize::MAX);
    assert_eq!(ledger.bytes(), 8, "another holder keeps it counted");
    drop(second);
    ledger.settle(usize::MAX);
    assert_eq!(ledger.bytes(), 0);
}
