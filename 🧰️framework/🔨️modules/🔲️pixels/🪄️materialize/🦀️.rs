//! 🪄️ Layer images as values that need no pixels to fold, and the one resumable job that produces their pixels outside
//! every fold: brush strokes, fills, filters, mask gradients, pixel writes, adjustments, retouch brushes, resize and free transform, each optionally limited to a selection, run tile by tile through the pixel kernels over a bounded
//! blob cache. A job is cancelled by dropping it; finished nodes stay remembered and written blobs stay with the host.

#[path = "🧬️schema/🦀️.rs"]
mod schema;
#[path = "🌿️value/🦀️.rs"]
mod value;
#[path = "🗃️cache/🦀️.rs"]
mod cache;
#[path = "🎯️selection/🦀️.rs"]
mod selection;
#[path = "🪟️windowed/🦀️.rs"]
mod windowed;
#[path = "🫳️smudge/🦀️.rs"]
mod smudge;
#[path = "🖌️stroke/🦀️.rs"]
mod stroke;
#[path = "🫥️blank/🦀️.rs"]
mod blank;
#[path = "⚙️job/🦀️.rs"]
mod job;

pub use blank::blank_image;
pub use job::{Job, Materializer};
pub use selection::MaskJob;
pub use schema::*;
pub use semio_framework_pixels::editing::{PixelAlphaBrush, PixelBrush, PixelEditError, PixelOperation};
pub use semio_framework_pixels_tiles::{Progress, TileError, TileHash, TiledImageRef};

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
