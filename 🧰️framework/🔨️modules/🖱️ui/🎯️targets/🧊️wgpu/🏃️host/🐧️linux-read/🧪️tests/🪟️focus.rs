use super::*;

#[test]
fn neutral_focus_sequence_invalidates_every_previous_lease() {
    let fixture = include_str!("🪟️focus.json");
    let window: u32 = fixture.split_once("\"window\": ").unwrap().1.split(',').next().unwrap().trim().parse().unwrap();
    let mut owner = X11FocusOwner::new(window).unwrap(); let reader = owner.reader(); let mut previous = None;
    for row in fixture.split('{').skip(2) {
        let focused = row.split_once("\"focused\": ").unwrap().1.trim_start().starts_with("true");
        let available = row.split_once("\"available\": ").unwrap().1.trim_start().starts_with("true");
        owner.set_focused(focused);
        assert_eq!(reader.lease().is_some(), available);
        if let Some(old) = previous { assert!(!reader.matches(old)); }
        if let Some(lease) = reader.lease() { assert_eq!(lease.window(), window); assert!(reader.matches(lease)); previous = Some(lease); }
    }
    drop(owner); assert!(reader.lease().is_none());
}

#[test]
fn same_xid_in_another_owner_cannot_revalidate_old_focus() {
    let mut first = X11FocusOwner::new(73).unwrap(); let reader = first.reader(); first.set_focused(true); let old = reader.lease().unwrap();
    drop(first); let mut second = X11FocusOwner::new(73).unwrap(); let next = second.reader(); second.set_focused(true);
    assert!(!reader.matches(old)); assert!(!next.matches(old)); assert_ne!(next.lease().unwrap(), old);
    drop(second); assert!(next.lease().is_none());
}

#[test]
fn zero_is_not_an_x11_window() { assert!(X11FocusOwner::new(0).is_none()); }
