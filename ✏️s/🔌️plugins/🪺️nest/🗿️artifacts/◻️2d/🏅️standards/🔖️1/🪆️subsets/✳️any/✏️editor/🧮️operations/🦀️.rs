//! 🧮️ Every editor command that rearranges placements, as pure functions from a document to the mutations of one history entry.

#[path = "📝️fields/🦀️.rs"]
pub mod fields;
#[path = "📏️linear/🦀️.rs"]
pub mod linear;
#[path = "📌️pin-audit/🦀️.rs"]
pub mod pin_audit;
#[path = "🪵️stock/🦀️.rs"]
pub mod stock;

use crate::inferences::conversion;
use crate::scene::{self, Shape};
use semio_s_artifact_nest_2d_mut_any::standards::v1::subsets::any::schema::mutations::{
    change_copy_states::{ChangeCopyStates, CopyState2d, CopyStateChange}, change_linear::ChangeLinear, set_part_quantity::SetPartQuantity, change_rules::ChangeRules, move_placements::MovePlacements, Nest2dMutation,
};
use semio_s_artifact_nest_2d_schema::standards::v1::subsets::any::schema::snapshot::*;
use semio_s_plugin_nest_engine::planar::{self, Hold, PlanarNester, PlanarPose};
use std::collections::{BTreeMap, BTreeSet};

/// 📏️ Fine and coarse nudge distances in millimetres.
pub const NUDGE_MM: [f64; 2] = [1.0, 10.0];
const DUPLICATE_OFFSET_MM: f64 = 10.0;
pub const FILL_QUANTA: usize = 4_096;
/// 🔄️ The most rotation steps searched for one that follows the grain.
const FULL_TURN_STEPS: u32 = 3_600;
/// 📐️ The rotation snap step in degrees where a part allows any angle.
pub const SNAP_DEGREES: f64 = 15.0;

/// 🔑️ The selection id of one copy, `copy:partId#copy`.
pub fn instance_target(key: &Nest2dInstanceKey) -> String {
    scene::interaction::copy_id(&key.part_id, key.copy)
}

/// 🔑️ Parses a `copy:partId#copy` selection id.
pub fn parse_instance(target: &str) -> Option<Nest2dInstanceKey> {
    let (part, copy) = scene::interaction::parse_copy(target)?;
    Some(Nest2dInstanceKey { part_id: part.to_string(), copy })
}

/// 🎯️ The placements named by ids, in document order; ids that name no placed copy are ignored.
pub fn targets(document: &Nest2dSnapshot, ids: &[String]) -> Vec<Nest2dPlacement> {
    targets_in(&document.placements, ids)
}

