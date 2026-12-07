//! 🖼️ Read-only Raster image window.

use semio_plugin::app::{ImageWindowKit, WindowKit};

//#region 🔖️Constants
pub const RASTER_VIEW_WINDOW_COMPOSITE: &str = ImageWindowKit::KIND_ID;
pub const RASTER_VIEW_BODY_COMPOSITE: &str = ImageWindowKit::KIND_ID;
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Declares the read-only Paint2d image window.
pub fn definition() -> semio_plugin::WindowKindDefinition {
    let mut definition = ImageWindowKit::window_kind();
    definition.surface_kind = semio_plugin::SurfaceKind::Paint2d;
    definition.actions = super::navigator::navigation_actions(true);
    definition
}
//#endregion 🔖️Definition

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
