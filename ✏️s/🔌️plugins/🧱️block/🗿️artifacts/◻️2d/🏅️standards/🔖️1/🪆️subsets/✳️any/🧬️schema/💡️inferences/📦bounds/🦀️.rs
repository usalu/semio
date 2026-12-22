//! 📦 `bounds` — one named inference: geometric bounding box + vertex count over a node kind's rim
//! handle templates (`Block2dSnapshot::handles`), converting each handle's polar `angle`/`radius`
//! placement into cartesian rim coordinates. Block2d has no parent/child object graph (unlike
//! puzzle2d's flatten pipeline) — it is a single flat catalog of rim placements — so this is a
//! plain whole-snapshot derivation, not a per-entity `InferredField` chain.

use semio_s_artifact_block_2d_model::Block2dSnapshot;

//#region 🔖️Bounds
/// 📦️ Axis-aligned bounding box in the node kind's local (rim) space.
#[derive(Clone, Copy, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
pub struct BoundingBox2d {
    pub min: [f64; 2],
    pub max: [f64; 2],
}

/// 📦️ Aggregate geometric stats over `Block2dSnapshot::handles` — `None` bounding box for an
/// empty catalog (matches `Block2dSnapshot::default()`, satisfying the inference default law).
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
pub struct Block2dBounds {
    pub bounding_box: Option<BoundingBox2d>,
    pub vertex_count: u32,
}

/// 📦️ Computes `bounds` from a block2d snapshot — each rim handle template's polar `angle`
/// (radians) / `radius` placement is converted to cartesian `(radius·cos(angle), radius·sin(angle))`
/// and folded into the running min/max; an empty handle catalog yields `Block2dBounds::default()`.
pub fn compute_block2d_bounds(snapshot: &Block2dSnapshot) -> Block2dBounds {
    compute_block2d_bounds_checkpointed(snapshot, &mut || Ok(())).expect("a checkpoint that never refuses")
}

/// ⏸️ [`compute_block2d_bounds`] with a cancellation checkpoint every 4096 records.
pub fn compute_block2d_bounds_checkpointed(snapshot: &Block2dSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), semio_framework_value::ValueError>) -> Result<Block2dBounds, semio_framework_value::ValueError> {
    if snapshot.handles.is_empty() {
        return Ok(Block2dBounds::default());
    }
    let points: Vec<[f64; 2]> = snapshot.handles.iter().map(|handle| [handle.radius * handle.angle.cos(), handle.radius * handle.angle.sin()]).collect();
    let mut min = points[0];
    let mut max = points[0];
    for (at, point) in points[1..].iter().enumerate() {
        if at % 4096 == 0 {
            checkpoint()?;
        }
        for axis in 0..2 {
            min[axis] = min[axis].min(point[axis]);
            max[axis] = max[axis].max(point[axis]);
        }
    }
    Ok(Block2dBounds { bounding_box: Some(BoundingBox2d { min, max }), vertex_count: snapshot.handles.len() as u32 })
}
//#endregion 🔖️Bounds

#[cfg(test)]
//#region 🧪️Tests
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
