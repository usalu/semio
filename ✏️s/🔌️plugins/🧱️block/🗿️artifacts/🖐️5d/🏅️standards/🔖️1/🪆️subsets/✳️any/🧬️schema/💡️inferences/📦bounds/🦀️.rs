//! 📦 `bounds` — one named inference: geometric bounding box + vertex count over a part kind's rim
//! grip templates' 3d placement (`Block5dGripTemplate::position`/`radius_3d` — the part's
//! 3d-projection rim geometry; the parallel 2d `angle`/`radius_2d` half is left for a future
//! `bounds2d` inference should the board projection need its own footprint). Block5d has no
//! parent/child object graph — it is a single flat catalog of rim placements — so this is a plain
//! whole-snapshot derivation, not a per-entity `InferredField` chain.

use semio_s_artifact_block_5d_model::Block5dSnapshot;

//#region 🔖️Bounds
/// 📦️ Axis-aligned bounding box in the part kind's local 3d space.
#[derive(Clone, Copy, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
pub struct BoundingBox3d {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// 📦️ Aggregate geometric stats over `Block5dSnapshot::grips`' 3d placements — `None` bounding box
/// for an empty catalog (matches `Block5dSnapshot::default()`, satisfying the inference default law).
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
pub struct Block5dBounds {
    pub bounding_box: Option<BoundingBox3d>,
    pub vertex_count: u32,
}

/// 📦️ Computes `bounds` from a block5d snapshot — each rim grip template contributes its 3d
/// `position` inflated by its own `radius_3d` (the rim placement's physical footprint in the 3d
/// projection) to the running min/max; an empty grip catalog yields `Block5dBounds::default()`.
pub fn compute_block5d_bounds(snapshot: &Block5dSnapshot) -> Block5dBounds {
    compute_block5d_bounds_checkpointed(snapshot, &mut || Ok(())).expect("a checkpoint that never refuses")
}

/// ⏸️ [`compute_block5d_bounds`] with a cancellation checkpoint every 4096 records.
pub fn compute_block5d_bounds_checkpointed(snapshot: &Block5dSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), semio_framework_value::ValueError>) -> Result<Block5dBounds, semio_framework_value::ValueError> {
    let Some(first) = snapshot.grips.first() else {
        return Ok(Block5dBounds::default());
    };
    let mut min = [first.position[0] - first.radius_3d, first.position[1] - first.radius_3d, first.position[2] - first.radius_3d];
    let mut max = [first.position[0] + first.radius_3d, first.position[1] + first.radius_3d, first.position[2] + first.radius_3d];
    for (at, grip) in snapshot.grips[1..].iter().enumerate() {
        if at % 4096 == 0 {
            checkpoint()?;
        }
        for axis in 0..3 {
            min[axis] = min[axis].min(grip.position[axis] - grip.radius_3d);
            max[axis] = max[axis].max(grip.position[axis] + grip.radius_3d);
        }
    }
    Ok(Block5dBounds { bounding_box: Some(BoundingBox3d { min, max }), vertex_count: snapshot.grips.len() as u32 })
}
//#endregion 🔖️Bounds

#[cfg(test)]
//#region 🧪️Tests
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
