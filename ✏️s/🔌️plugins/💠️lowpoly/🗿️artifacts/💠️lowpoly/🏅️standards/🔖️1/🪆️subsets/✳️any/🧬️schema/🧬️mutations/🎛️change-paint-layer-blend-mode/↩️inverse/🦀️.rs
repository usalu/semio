//! ↩️ `change-paint-layer-blend-mode` — undo restores the base-state blend mode; missing
//! object/index ⇒ `Vec::new()`.

use super::ChangePaintLayerBlendMode;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Inverse
pub fn inverse<Op: From<crate::change_paint_layer_blend_mode::ChangePaintLayerBlendMode>>(payload: &ChangePaintLayerBlendMode, base: &LowpolySnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok((|| {
    let Some((index, layer)) = base.objects.iter().find(|object| object.id == payload.object_id).and_then(|object| object.layer_position(payload.index, payload.layer_id.as_deref()).map(|index| (index, &object.paint_layers[index]))) else {
        return Vec::new();
    };
    vec![Op::from(ChangePaintLayerBlendMode { object_id: payload.object_id.clone(), index, new_blend_mode: layer.blend_mode.clone(), layer_id: None })]

    })())
}
//#endregion 🔖️Inverse
