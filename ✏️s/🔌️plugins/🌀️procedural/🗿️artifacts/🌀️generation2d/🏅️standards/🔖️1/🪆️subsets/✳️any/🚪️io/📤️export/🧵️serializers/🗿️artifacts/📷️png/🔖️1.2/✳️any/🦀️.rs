//! 🪄️ generation2d → png — the page drawing painted as an anti-aliased PNG raster, one node per turn.
//!
//! 🔖 `IoFidelity::Lossy`: a page drawing, not the document — there is no png import.

use crate::export::page::{Page, PageItem};
use crate::export::writer::{merged, DrawingWriter, ExportFormat, ExportSource, ExportedFile, Notice, Noticed, WriterStep};
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_s_artifact_stdio_semio_drawing_png_export::{encode_raster_png, DrawingRasterizer};

/// 🧾️ The offered PNG row and its writer.
pub const PNG_EXPORT: ExportFormat = ExportFormat { id: "png", kind: "s.stdio.png@1.2", mime: "image/png", filename: "drawing.png", label: ["PNG Image", "PNG-Bild"], source: ExportSource::Drawing(|| Box::new(PngWriter::default())) };

/// ✍️ The raster writer: one turn builds the drawing, one turn per node paints, the last encodes.
#[derive(Default)]
pub struct PngWriter {
    page: Page,
    painting: Option<(Box<DrawingRasterizer>, Vec<Notice>)>,
    done: bool,
}

impl DrawingWriter for PngWriter {
    fn push_scene(&mut self, scene_json: &str) -> Result<(), String> {
        self.page.push_scene(scene_json)
    }

    fn step(&mut self) -> Result<WriterStep, String> {
        if self.done {
            return Err("the file is already written / die Datei ist bereits geschrieben".into());
        }
        let Some((mut rasterizer, notices)) = self.painting.take() else {
            let drawing = crate::drawing_of_page(std::mem::take(&mut self.page))?;
            self.painting = Some((Box::new(DrawingRasterizer::new(&drawing.value).map_err(|error| error.to_string())?), drawing.notices));
            return Ok(WriterStep::Progress);
        };
        if rasterizer.step().map_err(|error| error.to_string())? {
            self.painting = Some((rasterizer, notices));
            return Ok(WriterStep::Progress);
        }
        self.done = true;
        let raster = rasterizer.finish();
        let png = encode_raster_png(raster.value)?;
        Ok(WriterStep::Done(Noticed { value: ExportedFile::binary(png), notices: merged(notices, raster.notices) }))
    }

    fn held_bytes(&self) -> usize {
        self.page.items.capacity() * size_of::<PageItem>()
    }
}

/// 🩹️ The file and what had to be adjusted to write it.
pub fn serialize_noticed(snapshot: &Generation2dSnapshot) -> Result<Noticed<Vec<u8>>, semio_framework_diagnostic::TextError> {
    PNG_EXPORT.serialize_noticed(snapshot)
}

/// 🔢️ The file bytes.
pub fn serialize_bytes(snapshot: &Generation2dSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    Ok(serialize_noticed(snapshot)?.value)
}
