//! 📦 `bounds` — the 3D min/max bounding box over every entity's own point-valued fields, folding
//! both top-level `entities` AND every `blocks[].entities` (a block reference's own nested
//! entities are real placed geometry, not opaque — this walk includes them, ignoring
//! `Insert.position`'s own referenced block content since resolving `block_name` back to its
//! `DxfBlock` and applying its own transform (`scale`/`rotation`) is a referential-invariant
//! concern out of scope for this pure structural fold, same rule semio-cad applies to its own
//! `Insert`). `Circle`/`Arc` contribute their FULL circle's bounding box (`center ± radius` on
//! every axis) rather than the arc's own tighter angular sweep — an honest superset, not a
//! heuristic understatement. `Other` (raw-retained unknown entity kinds — `3DFACE`, `POINT`,
//! `DIMENSION`, …) carries no typed point field, so it is counted in `entityCount` but
//! contributes nothing to the fold — never fabricated. A pure whole-snapshot scalar (one min/max
//! fold) — no `InferredField` needed.

use crate::schema::snapshot::{DxfEntity, DxfArc, DxfCircle, DxfInsert, DxfLine, DxfOther, DxfPolyline, DxfSolid, DxfText, DxfSnapshot};

//#region 🔖️Bounds
/// 📦️ Dxf's entity-derived 3D bounding box.
#[derive(Clone, Copy, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct DxfBounds {
    pub min: [f64; 3],
    pub max: [f64; 3],
    pub entity_count: u32,
}

/// 🩹 Hand-rolled: an empty entity set has no honest min/max — `[0,0,0]`/`[0,0,0]` matches what
/// `compute` returns for zero entities (the fold's identity value), keeping the inference-default
/// law correct.
impl Default for DxfBounds {
    fn default() -> Self {
        Self { min: [0.0, 0.0, 0.0], max: [0.0, 0.0, 0.0], entity_count: 0 }
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn expand(min: &mut [f64; 3], max: &mut [f64; 3], seen: &mut bool, p: [f64; 3]) {
    if !*seen {
        *min = p;
        *max = p;
        *seen = true;
        return;
    }
    for i in 0..3 {
        min[i] = min[i].min(p[i]);
        max[i] = max[i].max(p[i]);
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn expand_sphere(min: &mut [f64; 3], max: &mut [f64; 3], seen: &mut bool, center: [f64; 3], radius: f64) {
    let lo = [center[0] - radius, center[1] - radius, center[2] - radius];
    let hi = [center[0] + radius, center[1] + radius, center[2] + radius];
    expand(min, max, seen, lo);
    expand(min, max, seen, hi);
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn expand_entity(min: &mut [f64; 3], max: &mut [f64; 3], seen: &mut bool, entity: &DxfEntity) {
    match entity {
        DxfEntity::Line(DxfLine { start, end, .. }) => {
            expand(min, max, seen, *start);
            expand(min, max, seen, *end);
        }
        DxfEntity::Circle(DxfCircle { center, radius, .. }) | DxfEntity::Arc(DxfArc { center, radius, .. }) => {
            expand_sphere(min, max, seen, *center, *radius);
        }
        DxfEntity::Polyline(DxfPolyline { vertices, .. }) => {
            for v in vertices {
                expand(min, max, seen, [v.x, v.y, v.z]);
            }
        }
        DxfEntity::Text(DxfText { position, .. }) => expand(min, max, seen, *position),
        DxfEntity::Solid(DxfSolid { points, .. }) => {
            for p in points {
                expand(min, max, seen, *p);
            }
        }
        DxfEntity::Insert(DxfInsert { position, .. }) => expand(min, max, seen, *position),
        DxfEntity::LwPolyline(e) => e.vertices.iter().for_each(|v| expand(min, max, seen, [v.x, v.y, e.elevation])),
        DxfEntity::Ellipse(e) => expand_sphere(min, max, seen, e.center, e.major_axis.iter().map(|v| v * v).sum::<f64>().sqrt() * e.ratio.abs().max(1.0)),
        DxfEntity::Spline(e) => e.control_points.iter().chain(&e.fit_points).for_each(|p| expand(min, max, seen, *p)),
        DxfEntity::MText(e) => expand(min, max, seen, e.position),
        DxfEntity::Face3d(e) => e.points.iter().for_each(|p| expand(min, max, seen, *p)),
        DxfEntity::Point(e) => expand(min, max, seen, e.position),
        DxfEntity::Mesh(e) => e.vertices.iter().for_each(|p| expand(min, max, seen, *p)),
        DxfEntity::PolyfaceMesh(e) => e.vertices.iter().for_each(|p| expand(min, max, seen, *p)),
        DxfEntity::Other(DxfOther { .. }) => {}
    }
}

/// 📦️ Computes [`DxfBounds`] over every top-level `entities` record plus every block's own
/// nested `entities` — see module doc comment for the per-variant bounding rule.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn compute_dxf_bounds(snapshot: &DxfSnapshot) -> DxfBounds {
    compute_dxf_bounds_checkpointed(snapshot, &mut || Ok(())).expect("a checkpoint that never refuses")
}

/// ⏸️ [`compute_dxf_bounds`] with a cancellation checkpoint every 4096 records.
pub fn compute_dxf_bounds_checkpointed(snapshot: &DxfSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), semio_framework_value::ValueError>) -> Result<DxfBounds, semio_framework_value::ValueError> {
    let mut min = [0.0, 0.0, 0.0];
    let mut max = [0.0, 0.0, 0.0];
    let mut seen = false;
    let mut entity_count = 0u32;

    let entities = snapshot.entities.iter().chain(snapshot.blocks.iter().flat_map(|b| b.entities.iter()));
    for (at, entity) in entities.enumerate() {
        if at % 4096 == 0 {
            checkpoint()?;
        }
        entity_count += 1;
        expand_entity(&mut min, &mut max, &mut seen, entity);
    }

    Ok(DxfBounds { min, max, entity_count })
}
//#endregion 🔖️Bounds

#[cfg(test)]
//#region 🧪️Tests
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
