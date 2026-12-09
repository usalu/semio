//! 🧪️ Unit tests of the handcrafted workspace kit; the oracle is the window tree walked by hand.

use super::*;
use semio_plugin::WindowLayoutNode;

fn workspace() -> Workspace {
    let mode = |id: &'static str| WorkspaceMode { id, en: "Mode", de: "Modus", icon: "box", signature: vec!["sig"], desktop: pane_row(vec![(1.0, pane_window("a")), (3.0, pane_column(vec![(1.0, pane_window("sig")), (1.0, pane_tabs(&["b", "c"]))]))]), tablet: pane_row(vec![(1.0, pane_window("sig")), (1.0, pane_tabs(&["a", "b"]))]), mobile: pane_tabs_active(&["a", "sig", "b"], "sig") };
    Workspace { variant: "en0000", modes: vec![mode("first"), mode("second")] }
}

fn windows_of(node: &WindowLayoutNode, out: &mut Vec<String>) {
    match node {
        WindowLayoutNode::Window { window_kind_id, .. } => out.push(window_kind_id.clone()),
        WindowLayoutNode::Stack { children, .. } | WindowLayoutNode::Split { children, .. } => children.iter().for_each(|child| windows_of(child, out)),
    }
}

#[test]
fn a_mode_lists_its_windows_once_in_desktop_order() {
    assert_eq!(workspace().modes[0].windows(), vec!["a", "sig", "b", "c"]);
}

#[test]
fn the_layout_of_a_device_holds_exactly_the_windows_of_its_pane() {
    let workspace = workspace();
    for (device, expected) in [(DeviceClass::Desktop, vec!["norm-en0000-a", "norm-en0000-sig", "norm-en0000-b", "norm-en0000-c"]), (DeviceClass::Tablet, vec!["norm-en0000-sig", "norm-en0000-a", "norm-en0000-b"]), (DeviceClass::Mobile, vec!["norm-en0000-a", "norm-en0000-sig", "norm-en0000-b"])] {
        let mut found = Vec::new();
        windows_of(&workspace.layout("first", device).expect("layout").root, &mut found);
        assert_eq!(found, expected, "{device:?}");
    }
}

#[test]
fn shares_are_normalised_and_the_mobile_tab_bar_opens_the_active_window() {
    let workspace = workspace();
    let WindowLayoutNode::Split { children, .. } = workspace.layout("first", DeviceClass::Desktop).expect("layout").root else { panic!("desktop is a split") };
    let sizes: Vec<Option<f64>> = children.iter().map(|child| match child { WindowLayoutNode::Split { size, .. } | WindowLayoutNode::Stack { size, .. } => *size, WindowLayoutNode::Window { .. } => None }).collect();
    assert_eq!(sizes, vec![Some(0.25), Some(0.75)]);
    let WindowLayoutNode::Stack { active_window_id, .. } = workspace.layout("first", DeviceClass::Mobile).expect("layout").root else { panic!("mobile is a tab stack") };
    assert_eq!(active_window_id.as_deref(), Some("norm-en0000-sig"));
}

#[test]
fn modes_bind_to_their_desktop_layout_and_every_device_has_a_named_layout() {
    let workspace = workspace();
    let modes = workspace.mode_definitions();
    assert_eq!(modes.iter().map(|mode| mode.layout_id.clone().unwrap_or_default()).collect::<Vec<_>>(), vec!["en0000-first-desktop", "en0000-second-desktop"]);
    assert_eq!(workspace.named_layouts().len(), 6);
    assert_eq!(workspace.default_mode_id(), "first");
}

#[test]
fn the_summary_is_compared_with_an_expected_fixture() {
    let workspace = workspace();
    let mut expected = workspace.summary();
    assert_eq!(workspace.disagreement(&expected), None);
    expected[1].signature.clear();
    assert!(workspace.disagreement(&expected).is_some_and(|text| text.contains("second")));
}

