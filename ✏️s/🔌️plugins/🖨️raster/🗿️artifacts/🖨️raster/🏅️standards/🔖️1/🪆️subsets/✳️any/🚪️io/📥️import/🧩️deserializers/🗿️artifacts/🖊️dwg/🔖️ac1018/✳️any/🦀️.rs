//! 🖨️ raster ← dwg — the file is read by `s.stdio.semio/v1/drawing`'s own dwg import leaf
//! (`decode_world_drawing`, every version `decode_dwg` reads: AC1015 and the R2004 family), then fitted onto a
//! page and rendered into one pixel layer (`raster_document_from_dwg_drawing`).
//!
//! 🔖 `IoFidelity::Lossy`: vectors become pixels at one unit per pixel; layers, entity identity and
//! everything the drawing bridge itself drops (points, 3D faces, `z`) are gone.
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use {semio_s_artifact_stdio_semio_drawing_import::decode_world_drawing, semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat};

pub fn register() {}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<RasterSnapshot, String> {
    crate::raster_document_from_dwg_drawing(&decode_world_drawing(bytes, SemioDrawingFormat::Dwg)?)
}
