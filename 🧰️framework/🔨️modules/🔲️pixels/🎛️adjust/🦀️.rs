//! 🎛️ Colour adjustments, noise, gradient fills and retouch brushes on straight RGBA8 windows, in bounded steps. A job is
//! cancelled by dropping it. All arithmetic is integer, except the square root that seeds an integer square root and the
//! source-over of a gradient, which use only the correctly rounded IEEE 754 operations, so wasm32 and native agree byte
//! for byte. Twin of `🟦️.ts`.

#[path = "🧬️schema/🦀️.rs"]
mod schema;
#[path = "🧮️fixed/🦀️.rs"]
mod fixed;
#[path = "🌈️gradient/🦀️.rs"]
mod gradient;
#[path = "🎚️effect/🦀️.rs"]
mod effect;
#[path = "⚙️job/🦀️.rs"]
mod job;
#[path = "🩹️heal/🦀️.rs"]
mod heal;
#[path = "🖌️retouch/🦀️.rs"]
mod retouch;
#[path = "🧵️path/🦀️.rs"]
mod path;
#[path = "👣️live/🦀️.rs"]
mod live;
#[path = "🧊️cube/🦀️.rs"]
mod cube;

pub use cube::{lookup as cube_lookup, parse_cube, Cube, MAXIMUM_CUBE_SIZE};
pub use effect::{curve_table, Kernel};
pub use fixed::{noise_bits, pow_q};
pub use heal::{brush_reach, heal_radius};
pub use job::{apply_effect, tile_windows, EffectJob};
pub use path::{decode_path, encode_path, path_value_bytes, PATH_PAGE_BYTES};
pub use live::{LiveBrush, LiveRetouch};
pub use retouch::{clone_source, stroke_dabs, stroke_region, BrushJob, BrushWindow, SmudgeStroke};
pub use schema::*;
pub use semio_framework_pixels_tiles::{Progress, Rect, MAXIMUM_SIDE, TILE_SIDE};

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
