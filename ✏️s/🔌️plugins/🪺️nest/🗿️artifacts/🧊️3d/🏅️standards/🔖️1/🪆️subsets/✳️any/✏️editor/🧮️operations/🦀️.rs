//! 🧮️ Every editor command that rearranges placements, as pure functions from a document to the mutations of one history entry.

use crate::problem::{Nest3dProblem, Nest3dProblemError};
use crate::scene::{self, bins, bodies, key_id, multiply, parse_key, rotate, Body, V3};
use crate::schema::mutations::set_part_quantity::SetPartQuantity;
use crate::schema::mutations::change_copy_states::{ChangeCopyStates, CopyState3d, CopyStateChange};
use crate::schema::mutations::move_placements::MovePlacements;
use crate::schema::mutations::unplace_placements::UnplacePlacements;
use crate::schema::snapshot::{ContainerShape3d, Nest3dSnapshot, Placement3d, PlacementKey, Shape3d, inventory_row_source};
use crate::Nest3dMutation;
use semio_s_artifact_nest_3d_run::fill::{copy_state_batch_with_source, SpatialFillWork};
use std::collections::{BTreeMap, BTreeSet};

/// ⏭️ Selects the adjacent bounded inventory copy.
pub fn step_copy(document: &Nest3dSnapshot, selection: &[String], forward: bool) -> Option<String> {
    use std::collections::{BTreeMap, BTreeSet};
    use crate::scene::{key_id, parse_key};
    use crate::schema::snapshot::{Part3d, PlacementKey};
    let mut selected = BTreeMap::<String, u32>::new();
    for key in selection.iter().filter_map(|id| parse_key(id)) {
        selected.entry(key.part_id).and_modify(|copy| *copy = (*copy).min(key.copy)).or_insert(key.copy);
    }
    let kinds: BTreeSet<_> = selection.iter().filter_map(|id| id.strip_prefix("part:")).collect();
    let mut budget = semio_s_plugin_nest_spatial::problem::INSTANCE_LIMIT;
    let mut stock = document.parts.iter().filter_map(|part| {
        let count = u64::from(part.quantity).min(budget);
        budget -= count;
        (count > 0).then_some((part, count as u32))
    }).peekable();
    let key = |part: &Part3d, copy| key_id(&PlacementKey { part_id: part.id.clone(), copy });
    let first = stock.peek().copied()?;
    let mut earlier = None;
    let mut part_anchor = None;
    while let Some((part, count)) = stock.next() {
        if let Some(copy) = selected.get(&part.id).copied().filter(|copy| *copy < count) {
            if forward {
                let (next, offset) = if copy + 1 < count { (part, copy + 1) } else { (stock.next().unwrap_or(first).0, 0) };
                return Some(key(next, offset));
            }
            if copy > 0 { return Some(key(part, copy - 1)); }
            let (last, count) = earlier.unwrap_or_else(|| stock.last().unwrap_or((part, count)));
            return Some(key(last, count - 1));
        }
        if part_anchor.is_none() && kinds.contains(part.id.as_str()) {
            part_anchor = Some((part, earlier));
        }
        earlier = Some((part, count));
    }
    if let Some((part, previous)) = part_anchor {
        if forward { return Some(key(part, 0)); }
        let (part, count) = previous.or(earlier)?;
        return Some(key(part, count - 1));
    }
    let (part, copy) = if forward { (first.0, 0) } else { earlier.map(|(part, count)| (part, count - 1))? };
    Some(key(part, copy))
}


/// 📏️ Fine and coarse nudge distances in millimetres.
pub const NUDGE_MM: [f64; 2] = [1.0, 10.0];
const FILL_QUANTA: usize = 256;

