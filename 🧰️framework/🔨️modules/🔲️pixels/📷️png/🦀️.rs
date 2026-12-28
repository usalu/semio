//! 📷️ Owned PNG codec: RFC 1950 zlib/DEFLATE chunk coding, filters, Adam7, incremental encoding and paged or contiguous decoding into flat RGBA8.
use semio_framework_pixels_raster::{RasterError,RasterImage,PixelEditError,PixelProgress,validate_extent,validate_image,retirement};

/// 📏️ Longest side the streaming row encoder writes, the shared image side bound.
const MAXIMUM_ROW_ENCODE_SIDE: u32 = 16_384;

//#region Crc32
/// 🧮️ ISO 3309 / ITU-T V.42 CRC-32 (the PNG §5.4 checksum).
fn crc32(data: &[u8]) -> u32 {
    crc32_update(0xFFFF_FFFF, data) ^ 0xFFFF_FFFF
}

/// ➕️ Folds `data` into a running (pre-inversion) CRC-32 register.
fn crc32_update(crc: u32, data: &[u8]) -> u32 {
    !semio_framework_deflate::checksum::crc32_update(!crc, data)
}
//#endregion Crc32

#[path = "../🗜️deflate/🦀️.rs"]
mod deflate;

#[path = "../🧱️png-chunks-and-header/🦀️.rs"]
mod png_chunks_and_header;
use png_chunks_and_header::*;

#[path = "../🧮️png-filters-and-samples/🦀️.rs"]
mod png_filters_and_samples;
use png_filters_and_samples::*;

#[path = "../📤️png-encoding-core/🦀️.rs"]
mod png_encoding_core;
pub use png_encoding_core::*;

#[path = "../🔄️scanline-decoder/🦀️.rs"]
mod scanline_decoder;
pub use scanline_decoder::*;

#[path = "✍️encode/🦀️.rs"]
pub mod png_encoding;
#[path = "📥️decode/🦀️.rs"]
pub mod png_decoding;

#[cfg(feature = "testkit")]
#[doc(hidden)]
pub mod testkit {
    pub mod deflate {
        use super::super::deflate as inner;
        pub fn zlib_compress(data: &[u8]) -> Vec<u8> {
            inner::zlib_compress(data)
        }
        pub fn zlib_decompress(data: &[u8]) -> Result<Vec<u8>, String> {
            inner::zlib_decompress(data)
        }
    }
}

#[cfg(test)]
#[path = "📥️decode/🧪️tests/🔬️deep/🦀️.rs"]
mod deep_sample_tests;
