//! ↩️ `change-layer-adjustment-kind` inverse — the old kind from `base` with the old value, or `null`, of every parameter the
//! change writes. Not an `Adjustment`, or missing target ⇒ `Vec::new()`.

use semio_s_artifact_raster_raster_model::find_layer;
use semio_s_artifact_raster_raster_model::{RasterAdjustmentValue, RasterLayerNode};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_framework_value::DslValue;

use crate::change_layer_adjustment_kind::diff::reset_names;
use crate::change_layer_adjustment_kind::mutation::ChangeLayerAdjustmentKind;

//#region 🔖️Inverse
pub fn inverse<Op: From<ChangeLayerAdjustmentKind>>(payload: &ChangeLayerAdjustmentKind, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(match find_layer(&base.layers, &payload.layer_id) {
        Some(RasterLayerNode::Adjustment { adjustment_kind, params, .. }) => {
            let restored = (*adjustment_kind != payload.new_adjustment_kind || payload.params.is_some()).then(|| {
                RasterAdjustmentValue::new(DslValue::object(reset_names(&payload.new_adjustment_kind, adjustment_kind).into_iter().map(|name| (name.into(), params.get(name).cloned().unwrap_or(DslValue::Null)))))
            });
            vec![Op::from(ChangeLayerAdjustmentKind { layer_id: payload.layer_id.clone(), new_adjustment_kind: adjustment_kind.clone(), params: restored })]
        }
        _ => Vec::new(),
    })
}
//#endregion 🔖️Inverse
