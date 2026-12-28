//! 🚩️ Sets one flag of several layers in one edit: the layer list's eye and lock buttons, for one row or a swept range.
//! @see ./🧬️schema/🔣️.json

use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{find_drawing_layer, layer_base};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;

/// 🚩️ The flags the layer list shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerFlag {
    Visible,
    Locked,
}

/// 🔀️ Turns `flag` of the first named layer around and gives every named layer that value; layers that already have it and
/// ids that name no layer add nothing, so one dispatch is one undo step.
pub fn toggle_layer_flag(document: &DrawingSnapshot, ids: &[String], flag: LayerFlag) -> Vec<DrawingMutation> {
    let mut seen = std::collections::BTreeSet::new();
    let layers = ids.iter().filter(|id| seen.insert(id.as_str())).filter_map(|id| find_drawing_layer(document, id).map(layer_base)).collect::<Vec<_>>();
    let read = |base: &semio_s_artifact_draw_drawing_model::DrawingLayerBase| match flag {
        LayerFlag::Visible => base.visible,
        LayerFlag::Locked => base.locked,
    };
    let Some(target) = layers.first().map(|base| !read(base)) else { return Vec::new() };
    layers
        .into_iter()
        .filter(|base| read(base) != target)
        .map(|base| match flag {
            LayerFlag::Visible => semio_s_artifact_draw_drawing_metadata::set_layer_visible::mutation::set_layer_visible(base.id.clone(), target),
            LayerFlag::Locked => semio_s_artifact_draw_drawing_metadata::set_layer_locked::mutation::set_layer_locked(base.id.clone(), target),
        })
        .collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
