//! 🧮️ The one move rule of the energy model, used by `move-selection` and by the 3D window's live preview: which vertices
//! follow a moved zone, surface or window, which adjacencies dissolve, how zone volumes scale, and when it is refused.
//! Coordinates are computed with `+ - * /` and square roots only, so every replica replays a move bit for bit.

#[path = "../../../../📐️geometry/🦀️.rs"]
pub mod geometry;
#[path = "../🏗️building/🦀️.rs"]
pub mod building;

use building::{upright, Boundary, Building, Face, Refusal};
use geometry::{Frame, Rect, P2, P3, COINCIDENCE_M, PLANARITY_M};
use crate::model::{Model, OutsideBoundary, SurfaceClass, FENESTRATION_PLANE_TOLERANCE_M};

/// 🌍️ Floors at or below this elevation rest on the ground.
pub const GROUND_LEVEL_M: f64 = 0.001;

/// 🎯️ What a move acts on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Targets {
    pub zones: Vec<u32>,
    pub faces: Vec<u32>,
    pub windows: Vec<u32>,
}

impl Targets {
    /// 🗂️ Sorts selected ids into the families of `building`, each once; other ids are ignored.
    pub fn of(building: &Building, ids: impl IntoIterator<Item = u32>) -> Self {
        let mut targets = Self::default();
        for id in ids {
            if targets.zones.contains(&id) || targets.faces.contains(&id) || targets.windows.contains(&id) { continue; }
            if building.zones.iter().any(|zone| zone.id == id) { targets.zones.push(id); } else if building.face(id).is_some() { targets.faces.push(id); } else if building.aperture(id).is_some() { targets.windows.push(id); }
        }
        targets
    }
    /// 🈳️ Whether nothing is targeted.
    pub fn is_empty(&self) -> bool { self.zones.is_empty() && self.faces.is_empty() && self.windows.is_empty() }
    /// 🆔️ The targeted ids, the compact spelling `move-selection` carries.
    pub fn ids(&self) -> Vec<u32> { self.zones.iter().chain(&self.faces).chain(&self.windows).copied().collect() }
}

/// ⚖️ `after`, unless it breaks a geometry rule `before` did not break.
pub fn checked(after: Building, before: &Building) -> Result<Building, Refusal> {
    match after.refusal(before) { Some(refusal) => Err(refusal), None => Ok(after) }
}

fn partners(building: &Building, face: u32) -> Option<u32> {
    match building.face(face)?.boundary { Boundary::Interzone(other) => Some(other), _ => None }
}

/// 🔗️ The zones whose faces share a moved point with `zone` across an interzone pair, `zone` first.
pub fn coupled(building: &Building, zone: u32, moved: &impl Fn(P3) -> bool) -> Vec<u32> {
    let mut zones = vec![zone];
    let mut index = 0;
    while index < zones.len() {
        let current = zones[index];
        for face in building.faces.iter().filter(|face| face.zone == current && face.ring.iter().any(|point| moved(*point))) {
            if let Some(other) = partners(building, face.id).and_then(|partner| building.face(partner)) { if !zones.contains(&other.zone) { zones.push(other.zone); } }
        }
        index += 1;
    }
    zones
}

/// 🚚️ Shifts every chosen vertex of the listed zones.
pub fn shift_vertices(after: &mut Building, zones: &[u32], moved: &impl Fn(P3) -> bool, delta: P3) {
    for face in after.faces.iter_mut().filter(|face| zones.contains(&face.zone)) {
        for point in &mut face.ring { if moved(*point) { *point = geometry::add(*point, delta); } }
    }
}

