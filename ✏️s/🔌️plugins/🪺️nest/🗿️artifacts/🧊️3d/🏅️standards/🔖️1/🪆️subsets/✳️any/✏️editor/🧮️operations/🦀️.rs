//! 🧮️ Every editor command that rearranges placements, as pure functions from a document to the mutations of one history entry.

use crate::problem::{Nest3dProblem, Nest3dProblemError};
use crate::scene::{self, bins, bodies, key_id, multiply, parse_key, rotate, Body, V3};
use crate::schema::mutations::change_part::ChangePart;
use crate::schema::mutations::move_placements::MovePlacements;
use crate::schema::mutations::pin_placements::PinPlacements;
use crate::schema::mutations::unpin_placements::UnpinPlacements;
use crate::schema::mutations::unplace_placements::UnplacePlacements;
use crate::schema::snapshot::{Nest3dSnapshot, Placement3d, PlacementKey};
use crate::Nest3dMutation;
use semio_s_plugin_nest_spatial::{Advance, Hold, SpatialNester};
use std::collections::{BTreeMap, BTreeSet};

/// 📏️ Fine and coarse nudge distances in millimetres.
pub const NUDGE_MM: [f64; 2] = [1.0, 10.0];
const FILL_QUANTA: usize = 256;

/// 🎯️ The placements named by ids, in document order; ids that name no placed copy are ignored.
pub fn targets(document: &Nest3dSnapshot, ids: &[String]) -> Vec<Placement3d> {
    let keys: BTreeSet<PlacementKey> = ids.iter().filter_map(|id| parse_key(id)).collect();
    document.placements.iter().filter(|row| keys.contains(&row.placement_key())).cloned().collect()
}

fn moves(changed: Vec<Placement3d>) -> Vec<Nest3dMutation> {
    if changed.is_empty() {
        return Vec::new();
    }
    vec![Nest3dMutation::MovePlacements(MovePlacements { placements: changed })]
}

fn translated(row: &Placement3d, delta: V3) -> Placement3d {
    let mut next = row.clone();
    next.pose.x += delta[0];
    next.pose.y += delta[1];
    next.pose.z += delta[2];
    next
}

fn still(delta: V3) -> bool {
    delta.iter().all(|c| c.abs() < 1e-9)
}

/// ✋️ Shifts the named placed copies by one offset.
pub fn shift(document: &Nest3dSnapshot, ids: &[String], delta: V3) -> Vec<Nest3dMutation> {
    if still(delta) {
        return Vec::new();
    }
    moves(targets(document, ids).iter().map(|row| translated(row, delta)).collect())
}

fn chosen(document: &Nest3dSnapshot, ids: &[String]) -> Vec<Body> {
    bodies(document, &document.placements).into_iter().filter(|body| ids.contains(&body.id)).collect()
}

fn common_centre(bodies: &[Body]) -> V3 {
    let count = bodies.len().max(1) as f64;
    [0, 1, 2].map(|i| bodies.iter().map(|body| body.centre()[i]).sum::<f64>() / count)
}

/// 🎯️ Where the gizmo of the named copies stands, in millimetres: the point they turn about together, or the middle of those waiting.
pub fn pivot(document: &Nest3dSnapshot, ids: &[String]) -> Option<V3> {
    let (waiting, placed): (Vec<Body>, Vec<Body>) = chosen(document, ids).into_iter().partition(|body| body.staged);
    [placed, waiting].iter().find(|bodies| !bodies.is_empty()).map(|bodies| common_centre(bodies))
}

