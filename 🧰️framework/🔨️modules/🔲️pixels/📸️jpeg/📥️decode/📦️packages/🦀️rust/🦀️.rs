//! 📸️ Crate root of the JPEG decode package: binds the raster image under the name the decode module expects from its parent.
pub use semio_framework_pixels_raster::RasterImage;
#[path="../../🦀️.rs"]
mod jpeg_decoding;
pub use jpeg_decoding::*;
