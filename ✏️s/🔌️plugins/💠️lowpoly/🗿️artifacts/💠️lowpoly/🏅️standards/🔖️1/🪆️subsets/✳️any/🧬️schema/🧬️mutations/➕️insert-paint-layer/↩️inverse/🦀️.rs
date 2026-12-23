//! ↩️ `insert-paint-layer` — undo is `remove-paint-layer` at the same (now-final) index.

use super::InsertPaintLayer;
use crate::remove_paint_layer;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<crate::remove_paint_layer::RemovePaintLayer>>(payload: &InsertPaintLayer, base: &LowpolySnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok((|| {
    let Some(object) = base.objects.iter().find(|object| object.id == payload.object_id) else {
        return Vec::new();
    };
    vec![Op::from(remove_paint_layer::RemovePaintLayer { object_id: payload.object_id.clone(), index: payload.index.min(object.paint_layers.len()), layer_id: None })]

    })())
}
//#endregion 🔖️Inverse