/// 🧷️ Keeps the windows of reshaped walls: a window still on its wall stays where it is, a pushed or translated wall
/// carries it along, and a turned wall keeps its place measured from the wall's lower left.
pub fn follow_hosts(after: &mut Building, before: &Building) {
    let hosts: Vec<(u32, Vec<P3>, Vec<P3>)> = after.faces.iter().filter_map(|face| before.face(face.id).filter(|old| old.ring != face.ring).map(|old| (face.id, old.ring.clone(), face.ring.clone()))).collect();
    for (host, old, new) in hosts {
        let (Some(was), Some(now)) = (Frame::of(&old), Frame::of(&new)) else { continue };
        let shifts: Vec<P3> = old.iter().zip(&new).map(|(a, b)| geometry::sub(*b, *a)).collect();
        let shift = shifts.first().copied().filter(|first| shifts.len() == old.len() && shifts.iter().all(|other| geometry::distance(*first, *other) < PLANARITY_M));
        let (was_low, now_low) = (Rect::around(&was.flatten(&old)).min, Rect::around(&now.flatten(&new)).min);
        let outline = now.flatten(&new);
        for window in after.apertures.iter_mut().filter(|window| window.surface == host && window.authored) {
            let held = window.ring.iter().all(|point| now.height(*point).abs() <= PLANARITY_M) && geometry::contains(&outline, &now.flatten(&window.ring));
            window.ring = match shift {
                Some(shift) => window.ring.iter().map(|point| geometry::add(*point, shift)).collect(),
                None if held => continue,
                None => window.ring.iter().map(|point| { let flat = was.flat(*point); now.lift([flat[0] - was_low[0] + now_low[0], flat[1] - was_low[1] + now_low[1]]) }).collect(),
            };
            window.sill = (Rect::around(&now.flatten(&window.ring)).min[1] - now_low[1]).max(0.0);
        }
    }
}

/// 🟰️ Whether two plane rings have the same corners.
pub fn same_face(a: &[P2], b: &[P2]) -> bool {
    a.len() == b.len() && a.iter().all(|point| b.iter().any(|other| geometry::apart(*point, *other) < COINCIDENCE_M))
}

/// 🤝️ Whether two faces lie back to back in one plane, and if so whether they cover each other exactly.
pub fn coincident(a: &Face, b: &Face) -> Option<bool> {
    let frame = Frame::of(&a.ring)?;
    let other = geometry::normal(&b.ring)?;
    if geometry::dot(frame.n, other) > -0.999 || b.ring.iter().any(|point| frame.height(*point).abs() > COINCIDENCE_M) { return None; }
    Some(same_face(&frame.flatten(&a.ring), &frame.flatten(&b.ring)))
}

/// 🌤️ The class a face takes once nothing adjoins it.
pub fn exposed_class(class: SurfaceClass) -> SurfaceClass {
    match class { SurfaceClass::InteriorWall | SurfaceClass::Interzone => SurfaceClass::ExteriorWall, SurfaceClass::Ceiling => SurfaceClass::Roof, other => other }
}

/// 💔️ Dissolves interzone pairs whose two faces no longer coincide.
pub fn release_broken_pairs(after: &mut Building) {
    let broken: Vec<u32> = after
        .faces
        .iter()
        .filter(|face| matches!(face.boundary, Boundary::Interzone(partner) if after.face(partner).is_none_or(|other| coincident(face, other) != Some(true))))
        .map(|face| face.id)
        .collect();
    for face in after.faces.iter_mut().filter(|face| broken.contains(&face.id)) {
        face.boundary = Boundary::Outdoor;
        face.class = exposed_class(face.class);
        let downward = geometry::normal(&face.ring).is_some_and(|n| n[2] < -0.9);
        if downward && face.ring.iter().all(|point| point[2] <= GROUND_LEVEL_M) { face.boundary = Boundary::Ground; }
        (face.sun, face.wind) = (face.boundary == Boundary::Outdoor, face.boundary == Boundary::Outdoor);
    }
    after.pairs.retain(|(a, b)| !broken.contains(a) && !broken.contains(b));
}