/// 🔢️ Expands exact integral decimal and exponent input for an inspector field.
pub fn integral_text(value: &str) -> Option<String> {
    let value = value.trim();
    let (mantissa, exponent) = match value.find(['e', 'E']) {
        Some(index) => (&value[..index], value[index + 1..].parse::<i32>().ok()?),
        None => (value, 0),
    };
    let (sign, mantissa) = match mantissa.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", mantissa.strip_prefix('+').unwrap_or(mantissa)),
    };
    let mut parts = mantissa.split('.');
    let whole = parts.next()?;
    let fraction = parts.next().unwrap_or("");
    if parts.next().is_some() || (whole.is_empty() && fraction.is_empty()) || !whole.bytes().chain(fraction.bytes()).all(|byte| byte.is_ascii_digit()) { return None; }
    let digits = format!("{whole}{fraction}");
    if digits.bytes().all(|byte| byte == b'0') { return Some(format!("{sign}0")); }
    let shift = i64::from(exponent) - i64::try_from(fraction.len()).ok()?;
    let integer = if shift >= 0 {
        if shift > 40 { return None; }
        format!("{digits}{}", "0".repeat(shift as usize))
    } else {
        let removed = usize::try_from(-shift).ok()?;
        if removed > digits.len() || !digits[digits.len() - removed..].bytes().all(|byte| byte == b'0') { return None; }
        digits[..digits.len() - removed].to_string()
    };
    Some(format!("{sign}{}", if integer.is_empty() { "0" } else { &integer }))
}

/// 📐️ Reads an editable dimension from its matching target shape.
pub fn target_dimension(shape: &ContainerShape3d, field: &str) -> Option<f64> {
    match (shape, field) {
        (ContainerShape3d::Box { width, .. }, "width") => Some(*width),
        (ContainerShape3d::Box { depth, .. }, "depth") => Some(*depth),
        (ContainerShape3d::Box { height, .. } | ContainerShape3d::Cylinder { height, .. }, "height") => Some(*height),
        (ContainerShape3d::Cylinder { radius, .. }, "radius") => Some(*radius),
        (ContainerShape3d::Mesh { scale, .. } | ContainerShape3d::MeshChild { scale, .. }, axis) => ["scaleX", "scaleY", "scaleZ"].iter().position(|name| *name == axis).map(|index| scale[index]),
        _ => None,
    }
}

/// 🎯️ The placements named by ids, in document order; ids that name no placed copy are ignored.
pub fn targets(document: &Nest3dSnapshot, ids: &[String]) -> Vec<Placement3d> {
    let keys: BTreeSet<PlacementKey> = ids.iter().filter_map(|id| parse_key(id)).collect();
    document.placements.iter().filter(|row| keys.contains(&row.placement_key())).cloned().collect()
}

/// 🔒️ Linked meshes in the editor are visible but have no editable geometry yet.
pub fn linked_selection(document: &Nest3dSnapshot, ids: &[String]) -> bool {
    ids.iter().filter_map(|id| id.strip_prefix("container:")).any(|id| {
        document.container(id).is_some_and(|target| matches!(target.shape, ContainerShape3d::MeshChild { .. }))
    }) || ids.iter().filter_map(|id| parse_key(id)).any(|key| {
        document.part(&key.part_id).is_some_and(|part| matches!(&part.shape, Shape3d::MeshChild { .. })) || document.placements.iter().find(|row| row.placement_key() == key).and_then(|row| document.container(&row.container_id)).is_some_and(|container| matches!(&container.shape, ContainerShape3d::MeshChild { .. }))
    })
}

fn moves(changed: Vec<Placement3d>) -> Vec<Nest3dMutation> {
    if changed.is_empty() {
        return Vec::new();
    }
    vec![Nest3dMutation::MovePlacements(MovePlacements { placements: changed })]
}

fn observed_copy(document: &Nest3dSnapshot, key: &PlacementKey, committed: Option<&Placement3d>) -> CopyState3d {
    match committed {
        Some(placement) => CopyState3d::Placed { placement: placement.clone() },
        None if document.is_waiting_reserved(key) => CopyState3d::Reserved,
        None => CopyState3d::Waiting,
    }
}

fn copy_state_batch(document: &Nest3dSnapshot, changes: Vec<CopyStateChange>) -> Nest3dMutation {
    copy_state_batch_with_source(document, changes, None)
}

