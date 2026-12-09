//! ⬇️ EN 1996 play app — the `concentrated` mode: its own window tree per device class, declared once in [`crate::handcrafted::workspace`].

use semio_plugin::WindowLayout;
use semio_s_plugin_norm_app_surface::viewport3d::config::DeviceClass;

//#region 🔖️Definition
pub const MODE: &str = crate::handcrafted::MODE_CONCENTRATED;

/// 🪟️ The window layout of the `concentrated` mode on a device class: desktop dock, tablet two panes, mobile tab bar.
pub fn layout_for(device: DeviceClass) -> WindowLayout {
    crate::handcrafted::workspace(false).layout(MODE, device).expect("the workspace declares the mode")
}
//#endregion 🔖️Definition

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
