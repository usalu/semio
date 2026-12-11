//! 📈️ Integration tests for diagram lowering and interaction.

pub use semio_s_plugin_norm_app_surface_visual_chrome::diagrams2d::*;
pub use semio_s_plugin_norm_app_surface_visual_chrome::{device_profiles, viewport3d};
pub use semio_s_plugin_norm_structural_scene::{Axis, AxisRef, AxisScale, Diagram2d, Dash, EntityRef, Fill, Hatch, LocalizedCopy, Marker, MarkerShape, Series, SectionProfile, TickRule, Tone, Vec2};
pub use semio_ui_locale::Locale;

#[path = "../../../🪟️visual-windows/📈️diagrams2d/🧪️tests/🦀️.rs"]
mod tests;