/// 📌️ Freezes displayed placements and reserves selected waiting copies in one guarded edit.
pub fn pin_copies(document: &Nest3dSnapshot, rows: &[Placement3d], ids: &[String], pinned: bool) -> Vec<Nest3dMutation> {
    let mut keys = BTreeMap::<String, BTreeSet<u32>>::new();
    for key in ids.iter().filter_map(|id| parse_key(id)) {
        keys.entry(key.part_id).or_default().insert(key.copy);
    }
    if keys.is_empty() { return Vec::new(); }
    let selected = |row: &Placement3d| keys.get(row.part_id.as_str()).is_some_and(|copies| copies.contains(&row.copy));
    let committed: BTreeMap<_, _> = document.placements.iter().filter(|row| selected(row)).map(|row| ((row.part_id.as_str(), row.copy), row)).collect();
    let visible: BTreeMap<_, _> = if pinned {
        rows.iter().filter(|row| selected(row) && !row.container_id.is_empty() && document.admits(row)).map(|row| ((row.part_id.as_str(), row.copy), row)).collect()
    } else {
        BTreeMap::new()
    };
    let mut changes = Vec::new();
    for (part_id, copies) in keys {
        let Some(part) = document.part(&part_id) else { continue };
        for copy in copies.into_iter().take_while(|copy| *copy < part.quantity) {
            let identity = (part_id.as_str(), copy);
            let key = PlacementKey { part_id: part_id.clone(), copy };
            let current = committed.get(&identity).copied();
            let expected = observed_copy(document, &key, current);
            let replacement = match (&expected, pinned) {
                (CopyState3d::Reserved, true) | (CopyState3d::Waiting, false) => continue,
                (CopyState3d::Reserved, false) => CopyState3d::Waiting,
                (CopyState3d::Placed { placement }, _) if placement.pinned == pinned => continue,
                (CopyState3d::Placed { placement }, false) => CopyState3d::Placed { placement: Placement3d { pinned: false, ..placement.clone() } },
                (_, true) => visible.get(&identity).copied().or(current).map_or(CopyState3d::Reserved, |row| CopyState3d::Placed { placement: Placement3d { pinned: true, ..row.clone() } }),
            };
            changes.push(CopyStateChange { key, expected, replacement });
        }
    }
    (!changes.is_empty()).then(|| copy_state_batch(document, changes)).into_iter().collect()
}

/// 📍️ Adopts displayed poses only after checking both the live and committed layouts.
pub fn verified_pin_copies(document: &Nest3dSnapshot, rows: &[Placement3d], ids: &[String], children: Option<&semio_plugin::ChildContentView>) -> Result<Vec<Nest3dMutation>, &'static str> {
    let mut changes = pin_copies(document, rows, ids, true);
    let [Nest3dMutation::ChangeCopyStates(batch)] = changes.as_mut_slice() else { return Ok(changes) };
    let altered: BTreeMap<_, _> = batch.changes.iter().filter_map(|change| match (&change.expected, &change.replacement) {
        (CopyState3d::Placed { placement: previous }, CopyState3d::Placed { placement }) if crate::problem::same_pose(previous, placement) => None,
        (_, CopyState3d::Placed { placement }) => Some((&change.key, placement)),
        _ => None,
    }).collect();
    if altered.is_empty() { return Ok(changes); }
    let linked = scene::has_linked_meshes(document);
    let problem = if linked {
        let children = children.ok_or("linked geometry is unavailable")?;
        Nest3dProblem::with_child_content(document, children).map_err(|_| "linked geometry is unavailable")?
    } else {
        Nest3dProblem::new(document).map_err(|_| "packing geometry is unavailable")?
    };
    let head = document.placements.as_slice();
    if pinning_conflicts(&problem, head, &altered) || (rows != head && pinning_conflicts(&problem, rows, &altered)) {
        return Err("pinning the preview would conflict with geometry");
    }
    batch.packing_source = Some(crate::schema::snapshot::packing_source(document));
    Ok(changes)
}

fn pinning_conflicts(problem: &Nest3dProblem, layout: &[Placement3d], altered: &BTreeMap<&PlacementKey, &Placement3d>) -> bool {
    let mut candidate: BTreeMap<_, _> = layout.iter().map(|row| (row.placement_key(), row)).collect();
    for (&key, &row) in altered { candidate.insert(key.clone(), row); }
    let violations = problem.verify(&candidate.into_values().cloned().collect::<Vec<_>>());
    if violations.is_empty() { return false; }
    if violations.iter().any(|violation| violation.instances.iter().any(|key| altered.contains_key(key))) {
        return true;
    }
    let keys = |mut violation: crate::problem::Nest3dViolation| {
        violation.instances.sort_unstable();
        (violation.kind, violation.instances, violation.container_id, violation.container_copy)
    };
    let previous: BTreeSet<_> = problem.verify(layout).into_iter().map(keys).collect();
    violations.into_iter().map(keys).any(|violation| !previous.contains(&violation))
}

