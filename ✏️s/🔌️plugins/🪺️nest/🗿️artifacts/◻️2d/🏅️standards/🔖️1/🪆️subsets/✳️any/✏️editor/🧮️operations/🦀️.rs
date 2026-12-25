//! 🧮️ Every editor command that rearranges placements, as pure functions from a document to the mutations of one history entry.

use crate::inferences::conversion;
use crate::scene::{self, Shape};
use semio_s_artifact_nest_2d_mut_any::standards::v1::subsets::any::schema::mutations::{
    change_part::ChangePart, change_rules::ChangeRules, move_placements::MovePlacements, pin_placements::PinPlacements, unpin_placements::UnpinPlacements, unplace_placements::UnplacePlacements, Nest2dMutation,
};
use semio_s_artifact_nest_2d_schema::standards::v1::subsets::any::schema::snapshot::*;
use semio_s_plugin_nest_engine::planar::{self, Hold, PlanarNester, PlanarPose};
use std::collections::{BTreeMap, BTreeSet};

/// 📏️ Fine and coarse nudge distances in millimetres.
pub const NUDGE_MM: [f64; 2] = [1.0, 10.0];
const DUPLICATE_OFFSET_MM: f64 = 10.0;
const FILL_QUANTA: usize = 4_096;
/// 🔄️ The most rotation steps searched for one that follows the grain.
const FULL_TURN_STEPS: u32 = 3_600;
/// 📐️ The rotation snap step in degrees where a part allows any angle.
pub const SNAP_DEGREES: f64 = 15.0;

/// 🔑️ The selection id of one copy, `partId#copy`.
pub fn instance_target(key: &Nest2dInstanceKey) -> String {
    key.to_string()
}

/// 🔑️ Parses a `partId#copy` selection id.
pub fn parse_instance(target: &str) -> Option<Nest2dInstanceKey> {
    let (part, copy) = target.rsplit_once('#')?;
    Some(Nest2dInstanceKey { part_id: part.to_string(), copy: copy.parse().ok()? })
}

/// 🎯️ The placements named by ids, in document order; ids that name no placed copy are ignored.
pub fn targets(document: &Nest2dSnapshot, ids: &[String]) -> Vec<Nest2dPlacement> {
    let keys: BTreeSet<Nest2dInstanceKey> = ids.iter().filter_map(|id| parse_instance(id)).collect();
    document.placements.iter().filter(|placement| keys.contains(&placement.key())).cloned().collect()
}

fn local_bounds(document: &Nest2dSnapshot, placement: &Nest2dPlacement) -> Option<[f64; 4]> {
    scene::shape_of(document, placement, [0.0, 0.0]).map(|shape: Shape| scene::bounds(&shape.outline))
}

fn translated(placement: &Nest2dPlacement, dx: f64, dy: f64) -> Nest2dPlacement {
    let mut next = placement.clone();
    next.pose.x += dx;
    next.pose.y += dy;
    next
}

fn moves(changed: Vec<Nest2dPlacement>) -> Vec<Nest2dMutation> {
    if changed.is_empty() {
        return Vec::new();
    }
    vec![Nest2dMutation::MovePlacements(MovePlacements { placements: changed })]
}

/// ✋️ Shifts the named copies by one offset.
pub fn shift(document: &Nest2dSnapshot, ids: &[String], dx: f64, dy: f64) -> Vec<Nest2dMutation> {
    if dx == 0.0 && dy == 0.0 {
        return Vec::new();
    }
    moves(targets(document, ids).iter().map(|placement| translated(placement, dx, dy)).collect())
}

