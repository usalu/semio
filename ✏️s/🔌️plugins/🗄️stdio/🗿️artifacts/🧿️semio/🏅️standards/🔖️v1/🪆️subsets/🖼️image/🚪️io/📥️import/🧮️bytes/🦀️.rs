//! 🧮️ The `image` hub's byte import: one call from the bytes of a format to a
//! `SemioImageSnapshot`, with every loss named in a notice.
#![cfg(all(feature = "bmp", feature = "gif", feature = "jpg", feature = "tiff"))]

use crate::deserializers::artifacts::{bmp::v_v3::any::SemioImageFromBmp, gif::v89a::any::SemioImageFromGif, jpg::v_jfif_1_01::any::SemioImageFromJpg, png::v1_2::any::SemioImageFromPng, tiff::v6_0::any::SemioImageFromTiff};
use semio_framework_async::poll::resolve_ready;
use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_semio_image::io::SemioImageFormat;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;

fn icc_dropped() -> Notice {
    Notice::new("image.icc.dropped", &[], "The color profile was not imported.", "Das Farbprofil wurde nicht importiert.")
}

fn depth_reduced(bits: u32) -> Notice {
    Notice::new("image.bitDepth.reduced", &[("bits", bits.to_string())], format!("{bits}-bit samples were reduced to 8 bit."), format!("{bits}-Bit-Werte wurden auf 8 Bit reduziert."))
}

/// 🔎️ Whether the PNG chunk walk meets `kind`.
fn png_has_chunk(bytes: &[u8], kind: &[u8; 4]) -> bool {
    let mut at = 8;
    while let Some(head) = bytes.get(at..at + 8) {
        if &head[4..] == kind {
            return true;
        }
        at += 12 + u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize;
    }
    false
}

/// 📥️ Decodes `bytes` of `format`, composing its stdio codec with the leaf deserializer of that format.
///
/// SVG and PDF are refused: the `image` subset holds pixels and this crate rasterizes neither.
pub fn decode_image(bytes: &[u8], format: SemioImageFormat) -> Result<Noticed<SemioImageSnapshot>, String> {
    let mut notices = Vec::new();
    let image = match format {
        SemioImageFormat::Png => {
            let png = semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::decode_png(bytes)?;
            if png.image.bit_depth > 8 {
                notices.push(depth_reduced(png.image.bit_depth.into()));
            }
            if png_has_chunk(bytes, b"iCCP") {
                notices.push(icc_dropped());
            }
            if png_has_chunk(bytes, b"acTL") {
                notices.push(Notice::new("image.frames.dropped", &[], "Only the default image of the animated PNG was imported.", "Nur das Standardbild des animierten PNG wurde importiert."));
            }
            resolve_ready(SemioImageFromPng::deserialize(&png))
        }
        SemioImageFormat::Jpg => {
            let jpg = semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::decode_jpg(bytes).map_err(|error| error.to_string())?;
            let segments = &jpg.image.other_segments;
            if segments.iter().any(|segment| segment.marker == 0xE2 && segment.data.starts_with(b"ICC_PROFILE\0")) {
                notices.push(icc_dropped());
            }
            if segments.iter().any(|segment| matches!(segment.marker, 0xE1 | 0xED)) {
                notices.push(Notice::new("image.metadata.dropped", &[("keys", "Exif, XMP, IPTC".into())], "Exif, XMP and IPTC metadata were not imported.", "Exif-, XMP- und IPTC-Metadaten wurden nicht importiert."));
            }
            resolve_ready(SemioImageFromJpg::deserialize(&jpg))
        }
        SemioImageFormat::Gif => resolve_ready(SemioImageFromGif::deserialize(&semio_s_artifact_stdio_gif::standards::v89a::subsets::any::io::decode_gif(bytes)?)),
        SemioImageFormat::Bmp => {
            let bmp = semio_s_artifact_stdio_bmp::standards::v_v3::subsets::any::io::decode_bmp_noticed(bytes)?;
            notices.extend(bmp.notices);
            resolve_ready(SemioImageFromBmp::deserialize(&bmp.value))
        }
        SemioImageFormat::Tiff => {
            let tiff = semio_s_artifact_stdio_tiff::standards::v6_0::subsets::document::io::decode_tiff(bytes)?;
            if tiff.ifds.len() > 1 {
                let dropped = (tiff.ifds.len() - 1).to_string();
                notices.push(Notice::new("image.pages.dropped", &[("count", dropped.clone())], format!("Only the first page was imported; {dropped} more were left out."), format!("Nur die erste Seite wurde importiert; {dropped} weitere wurden ausgelassen.")));
            }
            if let Some(bits) = tiff.ifds.first().and_then(|ifd| ifd.integers(258).into_iter().max()).filter(|bits| *bits > 8) {
                notices.push(depth_reduced(bits));
            }
            resolve_ready(SemioImageFromTiff::deserialize(&tiff))
        }
        SemioImageFormat::Svg => return Err("semio/image←svg: SVG cannot be imported as an image; this importer does not rasterize vector graphics".into()),
        SemioImageFormat::Pdf => return Err("semio/image←pdf: PDF cannot be imported as an image; this importer does not rasterize pages".into()),
    }
    .map_err(|error| error.to_string())?;
    Ok(Noticed { value: image, notices })
}