/// 🔐️ Publishes displayed placement changes as one guarded batch against the observed head.
pub fn guard_changes(document: &Nest3dSnapshot, mutations: Vec<Nest3dMutation>, absent: &[PlacementKey]) -> Vec<Nest3dMutation> {
    use crate::schema::mutations::{change_placement::ChangePlacement, change_placements::ChangePlacements};
    let current: BTreeMap<_, _> = document.placements.iter().map(|row| ((row.part_id.as_str(), row.copy), row)).collect();
    let absent: BTreeSet<_> = absent.iter().map(|key| (key.part_id.as_str(), key.copy)).collect();
    let mut changes = Vec::new();
    let mut other = Vec::new();
    for mutation in mutations {
        match mutation {
            Nest3dMutation::MovePlacements(moved) => for row in moved.placements {
                let key = (row.part_id.as_str(), row.copy);
                let expected = if absent.contains(&key) { None } else { current.get(&key).copied().cloned() };
                changes.push(ChangePlacement { expected, replacement: Some(row) });
            },
            Nest3dMutation::ChangePlacement(change) => changes.push(change),
            Nest3dMutation::PinPlacements(op) => for key in op.keys {
                if let Some(row) = current.get(&(key.part_id.as_str(), key.copy)) { let mut next = (*row).clone(); next.pinned = true; if next != **row { changes.push(ChangePlacement { expected: Some((*row).clone()), replacement: Some(next) }); } }
            },
            Nest3dMutation::UnpinPlacements(op) => for key in op.keys {
                if let Some(row) = current.get(&(key.part_id.as_str(), key.copy)) { let mut next = (*row).clone(); next.pinned = false; if next != **row { changes.push(ChangePlacement { expected: Some((*row).clone()), replacement: Some(next) }); } }
            },
            op => other.push(op),
        }
    }
    if changes.iter().any(|change| change.expected.is_none() && change.replacement.as_ref().is_some_and(|row| document.is_waiting_reserved(&row.placement_key()))) {
        let changes = changes.into_iter().filter_map(|change| {
            let key = change.expected.as_ref().or(change.replacement.as_ref())?.placement_key();
            let expected = observed_copy(document, &key, change.expected.as_ref());
            let replacement = change.replacement.map_or(CopyState3d::Waiting, |mut placement| {
                placement.pinned |= matches!(expected, CopyState3d::Reserved);
                CopyState3d::Placed { placement }
            });
            Some(CopyStateChange { key, expected, replacement })
        }).collect();
        other.push(copy_state_batch(document, changes));
    } else if !changes.is_empty() {
        other.push(Nest3dMutation::ChangePlacements(ChangePlacements { changes }));
    }
    other
}

pub fn verified_linked_changes(document: &Nest3dSnapshot, rows: &[Placement3d], ids: &[String], children: &semio_plugin::ChildContentView, changes: Vec<Nest3dMutation>) -> Result<Vec<Nest3dMutation>, &'static str> {
    let problem = Nest3dProblem::with_child_content(document, children).map_err(|_| "linked geometry is unavailable")?;
    verified_changes_with_problem(document, rows, ids, &problem, changes)
}

fn verified_changes_with_problem(document: &Nest3dSnapshot, rows: &[Placement3d], ids: &[String], problem: &Nest3dProblem, changes: Vec<Nest3dMutation>) -> Result<Vec<Nest3dMutation>, &'static str> {
    let keys: BTreeSet<_> = ids.iter().filter_map(|id| parse_key(id)).collect();
    if keys.is_empty() || keys.len() != ids.len() { return Err("select placed copies with available geometry"); }
    let observed: BTreeSet<_> = rows.iter().filter(|row| keys.contains(&row.placement_key())).map(Placement3d::placement_key).collect();
    if observed != keys { return Err("selected copy is not placed"); }
    let [Nest3dMutation::MovePlacements(moved)] = changes.as_slice() else { return Err("no complete transform"); };
    let moved_keys: BTreeSet<_> = moved.placements.iter().map(Placement3d::placement_key).collect();
    if moved_keys != keys || moved.placements.len() != keys.len() { return Err("incomplete transform"); }
    let mut candidate: BTreeMap<_, _> = rows.iter().map(|row| (row.placement_key(), row.clone())).collect();
    if candidate.len() != rows.len() { return Err("duplicate placements"); }
    for row in &moved.placements { candidate.insert(row.placement_key(), row.clone()); }
    if !problem.verify(&candidate.into_values().collect::<Vec<_>>()).is_empty() { return Err("transform conflicts with geometry"); }
    let mut committed: BTreeMap<_, _> = document.placements.iter().map(|row| (row.placement_key(), row.clone())).collect();
    for row in &moved.placements { committed.insert(row.placement_key(), row.clone()); }
    if !problem.verify(&committed.into_values().collect::<Vec<_>>()).is_empty() { return Err("transform conflicts with committed geometry"); }
    Ok(guard_changes(document, changes, &[]))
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
    shift_rows(&document.placements, ids, delta)
}

