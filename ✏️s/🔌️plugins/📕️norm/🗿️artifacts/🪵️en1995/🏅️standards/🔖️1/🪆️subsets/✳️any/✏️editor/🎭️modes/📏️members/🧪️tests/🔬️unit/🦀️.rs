use super::*;

#[test]
fn every_device_class_has_its_own_layout_of_the_mode_windows() {
    let workspace = crate::handcrafted::workspace(false);
    let roles = workspace.modes.iter().find(|mode| mode.id == MODE).expect("mode").windows();
    for device in [DeviceClass::Desktop, DeviceClass::Tablet, DeviceClass::Mobile] {
        let json = serde_json::to_string(&layout_for(device)).expect("layout json");
        for role in &roles {
            assert!(json.contains(&semio_s_plugin_norm_app_surface::visual_window_id(crate::VARIANT, role)), "{device:?} layout of {MODE} lacks {role}: {json}");
        }
    }
}
