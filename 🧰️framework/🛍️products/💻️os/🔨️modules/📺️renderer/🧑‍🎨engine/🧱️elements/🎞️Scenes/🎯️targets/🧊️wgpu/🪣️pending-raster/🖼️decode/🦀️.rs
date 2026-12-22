//! 🖼️ Retained ownership for raster decoding and uploads.

#[path = "🪣️fifo.rs"]
mod fifo;
pub use fifo::*;
#[path = "🧾️ready.rs"]
mod ready;
pub use ready::*;
#[path = "🚦️pressure.rs"]
mod pressure;
pub use pressure::*;
#[path = "📨️raster-data.rs"]
mod raster_data;
#[path = "🪪️checked.rs"]
mod checked;
pub use checked::*;
#[path = "🧩️codec.rs"]
mod codec;
#[path = "🛤️decode.rs"]
mod decode;
pub use decode::PendingRasterDecode;
#[path = "📨️offer.rs"]
mod offer;
pub use offer::PendingRasterOffer;
#[path = "🪣️slot.rs"]
mod slot;
pub use slot::PendingRasterDecodeSlot;

#[path = "🖼️escaped-source.rs"]
mod escaped_source;
pub use escaped_source::EscapedRasterSource;
#[path = "♻️retirement.rs"]
mod retirement;
pub use retirement::{close_escaped_raster_source, close_pending_raster_producer, close_raster_refusal, close_pending_decode, close_pending_offer, close_ready_retirement};

/// 🖼️ Supported encoded raster media types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RasterDecodeMime { Png, Jpeg }
semio_framework_value::artifact_retire_leaf!(RasterDecodeMime);

impl RasterDecodeMime {
    pub fn as_str(self) -> &'static str { match self { Self::Png => "image/png", Self::Jpeg => "image/jpeg" } }
}

/// 🚦️ Progress of the retained raster request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendingRasterDecodeStatus { Pending, Ready, Refused }

/// 📏️ Maximum encoded bytes accepted from one raster data URI.
pub const RASTER_DATA_URI_BYTE_CAPACITY: usize = 2 * 1024 * 1024;

pub const RASTER_UPLOAD_KEY_BYTE_CAPACITY: usize = 256;
