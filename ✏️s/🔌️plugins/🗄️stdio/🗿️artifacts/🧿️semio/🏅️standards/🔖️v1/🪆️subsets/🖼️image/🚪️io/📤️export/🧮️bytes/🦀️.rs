//! 🧮️ The `image` hub's byte export: one call from a `SemioImageSnapshot` to the bytes of a format,
//! with every loss named in a notice.
#![cfg(all(feature = "bmp", feature = "gif", feature = "jpg", feature = "pdf", feature = "svg", feature = "tiff"))]

use crate::serializers::artifacts::{bmp::v_v3::any::SemioImageToBmp, gif::v89a::any::SemioImageToGif, jpg::v_jfif_1_01::any::SemioImageToJpg, pdf::v1_7::any::SemioImageToPdf, png::v1_2::any::SemioImageToPng, svg::v1_1::any::SemioImageToSvg, tiff::v6_0::any::SemioImageToTiff};
use semio_framework_async::poll::resolve_ready;
use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_plugin::ArtifactSerializer;
use semio_s_artifact_stdio_semio_image::io::SemioImageFormat;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;

fn keeps_metadata(format: SemioImageFormat, key: &str) -> bool {
    match format {
        SemioImageFormat::Png => true,
        SemioImageFormat::Jpg => key == "comment",
        SemioImageFormat::Gif => matches!(key, "comment" | "loopCount"),
        SemioImageFormat::Bmp => matches!(key, "xPixelsPerMeter" | "yPixelsPerMeter"),
        SemioImageFormat::Tiff => key.parse::<u16>().is_ok(),
        SemioImageFormat::Svg | SemioImageFormat::Pdf => false,
    }
}

/// 🧮️ What `format` cannot hold, applied to a copy of `image` so its codec accepts it.
fn prepare(image: &SemioImageSnapshot, format: SemioImageFormat) -> Result<Noticed<SemioImageSnapshot>, String> {
    let length = (image.width as usize).checked_mul(image.height as usize).and_then(|pixels| pixels.checked_mul(4)).ok_or("semio/image: raster extent overflow")?;
    if image.width == 0 || image.height == 0 || image.frames.is_empty() || image.frames.iter().any(|frame| frame.rgba8.len() != length) {
        return Err("semio/image: needs a positive size and frames of width*height*4 bytes".into());
    }
    let mut next = image.clone();
    let mut notices = Vec::new();
    if format != SemioImageFormat::Gif && next.frames.len() > 1 {
        let dropped = (next.frames.len() - 1).to_string();
        next.frames.truncate(1);
        notices.push(Notice::new("image.frames.dropped", &[("count", dropped.clone())], format!("Only the first frame was written; {dropped} more were left out."), format!("Nur das erste Einzelbild wurde geschrieben; {dropped} weitere wurden ausgelassen.")));
    }
    if format == SemioImageFormat::Gif {
        if next.frames.iter().any(|frame| frame.delay_ms % 10 != 0) {
            notices.push(Notice::new("image.frames.delay", &[], "Frame delays were cut to whole hundredths of a second.", "Anzeigedauern wurden auf ganze Hundertstelsekunden gekürzt."));
        }
        if next.frames.iter().any(|frame| frame.rgba8.chunks_exact(4).any(|pixel| pixel[3] != 0 && pixel[3] != 255)) {
            next.frames.iter_mut().for_each(|frame| frame.rgba8.chunks_exact_mut(4).for_each(|pixel| pixel[3] = if pixel[3] < 128 { 0 } else { 255 }));
            notices.push(Notice::new("image.alpha.thresholded", &[], "Partial transparency became fully opaque or fully transparent.", "Teiltransparenz wurde vollständig deckend oder vollständig durchsichtig."));
        }
    }
    if matches!(format, SemioImageFormat::Jpg | SemioImageFormat::Bmp) && next.frames[0].rgba8.chunks_exact(4).any(|pixel| pixel[3] != 255) {
        for pixel in next.frames[0].rgba8.chunks_exact_mut(4) {
            let alpha = u32::from(pixel[3]);
            for channel in &mut pixel[..3] {
                *channel = ((u32::from(*channel) * alpha + 255 * (255 - alpha) + 127) / 255) as u8;
            }
            pixel[3] = 255;
        }
        notices.push(Notice::new("image.alpha.flattened", &[], "Transparency was flattened onto white.", "Die Transparenz wurde auf Weiß reduziert."));
    }
    if format == SemioImageFormat::Jpg {
        notices.push(Notice::new("image.jpg.lossy", &[], "JPEG compression changes pixel values.", "Die JPEG-Kompression verändert Pixelwerte."));
    }
    if format != SemioImageFormat::Tiff && next.icc.take().is_some() {
        notices.push(Notice::new("image.icc.dropped", &[], "The color profile was not written.", "Das Farbprofil wurde nicht geschrieben."));
    }
    let dropped: Vec<&str> = next.metadata.iter().filter(|entry| !keeps_metadata(format, &entry.key)).map(|entry| entry.key.as_str()).collect();
    if !dropped.is_empty() {
        let keys = dropped.join(", ");
        notices.push(Notice::new("image.metadata.dropped", &[("keys", keys.clone())], format!("Metadata not written: {keys}."), format!("Nicht geschriebene Metadaten: {keys}.")));
        next.metadata.retain(|entry| keeps_metadata(format, &entry.key));
    }
    Ok(Noticed { value: next, notices })
}

/// 📤️ Encodes `image` as `format`, composing the leaf serializer of that format with its stdio codec.
///
/// GIF holds at most 256 colors; a richer frame is refused instead of being quantized.
pub fn encode_image(image: &SemioImageSnapshot, format: SemioImageFormat) -> Result<Noticed<Vec<u8>>, String> {
    let prepared = prepare(image, format)?;
    let image = &prepared.value;
    let bytes = match format {
        SemioImageFormat::Png => semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::encode_png(&resolve_ready(SemioImageToPng::serialize(image)).map_err(|error| error.to_string())?)?,
        SemioImageFormat::Jpg => semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::encode_jpg(&resolve_ready(SemioImageToJpg::serialize(image)).map_err(|error| error.to_string())?, &Default::default()).map_err(|error| error.to_string())?,
        SemioImageFormat::Gif => semio_s_artifact_stdio_gif::standards::v89a::subsets::any::io::encode_gif(&resolve_ready(SemioImageToGif::serialize(image)).map_err(|error| error.to_string())?)?,
        SemioImageFormat::Bmp => semio_s_artifact_stdio_bmp::standards::v_v3::subsets::any::io::encode_bmp(&resolve_ready(SemioImageToBmp::serialize(image)).map_err(|error| error.to_string())?)?,
        SemioImageFormat::Tiff => semio_s_artifact_stdio_tiff::standards::v6_0::subsets::document::io::encode_tiff(&resolve_ready(SemioImageToTiff::serialize(image)).map_err(|error| error.to_string())?)?,
        SemioImageFormat::Svg => semio_s_artifact_stdio_svg::standards::v1_1::subsets::base::io::text::snapshot::write_svg_xml(&resolve_ready(SemioImageToSvg::serialize(image)).map_err(|error| error.to_string())?.doc)?.into_bytes(),
        SemioImageFormat::Pdf => semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::export::encode_pdf(&resolve_ready(SemioImageToPdf::serialize(image)).map_err(|error| error.to_string())?).map_err(|error| error.to_string())?,
    };
    Ok(Noticed { value: bytes, notices: prepared.notices })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
