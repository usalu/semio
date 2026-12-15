//! 🖼️ The owned raster contract: error, contiguous and paged RGBA8 images, resize, orientation, validation limits and retirement leases shared by every codec family.

use std::fmt;

#[path="../📐️resize/🦀️.rs"]
mod resize;
pub use resize::{resize_bilinear,resize_triangle};
#[path="../🧭️orientation/🦀️.rs"]
mod orientation;
pub use orientation::{Orientation,tiff_orientation,encoded_orientation,apply_orientation};
#[path="../📜️contract/🦀️.rs"]
mod image_contract;
pub use image_contract::{MAX_IMAGE_SIDE,MAX_IMAGE_PIXELS,PixelProgress,PixelEditError,validate_extent,validate_image};
#[path="../../♻️retirement/🖼️image/🦀️.rs"]
pub mod retirement;

//#region Error
/// ⚠️ Raster codec failure — a malformed/unsupported input, never a panic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RasterError {
    Codec(String),
}

impl fmt::Display for RasterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Codec(message) => write!(formatter, "raster codec error: {message}"),
        }
    }
}

impl std::error::Error for RasterError {}

impl From<String> for RasterError {
    fn from(message: String) -> Self {
        Self::Codec(message)
    }
}
//#endregion Error

//#region RasterImage
/// 🎨️ Row-major 8-bit RGBA image with interleaved channels; pixel `(x, y)` occupies
/// `pixels[(y * width + x) * 4 ..][..4]`.
#[derive(Clone, Debug, PartialEq, Eq, Default, semio_framework_value::RetireOwned)]
pub struct RasterImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl RasterImage {
    /// 🔲️ Zero-filled (transparent black) RGBA image of the given size.
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height, pixels: vec![0u8; (width as usize) * (height as usize) * 4] }
    }
}
/// 🧩️ Row-major RGBA samples in independently funded and retired pages.
#[derive(Default, Debug)]
pub struct PagedRaster {
    pub width: u32,
    pub height: u32,
    pub samples: semio_framework_value_persistent::list::PagedList<[u8; 4], {usize::MAX}>,
}

impl semio_framework_value::RetireOwned for PagedRaster {
    type RetirementCursor = semio_framework_value::retirement::PagedListRetirement<[u8; 4], {usize::MAX}>;
    fn retirement_seed(self) -> Self::RetirementCursor {
        semio_framework_value::retirement::PagedListRetirement::from_plain_pages(self.samples).ok().expect("RGBA samples are plain")
    }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(std::mem::size_of::<Self::RetirementCursor>()) }
    fn controlled_retirement_supported() -> bool { true }
}

//#endregion RasterImage
