//! 🖼️ Package glue for owned raster image codecs and pixel-buffer utilities.

pub use semio_framework_pixels_codecs::{BlockingTurns,EffectTurns,RasterError,RasterImage,PagedRaster,Orientation,resize_bilinear,resize_triangle,tiff_orientation,encoded_orientation,apply_orientation,encode_png,encode_png_rgba8,encode_png_gray16, with_png_text,encode_png_gray8,inflate_zlib,decode_png_samples,PngSamples,decode_png,PngScanlineDecoder,PngScanlineStep,png_encoding,png_decoding,jpeg_decoding,image_decoding};
#[cfg(feature="testkit")]
pub use semio_framework_pixels_codecs::testkit;

pub use semio_framework_pixels_codecs::{CleanImage,CleanImageBytes,ImagePart,MetadataRemovalJob,METADATA_PART_LIMIT,remove_image_metadata};

#[path = "../../✍️editing/🦀️.rs"]
pub mod editing;

#[path = "../../🧩️compositing/🦀️.rs"]
pub mod compositing;

#[path = "../../📸️jpeg/✍️encode/🦀️.rs"]
pub mod jpeg_encoding;

#[path = "../../🖊️coverage/🦀️.rs"]
pub mod coverage;
#[path = "../../🎨️sampling/↗️affine/🦀️.rs"]
pub mod affine_sampling;

#[path="../../♻️retirement/🦀️.rs"]
pub mod retirement;

#[path = "../../💧️sample/🦀️.rs"]
pub mod sample;

#[path = "../../🌫️gaussian/🦀️.rs"]
pub mod gaussian;

#[path = "../../🧼️decontaminate/🦀️.rs"]
pub mod decontaminate;

#[path = "../../🖌️brush-tip/🦀️.rs"]
pub mod brush_tip;
