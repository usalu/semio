//! 🎭️ The modes of the editor: Zones, Balance and Systems, each with its own window tree per device class; the layout and fixture laws live in the handcrafted suite.

pub use semio_s_artifact_norm_din18599_editor::*;

use semio_s_artifact_norm_din18599_editor::handcrafted;

#[test]
fn the_editor_has_exactly_the_three_handcrafted_modes_and_starts_in_zones() {
    let workspace = handcrafted::workspace(true);
    assert_eq!(workspace.modes.iter().map(|mode| mode.id).collect::<Vec<_>>(), vec![handcrafted::MODE_ZONES, handcrafted::MODE_BALANCE, handcrafted::MODE_SYSTEMS]);
    assert_eq!(workspace.default_mode_id(), handcrafted::MODE_ZONES);
}

#[test]
fn the_default_layout_is_the_zones_desktop_tree_with_its_signature_window() {
    let json = serde_json::to_string(&handcrafted::workspace(true).default_layout()).expect("layout json");
    for role in [handcrafted::ZONE_TREE, "viewport", "properties", "checks"] {
        assert!(json.contains(&handcrafted::workspace(true).window_id(role)), "the default layout references {role}: {json}");
    }
    assert!(!json.contains(&handcrafted::workspace(true).window_id(handcrafted::MONTHLY_BALANCE)), "the balance window belongs to the balance mode");
}
