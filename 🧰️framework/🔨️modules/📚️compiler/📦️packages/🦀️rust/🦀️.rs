//! 📚️ The semio incremental document compiler: syntax, world, text, math layout, and SVG targets in one crate.
//!
//! Each domain is a `🦀️.rs` in the owner tree; this entry file is pure wiring.


#[path = "../../📖️syntax/🦀️.rs"]
pub mod syntax;

#[path = "../../🌍️world/🦀️.rs"]
pub mod world;

// 🔤️ Real glyph shaping/outline/math-table access (`rustybuzz`) and SVG serialization (`base64`
// for embedded raster glyphs) — host/browser-only. See this crate's Cargo.toml docstring and
// `🦀️.rs`'s `estimate_svg` for the `wasm32-wasip2` counterpart.
// RUNTIME-DEPENDENCY-ELIMINATION-FOR-S-PLUGINS-AND-ARTIFACTS (26/09/01).
#[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]
#[path = "../../🔤️text/🦀️.rs"]
pub mod text;

#[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]
#[path = "../../🧮️math/🦀️.rs"]
pub mod math;

#[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]
#[path = "../../📤️svg/🦀️.rs"]
pub mod svg;

#[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]
#[path = "../../😀️emoji/🦀️.rs"]
pub mod emoji;

#[path = "../../🦀️.rs"]
mod facade;

pub use facade::*;