/// ↔️ Moves the targets by `delta`: a zone and a window translate; an upright wall is pushed along its normal and a flat
/// face up or down, taking every vertex of its zone at those places with it, and across interzone pairs.
pub fn move_by(before: &Building, targets: &Targets, delta: P3) -> Result<Building, Refusal> {
    if targets.is_empty() { return Err(Refusal::NothingSelected); }
    if !geometry::finite(&[delta]) { return Err(Refusal::NotFinite); }
    let mut after = before.clone();
    for zone in &targets.zones {
        shift_vertices(&mut after, &[*zone], &|_| true, delta);
    }
    for id in &targets.faces {
        let Some(face) = before.face(*id) else { continue };
        if targets.zones.contains(&face.zone) { continue; }
        let normal = geometry::normal(&face.ring).ok_or(Refusal::TooSmall)?;
        if upright(&face.ring) {
            let across = geometry::unit([normal[0], normal[1], 0.0]).ok_or(Refusal::TooSmall)?;
            let push = geometry::scale(across, geometry::dot(delta, across));
            if geometry::length(push) <= PLANARITY_M { continue; }
            let corners: Vec<P2> = face.ring.iter().map(|point| [point[0], point[1]]).collect();
            let moved = move |point: P3| corners.iter().any(|corner| geometry::apart(*corner, [point[0], point[1]]) < COINCIDENCE_M);
            let zones = coupled(before, face.zone, &moved);
            shift_vertices(&mut after, &zones, &moved, push);
        } else if delta[2].abs() > PLANARITY_M {
            let corners = face.ring.clone();
            let moved = move |point: P3| corners.iter().any(|corner| geometry::distance(*corner, point) < COINCIDENCE_M);
            let zones = coupled(before, face.zone, &moved);
            shift_vertices(&mut after, &zones, &moved, [0.0, 0.0, delta[2]]);
        } else {
            shift_vertices(&mut after, &[face.zone], &|_| true, [delta[0], delta[1], 0.0]);
        }
    }
    follow_hosts(&mut after, before);
    for id in &targets.windows {
        let Some(window) = before.aperture(*id) else { continue };
        let Some(host) = before.face(window.surface) else { continue };
        if targets.faces.contains(&host.id) || targets.zones.contains(&host.zone) { continue; }
        let frame = Frame::of(&host.ring).ok_or(Refusal::NotAWall)?;
        let bounds = Rect::around(&frame.flatten(&host.ring));
        let rect = Rect::around(&frame.flatten(&window.ring));
        let step = [geometry::dot(delta, frame.u).clamp((bounds.min[0] - rect.min[0]).min(0.0), (bounds.max[0] - rect.max[0]).max(0.0)), geometry::dot(delta, frame.v).clamp((bounds.min[1] - rect.min[1]).min(0.0), (bounds.max[1] - rect.max[1]).max(0.0))];
        let shift = geometry::add(geometry::scale(frame.u, step[0]), geometry::scale(frame.v, step[1]));
        if let Some(moved) = after.apertures.iter_mut().find(|entry| entry.id == *id) {
            moved.ring = window.ring.iter().map(|point| geometry::add(*point, shift)).collect();
            moved.sill = (window.sill + step[1]).max(0.0);
            moved.authored = true;
        }
    }
    release_broken_pairs(&mut after);
    checked(after, before)
}

/// 🏗️ The building of a model, with the volumes, boundaries, exposures and adjacencies the scene does not read.
pub fn document(model: &Model) -> Building {
    let mut building = Building::of(model);
    for (zone, row) in building.zones.iter_mut().zip(model.zones.iter()) {
        zone.volume = row.volume_m3;
    }
    for (face, row) in building.faces.iter_mut().zip(model.surfaces.iter()) {
        face.boundary = match row.outside_boundary_condition {
            OutsideBoundary::OutdoorAir => Boundary::Outdoor,
            OutsideBoundary::Ground => Boundary::Ground,
            OutsideBoundary::OtherSideTemperature => Boundary::OtherSide,
            OutsideBoundary::Adiabatic => Boundary::Adiabatic,
            OutsideBoundary::Interzone(partner) => Boundary::Interzone(partner.0),
        };
        (face.sun, face.wind) = (row.sun_exposed, row.wind_exposed);
    }
    building.pairs = model.adjacency_pairs.iter().map(|pair| (pair.surface_a_id.0, pair.surface_b_id.0)).collect();
    building
}

/// 🚫️ Why `move-selection` cannot be applied to a model.
#[derive(Clone, Debug, PartialEq)]
pub enum Rejection {
    Empty,
    Missing(u32),
    Refused(Refusal),
    Unrestorable(u32),
}

