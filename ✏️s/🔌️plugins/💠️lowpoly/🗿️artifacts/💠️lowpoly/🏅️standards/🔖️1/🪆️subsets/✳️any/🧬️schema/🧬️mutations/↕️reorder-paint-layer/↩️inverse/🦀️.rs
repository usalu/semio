//! ↩️ `reorder-paint-layer` — undo moves the layer back from where it landed; nothing moved ⇒ `Vec::new()`.

use super::ReorderPaintLayer;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<ReorderPaintLayer>>(payload: &ReorderPaintLayer, base: &LowpolySnapshot) -> Vec<Op> {
    let Some(object) = base.objects.iter().find(|object| object.id == payload.object_id) else {
        return Vec::new();
    };
    let Some(index) = object.layer_position(payload.index, payload.layer_id.as_deref()) else {
        return Vec::new();
    };
    let new_index = payload.new_index.min(object.paint_layers.len() - 1);
    if index == new_index {
        return Vec::new();
    }
    vec![Op::from(ReorderPaintLayer { object_id: payload.object_id.clone(), index: new_index, new_index: index, layer_id: None })]
}
//#endregion 🔖️Inverse
