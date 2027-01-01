//! 📜️ Renderer-independent UI graph declarations.

pub use semio_ui_layout::{layout, utilities, role_chrome};
pub use semio_framework_icon_contract::IconName;
pub use ui_scene::SCENE_JSON_PAYLOAD_MAX_BYTES;

#[path = "🧩️ui-graph/🦀️.rs"]
pub mod ui;
