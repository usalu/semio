use super::*;
use semio_s_plugin_norm_app_surface::blocks::window_kinds;
use semio_s_plugin_norm_app_surface::viewport3d::config::DeviceClass;

#[test]
fn the_workspace_has_three_modes_and_members_is_first() {
    for viewer in [false, true] {
        let workspace = workspace(viewer);
        assert_eq!(workspace.modes.iter().map(|mode| mode.id).collect::<Vec<_>>(), [MODE_MEMBERS, MODE_CONNECTIONS, MODE_STABILITY]);
        assert_eq!(workspace.default_mode_id(), MODE_MEMBERS);
    }
}

#[test]
fn the_viewer_drops_the_outliner_and_the_properties_windows_and_the_app_keeps_them() {
    assert_eq!(workspace(false).roles().len(), 8);
    let viewer = workspace(true).roles();
    assert_eq!(viewer.len(), 6);
    assert!(!viewer.contains(&ROLE_OUTLINER) && !viewer.contains(&ROLE_PROPERTIES));
}

#[test]
fn every_narrow_layout_holds_every_window_of_the_workspace() {
    for viewer in [false, true] {
        let workspace = workspace(viewer);
        let mut all: Vec<String> = workspace.roles().into_iter().map(|role| workspace.window_id(role)).collect();
        all.sort();
        for mode in &workspace.modes {
            for device in [DeviceClass::Mobile, DeviceClass::Tablet] {
                let mut kinds = window_kinds(&workspace.layout(mode.id, device).expect("layout").root);
                kinds.sort();
                assert_eq!(kinds, all, "{} {device:?} viewer {viewer}", mode.id);
            }
        }
    }
}

#[test]
fn the_desktop_tree_places_the_primary_window_once_without_repeating_a_window() {
    for viewer in [false, true] {
        let workspace = workspace(viewer);
        for (mode, primary) in workspace.modes.iter().zip([ROLE_PROFILE, ROLE_CONNECTION, ROLE_BUCKLING]) {
            let kinds = window_kinds(&workspace.layout(mode.id, DeviceClass::Desktop).expect("layout").root);
            assert_eq!(kinds.iter().filter(|kind| **kind == workspace.window_id(primary)).count(), 1, "{}", mode.id);
            let mut unique = kinds.clone();
            unique.sort();
            unique.dedup();
            assert_eq!(unique.len(), kinds.len(), "{} repeats a window", mode.id);
        }
    }
}

#[test]
fn the_named_layout_ids_end_in_the_device_and_the_mode_points_at_its_desktop_layout() {
    for viewer in [false, true] {
        let workspace = workspace(viewer);
        let named = workspace.named_layouts();
        assert_eq!(named.len(), 9);
        for definition in workspace.mode_definitions() {
            assert_eq!(definition.layout_id, Some(format!("en1993-{}-desktop", definition.id)));
            for device in ["desktop", "mobile", "tablet"] {
                assert!(named.iter().any(|layout| layout.id == format!("en1993-{}-{device}", definition.id)));
            }
        }
    }
}

#[test]
fn registering_makes_the_shell_choose_the_members_layout_per_device() {
    for viewer in [false, true] {
        workspace(viewer).register(viewer);
        for device in [DeviceClass::Desktop, DeviceClass::Tablet, DeviceClass::Mobile] {
            let (id, _) = semio_s_plugin_norm_app_surface::workspace_layout_choice(VARIANT, viewer, "", device).expect("registered");
            assert!(id.starts_with("en1993-members-"));
        }
    }
}
