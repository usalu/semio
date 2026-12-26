//! 🛠️ The planners of the direct edits: draw a zone, place windows, set a window-to-wall ratio, move things and corners,
//! and match adjacent zones. Each is a pure function from one [`Building`] to the next, or a [`Refusal`].

use super::building::{upright, Aperture, Boundary, Building, Face, Refusal, Zone, NEW_ID};
use super::geometry::{self, Frame, Rect, P2, P3, COINCIDENCE_M, PLANARITY_M};
use crate::model::SurfaceClass;
use semio_ui_locale::Locale;

#[path = "🗺️arrange/🦀️.rs"]
pub mod arrange;

/// 🌍️ Floors at or below this elevation rest on the ground.
pub const GROUND_LEVEL_M: f64 = 0.001;
/// 🪟️ Smallest window side.
pub const MINIMUM_WINDOW_M: f64 = 0.05;
/// 🖼️ Wall left free around a ratio-sized window.
pub const WINDOW_MARGIN_M: f64 = 0.05;

/// 🎯️ What a move acts on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Targets {
    pub zones: Vec<u32>,
    pub faces: Vec<u32>,
    pub windows: Vec<u32>,
}

impl Targets {
    /// 🗂️ Sorts selected ids into the families of `building`; other ids are ignored.
    pub fn of(building: &Building, ids: impl IntoIterator<Item = u32>) -> Self {
        let mut targets = Self::default();
        for id in ids {
            if building.zones.iter().any(|zone| zone.id == id) { targets.zones.push(id); } else if building.face(id).is_some() { targets.faces.push(id); } else if building.aperture(id).is_some() { targets.windows.push(id); }
        }
        targets
    }
    /// 🈳️ Whether nothing is targeted.
    pub fn is_empty(&self) -> bool { self.zones.is_empty() && self.faces.is_empty() && self.windows.is_empty() }
}

fn checked(after: Building, before: &Building) -> Result<Building, Refusal> {
    match after.refusal(before) { Some(refusal) => Err(refusal), None => Ok(after) }
}

fn free_name(base: &str, taken: impl Fn(&str) -> bool) -> String {
    (1..).map(|number| format!("{base} {number}")).find(|name| !taken(name)).unwrap_or_else(|| base.to_string())
}

/// 🏠️ A new zone as a prism: the footprint counter-clockwise or clockwise at `base`, extruded by `height`, with one wall
/// per edge, a floor and a roof.
pub fn draw_zone(before: &Building, footprint: &[P2], base: f64, height: f64, name: Option<&str>, locale: Locale) -> Result<Building, Refusal> {
    let mut outline: Vec<P2> = Vec::new();
    for point in footprint { if outline.last().is_none_or(|last| geometry::apart(*last, *point) >= COINCIDENCE_M) { outline.push(*point); } }
    if outline.len() > 1 && geometry::apart(outline[0], outline[outline.len() - 1]) < COINCIDENCE_M { outline.pop(); }
    if !outline.iter().flatten().all(|value| value.is_finite()) || !base.is_finite() || !height.is_finite() { return Err(Refusal::NotFinite); }
    if outline.len() < 3 { return Err(Refusal::TooFewPoints); }
    if !(0.1..=1000.0).contains(&height) { return Err(Refusal::BadHeight); }
    if !geometry::untangled(&outline) { return Err(Refusal::SelfIntersecting); }
    if geometry::signed_area(&outline).abs() < geometry::MINIMUM_AREA_M2 { return Err(Refusal::TooSmall); }
    if geometry::signed_area(&outline) < 0.0 { outline.reverse(); }
    let mut after = before.clone();
    let id = after.next_id();
    let name = name.filter(|name| !name.trim().is_empty() && !before.zones.iter().any(|zone| zone.name == *name)).map(str::to_string).unwrap_or_else(|| free_name("Zone", |candidate| before.zones.iter().any(|zone| zone.name == candidate)));
    let [wall, floor, roof] = match locale { Locale::En => ["Wall", "Floor", "Roof"], Locale::De => ["Wand", "Boden", "Dach"] };
    after.zones.push(Zone { id, name: name.clone(), volume: geometry::signed_area(&outline) * height });
    let at = |point: P2, z: f64| [point[0], point[1], z];
    let grounded = base <= GROUND_LEVEL_M;
    let mut next = id + 1;
    let mut push = |after: &mut Building, label: String, class, boundary: Boundary, ring: Vec<P3>| {
        let exposed = boundary == Boundary::Outdoor;
        after.faces.push(Face { id: next, zone: id, name: label, class, boundary, sun: exposed, wind: exposed, ring, like: None });
        next += 1;
    };
    for index in 0..outline.len() {
        let (a, b) = (outline[index], outline[(index + 1) % outline.len()]);
        push(&mut after, format!("{name} {wall} {}", index + 1), SurfaceClass::ExteriorWall, Boundary::Outdoor, vec![at(a, base), at(b, base), at(b, base + height), at(a, base + height)]);
    }
    push(&mut after, format!("{name} {floor}"), SurfaceClass::Floor, if grounded { Boundary::Ground } else { Boundary::Outdoor }, outline.iter().rev().map(|point| at(*point, base)).collect());
    push(&mut after, format!("{name} {roof}"), SurfaceClass::Roof, Boundary::Outdoor, outline.iter().map(|point| at(*point, base + height)).collect());
    checked(after, before)
}

