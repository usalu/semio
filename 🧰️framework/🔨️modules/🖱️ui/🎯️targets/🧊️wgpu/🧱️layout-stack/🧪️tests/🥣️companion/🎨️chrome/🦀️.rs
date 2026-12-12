//! 🎨️ The chrome unit laws, mounted over the public `chrome` surface.

pub use semio_ui_theme::geometry::Rect;
pub use semio_ui_theme::Theme;
pub use semio_ui_wgpu_layout::chrome::*;

#[path = "../../../../../../🧪️tests/🎨️foreground-on-fill/🦀️.rs"]
mod foreground_on_fill_tests;

#[path = "../../../../../../🧪️tests/🎞️hover-motion/🦀️.rs"]
mod hover_motion_tests;
