//! 🧮️ fem2d snapshot's `nodes`/`elements` alone. A whole-snapshot scalar (not per-entity), so this
//! 📦 `bounds` — one named inference: the plan-view extent and entity counts derivable from a
//! leaf holds a plain pure function rather than an `InferredField` dependency chain — nothing here
//! benefits from per-entity incremental caching, unlike `puzzle3d`'s `flatPosition`.

use crate::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;

//#region 🔖️Bounds
/// 📦️ Axis-aligned plan-view bounding box in meters (empty snapshot: both corners at the origin).
#[derive(Clone, Copy, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Fem2dBoundingBox {
    pub min: [f64; 2],
    pub max: [f64; 2],
}

/// 📦️ `bounds` — plan-view extent plus node/element counts.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct Fem2dBounds {
    pub bounding_box: Fem2dBoundingBox,
    pub node_count: u32,
    pub element_count: u32,
}

/// 📦️ Computes `bounds` from a fem2d snapshot's `nodes`/`elements` — the min/max plan-view extent
/// of every node's `(x, y)`, plus their counts. Empty `nodes` yields the origin-degenerate box.
pub fn compute_fem2d_bounds(snapshot: &Fem2dSnapshot) -> Fem2dBounds {
    compute_fem2d_bounds_checkpointed(snapshot, &mut || Ok(())).expect("a checkpoint that never refuses")
}

/// ⏸️ [`compute_fem2d_bounds`] with a cancellation checkpoint every 4096 records.
pub fn compute_fem2d_bounds_checkpointed(snapshot: &Fem2dSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), semio_framework_value::ValueError>) -> Result<Fem2dBounds, semio_framework_value::ValueError> {
    let mut min = [f64::INFINITY; 2];
    let mut max = [f64::NEG_INFINITY; 2];
    for (at, node) in snapshot.nodes.iter().enumerate() {
        if at % 4096 == 0 {
            checkpoint()?;
        }
        min[0] = min[0].min(node.x);
        min[1] = min[1].min(node.y);
        max[0] = max[0].max(node.x);
        max[1] = max[1].max(node.y);
    }
    if snapshot.nodes.is_empty() {
        min = [0.0; 2];
        max = [0.0; 2];
    }
    Ok(Fem2dBounds { bounding_box: Fem2dBoundingBox { min, max }, node_count: snapshot.nodes.len() as u32, element_count: snapshot.elements.len() as u32 })
}
//#endregion 🔖️Bounds