/// 🧱️ The wall a window goes into, with its frame and its bounding rectangle there.
pub fn wall_frame(building: &Building, wall: u32) -> Result<(Frame, Vec<P2>, Rect), Refusal> {
    let face = building.face(wall).ok_or(Refusal::NoWall)?;
    if !upright(&face.ring) { return Err(Refusal::NotAWall); }
    let frame = Frame::of(&face.ring).ok_or(Refusal::NotAWall)?;
    let outline = frame.flatten(&face.ring);
    let bounds = Rect::around(&outline);
    Ok((frame, outline, bounds))
}

fn new_window(after: &mut Building, wall: u32, frame: &Frame, ring: Vec<P2>, floor: f64, locale: Locale) {
    let id = after.next_id();
    let word = match locale { Locale::En => "Window", Locale::De => "Fenster" };
    let name = free_name(word, |candidate| after.apertures.iter().any(|window| window.name == candidate));
    let bounds = Rect::around(&ring);
    let ring: Vec<P3> = ring.iter().map(|point| frame.lift(*point)).collect();
    after.apertures.push(Aperture { id, surface: wall, name, area: geometry::area(&ring), height: bounds.height(), sill: (bounds.min[1] - floor).max(0.0), ring, authored: true });
}

/// 🪟️ A window as the rectangle between two points of the wall's plane, cut to the wall's bounding rectangle.
pub fn window_between(before: &Building, wall: u32, a: P3, b: P3, locale: Locale) -> Result<Building, Refusal> {
    let (frame, _, bounds) = wall_frame(before, wall)?;
    let clamp = |point: P2| [point[0].clamp(bounds.min[0], bounds.max[0]), point[1].clamp(bounds.min[1], bounds.max[1])];
    let rect = Rect::spanning(clamp(frame.flat(a)), clamp(frame.flat(b)));
    if rect.width() < MINIMUM_WINDOW_M || rect.height() < MINIMUM_WINDOW_M { return Err(Refusal::WindowTooSmall); }
    let mut after = before.clone();
    new_window(&mut after, wall, &frame, rect.ring(), bounds.min[1], locale);
    checked(after, before)
}

/// ⌨️ A window from typed sizes: `offset` from the wall's left edge seen from outside (`None` centres it), `sill` above
/// its lowest point.
pub fn window_at(before: &Building, wall: u32, width: f64, height: f64, sill: f64, offset: Option<f64>, locale: Locale) -> Result<Building, Refusal> {
    let (frame, _, bounds) = wall_frame(before, wall)?;
    if ![width, height, sill, offset.unwrap_or(0.0)].iter().all(|value| value.is_finite()) { return Err(Refusal::NotFinite); }
    if width < MINIMUM_WINDOW_M || height < MINIMUM_WINDOW_M { return Err(Refusal::WindowTooSmall); }
    let left = bounds.min[0] + offset.unwrap_or((bounds.width() - width) / 2.0);
    let low = bounds.min[1] + sill;
    let mut after = before.clone();
    new_window(&mut after, wall, &frame, Rect { min: [left, low], max: [left + width, low + height] }.ring(), bounds.min[1], locale);
    checked(after, before)
}