/// 🫳️ Drops the named copies, placed or waiting, `delta` away from where they are: each moves into the container copy under its new centre, snaps to whole millimetres and, alone, to the closest valid pose, and is pinned in the same entry when asked.
pub fn drop_by(document: &Nest3dSnapshot, ids: &[String], delta: V3, pin: bool, snap: bool) -> Vec<Nest3dMutation> {
    if still(delta) {
        return Vec::new();
    }
    let bins = bins(document);
    let dragged = chosen(document, ids);
    let single = dragged.len() == 1;
    let problem = if snap && single { Nest3dProblem::new(document).ok() } else { None };
    let mut changed = Vec::new();
    for body in dragged {
        let centre = body.centre();
        let target = scene::bin_at(&bins, [0, 1, 2].map(|i| centre[i] + delta[i]));
        let Some(target) = target.or_else(|| if body.staged { None } else { scene::bin_of(&bins, &body.row) }) else { continue };
        let mut next = body.row.clone();
        next.container_id.clone_from(&target.container_id);
        next.container_copy = target.copy;
        next.pose.x += body.offset[0] + delta[0] - target.offset[0];
        next.pose.y += body.offset[1] + delta[1] - target.offset[1];
        next.pose.z += body.offset[2] + delta[2] - target.offset[2];
        if snap {
            next.pose.x = next.pose.x.round();
            next.pose.y = next.pose.y.round();
            next.pose.z = next.pose.z.round();
            if let Some(valid) = problem.as_ref().and_then(|problem| problem.snap(&document.placements, &next)) {
                next.pose = valid.pose;
            }
        }
        next.pinned |= pin;
        if body.staged || next != body.row {
            changed.push(next);
        }
    }
    moves(changed)
}

/// 🔄️ Turns the named placed copies by the quaternion `[x, y, z, w]`: each about its own centre, or all about their common centre when `together`.
pub fn turn(document: &Nest3dSnapshot, ids: &[String], by: [f64; 4], together: bool) -> Vec<Nest3dMutation> {
    let turned: Vec<Body> = chosen(document, ids).into_iter().filter(|body| !body.staged).collect();
    let common = common_centre(&turned);
    let changed = turned
        .into_iter()
        .filter_map(|body| {
            let pivot = if together { common } else { body.centre() };
            let at = [body.row.pose.x + body.offset[0], body.row.pose.y + body.offset[1], body.row.pose.z + body.offset[2]];
            let arm = rotate(by, [0, 1, 2].map(|i| at[i] - pivot[i]));
            let pose = body.row.pose;
            let [qx, qy, qz, qw] = multiply(by, [pose.qx, pose.qy, pose.qz, pose.qw]);
            let mut next = body.row.clone();
            next.pose.x = pivot[0] + arm[0] - body.offset[0];
            next.pose.y = pivot[1] + arm[1] - body.offset[1];
            next.pose.z = pivot[2] + arm[2] - body.offset[2];
            (next.pose.qx, next.pose.qy, next.pose.qz, next.pose.qw) = (qx, qy, qz, qw);
            (next != body.row).then_some(next)
        })
        .collect();
    moves(changed)
}

fn per_container(document: &Nest3dSnapshot, ids: &[String]) -> BTreeMap<(String, u32), Vec<Body>> {
    let mut groups: BTreeMap<(String, u32), Vec<Body>> = BTreeMap::new();
    for body in chosen(document, ids).into_iter().filter(|body| !body.staged) {
        groups.entry((body.row.container_id.clone(), body.row.container_copy)).or_default().push(body);
    }
    groups
}

fn along(row: &Placement3d, axis: usize, delta: f64) -> Placement3d {
    let mut shift = [0.0; 3];
    shift[axis] = delta;
    translated(row, shift)
}

/// 🪞️ Mirrors where the named copies stand across the middle of their container along `axis`; the parts keep their shape.
pub fn mirror(document: &Nest3dSnapshot, ids: &[String], axis: usize) -> Vec<Nest3dMutation> {
    let bins = bins(document);
    let changed = per_container(document, ids)
        .into_values()
        .flatten()
        .filter_map(|body| {
            let bin = scene::bin_of(&bins, &body.row)?;
            let delta = bin.min[axis] + bin.max[axis] - 2.0 * body.centre()[axis];
            (delta.abs() > 1e-9).then(|| along(&body.row, axis, delta))
        })
        .collect();
    moves(changed)
}

