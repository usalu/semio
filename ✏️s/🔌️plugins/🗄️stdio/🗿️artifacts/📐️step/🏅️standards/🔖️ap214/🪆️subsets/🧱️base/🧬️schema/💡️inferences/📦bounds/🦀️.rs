//! 📦 `bounds` — the spatial min/max bounding box over every real
//! `CARTESIAN_POINT('label',(x,y,z));` entity in `entities` (ISO 10303-21 AP214, Automotive
//! Design — https://www.iso.org/standard/63151.html). Unlike `🏗️ifc`'s `IFCCARTESIANPOINT`
//! (whose sole EXPRESS attribute IS the coordinate list), AP214's `CARTESIAN_POINT` has a leading
//! `label: STRING` attribute before `coordinates: LIST OF REAL` (confirmed against this
//! subset's own `📸️snapshot/🦀️.rs` fixture: `CARTESIAN_POINT('',(0.,0.,0.));` — args[0]
//! is the label, args[1] the coordinate aggregate) — so this fold scans `entity.args` for the
//! first `Aggregate` whose members are ALL real/integer-convertible with 2-4 items, rather than
//! assuming `args.first()`, honestly tolerating either arg order a real AP214 exporter might use.
//! `StepValue` has no `as_aggregate`/`as_real` helper methods of its own (unlike `IfcValue`), so
//! this fold matches its variants directly. A point's missing 3rd (z) component defaults to
//! `0.0`, same convention `🏗️ifc`'s bounds fold uses for honestly-2D placements. A pure
//! whole-snapshot scalar (one min/max fold) — no `InferredField` needed.

use semio_s_artifact_stdio_step_snapshot::standards::v_ap214::subsets::base::schema::snapshot::StepValue;
use semio_s_artifact_stdio_step_snapshot::standards::v_ap214::subsets::base::schema::snapshot::StepSnapshot;

//#region 🔖️Bounds
/// 📦️ STEP AP214's `CARTESIAN_POINT`-derived spatial bounding box.
#[derive(Clone, Copy, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(rename_all = "camelCase")]
pub struct StepBounds {
    pub min: [f64; 3],
    pub max: [f64; 3],
    pub point_count: u32,
}

/// 🩹 Hand-rolled: an empty entity set has no honest min/max — `[0,0,0]`/`[0,0,0]` matches what
/// `compute_step_bounds` returns for zero `CARTESIAN_POINT` entities (the fold's identity value),
/// keeping the inference-default law correct.
impl Default for StepBounds {
    fn default() -> Self {
        Self { min: [0.0, 0.0, 0.0], max: [0.0, 0.0, 0.0], point_count: 0 }
    }
}

/// 🔢️ `StepValue::Real`/`Integer` -> `f64`, mirroring `IfcValue::as_real`/`Part21Value::as_real`
/// since `StepValue` itself has no such helper.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn step_value_as_real(v: &StepValue) -> Option<f64> {
    match v {
        StepValue::Real(r) => Some(*r),
        StepValue::Integer(i) => Some(*i as f64),
        _ => None,
    }
}

/// 🔍️ Finds `entity.args`'s coordinate aggregate: the first `Aggregate` of 2-4 members, every
/// member real/integer-convertible — tolerates AP214's real `('label',(x,y,z))` arg order (the
/// aggregate at index 1) without assuming a fixed position.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn coordinate_aggregate(args: &[StepValue]) -> Option<Vec<f64>> {
    args.iter().find_map(|v| match v {
        StepValue::Aggregate(items) if (2..=4).contains(&items.len()) => {
            let reals: Vec<f64> = items.iter().filter_map(step_value_as_real).collect();
            (reals.len() == items.len()).then_some(reals)
        }
        _ => None,
    })
}

/// 📦️ Computes [`StepBounds`] by folding every `CARTESIAN_POINT` entity's coordinate aggregate
/// (found via [`coordinate_aggregate`], honest about AP214's real leading-label arg shape).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn compute_step_bounds(snapshot: &StepSnapshot) -> StepBounds {
    compute_step_bounds_checkpointed(snapshot, &mut || Ok(())).expect("a checkpoint that never refuses")
}

/// ⏸️ [`compute_step_bounds`] with a cancellation checkpoint every 4096 records.
pub fn compute_step_bounds_checkpointed(snapshot: &StepSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), semio_framework_value::ValueError>) -> Result<StepBounds, semio_framework_value::ValueError> {
    let mut min = [0.0f64; 3];
    let mut max = [0.0f64; 3];
    let mut seen = false;
    let mut point_count = 0u32;

    for (at, entity) in snapshot.entities.iter().enumerate() {
        if at % 4096 == 0 {
            checkpoint()?;
        }
        if !entity.name.eq_ignore_ascii_case("CARTESIAN_POINT") {
            continue;
        }
        let Some(coords) = coordinate_aggregate(&entity.args) else { continue };
        let p = [coords.first().copied().unwrap_or(0.0), coords.get(1).copied().unwrap_or(0.0), coords.get(2).copied().unwrap_or(0.0)];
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

    Ok(StepBounds { min, max, point_count })
}
//#endregion 🔖️Bounds

#[cfg(test)]
//#region 🧪️Tests
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
