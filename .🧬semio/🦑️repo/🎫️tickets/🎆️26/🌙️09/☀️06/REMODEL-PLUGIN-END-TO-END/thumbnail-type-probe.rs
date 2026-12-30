extern crate self as semio_framework_pixels;
extern crate self as semio_s_artifact_remodel_remodeling_model;
pub mod png_encoding {
    pub struct PngRowEncoder;
    impl PngRowEncoder {
        pub const MAXIMUM_APPEND_BYTES: usize = 4736;
        pub fn new(_: u32, _: u32) -> Result<Self, &'static str> { Ok(Self) }
        pub fn encode(&mut self, _: &[u8], _: u32, _: &mut Vec<u8>) -> Result<usize, &'static str> { Ok(1) }
        pub fn done(&self) -> bool { true }
    }
}
pub mod standards { pub mod v1 { pub mod subsets { pub mod any { pub mod schema { pub mod snapshot {
    pub const THUMBNAIL_RECIPE: &str = "rgba-box-png-v1";
}}}}}}
#[derive(Clone)]
pub struct ImageRgba8 { pub width: u32, pub height: u32, pub data: Vec<u8> }
pub const MAX_STILL_PIXELS: u64 = 7_680_000;
pub enum ImageError { Dimensions, Encode(String) }
pub struct PreparedPhoto { pub width: u32, pub height: u32 }
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🖼️images/🖼️thumbnail/🦀️.rs"]
pub mod thumbnail;