/// 📊️ Replaces the windows of every listed wall with one centred window covering `ratio` of its area. A rectangular wall
/// keeps the sill when the window fits above it; another convex wall gets its own shape scaled down.
pub fn window_ratio(before: &Building, walls: &[u32], ratio: f64, sill: f64, locale: Locale) -> Result<Building, Refusal> {
    if walls.is_empty() { return Err(Refusal::NoWall); }
    if !(ratio > 0.0 && ratio <= 0.95) { return Err(Refusal::RatioOutOfRange); }
    if !(sill.is_finite() && sill >= 0.0) { return Err(Refusal::NotFinite); }
    let mut after = before.clone();
    for wall in walls {
        let (frame, outline, bounds) = wall_frame(before, *wall)?;
        after.apertures.retain(|window| window.surface != *wall);
        let ring = match geometry::rectangle(&outline) {
            Some(rect) => {
                let (full_width, full_height) = (rect.width() - 2.0 * WINDOW_MARGIN_M, rect.height() - 2.0 * WINDOW_MARGIN_M);
                let target = ratio * rect.width() * rect.height();
                if full_width < MINIMUM_WINDOW_M || full_height < MINIMUM_WINDOW_M || target > full_width * full_height + 1e-9 { return Err(Refusal::RatioTooLarge); }
                let above = (rect.height() - sill - WINDOW_MARGIN_M).max(0.0);
                let height = if target / full_width <= above { (target / full_width).max(above.min(1.2)).min(above) } else { (target / full_width).max(above).min(full_height) };
                let height = height.max(target / full_width).max(MINIMUM_WINDOW_M);
                let width = (target / height).min(full_width);
                let low = rect.min[1] + sill.min(rect.height() - WINDOW_MARGIN_M - height).max(WINDOW_MARGIN_M.min(sill));
                let left = rect.min[0] + (rect.width() - width) / 2.0;
                Rect { min: [left, low], max: [left + width, low + height] }.ring()
            }
            None => {
                let middle = outline.iter().fold([0.0; 2], |sum, point| [sum[0] + point[0] / outline.len() as f64, sum[1] + point[1] / outline.len() as f64]);
                let factor = ratio.sqrt();
                outline.iter().map(|point| [middle[0] + (point[0] - middle[0]) * factor, middle[1] + (point[1] - middle[1]) * factor]).collect()
            }
        };
        new_window(&mut after, *wall, &frame, ring, bounds.min[1], locale);
    }
    checked(after, before)
}

fn partners(building: &Building, face: u32) -> Option<u32> {
    match building.face(face)?.boundary { Boundary::Interzone(other) => Some(other), _ => None }
}