/// 📐️ Lines the named copies of each container up along `axis`: `side` `-1` at their lowest face, `0` at their centres, `1` at their highest face.
pub fn align(document: &Nest3dSnapshot, ids: &[String], axis: usize, side: i8) -> Vec<Nest3dMutation> {
    let mut changed = Vec::new();
    for group in per_container(document, ids).values() {
        let low = group.iter().map(|body| body.min[axis]).fold(f64::INFINITY, f64::min);
        let high = group.iter().map(|body| body.max[axis]).fold(f64::NEG_INFINITY, f64::max);
        for body in group {
            let delta = match side {
                -1 => low - body.min[axis],
                1 => high - body.max[axis],
                _ => (low + high) / 2.0 - body.centre()[axis],
            };
            if delta.abs() > 1e-9 {
                changed.push(along(&body.row, axis, delta));
            }
        }
    }
    moves(changed)
}

/// ↔️ Spaces the centres of at least three copies per container evenly along `axis`.
pub fn distribute(document: &Nest3dSnapshot, ids: &[String], axis: usize) -> Vec<Nest3dMutation> {
    let mut changed = Vec::new();
    for mut group in per_container(document, ids).into_values().filter(|group| group.len() > 2) {
        group.sort_by(|a, b| a.centre()[axis].total_cmp(&b.centre()[axis]).then_with(|| a.id.cmp(&b.id)));
        let first = group[0].centre()[axis];
        let step = (group[group.len() - 1].centre()[axis] - first) / (group.len() - 1) as f64;
        for (index, body) in group.iter().enumerate() {
            let delta = first + step * index as f64 - body.centre()[axis];
            if delta.abs() > 1e-9 {
                changed.push(along(&body.row, axis, delta));
            }
        }
    }
    moves(changed)
}

/// 🗜️ Pushes the named unpinned copies (all of them when none is named), lowest first, to the closest valid pose towards the floor corner of their container.
pub fn compact(document: &Nest3dSnapshot, ids: &[String]) -> Result<Vec<Nest3dMutation>, Nest3dProblemError> {
    let problem = Nest3dProblem::new(document)?;
    let bins = bins(document);
    let named = targets(document, ids);
    let movable: BTreeSet<String> = if named.is_empty() { &document.placements } else { &named }.iter().filter(|row| !row.pinned).map(|row| key_id(&row.placement_key())).collect();
    let mut order: Vec<Body> = bodies(document, &document.placements).into_iter().filter(|body| movable.contains(&body.id)).collect();
    order.sort_by(|a, b| a.min[2].total_cmp(&b.min[2]).then(a.min[1].total_cmp(&b.min[1])).then(a.min[0].total_cmp(&b.min[0])).then_with(|| a.id.cmp(&b.id)));
    let mut layout = document.placements.clone();
    let mut changed = Vec::new();
    for body in order {
        let Some(bin) = scene::bin_of(&bins, &body.row) else { continue };
        let corner: V3 = [0, 1, 2].map(|i| bin.min[i] - body.min[i]);
        let Some(next) = problem.snap(&layout, &translated(&body.row, corner)) else { continue };
        let distance = |row: &Placement3d| [(row.pose.x - body.row.pose.x + body.min[0] - bin.min[0]), (row.pose.y - body.row.pose.y + body.min[1] - bin.min[1]), (row.pose.z - body.row.pose.z + body.min[2] - bin.min[2])].iter().map(|c| c * c).sum::<f64>();
        if distance(&next) + 1e-6 >= distance(&body.row) {
            continue;
        }
        if let Some(row) = layout.iter_mut().find(|row| row.part_id == next.part_id && row.copy == next.copy) {
            row.clone_from(&next);
        }
        changed.push(next);
    }
    changed.sort_by_key(Placement3d::placement_key);
    Ok(moves(changed))
}

