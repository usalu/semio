//! 📦 `bounds` — the spatial min/max bounding box over every real `IFCCARTESIANPOINT((x,y,z));`
//! entity in `entities` (buildingSMART IFC4, ISO 10303-21 Part-21 syntax over IFC4's own EXPRESS
//! schema — https://www.iso.org/standard/70303.html). `IfcSnapshot` owns its own typed model
//! (`IfcEntity`/`IfcValue`, never the shared `Part21Document` — see the sibling
//! `📸️snapshot/🦀️.rs` doc comment), so this fold matches on `entity.name` directly and
//! reads coordinates via `IfcValue::as_aggregate`/`IfcValue::as_real`. A point's missing 3rd (z)
//! component defaults to `0.0` — the same convention `engine::spatial::cartesian_point` already
//! uses for honestly-2D placements. A pure whole-snapshot scalar (one min/max fold) — no
//! `InferredField` needed.

use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcValue;
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcSnapshot;

//#region 🔖️Bounds
/// 📦️ IFC4's `IFCCARTESIANPOINT`-derived spatial bounding box.
#[derive(Clone, Copy, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(rename_all = "camelCase")]
pub struct IfcBounds {
    pub min: [f64; 3],
    pub max: [f64; 3],
    pub point_count: u32,
}

/// 🩹 Hand-rolled: an empty entity set has no honest min/max — `[0,0,0]`/`[0,0,0]` matches what
/// `compute_ifc_bounds` returns for zero `IFCCARTESIANPOINT` entities (the fold's identity
/// value), keeping the inference-default law correct.
impl Default for IfcBounds {
    fn default() -> Self {
        Self { min: [0.0, 0.0, 0.0], max: [0.0, 0.0, 0.0], point_count: 0 }
    }
}

/// 📦️ Computes [`IfcBounds`] by folding every `IFCCARTESIANPOINT` entity's coordinate aggregate
/// (`args.first()`, no leading label arg — `IfcCartesianPoint.Coordinates` is IFC4's own sole
/// attribute, unlike STEP AP214's `CARTESIAN_POINT('label',(x,y,z))` shape). `name` is matched
/// case-insensitively even though this format's own convention always persists it uppercase.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn compute_ifc_bounds(snapshot: &IfcSnapshot) -> IfcBounds {
    compute_ifc_bounds_checkpointed(snapshot, &mut || Ok(())).expect("a checkpoint that never refuses")
}

/// ⏸️ [`compute_ifc_bounds`] with a cancellation checkpoint every 4096 records.
pub fn compute_ifc_bounds_checkpointed(snapshot: &IfcSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), semio_framework_value::ValueError>) -> Result<IfcBounds, semio_framework_value::ValueError> {
    let mut min = [0.0f64; 3];
    let mut max = [0.0f64; 3];
    let mut seen = false;
    let mut point_count = 0u32;

    for (at, entity) in snapshot.entities.iter().enumerate() {
        if at % 4096 == 0 {
            checkpoint()?;
        }
        if !entity.name.eq_ignore_ascii_case("IFCCARTESIANPOINT") {
            continue;
        }
        let Some(coords) = entity.args.first().and_then(IfcValue::as_aggregate) else { continue };
        let p = [coords.first().and_then(IfcValue::as_real).unwrap_or(0.0), coords.get(1).and_then(IfcValue::as_real).unwrap_or(0.0), coords.get(2).and_then(IfcValue::as_real).unwrap_or(0.0)];
        point_count += 1;
        if !seen {
            min = p;
            max = p;
            seen = true;
        } else {
            for i in 0..3 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
        }
    }

    Ok(IfcBounds { min, max, point_count })
}
//#endregion 🔖️Bounds

#[cfg(test)]
//#region 🧪️Tests
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
