//! ↩️ `resize-paint-texture` — resizes back and repaints what resampling lost. The store applies the answer last to first, so
//! the pixel chunks come before the resize; each chunk stays well inside one operation.

use super::ResizePaintTexture;
use crate::edit_paint_layer::EditPaintLayer;
use semio_s_artifact_lowpoly_lowpoly_model::paint_texture::{resample_paint, LOWPOLY_PAINT_TEXTURE_SIZES};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_lowpoly_lowpoly_model::{pixel_runs_from_diff, PixelRun};

/// 📏️ The most pixel bytes and run overhead one restoring leaf holds.
const UNDO_LEAF_BYTES: usize = 120 * 1024;
const RUN_OVERHEAD: usize = 48;

//#region 🔖️Inverse
pub fn inverse<Op: From<ResizePaintTexture> + From<EditPaintLayer>>(payload: &ResizePaintTexture, base: &LowpolySnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    let Some(object) = base.objects.iter().find(|object| object.id == payload.object_id) else {
        return Ok(Vec::new());
    };
    let side = object.texture_side();
    let size = payload.size as usize;
    if size == side || !LOWPOLY_PAINT_TEXTURE_SIZES.contains(&payload.size) {
        return Ok(Vec::new());
    }
    let mut leaves: Vec<Op> = Vec::new();
    for (layer_index, layer) in object.paint_layers.iter().enumerate() {
        layer.validate_pixels()?;
        if layer.pixels.is_empty() {
            continue;
        }
        let mut back = resample_paint(&resample_paint(&layer.pixels, side, size, payload.smooth), size, side, payload.smooth);
        back.resize(side * side * 4, 0);
        let mut runs: Vec<PixelRun> = Vec::new();
        let mut held = 0;
        for (offset, bytes) in pixel_runs_from_diff(&back, &layer.pixels) {
            for (piece, chunk) in bytes.chunks(UNDO_LEAF_BYTES - RUN_OVERHEAD & !3).enumerate() {
                if held + chunk.len() + RUN_OVERHEAD > UNDO_LEAF_BYTES && !runs.is_empty() {
                    leaves.push(Op::from(EditPaintLayer { object_id: payload.object_id.clone(), layer_index, runs: std::mem::take(&mut runs), layer_id: None }));
                    held = 0;
                }
                held += chunk.len() + RUN_OVERHEAD;
                runs.push(PixelRun { offset: offset + (piece * (UNDO_LEAF_BYTES - RUN_OVERHEAD & !3)) as u32, bytes: chunk.to_vec() });
            }
        }
        if !runs.is_empty() {
            leaves.push(Op::from(EditPaintLayer { object_id: payload.object_id.clone(), layer_index, runs, layer_id: None }));
        }
    }
    leaves.push(Op::from(ResizePaintTexture { object_id: payload.object_id.clone(), size: side as u32, smooth: payload.smooth }));
    Ok(leaves)
}
//#endregion 🔖️Inverse