/// ✋️ Shifts named copies from the displayed layout, including provisional placements.
pub fn shift_rows(rows: &[Placement3d], ids: &[String], delta: V3) -> Vec<Nest3dMutation> {
    if still(delta) {
        return Vec::new();
    }
    let keys: BTreeSet<PlacementKey> = ids.iter().filter_map(|id| parse_key(id)).collect();
    moves(rows.iter().filter(|row| keys.contains(&row.placement_key())).map(|row| translated(row, delta)).collect())
}

fn chosen(document: &Nest3dSnapshot, rows: &[Placement3d], ids: &[String]) -> Vec<Body> {
    chosen_on_waiting_page(document, rows, ids, 0)
}

/// 🧺️ Whether a transform would exceed the bounded waiting-copy projection.
pub fn waiting_selection_exceeds_limit(document: &Nest3dSnapshot, rows: &[Placement3d], ids: &[String]) -> bool {
    let taken: BTreeSet<_> = rows.iter().map(|row| row.placement_key()).collect();
    let mut waiting = BTreeSet::new();
    for key in ids.iter().filter_map(|id| parse_key(id)) {
        if !taken.contains(&key) && document.part(&key.part_id).is_some_and(|part| key.copy < part.quantity) {
            waiting.insert(key);
            if waiting.len() > scene::STAGE_SHOWN { return true; }
        }
    }
    false
}

/// 🧺️ The selected bodies at their rendered staging positions.
pub fn chosen_on_waiting_page(document: &Nest3dSnapshot, rows: &[Placement3d], ids: &[String], page: u32) -> Vec<Body> {
    let selected: BTreeSet<&str> = ids.iter().map(String::as_str).collect();
    scene::bodies_on_waiting_page(document, rows, ids, page).into_iter().filter(|body| selected.contains(body.id.as_str())).collect()
}

pub fn chosen_with_children(document: &Nest3dSnapshot, rows: &[Placement3d], ids: &[String], page: u32, children: &scene::ViewerChildMeshes) -> Vec<Body> {
    let selected: BTreeSet<&str> = ids.iter().map(String::as_str).collect();
    scene::bodies_on_waiting_page_with_children(document, rows, ids, page, children).into_iter().filter(|body| selected.contains(body.id.as_str())).collect()
}

/// 🎯️ The linked-aware gizmo centre from the exact captured scene.
pub fn pivot_with_children(document: &Nest3dSnapshot, rows: &[Placement3d], ids: &[String], page: u32, children: &scene::ViewerChildMeshes) -> Option<V3> {
    let (waiting, placed): (Vec<Body>, Vec<Body>) = chosen_with_children(document, rows, ids, page, children).into_iter().partition(|body| body.staged);
    [placed, waiting].iter().find(|bodies| !bodies.is_empty()).map(|bodies| common_centre(bodies))
}

fn common_centre(bodies: &[Body]) -> V3 {
    let count = bodies.len().max(1) as f64;
    [0, 1, 2].map(|i| bodies.iter().map(|body| body.centre()[i]).sum::<f64>() / count)
}

/// 🎯️ Where the gizmo of the named copies stands, in millimetres: the point they turn about together, or the middle of those waiting.
pub fn pivot(document: &Nest3dSnapshot, rows: &[Placement3d], ids: &[String], page: u32) -> Option<V3> {
    let (waiting, placed): (Vec<Body>, Vec<Body>) = chosen_on_waiting_page(document, rows, ids, page).into_iter().partition(|body| body.staged);
    [placed, waiting].iter().find(|bodies| !bodies.is_empty()).map(|bodies| common_centre(bodies))
}

#[derive(Debug, PartialEq)]
struct WaitingDestination { id: String, copy: u32, position: [f64; 3] }

