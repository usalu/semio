//! 🔁️ Resize, free transform and canvas placement of RGBA8 pixels, one destination window at a time, in bounded resumable
//! steps with progress and cancel. Colour is filtered premultiplied by alpha. Only `+ - * /`, `sqrt`, `floor`, `ceil` and
//! `round` of `f64` are used (no `libm` function, `f32` or fused multiply-add), so wasm32, native and the TypeScript twin
//! produce the same bytes.

#[path = "🧬️schema/🦀️.rs"]
mod schema;
#[path = "📐️geometry/🦀️.rs"]
mod geometry;
#[path = "🎚️filter/🦀️.rs"]
mod filter;
#[path = "📏️resize/🦀️.rs"]
mod resize;
#[path = "🌀️transform/🦀️.rs"]
mod transform;

pub use geometry::{bounds, canvas_offset, compose, constrained_side, invert, sin_cos_degrees};
pub use resize::ResizeJob;
pub use schema::*;
pub use transform::{drop_floating, TransformJob};

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
