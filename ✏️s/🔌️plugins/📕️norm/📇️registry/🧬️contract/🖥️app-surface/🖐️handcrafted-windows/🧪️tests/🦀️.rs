//! 🧪️ Unit tests of the standard windows; the oracle is the id scheme `norm-<norm>-<role>` and `norm.<norm>.<play|view>.<role>` written out by hand.

use super::*;

fn windows() -> StandardWindows {
    StandardWindows::new("en0000", [("members", "Members", "Bauteile"), ("loads", "Loads", "Lasten")])
}

#[test]
fn ids_and_body_keys_follow_the_norm_scheme() {
    let windows = windows();
    assert_eq!(windows.window_id(StandardWindow::Checks), "norm-en0000-checks");
    assert_eq!(windows.window_id(StandardWindow::Outliner), "norm-en0000-outliner");
    assert_eq!(windows.window_id(StandardWindow::Properties), "norm-en0000-properties");
    assert_eq!(windows.body_key(StandardWindow::Checks, false), "norm.en0000.play.checks");
    assert_eq!(windows.body_key(StandardWindow::Checks, true), "norm.en0000.view.checks");
    assert_eq!(windows.interaction_domain(), "norm.en0000");
}

#[test]
fn a_body_key_resolves_to_its_window_only_on_its_surface() {
    let windows = windows();
    assert_eq!(windows.window_of_body("norm.en0000.play.outliner", false), Some(StandardWindow::Outliner));
    assert_eq!(windows.window_of_body("norm.en0000.play.outliner", true), None);
    assert_eq!(windows.window_of_body("norm.en0000.view.checks", true), Some(StandardWindow::Checks));
    assert_eq!(windows.window_of_body("norm.en0000.play.viewport", false), None);
}

#[test]
fn the_editor_declares_three_windows_and_the_picking_ones_are_selectable() {
    let windows = windows();
    let kinds = windows.editor_definitions();
    assert_eq!(kinds.iter().map(|kind| kind.id.as_str()).collect::<Vec<_>>(), ["norm-en0000-outliner", "norm-en0000-properties", "norm-en0000-checks"]);
    assert_eq!(kinds.iter().map(|kind| !kind.interactions.is_empty()).collect::<Vec<_>>(), [true, false, true]);
    assert!(windows.definition(StandardWindow::Checks, true).interactions.is_empty());
}

#[test]
fn the_outliner_lists_the_entity_kinds_in_the_order_given() {
    assert_eq!(windows().collections().iter().map(|collection| (collection.path, collection.label_de)).collect::<Vec<_>>(), [("members", "Bauteile"), ("loads", "Lasten")]);
}
