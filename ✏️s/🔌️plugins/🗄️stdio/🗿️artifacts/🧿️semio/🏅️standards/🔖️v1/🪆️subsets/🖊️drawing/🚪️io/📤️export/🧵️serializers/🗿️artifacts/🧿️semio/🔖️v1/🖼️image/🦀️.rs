//! 🖼️ `s.stdio.semio/v1/drawing` → `image`, painted by the png leaf's rasterizer: one pixel per canvas unit, uniformly
//! shrunk so neither edge exceeds `DRAWING_RASTER_MAX_EDGE`.

use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;
use semio_s_artifact_stdio_semio_drawing_png_export::DrawingRasterizer;
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioColorspace, SemioImageFrame, SemioImageSnapshot, STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA};

/// 🎨️ The drawing as one RGBA8 frame.
pub fn drawing_to_image(drawing: &SemioDrawingSnapshot) -> Result<Noticed<SemioImageSnapshot>, String> {
    let mut rasterizer = DrawingRasterizer::new(drawing).map_err(|refusal| refusal.to_string())?;
    while rasterizer.step().map_err(|refusal| refusal.to_string())? {}
    let Noticed { value: raster, mut notices } = rasterizer.finish();
    notices.push(Notice::new("convert.vectorRasterized", &[("pixelsPerUnit", "1".into())], "vector shapes and text become pixels", "Vektorformen und Text werden zu Pixeln"));
    let value = SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), width: raster.width, height: raster.height, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8: raster.rgba8 }], icc: None, metadata: Vec::new() };
    Ok(Noticed { value, notices })
}