/// 📥️ Places the waiting copies around the existing layout, which stays untouched.
pub fn fill_remaining(document: &Nest3dSnapshot) -> Result<Vec<Nest3dMutation>, String> {
    let taken: BTreeSet<PlacementKey> = document.placements.iter().map(Placement3d::placement_key).collect();
    if document.parts.iter().map(|part| u64::from(part.quantity)).sum::<u64>() <= taken.len() as u64 {
        return Ok(Vec::new());
    }
    let problem = Nest3dProblem::new(document).map_err(|error| error.id().to_string())?;
    let mut warm = problem.engine_placements(&document.placements);
    warm.iter_mut().for_each(|placement| placement.hold = Hold::Pinned);
    let mut nester = SpatialNester::new(problem.problem().clone(), &warm, document.rules.seed).map_err(|refusal| refusal.to_string())?;
    for _ in 0..FILL_QUANTA {
        if nester.step(&mut || true) == Advance::Exhausted || nester.best().unplaced.is_empty() {
            break;
        }
    }
    let added = problem.rows(&nester.best().placements).into_values().filter(|row| !taken.contains(&row.placement_key())).map(|row| Placement3d { pinned: false, ..row }).collect();
    Ok(moves(added))
}

/// ➕️ Raises each affected part's quantity and places the new copies beside the originals, as one entry.
pub fn duplicate(document: &Nest3dSnapshot, ids: &[String]) -> Vec<Nest3dMutation> {
    let mut by_part: BTreeMap<usize, Vec<Body>> = BTreeMap::new();
    for body in chosen(document, ids).into_iter().filter(|body| !body.staged) {
        by_part.entry(body.part).or_default().push(body);
    }
    let mut changes = Vec::new();
    let mut added = Vec::new();
    for (index, copies) in by_part {
        let part = &document.parts[index];
        let mut grown = part.clone();
        grown.quantity += u32::try_from(copies.len()).unwrap_or(0);
        for (offset, original) in copies.iter().enumerate() {
            let mut copy = along(&original.row, 0, original.max[0] - original.min[0]);
            copy.copy = part.quantity + u32::try_from(offset).unwrap_or(0);
            copy.pinned = false;
            added.push(copy);
        }
        changes.push(Nest3dMutation::ChangePart(ChangePart { part: grown }));
    }
    changes.extend(moves(added));
    changes
}

fn pin_rows(rows: &[Placement3d], pinned: bool) -> Vec<Nest3dMutation> {
    let keys: Vec<PlacementKey> = rows.iter().filter(|row| row.pinned != pinned).map(Placement3d::placement_key).collect();
    if keys.is_empty() {
        return Vec::new();
    }
    vec![if pinned { Nest3dMutation::PinPlacements(PinPlacements { keys }) } else { Nest3dMutation::UnpinPlacements(UnpinPlacements { keys }) }]
}

/// 📌️ Pins or releases the named copies that are not already there.
pub fn set_pinned(document: &Nest3dSnapshot, ids: &[String], pinned: bool) -> Vec<Nest3dMutation> {
    pin_rows(&targets(document, ids), pinned)
}

/// 📌️ Pins or releases every placement.
pub fn set_all_pinned(document: &Nest3dSnapshot, pinned: bool) -> Vec<Nest3dMutation> {
    pin_rows(&document.placements, pinned)
}

fn unplace_rows(rows: &[Placement3d]) -> Vec<Nest3dMutation> {
    if rows.is_empty() {
        return Vec::new();
    }
    vec![Nest3dMutation::UnplacePlacements(UnplacePlacements { keys: rows.iter().map(Placement3d::placement_key).collect() })]
}

/// 📤️ Takes the named copies out of their containers.
pub fn unplace(document: &Nest3dSnapshot, ids: &[String]) -> Vec<Nest3dMutation> {
    unplace_rows(&targets(document, ids))
}

/// 📤️ Takes every unpinned copy out of its container.
pub fn clear_unpinned(document: &Nest3dSnapshot) -> Vec<Nest3dMutation> {
    let rows: Vec<Placement3d> = document.placements.iter().filter(|row| !row.pinned).cloned().collect();
    unplace_rows(&rows)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
