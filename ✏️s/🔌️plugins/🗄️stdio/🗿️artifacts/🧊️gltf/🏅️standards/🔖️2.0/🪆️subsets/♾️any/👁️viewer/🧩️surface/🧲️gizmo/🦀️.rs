//! 🧲️ What the move, rotate and scale gizmo acts on: the selected subtree roots and their shared centre in the Z-up scene frame.

use super::{entity_index, math};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{GltfAnimationPath, GltfDocument};
use std::collections::BTreeSet;

/// 🌳️ The selected nodes that have no selected ancestor, ascending, so that no node moves twice.
pub fn roots(document: &GltfDocument, selected: &[String]) -> Vec<usize> {
    let chosen: BTreeSet<usize> = selected.iter().filter_map(|id| entity_index(id, "node")).filter(|index| *index < document.nodes.len()).collect();
    let parents = math::parents(document);
    chosen
        .iter()
        .copied()
        .filter(|index| {
            let mut at = parents[*index];
            for _ in 0..parents.len() {
                let Some(parent) = at else { return true };
                if chosen.contains(&parent) {
                    return false;
                }
                at = parents[parent];
            }
            true
        })
        .collect()
}

/// 🎯️ The mean world position of `nodes` in the scene frame.
pub fn pivot(document: &GltfDocument, nodes: &[usize]) -> Option<[f64; 3]> {
    if nodes.is_empty() {
        return None;
    }
    let parents = math::parents(document);
    let worlds: Vec<math::Matrix> = nodes.iter().map(|index| scene_assembly::to_scene(math::world_matrix(document, &parents, *index))).collect();
    Some(std::array::from_fn(|axis| worlds.iter().map(|world| world[12 + axis]).sum::<f64>() / worlds.len() as f64))
}

/// 🎞️ Whether dragging `node` would fight playback or show nothing: an animation drives its transform, or its mesh follows a skin.
pub fn driven(document: &GltfDocument, node: usize) -> bool {
    document.nodes.get(node).is_some_and(|record| record.skin.is_some())
        || document.animations.iter().flat_map(|animation| &animation.channels).any(|channel| channel.target.node == Some(node) && matches!(channel.target.path, GltfAnimationPath::Translation | GltfAnimationPath::Rotation | GltfAnimationPath::Scale))
}

/// 🧲️ The gizmo anchor of a selection, `None` when nothing movable is selected or one of its roots is hidden or driven.
pub fn anchor(document: &GltfDocument, selected: &[String], hidden: &BTreeSet<usize>) -> Option<[f64; 3]> {
    let roots = roots(document, selected);
    if roots.iter().any(|node| hidden.contains(node) || driven(document, *node)) {
        return None;
    }
    pivot(document, &roots)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
