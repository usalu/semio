//! 🪄️ generation2d → png — the page drawing (`generation2d_drawing`) written as an anti-aliased PNG raster by `s.stdio.semio/v1/drawing`'s own
//! export leaf, the one png writer every owner shares.
//!
//! 🔖 `IoFidelity::Lossy`: a page drawing, not the document — there is no png import.
use crate::{drawing_of_page, export::page::Page};
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use {semio_s_artifact_stdio_semio_drawing_export::encode_drawing_reporting, semio_s_artifact_stdio_semio_drawing::io::{refusal::Noticed, SemioDrawingFormat}};

pub fn register() {}

/// 🩹️ The file and what had to be adjusted to write it.
pub fn serialize_noticed(snapshot: &Generation2dSnapshot) -> Result<Noticed<Vec<u8>>, semio_framework_diagnostic::TextError> {
    let refused = |error: String| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("generation2d→png: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1));
    let mut page = Page::default();
    for scene in crate::generation2d_scenes(snapshot).map_err(refused)? {
        page.push_scene(&scene).map_err(refused)?;
    }
    let drawing = drawing_of_page(page).map_err(refused)?;
    let mut file = encode_drawing_reporting(&drawing.value, SemioDrawingFormat::Png).map_err(refused)?;
    file.notices.splice(0..0, drawing.notices);
    Ok(file)
}

pub fn serialize_bytes(snapshot: &Generation2dSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    Ok(serialize_noticed(snapshot)?.value)
}