/// ✏️ One stored value a move rewrites, with its new value.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Ring(u32, Vec<P3>),
    Boundary(u32, OutsideBoundary),
    Class(u32, SurfaceClass),
    Sun(u32, bool),
    Wind(u32, bool),
    Polygon(u32, Vec<P3>),
    Sill(u32, f64),
    Height(u32, f64),
    Area(u32, f64),
    Unpair(u32, u32),
    Volume(u32, f64),
}

fn restorable(model: &Model, id: u32) -> bool {
    model.fenestrations.iter().find(|window| window.id.0 == id).is_some_and(|window| {
        let host = model.surfaces.iter().find(|surface| surface.id == window.surface_id);
        window.area_m2 > 0.0 && window.height_m > 0.0 && window.sill_height_m >= 0.0 && host.is_none_or(|host| crate::engine_geometry::polygon_lies_on_plane(&window.vertices_m, &host.vertices_m, FENESTRATION_PLANE_TOLERANCE_M))
    })
}

/// 🧾️ Every stored value moving `ids` by `offset` rewrites in `model`; empty when nothing moves.
pub fn changes(model: &Model, ids: &[u32], offset: P3) -> Result<Vec<Change>, Rejection> {
    if ids.is_empty() { return Err(Rejection::Empty); }
    let before = document(model);
    let targets = Targets::of(&before, ids.iter().copied());
    if let Some(missing) = ids.iter().find(|id| !targets.zones.contains(id) && !targets.faces.contains(id) && !targets.windows.contains(id)) { return Err(Rejection::Missing(*missing)); }
    let after = move_by(&before, &targets, offset).map_err(Rejection::Refused)?;
    let mut found: Vec<Change> = before.pairs.iter().filter(|pair| !after.pairs.contains(pair)).map(|(a, b)| Change::Unpair(*a, *b)).collect();
    for ((old, new), stored) in before.faces.iter().zip(&after.faces).zip(model.surfaces.iter()) {
        if old.ring != new.ring { found.push(Change::Ring(new.id, new.ring.clone())); }
        if old.class != new.class { found.push(Change::Class(new.id, new.class)); }
        if old.sun != new.sun { found.push(Change::Sun(new.id, new.sun)); }
        if old.wind != new.wind { found.push(Change::Wind(new.id, new.wind)); }
        if old.boundary != new.boundary {
            let boundary = match new.boundary { Boundary::Ground => OutsideBoundary::Ground, Boundary::OtherSide => OutsideBoundary::OtherSideTemperature, Boundary::Adiabatic => OutsideBoundary::Adiabatic, Boundary::Outdoor => OutsideBoundary::OutdoorAir, Boundary::Interzone(_) => stored.outside_boundary_condition };
            found.push(Change::Boundary(new.id, boundary));
        }
    }
    for new in after.apertures.iter().filter(|window| window.authored) {
        let (Some(old), Some(stored)) = (before.aperture(new.id), model.fenestrations.iter().find(|window| window.id.0 == new.id)) else { continue };
        if old.ring == new.ring && old.area == new.area && old.height == new.height && old.sill == new.sill { continue; }
        let held = found.len();
        if (old.area - new.area).abs() > 1e-9 { found.push(Change::Area(new.id, new.area)); }
        if (old.height - new.height).abs() > 1e-9 { found.push(Change::Height(new.id, new.height)); }
        if (old.sill - new.sill).abs() > 1e-9 { found.push(Change::Sill(new.id, new.sill)); }
        if stored.vertices_m != new.ring { found.push(Change::Polygon(new.id, new.ring.clone())); }
        if found.len() > held && !restorable(model, new.id) { return Err(Rejection::Unrestorable(new.id)); }
    }
    for zone in &before.zones {
        let (was, now) = (before.enclosed(zone.id), after.enclosed(zone.id));
        if was <= COINCIDENCE_M || (now - was).abs() <= 1e-6 { continue; }
        let volume = zone.volume * now / was;
        if volume > 0.0 && volume != zone.volume { found.push(Change::Volume(zone.id, volume)); }
    }
    Ok(found)
}
