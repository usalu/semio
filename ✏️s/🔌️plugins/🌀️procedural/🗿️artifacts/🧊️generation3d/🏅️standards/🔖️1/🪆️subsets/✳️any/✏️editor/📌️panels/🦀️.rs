//! 📌️ Generation3d editor panels: the catalogue, artifact and inspection panels.

#[path = "🛍️catalogue/🦀️.rs"]
pub mod catalogue;
#[path = "🗿️artifact/🦀️.rs"]
pub mod artifact;
#[path = "🔍️inspection/🦀️.rs"]
pub mod inspection;

#[path = "🖼️render-body/🦀️.rs"]
mod render_body;
pub use render_body::generation3d_render_body;