fn waiting_destination(value: &str) -> Result<WaitingDestination, &'static str> {
    let mut fields = value.rsplitn(4, ';');
    let coordinate = |value: Option<&str>| -> Result<f64, &'static str> {
        let number = value.ok_or("three coordinates are required")?.trim().parse::<f64>().map_err(|_| "invalid coordinate")?;
        if !number.is_finite() { return Err("invalid coordinate"); }
        Ok(number)
    };
    let z = coordinate(fields.next())?;
    let y = coordinate(fields.next())?;
    let x = coordinate(fields.next())?;
    let target = fields.next().ok_or("target is missing")?;
    let (id, copy) = target.rsplit_once('#').ok_or("target needs a physical copy number")?;
    let copy = copy.trim().parse::<u32>().ok().and_then(|n| n.checked_sub(1)).ok_or("invalid physical copy number")?;
    if id.is_empty() { return Err("invalid target"); }
    Ok(WaitingDestination { id: id.to_owned(), copy, position: [x, y, z] })
}

/// 📍️ Places one visible waiting copy in an explicit target and local millimetre position.
pub fn place_waiting(document: &Nest3dSnapshot, rows: &[Placement3d], key: &str, value: &str, pin: bool, snap: bool) -> Result<Nest3dMutation, &'static str> {
    place_waiting_with_content(document, rows, key, value, pin, snap, None)
}

pub fn place_waiting_with_content(document: &Nest3dSnapshot, rows: &[Placement3d], key: &str, value: &str, pin: bool, snap: bool, children: Option<&semio_plugin::ChildContentView>) -> Result<Nest3dMutation, &'static str> {
    use crate::schema::{mutations::change_placement::ChangePlacement, snapshot::Pose3d};
    let destination = waiting_destination(value)?;
    let linked = document.parts.iter().any(|part| matches!(&part.shape, crate::schema::snapshot::Shape3d::MeshChild { .. })) || document.containers.iter().any(|container| matches!(&container.shape, ContainerShape3d::MeshChild { .. }));
    if linked && children.is_none() { return Err("linked geometry is unavailable"); }
    let key = parse_key(key).ok_or("invalid copy")?;
    if document.placements.iter().chain(rows).any(|row| row.placement_key() == key) { return Err("copy is already placed"); }
    if !document.part(&key.part_id).is_some_and(|part| key.copy < part.quantity) { return Err("copy is not in stock"); }
    let target = document.container(&destination.id).ok_or("target is missing")?;
    if destination.copy >= target.quantity { return Err("target copy is missing"); }
    let [mut x, mut y, mut z] = destination.position;
    if snap { x = x.round(); y = y.round(); z = z.round(); }
    let mut row = Placement3d { part_id: key.part_id, copy: key.copy, container_id: destination.id, container_copy: destination.copy, pose: Pose3d { x, y, z, ..Pose3d::default() }, pinned: pin };
    if !document.admits(&row) || row.pose.validate().is_err() { return Err("placement is not admitted"); }
    let problem = if linked { Some(Nest3dProblem::with_child_content(document, children.ok_or("linked geometry is unavailable")?).map_err(|_| "target geometry is unavailable")?) } else if snap { Some(Nest3dProblem::new(document).map_err(|_| "target geometry is unavailable")?) } else { None };
    if snap {
        let valid = problem.as_ref().and_then(|problem| problem.snap(rows, &row)).ok_or("no valid snapped placement")?;
        if valid.container_id != row.container_id || valid.container_copy != row.container_copy { return Err("snapped target changed"); }
        row.pose = valid.pose;
    }
    if linked {
        let mut candidate = rows.to_vec(); candidate.push(row.clone());
        if problem.as_ref().is_none_or(|problem| !problem.verify(&candidate).is_empty()) { return Err("placement conflicts with geometry"); }
        let mut committed = document.placements.clone(); committed.push(row.clone());
        if problem.as_ref().is_none_or(|problem| !problem.verify(&committed).is_empty()) { return Err("placement conflicts with committed geometry"); }
    }
    let key = row.placement_key();
    if document.is_waiting_reserved(&key) {
        row.pinned = true;
        return Ok(copy_state_batch(document, vec![CopyStateChange { key, expected: CopyState3d::Reserved, replacement: CopyState3d::Placed { placement: row } }]));
    }
    Ok(Nest3dMutation::ChangePlacement(ChangePlacement { expected: None, replacement: Some(row) }))
}