/// 🪪️ Resolves selected copy IDs from the currently displayed placement rows.
pub fn targets_in(placements: &[Nest2dPlacement], ids: &[String]) -> Vec<Nest2dPlacement> {
    let keys: BTreeSet<Nest2dInstanceKey> = ids.iter().filter_map(|id| parse_instance(id)).collect();
    placements.iter().filter(|placement| keys.contains(&placement.key())).cloned().collect()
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

/// 🛡️ Freezes the document row expected by each authored placement change.
pub fn copy_state(document: &Nest2dSnapshot, key: &Nest2dInstanceKey) -> CopyState2d {
    observed_copy(document, key, document.placements.iter().find(|row| row.part_id == key.part_id && row.copy == key.copy))
}

fn observed_copy(document: &Nest2dSnapshot, key: &Nest2dInstanceKey, placement: Option<&Nest2dPlacement>) -> CopyState2d {
    match placement {
        Some(placement) => CopyState2d::Placed { placement: placement.clone() },
        None if document.waiting_reservations.binary_search(key).is_ok() => CopyState2d::Reserved,
        None => CopyState2d::Waiting,
    }
}

/// 📌️ Pins the displayed pose of each selected copy and reserves copies still waiting.
pub fn pin_copies(document: &Nest2dSnapshot, rows: &[Nest2dPlacement], ids: &[String], pinned: bool) -> Vec<Nest2dMutation> {
    let keys: BTreeSet<_> = ids.iter().filter_map(|id| parse_instance(id)).collect();
    let quantities: BTreeMap<_, _> = document.parts.iter().map(|part| (part.id.as_str(), part.quantity)).collect();
    let authored: BTreeMap<_, _> = document.placements.iter().map(|row| ((row.part_id.as_str(), row.copy), row)).collect();
    let visible: BTreeMap<_, _> = rows.iter().map(|row| ((row.part_id.as_str(), row.copy), row)).collect();
    let changes = keys.into_iter().filter_map(|key| {
        let index = (key.part_id.as_str(), key.copy);
        if quantities.get(index.0).is_none_or(|&quantity| key.copy >= quantity) { return None; }
        let current = authored.get(&index).copied();
        let expected = observed_copy(document, &key, current);
        let replacement = match (&expected, pinned) {
            (CopyState2d::Reserved, true) | (CopyState2d::Waiting, false) => return None,
            (CopyState2d::Reserved, false) => CopyState2d::Waiting,
            (CopyState2d::Placed { placement }, _) if placement.pinned == pinned => return None,
            (CopyState2d::Placed { placement }, false) => CopyState2d::Placed { placement: Nest2dPlacement { pinned: false, ..placement.clone() } },
            (_, true) => visible.get(&index).copied().or(current).map_or(CopyState2d::Reserved, |row| {
                CopyState2d::Placed { placement: Nest2dPlacement { pinned: true, ..row.clone() } }
            }),
        };
        Some(CopyStateChange { key, expected, replacement })
    }).collect();
    change_copy_states(document, changes)
}

/// 🚧️ Detects pins adopting a pose the captured solver preview marks as overlapping.
pub fn adopts_reported_overlap(mutations: &[Nest2dMutation], overlapping: &[Nest2dInstanceKey]) -> bool {
    if overlapping.is_empty() { return false; }
    let overlapping: BTreeSet<_> = overlapping.iter().collect();
    mutations.iter().any(|mutation| {
        let Nest2dMutation::ChangeCopyStates(batch) = mutation else { return false };
        batch.changes.iter().any(|change| {
            let CopyState2d::Placed { placement } = &change.replacement else { return false };
            placement.pinned && overlapping.contains(&change.key)
                && !matches!(&change.expected, CopyState2d::Placed { placement: previous }
                    if previous.stock_id == placement.stock_id && previous.stock_copy == placement.stock_copy && previous.pose == placement.pose)
        })
    })
}

/// 🛡️ Freezes the combined state of each changed copy.
pub fn change_copy_states(document: &Nest2dSnapshot, changes: Vec<CopyStateChange>) -> Vec<Nest2dMutation> {
    if changes.is_empty() { return Vec::new(); }
    vec![Nest2dMutation::ChangeCopyStates(copy_state_batch(document, changes))]
}

pub fn copy_state_batch(document: &Nest2dSnapshot, changes: Vec<CopyStateChange>) -> ChangeCopyStates {
    let part_ids: BTreeSet<_> = changes.iter().map(|change| change.key.part_id.as_str()).collect();
    let stock_ids: BTreeSet<_> = changes.iter().flat_map(|change| [&change.expected, &change.replacement]).filter_map(|state| match state { CopyState2d::Placed { placement } => Some(placement.stock_id.as_str()), _ => None }).collect();
    let part_sources = part_ids.into_iter().filter_map(|id| part(document, id)).map(inventory_row_source).collect();
    let stock_sources = stock_ids.into_iter().filter_map(|id| stock(document, id)).map(inventory_row_source).collect();
    ChangeCopyStates { changes, part_sources: Some(part_sources), stock_sources: Some(stock_sources), packing_source: None }
}

/// 🛡️ Freezes the document state expected by each placement change.
pub fn guarded_moves(document: &Nest2dSnapshot, rows: Vec<Nest2dPlacement>) -> Vec<Nest2dMutation> {
    let changes = rows.into_iter().filter_map(|row| {
        let key = row.key();
        let expected = copy_state(document, &key);
        let replacement = CopyState2d::Placed { placement: row };
        (expected != replacement).then_some(CopyStateChange { key, expected, replacement })
    }).collect();
    change_copy_states(document, changes)
}

/// 🧷️ Keeps the whole drag only while authored copy states match their origins.
pub fn reconcile_drag_rows(document: &Nest2dSnapshot, origin: &[Nest2dPlacement], rows: &mut Vec<Nest2dPlacement>) {
    let expected: BTreeMap<_, _> = origin.iter().map(|row| ((row.part_id.as_str(), row.copy), row)).collect();
    let authored: BTreeMap<_, _> = {
        let held: BTreeSet<_> = rows.iter().map(|row| (row.part_id.as_str(), row.copy)).collect();
        document.placements.iter().filter_map(|row| {
            let key = (row.part_id.as_str(), row.copy);
            held.contains(&key).then_some((key, row))
        }).collect()
    };
    let count = rows.len();
    rows.retain_mut(|row| {
        let key = (row.part_id.as_str(), row.copy);
        let current = authored.get(&key).copied();
        let same = match (expected.get(&key).copied(), current) {
            (None, None) => !document.waiting_reservations.binary_search(&row.key()).is_ok(),
            (Some(before), Some(now)) => before == now,
            _ => false,
        };
        row.pinned = current.is_some_and(|row| row.pinned);
        same
    });
    if rows.len() != count { rows.clear(); }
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

/// 🖱️ Chooses free-movement preview or a release onto the stock material.
#[derive(Clone, Copy)]
pub enum DragIntent {
    Preview,
    Drop { pin: bool, snap: bool },
}

/// 🧲️ Places the grabbed shapes at their absolute drag offset, retaining sheet-local coordinates.
pub fn drag_positions_at(document: &Nest2dSnapshot, sheets: &[scene::Sheet], grabbed: &[Nest2dPlacement], from: [f64; 2], to: [f64; 2], intent: DragIntent) -> Vec<Nest2dPlacement> {
    let delta = [to[0] - from[0], to[1] - from[1]];
    let mut positions = Vec::new();
    for placement in grabbed {
        let Some(origin) = scene::sheet_of(document, sheets, placement) else { continue };
        let Some(shape) = scene::shape_of(document, placement, origin.offset) else { continue };
        let [left, top, right, bottom] = scene::bounds(&shape.outline);
        let center = [(left + right) / 2.0 + delta[0], (top + bottom) / 2.0 + delta[1]];
        let target = scene::sheet_hit(document, sheets, center).or_else(||
            matches!(intent, DragIntent::Preview).then(|| scene::sheet_at(sheets, center)).flatten()
        );
        let Some(target) = target else { continue };
        let stock_id = &document.stock[target.stock].id;
        if matches!(intent, DragIntent::Drop { .. }) && part(document, &placement.part_id).is_some_and(|part| !part.allows_stock(stock_id)) {
            return Vec::new();
        }
        let mut next = translated(placement, delta[0] + origin.offset[0] - target.offset[0], delta[1] + origin.offset[1] - target.offset[1]);
        next.stock_id = stock_id.clone();
        next.stock_copy = target.copy;
        if let DragIntent::Drop { pin, snap } = intent {
            next.pinned |= pin;
            if snap {
                next.pose.x = next.pose.x.round();
                next.pose.y = next.pose.y.round();
                if grabbed.len() == 1 {
                    if let Some(pose) = conversion::engine_placement(document, &next).and_then(|moved| planar::nearest_valid(&conversion::problem(document), &conversion::engine_placements(document, &document.placements), moved)) {
                        next.pose.x = pose.x;
                        next.pose.y = pose.y;
                    }
                }
            }
        }
        positions.push(next);
    }
    positions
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
    if !snapping { return degrees; }
    snapped_turn_angle(document, &targets(document, ids), degrees)
}

fn snapped_turn_angle(document: &Nest2dSnapshot, rows: &[Nest2dPlacement], degrees: f64) -> f64 {
    let stepped = |value: f64, step: f64| (value / step).round() * step;
    if let [only] = rows {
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
    turned_rows(document, &targets(document, ids), degrees)
}

fn turned_rows(document: &Nest2dSnapshot, rows: &[Nest2dPlacement], degrees: f64) -> Vec<Nest2dPlacement> {
    rows.iter().filter_map(|placement| reshaped(document, placement, |pose| pose.angle = (pose.angle + degrees).rem_euclid(360.0))).collect()
}

/// 🎛️ Turns the grabbed poses against borrowed inventory, including copies that only exist in the live layout.
pub fn turn_grabbed(document: &Nest2dSnapshot, rows: &[Nest2dPlacement], degrees: f64, snapping: bool) -> (f64, Vec<Nest2dPlacement>) {
    let degrees = if snapping { snapped_turn_angle(document, rows, degrees) } else { degrees };
    (degrees, turned_rows(document, rows, degrees))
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
pub fn place_part(document: &Nest2dSnapshot, sheets: &[scene::Sheet], part_id: &str, at: [f64; 2], pin: bool, snap: bool) -> Vec<Nest2dMutation> {
    let Some(sheet) = scene::sheet_at(sheets, at) else { return Vec::new() };
    let local = [at[0] - sheet.offset[0], at[1] - sheet.offset[1]];
    guarded_moves(document, place_part_on_sheet(document, sheet, part_id, local, pin, snap).into_iter().collect())
}

/// 🧩️ Places the next unplaced copy with its centre at sheet-local coordinates.
pub fn place_part_on_sheet(document: &Nest2dSnapshot, sheet: &scene::Sheet, part_id: &str, at: [f64; 2], pin: bool, snap: bool) -> Option<Nest2dPlacement> {
    let found = part(document, part_id)?;
    let occupied: BTreeSet<_> = document.placements.iter().filter(|row| row.part_id == part_id).map(|row| row.copy).chain(document.waiting_reservations.iter().filter(|key| key.part_id == part_id).map(|key| key.copy)).collect();
    let copy = (0..found.quantity).find(|copy| !occupied.contains(copy))?;
    place_available_on_sheet(document, sheet, found, copy, at, pin, snap)
}

/// 🧷️ Places one named available copy at sheet-local coordinates.
pub fn place_copy_on_sheet(document: &Nest2dSnapshot, sheet: &scene::Sheet, key: &Nest2dInstanceKey, at: [f64; 2], pin: bool, snap: bool) -> Option<Nest2dPlacement> {
    let found = part(document, &key.part_id)?;
    if key.copy >= found.quantity || document.placements.iter().any(|row| row.copy == key.copy && row.part_id == key.part_id) {
        return None;
    }
    place_available_on_sheet(document, sheet, found, key.copy, at, pin || document.waiting_reservations.binary_search(key).is_ok(), snap)
}

fn place_available_on_sheet(document: &Nest2dSnapshot, sheet: &scene::Sheet, found: &Nest2dPart, copy: u32, at: [f64; 2], pin: bool, snap: bool) -> Option<Nest2dPlacement> {
    let stock = document.stock.get(sheet.stock)?;
    if sheet.copy >= stock.quantity || !found.allows_stock(&stock.id) {
        return None;
    }
    let angle = resting_angle(found, stock);
    let stock_id = stock.id.clone();
    let mut next = Nest2dPlacement { part_id: found.id.clone(), copy, stock_id, stock_copy: sheet.copy, pose: Nest2dPose { x: 0.0, y: 0.0, angle, mirrored: false }, pinned: pin };
    let b = local_bounds(document, &next)?;
    next.pose.x = at[0] - (b[0] + b[2]) / 2.0;
    next.pose.y = at[1] - (b[1] + b[3]) / 2.0;
    if snap {
        next.pose.x = next.pose.x.round();
        next.pose.y = next.pose.y.round();
        if let Some(pose) = conversion::engine_placement(document, &next).and_then(|moved| planar::nearest_valid(&conversion::problem(document), &conversion::engine_placements(document, &document.placements), moved)) {
            next.pose.x = pose.x;
            next.pose.y = pose.y;
        }
    }
    Some(next)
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
    let sheet = scene::bounds(&scene::stock_ring(stock));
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
pub fn fill_remaining(document: &Nest2dSnapshot, suggestions: &[Nest2dPlacement]) -> Result<Vec<Nest2dMutation>, planar::NestRefusal> {
    let Some(mut work) = PlanarFillWork::prepare(document, suggestions)? else { return Ok(Vec::new()); };
    for _ in 0..FILL_QUANTA {
        if work.advance(&mut || true) { break; }
    }
    Ok(work.mutations(document))
}

/// ⏱️ Warm sheet layout preparation retained between solver turns.
pub struct PlanarFillPreparation {
    nester: planar::PlanarNesterPreparation<std::vec::IntoIter<planar::PlanarPlacement>>,
    reserved: Vec<planar::InstanceId>,
    packing_source: String,
}

impl PlanarFillPreparation {
    /// 🌱️ Advances warm placement replay and transfers the solver when it is ready.
    pub fn advance(&mut self, should_yield: &mut dyn FnMut() -> bool) -> Result<Option<PlanarFillWork>, planar::NestRefusal> {
        let Some(mut nester) = self.nester.advance(should_yield)? else { return Ok(None); };
        nester.amend_exclusions(&self.reserved, &[])?;
        Ok(Some(PlanarFillWork { nester, packing_source: std::mem::take(&mut self.packing_source), exhausted: false }))
    }
}

/// 🧮️ Planar solver state retained between fill steps, separate from publication.
pub struct PlanarFillWork {
    nester: PlanarNester,
    packing_source: String,
    exhausted: bool,
}

impl PlanarFillWork {
    /// 🏁️ Prepares a warm fill for synchronous callers.
    pub fn prepare(document: &Nest2dSnapshot, suggestions: &[Nest2dPlacement]) -> Result<Option<Self>, planar::NestRefusal> {
        let Some(mut preparation) = Self::begin(document, suggestions)? else { return Ok(None); };
        preparation.advance(&mut || false)
    }

    /// 🚦️ Starts a warm fill that can yield between placement checks.
    pub fn begin(document: &Nest2dSnapshot, suggestions: &[Nest2dPlacement]) -> Result<Option<PlanarFillPreparation>, planar::NestRefusal> {
        let occupied: BTreeSet<_> = document.placements.iter().map(|row| (row.part_id.as_str(), row.copy))
            .chain(document.waiting_reservations.iter().map(|key| (key.part_id.as_str(), key.copy))).collect();
        let has_waiting = document.parts.iter().any(|part| {
            let id = part.id.as_str();
            occupied.range((id, 0)..(id, part.quantity)).count() < part.quantity as usize
        });
        if !has_waiting { return Ok(None); }

        let mut warm = conversion::engine_placements(document, &document.placements);
        warm.iter_mut().for_each(|placement| placement.hold = Hold::Pinned);
        warm.extend(suggestions.iter()
            .filter(|row| !occupied.contains(&(row.part_id.as_str(), row.copy)))
            .filter_map(|row| conversion::engine_placement(document, row))
            .map(|mut placement| { placement.hold = Hold::Free; placement }));
        let nester = PlanarNester::prepare(conversion::problem(document), warm.into_iter(), document.rules.seed)?;
        let reserved = document.waiting_reservations.iter().filter_map(|key| conversion::instance_id(document, key)).collect();
        Ok(Some(PlanarFillPreparation { nester, reserved, packing_source: packing_source(document) }))
    }

    pub fn waiting(&self) -> usize {
        self.nester.available_unplaced()
    }

    pub fn advance(&mut self, should_yield: &mut dyn FnMut() -> bool) -> bool {
        if !self.exhausted && self.waiting() != 0 {
            self.exhausted = self.nester.step(should_yield) == planar::Advance::Exhausted;
        }
        self.exhausted || self.waiting() == 0
    }

    pub fn additions(&self, document: &Nest2dSnapshot) -> Vec<Nest2dPlacement> {
        self.nester.best().placements.iter().filter_map(|row| {
            let key = conversion::instance_key(document, row.instance)?;
            if row.hold.fixed() {
                return None;
            }
            let PlanarPose { x, y, angle, mirrored } = row.pose;
            let stock = document.stock.get(row.stock.stock as usize)?;
            Some(Nest2dPlacement { part_id: key.part_id, copy: key.copy, stock_id: stock.id.clone(), stock_copy: row.stock.copy, pose: Nest2dPose { x, y, angle: angle.to_degrees().rem_euclid(360.0), mirrored }, pinned: false })
        }).collect()
    }

    pub fn mutations(self, document: &Nest2dSnapshot) -> Vec<Nest2dMutation> {
        let placed = self.additions(document);
        if placed.is_empty() { return Vec::new(); }
        let mut changes: Vec<_> = placed.into_iter().map(|placement| CopyStateChange {
            key: placement.key(),
            expected: CopyState2d::Waiting,
            replacement: CopyState2d::Placed { placement },
        }).collect();
        changes.sort_by(|first, second| first.key.cmp(&second.key));
        let mut batch = copy_state_batch(document, changes);
        batch.packing_source = Some(self.packing_source);
        vec![Nest2dMutation::ChangeCopyStates(batch)]
    }
}

/// ➕️ Raises each affected part's quantity and places the new copies beside the originals, as one entry.
pub fn duplicate(document: &Nest2dSnapshot, ids: &[String]) -> Vec<Nest2dMutation> {
    let mut by_part: BTreeMap<String, BTreeSet<u32>> = BTreeMap::new();
    for key in ids.iter().filter_map(|id| parse_instance(id)) {
        if part(document, &key.part_id).is_some_and(|row| key.copy < row.quantity) {
            by_part.entry(key.part_id).or_default().insert(key.copy);
        }
    }
    let displayed: BTreeMap<_, _> = document.placements.iter().map(|row| (row.key(), row)).collect();
    by_part.into_iter().filter_map(|(id, copies)| {
        let found = part(document, &id)?;
        let count = u32::try_from(copies.len()).ok()?;
        let quantity = found.quantity.checked_add(count)?;
        let restore = copies.into_iter().enumerate().filter_map(|(index, source)| {
            let key = Nest2dInstanceKey { part_id: id.clone(), copy: source };
            displayed.get(&key).map(|row| {
                let mut copy = translated(row, DUPLICATE_OFFSET_MM, DUPLICATE_OFFSET_MM);
                copy.copy = found.quantity + index as u32;
                copy.pinned = false;
                copy
            })
        }).collect();
        Some(Nest2dMutation::SetPartQuantity(SetPartQuantity { id, expected: found.quantity, quantity, restore, expected_pruned: None, restore_reservations: Vec::new(), expected_pruned_reservations: None }))
    }).collect()
}

/// 📌️ Pins or releases the named copies.
pub fn set_pinned(document: &Nest2dSnapshot, ids: &[String], pinned: bool) -> Vec<Nest2dMutation> {
    let keys: BTreeSet<_> = ids.iter().filter_map(|id| parse_instance(id)).filter(|key| part(document, &key.part_id).is_some_and(|part| key.copy < part.quantity)).collect();
    change_copy_states(document, keys.into_iter().filter_map(|key| {
        let expected = copy_state(document, &key);
        let replacement = match &expected {
            CopyState2d::Waiting if pinned => CopyState2d::Reserved,
            CopyState2d::Reserved if !pinned => CopyState2d::Waiting,
            CopyState2d::Placed { placement } => { let mut placement = placement.clone(); placement.pinned = pinned; CopyState2d::Placed { placement } },
            _ => expected.clone(),
        };
        (expected != replacement).then_some(CopyStateChange { key, expected, replacement })
    }).collect())
}

/// 📌️ Pins or releases every placed copy and releases waiting reservations.
pub fn set_all_pinned(document: &Nest2dSnapshot, pinned: bool) -> Vec<Nest2dMutation> {
    let ids = document.placements.iter().map(|row| instance_target(&row.key())).chain(document.waiting_reservations.iter().map(instance_target)).collect::<Vec<_>>();
    set_pinned(document, &ids, pinned)
}

/// 🛡️ Removes selected authored copies only while their placement rows still match.
pub fn guarded_unplace(document: &Nest2dSnapshot, ids: &[String]) -> Vec<Nest2dMutation> {
    change_copy_states(document, targets(document, ids).into_iter().map(|row| CopyStateChange { key: row.key(), expected: CopyState2d::Placed { placement: row }, replacement: CopyState2d::Waiting }).collect())
}

/// 📤️ Takes the named copies off their sheets.
pub fn unplace(document: &Nest2dSnapshot, ids: &[String]) -> Vec<Nest2dMutation> {
    guarded_unplace(document, ids)
}

/// 📤️ Takes every unpinned copy off its sheet.
pub fn clear_unpinned(document: &Nest2dSnapshot) -> Vec<Nest2dMutation> {
    let ids = document.placements.iter().filter(|row| !row.pinned).map(|row| instance_target(&row.key())).collect::<Vec<_>>();
    guarded_unplace(document, &ids)
}

/// ⚙️ Replaces the rules, or nothing when they already hold.
pub fn change_rules(document: &Nest2dSnapshot, rules: Nest2dRules, field: &str) -> Vec<Nest2dMutation> {
    if rules == document.rules {
        return Vec::new();
    }
    ChangeRules::between(&document.rules, &rules, field).into_iter().map(Nest2dMutation::ChangeRules).collect()
}

/// 📏️ Atomically replaces the current linear plan.
pub fn change_linear(document: &Nest2dSnapshot, replacement: Option<Nest2dLinearSnapshot>) -> Vec<Nest2dMutation> {
    match (document.rules.linear.as_ref(), replacement) {
        (Some(expected), Some(replacement)) if *expected != replacement => vec![Nest2dMutation::ChangeLinear(ChangeLinear { expected: expected.clone(), replacement })],
        _ => Vec::new(),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