/// 🫳️ Drops the dragged copies `to` where they were grabbed `from` (layout millimetres): they move to the sheet under their new centre, snap to whole millimetres and, for a single copy, to the closest valid pose, and are pinned in the same entry when asked.
pub fn drop_at(document: &Nest2dSnapshot, ids: &[String], from: [f64; 2], to: [f64; 2], pin: bool, snap: bool) -> Vec<Nest2dMutation> {
    let sheets = scene::sheets(document);
    let delta = [to[0] - from[0], to[1] - from[1]];
    let dragged = targets(document, ids);
    let single = dragged.len() == 1;
    let mut changed = Vec::new();
    for placement in dragged {
        let Some(origin) = scene::sheet_of(document, &sheets, &placement) else { continue };
        let Some(shape) = scene::shape_of(document, &placement, origin.offset) else { continue };
        let b = scene::bounds(&shape.outline);
        let Some(target) = scene::sheet_at(&sheets, [(b[0] + b[2]) / 2.0 + delta[0], (b[1] + b[3]) / 2.0 + delta[1]]) else { continue };
        let mut next = translated(&placement, delta[0] + origin.offset[0] - target.offset[0], delta[1] + origin.offset[1] - target.offset[1]);
        next.stock_id = document.stock[target.stock].id.clone();
        next.stock_copy = target.copy;
        if snap {
            next.pose.x = next.pose.x.round();
            next.pose.y = next.pose.y.round();
            if single {
                if let Some(pose) = conversion::engine_placement(document, &next).and_then(|moved| planar::nearest_valid(&conversion::problem(document), &conversion::engine_placements(document, &document.placements), moved)) {
                    next.pose.x = pose.x;
                    next.pose.y = pose.y;
                }
            }
        }
        next.pinned |= pin;
        if next != placement {
            changed.push(next);
        }
    }
    moves(changed)
}

fn reshaped(document: &Nest2dSnapshot, placement: &Nest2dPlacement, edit: impl Fn(&mut Nest2dPose)) -> Option<Nest2dPlacement> {
    let before = local_bounds(document, placement)?;
    let mut next = placement.clone();
    edit(&mut next.pose);
    let after = local_bounds(document, &next)?;
    next.pose.x += (before[0] + before[2] - after[0] - after[2]) / 2.0;
    next.pose.y += (before[1] + before[3] - after[1] - after[3]) / 2.0;
    Some(next)
}

/// 🔄️ Turns every named copy by `degrees` about the centre of its bounds.
pub fn rotate(document: &Nest2dSnapshot, ids: &[String], degrees: f64) -> Vec<Nest2dMutation> {
    if degrees.rem_euclid(360.0) == 0.0 {
        return Vec::new();
    }
    moves(targets(document, ids).iter().filter_map(|placement| reshaped(document, placement, |pose| pose.angle = (pose.angle + degrees).rem_euclid(360.0))).collect())
}

fn distance_degrees(a: f64, b: f64) -> f64 {
    let apart = (a - b).rem_euclid(360.0);
    apart.min(360.0 - apart)
}

/// 🧲️ The angle a rotate drag applies: free without snapping; with it the nearest angle the part of a single copy allows, else a multiple of [`SNAP_DEGREES`].
pub fn turn_angle(document: &Nest2dSnapshot, ids: &[String], degrees: f64, snapping: bool) -> f64 {
    if !snapping {
        return degrees;
    }
    let stepped = |value: f64, step: f64| (value / step).round() * step;
    if let [only] = targets(document, ids).as_slice() {
        if let Some(found) = part(document, &only.part_id) {
            let wanted = only.pose.angle + degrees;
            let allowed = match &found.orientation {
                Nest2dOrientation::Fixed => Some(0.0),
                Nest2dOrientation::Step(step) if step.degrees > 0.0 => Some(stepped(wanted, step.degrees)),
                Nest2dOrientation::List(list) => list.degrees.iter().copied().min_by(|a, b| distance_degrees(*a, wanted).total_cmp(&distance_degrees(*b, wanted))),
                Nest2dOrientation::Step(_) | Nest2dOrientation::Free => None,
            };
            if let Some(angle) = allowed {
                return (angle - only.pose.angle).rem_euclid(360.0);
            }
        }
    }
    stepped(degrees, SNAP_DEGREES)
}