#[test]
fn a_registered_workspace_answers_the_layout_request_of_its_variant_only() {
    register_workspace(false, &workspace());
    let (id, _) = workspace_layout_choice("en0000", false, "first", DeviceClass::Mobile).expect("registered");
    assert_eq!(id, "en0000-first-mobile");
    assert!(workspace_layout_choice("en0000", true, "first", DeviceClass::Mobile).is_none());
    assert!(workspace_layout_choice("en0001", false, "first", DeviceClass::Mobile).is_none());
}

#[test]
fn the_layout_follows_the_active_mode_and_an_unknown_mode_keeps_the_default() {
    register_workspace(false, &workspace());
    let workspace = workspace();
    for device in DEVICES {
        for mode in ["first", "second"] {
            let (id, layout) = workspace_layout_choice("en0000", false, mode, device).expect("registered");
            assert_eq!((id.as_str(), Some(&layout)), (workspace.layout_id(mode, device).as_str(), workspace.layout(mode, device).as_ref()), "{mode} {device:?}");
        }
        for unknown in ["", "nonexistent"] {
            assert_eq!(workspace_layout_choice("en0000", false, unknown, device).map(|(id, _)| id), Some(workspace.layout_id("first", device)), "{unknown:?}");
        }
    }
    assert_ne!(workspace_layout_choice("en0000", false, "first", DeviceClass::Desktop).map(|(id, _)| id), workspace_layout_choice("en0000", false, "second", DeviceClass::Desktop).map(|(id, _)| id), "the layout id is stable per mode and device");
}

#[test]
fn the_registered_variant_is_found_from_an_app_id_and_a_window_id() {
    register_workspace(false, &workspace());
    assert_eq!(registered_workspace_variant("s.norm.en0000#editor"), Some("en0000"));
    assert_eq!(registered_workspace_variant("s.norm.nothing#editor"), None);
    assert_eq!(registered_workspace_variant_of_window("norm-en0000-sig"), Some("en0000"));
    assert_eq!(registered_workspace_variant_of_window("norm-en0009-sig"), None);
}

#[test]
fn the_block_helpers_drop_the_outliner_and_properties_from_the_viewer_and_collapse_single_panes() {
    use super::blocks::*;
    assert_eq!(tabs(true, &["properties", "outliner"]), None);
    assert_eq!(tabs(true, &["checks", "outliner"]), Some(pane_window("checks")));
    assert_eq!(tabs(false, &["checks", "outliner"]), Some(pane_tabs(&["checks", "outliner"])));
    assert_eq!(mobile(true, &["a", "properties", "b"], "b"), pane_tabs_active(&["a", "b"], "b"));
    assert_eq!(joined(true, vec![(1.0, None), (2.0, Some(pane_window("a")))]), pane_window("a"));
    assert_eq!(stacked(Vec::new()), None);
    assert_eq!(body_key("en0000", true, "x"), "norm.en0000.view.x");
    assert_eq!(paths("w1", "walls", &["h", "t"]), ["walls[id=w1].h", "walls[id=w1].t"]);
}

#[test]
fn a_mode_about_one_window_lays_out_the_tablet_and_phone_around_it() {
    let mode = WorkspaceMode::about(false, "m", "M", "M", "box", &["a"], "a", &["a", "b", "c"], pane_window("a"));
    assert_eq!(mode.tablet, pane_row(vec![(0.6, pane_window("a")), (0.4, pane_tabs(&["b", "c"]))]));
    assert_eq!(mode.mobile, pane_tabs_active(&["a", "b", "c"], "a"));
    assert_eq!(Workspace { variant: "en0000", modes: vec![mode] }.window_id("a"), "norm-en0000-a");
    let viewer = WorkspaceMode::about(true, "m", "M", "M", "box", &["a"], "a", &["a", "properties", "b"], pane_window("a"));
    assert_eq!(viewer.mobile, pane_tabs_active(&["a", "b"], "a"));
}
