//! 🖼️ Crate root of the image decode package: binds the sibling codec crates under the names the decode module expects from its parent.
pub use semio_framework_pixels_raster::{RasterImage,Orientation,EncodedOrientationCursor,apply_orientation,encoded_orientation};
pub mod png_decoding{pub use semio_framework_pixels_png::png_decoding::*;}
pub mod jpeg_decoding{pub use semio_framework_pixels_jpeg::*;}
#[path="../../🦀️.rs"]
mod image_decoding;
pub use image_decoding::*;