/// 🔄️ The named copies turned by `degrees` about the centres of their bounds, unchanged ones included.
pub fn turned(document: &Nest2dSnapshot, ids: &[String], degrees: f64) -> Vec<Nest2dPlacement> {
    targets(document, ids).iter().filter_map(|placement| reshaped(document, placement, |pose| pose.angle = (pose.angle + degrees).rem_euclid(360.0))).collect()
}

/// 🔄️ One entry finishing a rotate drag: the copies that changed, pinned when asked.
pub fn turn(document: &Nest2dSnapshot, ids: &[String], degrees: f64, pin: bool) -> Vec<Nest2dMutation> {
    if degrees.rem_euclid(360.0).abs() < 1e-9 {
        return Vec::new();
    }
    let mut rows = turned(document, ids, degrees);
    rows.iter_mut().for_each(|row| row.pinned |= pin);
    moves(rows)
}

/// 🌾️ The first angle the part allows that follows the grain of the stock; its first allowed angle where none does.
pub fn resting_angle(part: &Nest2dPart, stock: &Nest2dStock) -> f64 {
    let turn = part.grain_degrees.zip(stock.grain_degrees).map(|(grain, direction)| (direction - grain).rem_euclid(180.0));
    let allowed = match &part.orientation {
        Nest2dOrientation::Fixed => vec![0.0],
        Nest2dOrientation::Free => vec![turn.unwrap_or(0.0)],
        Nest2dOrientation::Step(step) if step.degrees > 0.0 => (0..FULL_TURN_STEPS).map(|index| f64::from(index) * step.degrees).take_while(|angle| *angle < 360.0).collect(),
        Nest2dOrientation::Step(_) => vec![0.0],
        Nest2dOrientation::List(list) => list.degrees.clone(),
    };
    let follows = |angle: &f64| turn.is_none_or(|turn| distance_degrees(2.0 * angle, 2.0 * turn) < 1e-6);
    allowed.iter().copied().find(follows).or_else(|| allowed.first().copied()).unwrap_or(0.0)
}

/// 🧩️ Places the first unplaced copy of a dragged part with its centre at the layout point, on the sheet under it, at the part's first allowed angle.
pub fn place_part(document: &Nest2dSnapshot, part_id: &str, at: [f64; 2], pin: bool, snap: bool) -> Vec<Nest2dMutation> {
    let Some(key) = scene::unplaced(document).into_iter().find(|key| key.part_id == part_id) else { return Vec::new() };
    let Some(found) = part(document, part_id) else { return Vec::new() };
    let sheets = scene::sheets(document);
    let Some(sheet) = scene::sheet_at(&sheets, at) else { return Vec::new() };
    let stock = &document.stock[sheet.stock];
    let angle = resting_angle(found, stock);
    let stock_id = stock.id.clone();
    let mut next = Nest2dPlacement { part_id: key.part_id, copy: key.copy, stock_id, stock_copy: sheet.copy, pose: Nest2dPose { x: 0.0, y: 0.0, angle, mirrored: false }, pinned: pin };
    let Some(b) = local_bounds(document, &next) else { return Vec::new() };
    next.pose.x = at[0] - sheet.offset[0] - (b[0] + b[2]) / 2.0;
    next.pose.y = at[1] - sheet.offset[1] - (b[1] + b[3]) / 2.0;
    if snap {
        next.pose.x = next.pose.x.round();
        next.pose.y = next.pose.y.round();
        if let Some(pose) = conversion::engine_placement(document, &next).and_then(|moved| planar::nearest_valid(&conversion::problem(document), &conversion::engine_placements(document, &document.placements), moved)) {
            next.pose.x = pose.x;
            next.pose.y = pose.y;
        }
    }
    moves(vec![next])
}

