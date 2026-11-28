//! ↩️ `change-layer-depth-bottom` inverse: restores the previous `depth_bottom`.

use crate::change_layer_depth_bottom::ChangeLayerDepthBottom;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeLayerDepthBottom, base: &En1997Snapshot) -> Option<crate::change_layer_depth_bottom::ChangeLayerDepthBottom> {
    match base.layers.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeLayerDepthBottom { id: payload.id.clone(), new_depth_bottom: row.depth_bottom }),
        None => None,
    }
}
