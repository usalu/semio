//! ↩️ `duplicate-paint-layer` — undo removes the copy above the source; missing source ⇒ `Vec::new()`.

use super::DuplicatePaintLayer;
use crate::remove_paint_layer;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<crate::remove_paint_layer::RemovePaintLayer>>(payload: &DuplicatePaintLayer, base: &LowpolySnapshot) -> Vec<Op> {
    let Some(index) = base.objects.iter().find(|object| object.id == payload.object_id).and_then(|object| object.layer_position(payload.index, payload.layer_id.as_deref())) else {
        return Vec::new();
    };
    vec![Op::from(remove_paint_layer::RemovePaintLayer { object_id: payload.object_id.clone(), index: index + 1, layer_id: None })]
}
//#endregion 🔖️Inverse