/// 🪞️ Mirrors the named copies whose part allows it, about the centre of their bounds.
pub fn mirror(document: &Nest2dSnapshot, ids: &[String]) -> Vec<Nest2dMutation> {
    moves(targets(document, ids)
        .iter()
        .filter(|placement| part(document, &placement.part_id).is_some_and(|part| part.mirrorable))
        .filter_map(|placement| reshaped(document, placement, |pose| pose.mirrored = !pose.mirrored))
        .collect())
}

/// 📐️ What [`align`] lines up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Left,
    Right,
    Top,
    Bottom,
    CentreX,
    CentreY,
}

impl Edge {
    /// 🔤️ The action id of aligning on this edge.
    pub const fn action(self) -> &'static str {
        match self {
            Self::Left => "align-left",
            Self::Right => "align-right",
            Self::Top => "align-top",
            Self::Bottom => "align-bottom",
            Self::CentreX => "align-centre-x",
            Self::CentreY => "align-centre-y",
        }
    }
    /// 📇️ Every edge in menu order.
    pub const ALL: [Self; 6] = [Self::Left, Self::Right, Self::Top, Self::Bottom, Self::CentreX, Self::CentreY];
}

fn groups(document: &Nest2dSnapshot, ids: &[String]) -> BTreeMap<(String, u32), Vec<(Nest2dPlacement, [f64; 4])>> {
    let mut out: BTreeMap<(String, u32), Vec<(Nest2dPlacement, [f64; 4])>> = BTreeMap::new();
    for placement in targets(document, ids) {
        if let Some(bounds) = local_bounds(document, &placement) {
            out.entry((placement.stock_id.clone(), placement.stock_copy)).or_default().push((placement, bounds));
        }
    }
    out
}

/// 📐️ Lines the named copies of each sheet up on one edge of their common bounds.
pub fn align(document: &Nest2dSnapshot, ids: &[String], edge: Edge) -> Vec<Nest2dMutation> {
    let mut changed = Vec::new();
    for group in groups(document, ids).values() {
        let [x0, y0, x1, y1] = group.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |all, (_, b)| [all[0].min(b[0]), all[1].min(b[1]), all[2].max(b[2]), all[3].max(b[3])]);
        for (placement, b) in group {
            let (dx, dy) = match edge {
                Edge::Left => (x0 - b[0], 0.0),
                Edge::Right => (x1 - b[2], 0.0),
                Edge::Bottom => (0.0, y0 - b[1]),
                Edge::Top => (0.0, y1 - b[3]),
                Edge::CentreX => ((x0 + x1 - b[0] - b[2]) / 2.0, 0.0),
                Edge::CentreY => (0.0, (y0 + y1 - b[1] - b[3]) / 2.0),
            };
            if dx != 0.0 || dy != 0.0 {
                changed.push(translated(placement, dx, dy));
            }
        }
    }
    moves(changed)
}

/// ↔️ Spaces the centres of at least three copies per sheet evenly along x (`horizontal`) or y.
pub fn distribute(document: &Nest2dSnapshot, ids: &[String], horizontal: bool) -> Vec<Nest2dMutation> {
    let axis = usize::from(!horizontal);
    let mut changed = Vec::new();
    for group in groups(document, ids).into_values().filter(|group| group.len() > 2) {
        let mut ordered: Vec<(Nest2dPlacement, f64)> = group.into_iter().map(|(placement, b)| (placement, (b[axis] + b[axis + 2]) / 2.0)).collect();
        ordered.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.key().cmp(&b.0.key())));
        let (first, last) = (ordered[0].1, ordered[ordered.len() - 1].1);
        let step = (last - first) / (ordered.len() - 1) as f64;
        for (index, (placement, centre)) in ordered.iter().enumerate() {
            let delta = first + step * index as f64 - centre;
            if delta.abs() > 1e-9 {
                changed.push(if horizontal { translated(placement, delta, 0.0) } else { translated(placement, 0.0, delta) });
            }
        }
    }
    moves(changed)
}

