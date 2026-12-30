//! 🧪️ Three faults set one owner aside once; a clean step between forgets the count.
use super::*;

#[test]
fn an_owner_is_set_aside_once_on_its_third_consecutive_fault() {
    let mut strikes = CleanupStrikes::new();
    let (owner, other) = ((1, 7), (1, 8));
    assert!(!strikes.struck(owner) && !strikes.struck(owner));
    strikes.cleaned(owner);
    assert_eq!([(); 4].map(|()| strikes.struck(owner)), [false, false, true, false]);
    assert!(strikes.set_aside(owner) && !strikes.set_aside(other));
    strikes.cleaned(owner);
    assert!(strikes.set_aside(owner));
}
