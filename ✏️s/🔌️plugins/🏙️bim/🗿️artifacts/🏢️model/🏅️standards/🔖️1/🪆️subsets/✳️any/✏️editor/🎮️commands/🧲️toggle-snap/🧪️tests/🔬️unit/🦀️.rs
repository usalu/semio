//! 🧪️ Toggling a snap kind: the choice is kept in the app config, the mask follows it, and a second toggle forgets it.

use super::*;

#[test]
fn a_kind_is_switched_off_and_on_again_and_an_unknown_kind_changes_nothing() {
    let base = BimConfig::default();
    let off = toggled(&base, "face").expect("face is a snap kind");
    assert_eq!(off.entries(), vec![("snap.face".to_string(), "off".to_string())]);
    assert_eq!(snaps_off(&off.entries()), SnapKind::Face.bit());
    assert_eq!(toggled(&off, "face"), Some(base.clone()));
    assert_eq!(toggled(&base, "nothing"), None);
}