fn corner_target(document: &Nest2dSnapshot, placement: &Nest2dPlacement) -> Option<(f64, f64)> {
    let stock = stock(document, &placement.stock_id)?;
    let sheet = scene::bounds(&scene::ring(&crate::inferences::conversion::stock_contour(stock)));
    let b = local_bounds(document, placement)?;
    let margin = stock.margin;
    let (right, top) = match document.rules.start_corner {
        Nest2dCorner::BottomLeft => (false, false),
        Nest2dCorner::BottomRight => (true, false),
        Nest2dCorner::TopLeft => (false, true),
        Nest2dCorner::TopRight => (true, true),
    };
    let dx = if right { sheet[2] - margin.right - b[2] } else { sheet[0] + margin.left - b[0] };
    let dy = if top { sheet[3] - margin.top - b[3] } else { sheet[1] + margin.bottom - b[1] };
    Some((dx, dy))
}

/// 🗜️ Pushes the named unpinned copies (all of them when none is named), nearest the start corner first, to the closest valid pose towards that corner.
pub fn compact(document: &Nest2dSnapshot, ids: &[String]) -> Vec<Nest2dMutation> {
    let named = targets(document, ids);
    let chosen = if named.is_empty() { document.placements.clone() } else { named };
    let mut order: Vec<(f64, Nest2dPlacement)> = chosen.into_iter().filter(|placement| !placement.pinned).filter_map(|placement| corner_target(document, &placement).map(|(dx, dy)| (dx.hypot(dy), placement))).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.key().cmp(&b.1.key())));
    let problem = conversion::problem(document);
    let mut layout = conversion::engine_placements(document, &document.placements);
    let mut changed = Vec::new();
    for (distance, placement) in order {
        let Some(mut moved) = conversion::engine_placement(document, &placement) else { continue };
        let Some((dx, dy)) = corner_target(document, &placement) else { continue };
        moved.pose.x += dx;
        moved.pose.y += dy;
        let Some(pose) = planar::nearest_valid(&problem, &layout, moved) else { continue };
        let next = translated(&placement, pose.x - placement.pose.x, pose.y - placement.pose.y);
        if corner_target(document, &next).is_none_or(|(x, y)| x.hypot(y) >= distance - 1e-6) {
            continue;
        }
        if let Some(row) = layout.iter_mut().find(|row| row.instance == moved.instance) {
            row.pose = pose;
        }
        changed.push(next);
    }
    changed.sort_by_key(Nest2dPlacement::key);
    moves(changed)
}

/// 📥️ Places the unplaced copies around the existing layout, which stays untouched.
pub fn fill_remaining(document: &Nest2dSnapshot) -> Result<Vec<Nest2dMutation>, planar::NestRefusal> {
    let missing: BTreeSet<Nest2dInstanceKey> = scene::unplaced(document).into_iter().collect();
    if missing.is_empty() {
        return Ok(Vec::new());
    }
    let mut warm = conversion::engine_placements(document, &document.placements);
    warm.iter_mut().for_each(|placement| placement.hold = Hold::Pinned);
    let mut nester = PlanarNester::new(conversion::problem(document), &warm, document.rules.seed)?;
    for _ in 0..FILL_QUANTA {
        if matches!(nester.step(&mut || true), planar::Advance::Exhausted) || nester.best().unplaced.is_empty() {
            break;
        }
    }
    let placed: Vec<Nest2dPlacement> = nester.best().placements.iter().filter_map(|row| {
        let key = conversion::instance_key(document, row.instance)?;
        if !missing.contains(&key) {
            return None;
        }
        let PlanarPose { x, y, angle, mirrored } = row.pose;
        let stock = document.stock.get(row.stock.stock as usize)?;
        Some(Nest2dPlacement { part_id: key.part_id, copy: key.copy, stock_id: stock.id.clone(), stock_copy: row.stock.copy, pose: Nest2dPose { x, y, angle: angle.to_degrees().rem_euclid(360.0), mirrored }, pinned: false })
    }).collect();
    let mut placed = placed;
    placed.sort_by_key(Nest2dPlacement::key);
    Ok(moves(placed))
}

