//! 🔤️ Retained Layout story shaping, flow and font ownership.
use std::sync::OnceLock;
use ui_render::{TextFontSet,TextFontError,TextFontRole,TextSystem};
#[cfg(not(target_arch = "wasm32"))]
use ui_render::{TextFontFiles,TextFontReadError};
#[path = "../🔤️text-fonts/🦀️.rs"] pub mod text_fonts;
#[path = "../📇️metadata-index/🦀️.rs"] pub mod metadata_index;
#[path = "../🧵️flow/🦀️.rs"] pub mod text_flow;
#[path = "../📄️paragraph/🦀️.rs"] pub mod paragraph;
