//! 🪺️ Nesting engines shared by every `nest` artifact: the shared vocabulary and the planar and spatial engines.
//! Engines know nothing of documents, jobs or user interfaces.

pub use semio_s_plugin_nest_foundation as foundation;
pub use semio_s_plugin_nest_planar as planar;
pub use semio_s_plugin_nest_spatial as spatial;

#[path = "📏️linear/🦀️.rs"]
pub mod linear;