/// ➕️ Raises each affected part's quantity and places the new copies beside the originals, as one entry.
pub fn duplicate(document: &Nest2dSnapshot, ids: &[String]) -> Vec<Nest2dMutation> {
    let mut by_part: BTreeMap<String, Vec<Nest2dPlacement>> = BTreeMap::new();
    for placement in targets(document, ids) {
        by_part.entry(placement.part_id.clone()).or_default().push(placement);
    }
    let mut changes = Vec::new();
    let mut added = Vec::new();
    for (id, copies) in by_part {
        let Some(found) = part(document, &id) else { continue };
        let mut grown = found.clone();
        grown.quantity += u32::try_from(copies.len()).unwrap_or(0);
        for (index, original) in copies.iter().enumerate() {
            let mut copy = translated(original, DUPLICATE_OFFSET_MM, DUPLICATE_OFFSET_MM);
            copy.copy = found.quantity + u32::try_from(index).unwrap_or(0);
            copy.pinned = false;
            added.push(copy);
        }
        changes.push(Nest2dMutation::ChangePart(ChangePart { part: grown }));
    }
    changes.extend(moves(added));
    changes
}

fn keys_of(rows: &[Nest2dPlacement]) -> Vec<Nest2dInstanceKey> {
    rows.iter().map(Nest2dPlacement::key).collect()
}

/// 📌️ Pins or releases the named copies that are not already there.
pub fn set_pinned(document: &Nest2dSnapshot, ids: &[String], pinned: bool) -> Vec<Nest2dMutation> {
    let rows: Vec<Nest2dPlacement> = targets(document, ids).into_iter().filter(|placement| placement.pinned != pinned).collect();
    pin_rows(&rows, pinned)
}

/// 📌️ Pins or releases every placement.
pub fn set_all_pinned(document: &Nest2dSnapshot, pinned: bool) -> Vec<Nest2dMutation> {
    let rows: Vec<Nest2dPlacement> = document.placements.iter().filter(|placement| placement.pinned != pinned).cloned().collect();
    pin_rows(&rows, pinned)
}

fn pin_rows(rows: &[Nest2dPlacement], pinned: bool) -> Vec<Nest2dMutation> {
    if rows.is_empty() {
        return Vec::new();
    }
    let keys = keys_of(rows);
    vec![if pinned { Nest2dMutation::PinPlacements(PinPlacements { keys }) } else { Nest2dMutation::UnpinPlacements(UnpinPlacements { keys }) }]
}

/// 📤️ Takes the named copies off their sheets.
pub fn unplace(document: &Nest2dSnapshot, ids: &[String]) -> Vec<Nest2dMutation> {
    unplace_rows(&targets(document, ids))
}

/// 📤️ Takes every unpinned copy off its sheet.
pub fn clear_unpinned(document: &Nest2dSnapshot) -> Vec<Nest2dMutation> {
    let rows: Vec<Nest2dPlacement> = document.placements.iter().filter(|placement| !placement.pinned).cloned().collect();
    unplace_rows(&rows)
}

fn unplace_rows(rows: &[Nest2dPlacement]) -> Vec<Nest2dMutation> {
    if rows.is_empty() {
        return Vec::new();
    }
    vec![Nest2dMutation::UnplacePlacements(UnplacePlacements { keys: keys_of(rows) })]
}

/// ⚙️ Replaces the rules, or nothing when they already hold.
pub fn change_rules(document: &Nest2dSnapshot, rules: Nest2dRules) -> Vec<Nest2dMutation> {
    if rules == document.rules {
        return Vec::new();
    }
    vec![Nest2dMutation::ChangeRules(ChangeRules { rules })]
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
