//! 🕰️ Unit tests of time-travel-panel; the work package moves the tests of its sources here.

use crate::command_history_panel_lift::ui_history_panel;
use semio_framework::ViewModel;
use semio_plugin_decl_views::history_view::{HistoryCommandFilter, HistoryView};
use semio_ui_contract::{BuiltNode, Component};
use semio_ui_locale::{Locale, Terminology};

/// ⏮️ LAW (2026-11-29): the declared `checkoutCheckpoint` verb keeps a user surface: a History panel Actions row right after Commit Checkpoint, named in English and German, disabled until the document holds a committed checkpoint and for a viewer, enabled once it does.
#[test]
fn the_history_panel_offers_checkout_checkpoint_once_a_checkpoint_exists() {
    let history = |checkpoint: Option<&str>| HistoryView { columns: Vec::new(), can_undo: true, can_redo: false, active_alternative_id: None, alternatives: Vec::new(), current_checkpoint_id: checkpoint.map(str::to_string), commands: Vec::new(), command_filter: HistoryCommandFilter::All };
    let panel = |checkpoint: Option<&str>, locale: Locale, read_only: bool| -> BuiltNode {
        semio_framework_async::poll::resolve_ready(ui_history_panel(&history(checkpoint), None, None, &Default::default(), "ctrl", locale, read_only, false, &ViewModel::new(locale, Terminology::Native))).expect("history panel assembles")
    };
    let row = |panel: &BuiltNode| {
        let position = panel.children[0].children.iter().position(|item| item.key.as_str() == "framework.history.checkoutCheckpoint").expect("the Actions section lists Checkout Checkpoint");
        let item = &panel.children[0].children[position];
        let Component::TreeItem(props) = &item.component else { panic!("expected a TreeItem") };
        (position, props.label.0.to_string(), item.disabled)
    };
    assert_eq!(row(&panel(None, Locale::En, false)), (3, "Checkout Checkpoint".to_string(), true), "named and placed after Commit Checkpoint, disabled until a checkpoint exists");
    assert_eq!(row(&panel(Some("c1"), Locale::En, false)), (3, "Checkout Checkpoint".to_string(), false));
    assert_eq!(row(&panel(Some("c1"), Locale::De, false)), (3, "Checkpoint auschecken".to_string(), false));
    assert!(row(&panel(Some("c1"), Locale::En, true)).2, "a viewer never checks out through the panel");
}

/// 🧮️ Fixed session controls consume the same surface budget as windowed history rows.
#[test]
fn history_fixed_chrome_is_charged_before_requested_windows() {
    use crate::command_history_panel_lift::debit_fixed;
    use semio_plugin_window_kits_rich::tree_kit::TreeWindows;
    use semio_ui_contract::{TREE_WINDOW_BODY_NODE_BUDGET, TREE_WINDOW_FIXED_NODE_HEADROOM};

    let windows = TreeWindows::unhosted();
    debit_fixed(&windows, TREE_WINDOW_FIXED_NODE_HEADROOM + 7).expect("fixed controls fit");
    assert_eq!(windows.nodes_remaining(), TREE_WINDOW_BODY_NODE_BUDGET - 7);
}
