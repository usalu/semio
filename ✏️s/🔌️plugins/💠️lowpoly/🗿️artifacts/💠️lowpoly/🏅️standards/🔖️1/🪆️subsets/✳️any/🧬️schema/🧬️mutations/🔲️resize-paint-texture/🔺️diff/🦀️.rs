//! 🔺️ `resize-paint-texture` — the object's new side and one `replace` paint edit per painted layer. Warning `no-op` for an
//! absent object or the side it already has; a side the editor does not offer is refused.

use super::ResizePaintTexture;
use semio_s_artifact_lowpoly_lowpoly_model::paint_texture::{resample_paint, LOWPOLY_PAINT_TEXTURE_SIZES};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolyPaintLayer, LowpolySnapshot};
use semio_s_artifact_lowpoly_lowpoly_model_diff::diff_resize_paint_texture;
use semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff;

//#region 🔖️Diff
pub fn diff(payload: &ResizePaintTexture, base: &LowpolySnapshot) -> protocol::MutationOutcome<LowpolyDiff> {
    let Some(object) = base.objects.iter().find(|object| object.id == payload.object_id) else {
        return semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_vanished_target(&payload.object_id, format!("Object \"{}\" does not exist.", payload.object_id));
    };
    if !LOWPOLY_PAINT_TEXTURE_SIZES.contains(&payload.size) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "the paint texture side is not one of the offered sides", [payload.object_id.clone()]);
    }
    let side = object.texture_side();
    if payload.size as usize == side {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("The paint texture of object \"{}\" already has that size.", payload.object_id));
    }
    let mut layers = Vec::new();
    for (index, layer) in object.paint_layers.iter().enumerate() {
        if let Err(error) = layer.validate_pixels() {
            return protocol::MutationOutcome::fatal("lowpoly.paint.invalid-texture", error.to_string(), [payload.object_id.clone()]);
        }
        if !layer.pixels.is_empty() {
            layers.push((index, LowpolyPaintLayer { pixels: resample_paint(&layer.pixels, side, payload.size as usize, payload.smooth), ..layer.clone() }));
        }
    }
    protocol::MutationOutcome::new(diff_resize_paint_texture(payload.object_id.clone(), payload.size, layers))
}
//#endregion 🔖️Diff