/// 🫳️ Drops the named copies, placed or waiting, `delta` away from where they are: each moves into the container copy under its new centre, snaps to whole millimetres and, alone, to the closest valid pose, and is pinned in the same entry when asked.
pub fn drop_by(document: &Nest3dSnapshot, rows: &[Placement3d], ids: &[String], delta: V3, pin: bool, snap: bool, page: u32, reveal: Option<&str>) -> Vec<Nest3dMutation> {
    drop_bodies(document, rows, chosen_on_waiting_page(document, rows, ids, page), delta, pin, snap, &[], None, None, reveal)
}

/// 🫳️ Drops from the staged positions captured at the start of a streamed gesture.
pub fn drop_from(document: &Nest3dSnapshot, rows: &[Placement3d], ids: &[String], delta: V3, pin: bool, snap: bool, origins: &[Placement3d], reveal: Option<&str>) -> Vec<Nest3dMutation> {
    drop_bodies(document, rows, chosen(document, rows, ids), delta, pin, snap, origins, None, None, reveal)
}

pub fn drop_from_with_children(document: &Nest3dSnapshot, rows: &[Placement3d], ids: &[String], delta: V3, pin: bool, snap: bool, origins: &[Placement3d], children: &scene::ViewerChildMeshes, problem: Option<&Nest3dProblem>, reveal: Option<&str>) -> Vec<Nest3dMutation> {
    drop_bodies(document, rows, chosen_with_children(document, rows, ids, 0, children), delta, pin, snap, origins, Some(children), problem, reveal)
}

pub fn drop_projected(document: &Nest3dSnapshot, rows: &[Placement3d], bodies: Vec<Body>, delta: V3, pin: bool, snap: bool, origins: &[Placement3d], children: &scene::ViewerChildMeshes, problem: Option<&Nest3dProblem>, reveal: Option<&str>) -> Vec<Nest3dMutation> {
    drop_bodies(document, rows, bodies, delta, pin, snap, origins, Some(children), problem, reveal)
}

pub fn turn_projected(bodies: Vec<Body>, by: [f64; 4], together: bool) -> Vec<Nest3dMutation> {
    turn_bodies(bodies, by, together)
}