/// 🔗️ The zones whose faces share a moved point with `zone` across an interzone pair, `zone` first.
fn coupled(building: &Building, zone: u32, moved: &impl Fn(P3) -> bool) -> Vec<u32> {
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

fn shift_vertices(after: &mut Building, zones: &[u32], moved: &impl Fn(P3) -> bool, delta: P3) {
    for face in after.faces.iter_mut().filter(|face| zones.contains(&face.zone)) {
        for point in &mut face.ring { if moved(*point) { *point = geometry::add(*point, delta); } }
    }
}

/// 🧷️ Keeps the windows of reshaped walls: a window still on its wall stays where it is, a pushed or translated wall
/// carries it along, and a turned wall keeps its place measured from the wall's lower left.
fn follow_hosts(after: &mut Building, before: &Building) {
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

fn same_face(a: &[P2], b: &[P2]) -> bool {
    a.len() == b.len() && a.iter().all(|point| b.iter().any(|other| geometry::apart(*point, *other) < COINCIDENCE_M))
}

fn coincident(a: &Face, b: &Face) -> Option<bool> {
    let frame = Frame::of(&a.ring)?;
    let other = geometry::normal(&b.ring)?;
    if geometry::dot(frame.n, other) > -0.999 || b.ring.iter().any(|point| frame.height(*point).abs() > COINCIDENCE_M) { return None; }
    Some(same_face(&frame.flatten(&a.ring), &frame.flatten(&b.ring)))
}

fn exposed_class(class: SurfaceClass) -> SurfaceClass {
    match class { SurfaceClass::InteriorWall | SurfaceClass::Interzone => SurfaceClass::ExteriorWall, SurfaceClass::Ceiling => SurfaceClass::Roof, other => other }
}

/// 💔️ Dissolves interzone pairs whose two faces no longer coincide.
fn release_broken_pairs(after: &mut Building) {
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

/// 📌️ Moves one corner of a face: sideways it takes the zone's whole vertical edge there, up or down the zone's whole
/// level at that height, so walls, floors and roofs stay flat. On a window the neighbouring corners follow, keeping it a
/// rectangle.
pub fn move_corner(before: &Building, element: u32, corner: usize, delta: P3) -> Result<Building, Refusal> {
    if !geometry::finite(&[delta]) { return Err(Refusal::NotFinite); }
    let mut after = before.clone();
    if let Some(window) = before.aperture(element) {
        let host = before.face(window.surface).ok_or(Refusal::NoWall)?;
        let frame = Frame::of(&host.ring).ok_or(Refusal::NotAWall)?;
        let ring = frame.flatten(&window.ring);
        let held = *ring.get(corner).ok_or(Refusal::NoSuchCorner)?;
        let rect = geometry::rectangle(&ring).ok_or(Refusal::NoSuchCorner)?;
        let fixed = [if (held[0] - rect.min[0]).abs() < COINCIDENCE_M { rect.max[0] } else { rect.min[0] }, if (held[1] - rect.min[1]).abs() < COINCIDENCE_M { rect.max[1] } else { rect.min[1] }];
        let dragged = [held[0] + geometry::dot(delta, frame.u), held[1] + geometry::dot(delta, frame.v)];
        let resized = Rect::spanning(fixed, dragged);
        if resized.width() < MINIMUM_WINDOW_M || resized.height() < MINIMUM_WINDOW_M { return Err(Refusal::WindowTooSmall); }
        if let Some(entry) = after.apertures.iter_mut().find(|entry| entry.id == element) {
            entry.ring = resized.ring().iter().map(|point| frame.lift(*point)).collect();
            entry.area = resized.width() * resized.height();
            entry.height = resized.height();
            entry.sill = (resized.min[1] - Rect::around(&frame.flatten(&host.ring)).min[1]).max(0.0);
            entry.authored = true;
        }
        return checked(after, before);
    }
    let face = before.face(element).ok_or(Refusal::NothingSelected)?;
    let held = *face.ring.get(corner).ok_or(Refusal::NoSuchCorner)?;
    if delta[0].abs() > PLANARITY_M || delta[1].abs() > PLANARITY_M {
        let moved = move |point: P3| geometry::apart([point[0], point[1]], [held[0], held[1]]) < COINCIDENCE_M;
        let zones = coupled(before, face.zone, &moved);
        shift_vertices(&mut after, &zones, &moved, [delta[0], delta[1], 0.0]);
    }
    if delta[2].abs() > PLANARITY_M {
        let level = held[2];
        let shifted = [held[0] + delta[0], held[1] + delta[1]];
        let moved = move |point: P3| (point[2] - level).abs() < COINCIDENCE_M;
        let zones = coupled(before, face.zone, &move |point: P3| moved(point) && (geometry::apart([point[0], point[1]], [held[0], held[1]]) < COINCIDENCE_M || geometry::apart([point[0], point[1]], shifted) < COINCIDENCE_M));
        shift_vertices(&mut after, &zones, &moved, [0.0, 0.0, delta[2]]);
    }
    follow_hosts(&mut after, before);
    release_broken_pairs(&mut after);
    checked(after, before)
}

/// 📏️ The corners `move_corner` can grab on the targets: distinct plan positions of a face at its lowest level, and a
/// window's four.
pub fn corners(building: &Building, targets: &Targets) -> Vec<(u32, usize, P3)> {
    let mut found = Vec::new();
    for window in targets.windows.iter().filter_map(|id| building.aperture(*id)) {
        found.extend(window.ring.iter().enumerate().map(|(index, point)| (window.id, index, *point)));
    }
    for face in targets.faces.iter().filter_map(|id| building.face(*id)) {
        let low = face.ring.iter().fold(f64::INFINITY, |low, point| low.min(point[2]));
        found.extend(face.ring.iter().enumerate().filter(|(_, point)| point[2] - low < COINCIDENCE_M).map(|(index, point)| (face.id, index, *point)));
    }
    found
}

/// 🧩️ What matching did: how many face pairs are interzone now, and how many adjacencies it could not pair.
#[derive(Clone, Debug, PartialEq)]
pub struct Matched {
    pub building: Building,
    pub paired: usize,
    pub skipped: usize,
}

struct Split {
    face: u32,
    parts: Vec<Vec<P3>>,
    windows: Vec<(u32, usize)>,
}

fn split(building: &Building, face: &Face, frame: &Frame, keep: Rect) -> Option<Split> {
    let ring = frame.flatten(&face.ring);
    let rect = geometry::rectangle(&ring)?;
    let lift = |part: Rect| {
        let mut points: Vec<P3> = part.ring().iter().map(|point| frame.lift(*point)).collect();
        if geometry::dot(geometry::area_vector(&points), geometry::area_vector(&face.ring)) < 0.0 { points.reverse(); }
        points
    };
    let pieces: Vec<Rect> = std::iter::once(keep).chain(rect.without(&keep)).collect();
    let mut windows = Vec::new();
    for window in building.apertures_of(face.id) {
        let inner = frame.flatten(&window.ring);
        let home = pieces.iter().position(|piece| geometry::contains(&piece.ring(), &inner))?;
        if home == 0 || !window.authored { return None; }
        windows.push((window.id, home));
    }
    Some(Split { face: face.id, parts: pieces.into_iter().map(lift).collect(), windows })
}

fn apply_split(building: &mut Building, split: Split) {
    let Some(index) = building.faces.iter().position(|face| face.id == split.face) else { return };
    let source = building.faces[index].clone();
    let mut hosts = vec![source.id];
    building.faces[index].ring = split.parts[0].clone();
    for (number, ring) in split.parts.iter().enumerate().skip(1) {
        let id = building.next_id();
        hosts.push(id);
        building.faces.push(Face { id, name: format!("{} {}", source.name, number + 1), ring: ring.clone(), like: Some(if source.id >= NEW_ID { source.like.unwrap_or(source.id) } else { source.id }), ..source.clone() });
    }
    for (window, home) in split.windows {
        if let Some(entry) = building.apertures.iter_mut().find(|entry| entry.id == window) { entry.surface = hosts[home]; }
    }
}

/// 🤝️ Pairs coincident faces of different zones as interzone surfaces, splitting partly covered rectangles first, then
/// puts ground floors on the ground and every other unpaired face outdoors.
pub fn match_zones(before: &Building) -> Matched {
    let mut after = before.clone();
    release_broken_pairs(&mut after);
    let mut skipped = std::collections::BTreeSet::new();
    let mut paired = 0;
    let mut budget = 4 * before.faces.len() + 16;
    'search: while budget > 0 {
        budget -= 1;
        for first in 0..after.faces.len() {
            for second in first + 1..after.faces.len() {
                let (a, b) = (after.faces[first].clone(), after.faces[second].clone());
                if a.zone == b.zone || matches!(a.boundary, Boundary::Interzone(_)) || matches!(b.boundary, Boundary::Interzone(_)) || skipped.contains(&(a.id, b.id)) { continue; }
                let Some(whole) = coincident(&a, &b) else { continue };
                let Some(frame) = Frame::of(&a.ring) else { continue };
                if whole {
                    if after.apertures_of(a.id).next().is_some() || after.apertures_of(b.id).next().is_some() { skipped.insert((a.id, b.id)); continue; }
                    for (index, other) in [(first, b.id), (second, a.id)] {
                        let face = &mut after.faces[index];
                        face.boundary = Boundary::Interzone(other);
                        (face.sun, face.wind) = (false, false);
                        face.class = match face.class { SurfaceClass::ExteriorWall | SurfaceClass::Interzone => SurfaceClass::InteriorWall, SurfaceClass::Roof => SurfaceClass::Ceiling, class => class };
                    }
                    after.pairs.push((a.id.min(b.id), a.id.max(b.id)));
                    paired += 1;
                    continue 'search;
                }
                let (flat_a, flat_b) = (frame.flatten(&a.ring), frame.flatten(&b.ring));
                if !geometry::overlaps(&flat_a, &flat_b) { continue; }
                let parts = geometry::rectangle(&flat_a).zip(geometry::rectangle(&flat_b)).and_then(|(ra, rb)| ra.common(&rb).map(|common| (ra, rb, common)));
                let Some((rect_a, rect_b, common)) = parts else { skipped.insert((a.id, b.id)); continue };
                let cut = |building: &Building, face: &Face, rect: Rect| if rect == common || same_face(&rect.ring(), &common.ring()) { Some(None) } else { split(building, face, &frame, common).map(Some) };
                let (Some(cut_a), Some(cut_b)) = (cut(&after, &a, rect_a), cut(&after, &b, rect_b)) else { skipped.insert((a.id, b.id)); continue };
                if (cut_a.is_none() && after.apertures_of(a.id).next().is_some()) || (cut_b.is_none() && after.apertures_of(b.id).next().is_some()) { skipped.insert((a.id, b.id)); continue; }
                for part in [cut_a, cut_b].into_iter().flatten() { apply_split(&mut after, part); }
                continue 'search;
            }
        }
        break;
    }
    for face in &mut after.faces {
        if matches!(face.boundary, Boundary::Interzone(_) | Boundary::Adiabatic | Boundary::OtherSide) { continue; }
        let downward = geometry::normal(&face.ring).is_some_and(|n| n[2] < -0.9);
        let grounded = downward && face.ring.iter().all(|point| point[2] <= GROUND_LEVEL_M);
        let boundary = if grounded { Boundary::Ground } else if face.boundary == Boundary::Ground && !upright(&face.ring) { Boundary::Outdoor } else { face.boundary };
        if boundary != face.boundary {
            face.boundary = boundary;
            (face.sun, face.wind) = (boundary == Boundary::Outdoor, boundary == Boundary::Outdoor);
        }
    }
    Matched { building: after, paired, skipped: skipped.len() }
}
