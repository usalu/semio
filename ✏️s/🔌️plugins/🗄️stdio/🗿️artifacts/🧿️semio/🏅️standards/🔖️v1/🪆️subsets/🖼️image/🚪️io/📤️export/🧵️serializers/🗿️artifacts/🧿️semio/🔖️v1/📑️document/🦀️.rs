//! 🖼️ `s.stdio.semio/v1/image` → `document`: the first frame embedded as one png figure at one document unit per pixel.

use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_s_artifact_stdio_png::{schema::snapshot::{PngColorType, PngImage}, PngSnapshot};
use semio_s_artifact_stdio_semio_document::schema::snapshot::{DocBlock, DocImage, SemioDocumentSnapshot, STDIO_SEMIODOCUMENT_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;

/// 🗜️ One frame of `image` as png file bytes.
pub fn frame_png(image: &SemioImageSnapshot, index: usize) -> Result<Vec<u8>, String> {
    let frame = image.frames.get(index).ok_or_else(|| format!("the image has no frame {index} | das Bild hat kein Einzelbild {index}"))?;
    if image.width == 0 || image.height == 0 || frame.rgba8.len() as u64 != u64::from(image.width) * u64::from(image.height) * 4 {
        return Err("the frame does not hold width x height RGBA pixels | das Einzelbild enthält nicht Breite x Höhe RGBA-Pixel".into());
    }
    let png = PngSnapshot { schema: semio_s_artifact_stdio_png::STDIO_PNG_DOCUMENT_SCHEMA.into(), image: PngImage { width: image.width, height: image.height, color_type: PngColorType::Rgba, bit_depth: 8, samples: frame.rgba8.iter().copied().map(u16::from).collect(), ..Default::default() } };
    semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::encode_png(&png)
}

/// 🚮️ What a still png of the first frame leaves behind.
pub fn still_losses(image: &SemioImageSnapshot) -> Vec<Notice> {
    let mut notices = Vec::new();
    if image.frames.len() > 1 {
        notices.push(Notice::new("convert.framesDropped", &[("count", (image.frames.len() - 1).to_string())], "only the first frame is kept", "nur das erste Einzelbild bleibt erhalten"));
    }
    if image.icc.is_some() {
        notices.push(Notice::new("convert.colourProfileDropped", &[], "the colour profile is left out", "das Farbprofil wird weggelassen"));
    }
    if !image.metadata.is_empty() {
        notices.push(Notice::new("convert.metadataDropped", &[("count", image.metadata.len().to_string())], "the image metadata is left out", "die Bildmetadaten werden weggelassen"));
    }
    notices
}

/// 📑️ A document holding `image` as one figure with the alternative text `alt`.
pub fn figure_document(image: &SemioImageSnapshot, alt: String) -> Result<Noticed<SemioDocumentSnapshot>, String> {
    let bytes = frame_png(image, 0)?;
    let id = "figure-1".to_string();
    let value = SemioDocumentSnapshot {
        schema: STDIO_SEMIODOCUMENT_DOCUMENT_SCHEMA.into(),
        styles: Vec::new(),
        images: vec![DocImage { id: id.clone(), mime: "image/png".into(), bytes }],
        blocks: vec![DocBlock::Image { image_id: id, alt, width: Some(f64::from(image.width)), height: Some(f64::from(image.height)) }],
    };
    Ok(Noticed { value, notices: still_losses(image) })
}

/// 📑️ [`figure_document`] with the image's own `alt` or `title` metadata as alternative text.
pub fn image_to_document(image: &SemioImageSnapshot) -> Result<Noticed<SemioDocumentSnapshot>, String> {
    let alt = image.metadata.iter().find(|entry| entry.key.eq_ignore_ascii_case("alt") || entry.key.eq_ignore_ascii_case("title")).map(|entry| entry.value.clone()).unwrap_or_default();
    figure_document(image, alt)
}
