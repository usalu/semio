//! 🖼️ Retained ownership for raster decoding and uploads.

#[path = "🪣️fifo.rs"]
mod fifo;
pub use fifo::*;

/// 🖼️ Supported encoded raster media types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RasterDecodeMime { Png, Jpeg }

impl RasterDecodeMime {
    pub fn as_str(self) -> &'static str { match self { Self::Png => "image/png", Self::Jpeg => "image/jpeg" } }
}

/// 🚦️ Progress of the retained raster request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendingRasterDecodeStatus { Pending, Ready, Refused }

pub const RASTER_UPLOAD_KEY_BYTE_CAPACITY: usize = 256;