fn drop_bodies(document: &Nest3dSnapshot, rows: &[Placement3d], dragged: Vec<Body>, delta: V3, pin: bool, snap: bool, origins: &[Placement3d], children: Option<&scene::ViewerChildMeshes>, captured_problem: Option<&Nest3dProblem>, reveal: Option<&str>) -> Vec<Nest3dMutation> {
    if still(delta) || delta.iter().any(|coordinate| !coordinate.is_finite()) {
        return Vec::new();
    }
    let bins = scene::bins_for_reveal(document, rows, children, reveal);
    let single = dragged.len() == 1;
    let owned_problem = if snap && single && captured_problem.is_none() && children.is_none() { Nest3dProblem::new(document).ok() } else { None };
    let problem = captured_problem.or(owned_problem.as_ref());
    let mut changed = Vec::new();
    let staged_origins: BTreeMap<_, _> = origins.iter().filter(|row| !document.admits(row)).map(|row| ((row.part_id.as_str(), row.copy), row)).collect();
    for mut body in dragged {
        if body.staged {
            if let Some(origin) = staged_origins.get(&(body.row.part_id.as_str(), body.row.copy)) {
                let offset = [origin.pose.x - body.row.pose.x, origin.pose.y - body.row.pose.y, origin.pose.z - body.row.pose.z];
                body.min = [0, 1, 2].map(|i| body.min[i] + offset[i]);
                body.max = [0, 1, 2].map(|i| body.max[i] + offset[i]);
                body.row.pose = origin.pose;
            }
        }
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
            if let Some(valid) = problem.and_then(|problem| problem.snap(rows, &next)) {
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
pub fn turn(document: &Nest3dSnapshot, rows: &[Placement3d], ids: &[String], by: [f64; 4], together: bool) -> Vec<Nest3dMutation> {
    turn_bodies(chosen(document, rows, ids), by, together)
}

pub fn turn_with_children(document: &Nest3dSnapshot, rows: &[Placement3d], ids: &[String], by: [f64; 4], together: bool, children: &scene::ViewerChildMeshes) -> Vec<Nest3dMutation> {
    turn_bodies(chosen_with_children(document, rows, ids, 0, children), by, together)
}

fn turn_bodies(bodies: Vec<Body>, by: [f64; 4], together: bool) -> Vec<Nest3dMutation> {
    let turned: Vec<Body> = bodies.into_iter().filter(|body| !body.staged).collect();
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
    for body in chosen(document, &document.placements, ids).into_iter().filter(|body| !body.staged) {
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
    let named = targets(document, ids);
    if !ids.is_empty() && named.is_empty() { return Ok(Vec::new()); }
    let problem = Nest3dProblem::new(document)?;
    let bins = bins(document);
    let movable: BTreeSet<String> = if ids.is_empty() { &document.placements } else { &named }.iter().filter(|row| !row.pinned).map(|row| key_id(&row.placement_key())).collect();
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
pub fn fill_remaining(document: &Nest3dSnapshot, suggestions: &[Placement3d], children: Option<&semio_plugin::ChildContentView>) -> Result<Vec<Nest3dMutation>, String> {
    fill_remaining_from(document, suggestions, || match children {
        Some(children) => Nest3dProblem::with_child_content(document, children),
        None => Nest3dProblem::new(document),
    })
}

fn fill_remaining_from(document: &Nest3dSnapshot, suggestions: &[Placement3d], compile: impl FnOnce() -> Result<Nest3dProblem, Nest3dProblemError>) -> Result<Vec<Nest3dMutation>, String> {
    let Some(mut work) = SpatialFillWork::prepare(document, suggestions, compile)? else { return Ok(Vec::new()); };
    for _ in 0..FILL_QUANTA {
        if work.advance(&mut || true) { break; }
    }
    Ok(work.mutations(document))
}

/// ➕️ Adds copies of the displayed items and places duplicates of packed items beside their originals.
pub fn duplicate(document: &Nest3dSnapshot, rows: &[Placement3d], ids: &[String], page: u32) -> Result<Vec<Nest3dMutation>, &'static str> {
    let mut by_part: BTreeMap<usize, Vec<Body>> = BTreeMap::new();
    for body in chosen_on_waiting_page(document, rows, ids, page) {
        by_part.entry(body.part).or_default().push(body);
    }
    let mut changes = Vec::new();
    for (index, mut copies) in by_part {
        let part = &document.parts[index];
        let quantity = u32::try_from(copies.len()).ok().and_then(|count| part.quantity.checked_add(count)).ok_or("the duplicated stock count exceeds the supported range")?;
        copies.sort_by_key(|body| body.row.copy);
        let mut restore = Vec::new();
        for (copy_index, original) in (part.quantity..quantity).zip(copies) {
            if original.staged { continue; }
            let mut copy = along(&original.row, 0, original.max[0] - original.min[0]);
            copy.copy = copy_index;
            copy.pinned = false;
            restore.push(copy);
        }
        changes.push(Nest3dMutation::SetPartQuantity(SetPartQuantity { id: part.id.clone(), expected: part.quantity, quantity, restore, expected_pruned: None, restore_reservations: Vec::new(), expected_pruned_reservations: None }));
    }
    Ok(changes)
}

/// 📌️ Changes pinning for committed placements, and releases reservations on unpin-all.
pub fn set_all_pinned(document: &Nest3dSnapshot, pinned: bool) -> Vec<Nest3dMutation> {
    let ids: Vec<_> = document.placements.iter().map(|row| key_id(&row.placement_key())).chain(
        document.waiting_reservations.iter().filter(|_| !pinned).map(key_id),
    ).collect();
    pin_copies(document, &document.placements, &ids, pinned)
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

#[cfg(test)]
mod waiting_input_tests {
    use super::*;
    #[test]
    fn destination_matches_language_neutral_vectors() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🎭️modes/✏️edit/🛠️tools/🪺️nest/🧪️tests/🧫️fixtures/🔣️place-waiting.json")).unwrap();
        for case in fixture["valid"].as_array().unwrap() {
            let parsed = waiting_destination(case["text"].as_str().unwrap()).unwrap();
            assert_eq!(parsed.id, case["id"].as_str().unwrap());
            assert_eq!(parsed.copy, case["copy"].as_u64().unwrap() as u32);
            let expected: Vec<f64> = serde_json::from_value(case["position"].clone()).unwrap();
            assert_eq!(parsed.position.as_slice(), expected.as_slice());
        }
        for value in fixture["invalid"].as_array().unwrap() { assert!(waiting_destination(value.as_str().unwrap()).is_err()); }
    }
}
