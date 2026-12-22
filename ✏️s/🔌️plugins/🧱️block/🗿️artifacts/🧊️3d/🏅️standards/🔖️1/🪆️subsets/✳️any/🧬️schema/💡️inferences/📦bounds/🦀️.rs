//! 📦 `bounds` — one named inference: geometric bounding box + vertex count over an object kind's
//! rim vortex templates (`Block3dSnapshot::vortices`). Block3d has no parent/child object graph
//! (unlike puzzle3d's `flatPosition`) — it is a single flat catalog of rim placements — so this is
//! a plain whole-snapshot derivation, not a per-entity `InferredField` chain: every vortex
//! contributes independently to one aggregate box, there is nothing to invalidate incrementally.

use semio_s_artifact_block_3d_model::Block3dSnapshot;

//#region 🔖️Bounds
/// 📦️ Axis-aligned bounding box in the object kind's local space.
#[derive(Clone, Copy, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
pub struct BoundingBox3d {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// 📦️ Aggregate geometric stats over `Block3dSnapshot::vortices` — `None` bounding box for an
/// empty catalog (matches `Block3dSnapshot::default()`, satisfying the inference default law).
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
pub struct Block3dBounds {
    pub bounding_box: Option<BoundingBox3d>,
    pub vertex_count: u32,
}

/// 📦️ Computes `bounds` from a block3d snapshot — each rim vortex template contributes its
/// `position` inflated by its own `radius` (the rim placement's physical footprint) to the
/// running min/max; an empty vortex catalog yields `Block3dBounds::default()`.
pub fn compute_block3d_bounds(snapshot: &Block3dSnapshot) -> Block3dBounds {
    compute_block3d_bounds_checkpointed(snapshot, &mut || Ok(())).expect("a checkpoint that never refuses")
}

/// ⏸️ [`compute_block3d_bounds`] with a cancellation checkpoint every 4096 records.
pub fn compute_block3d_bounds_checkpointed(snapshot: &Block3dSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), semio_framework_value::ValueError>) -> Result<Block3dBounds, semio_framework_value::ValueError> {
    let Some(first) = snapshot.vortices.first() else {
        return Ok(Block3dBounds::default());
    };
    let mut min = [first.position[0] - first.radius, first.position[1] - first.radius, first.position[2] - first.radius];
    let mut max = [first.position[0] + first.radius, first.position[1] + first.radius, first.position[2] + first.radius];
    for (at, vortex) in snapshot.vortices[1..].iter().enumerate() {
        if at % 4096 == 0 {
            checkpoint()?;
        }
        for axis in 0..3 {
            min[axis] = min[axis].min(vortex.position[axis] - vortex.radius);
            max[axis] = max[axis].max(vortex.position[axis] + vortex.radius);
        }
    }
    Ok(Block3dBounds { bounding_box: Some(BoundingBox3d { min, max }), vertex_count: snapshot.vortices.len() as u32 })
}
//#endregion 🔖️Bounds

#[cfg(test)]
//#region 🧪️Tests
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
