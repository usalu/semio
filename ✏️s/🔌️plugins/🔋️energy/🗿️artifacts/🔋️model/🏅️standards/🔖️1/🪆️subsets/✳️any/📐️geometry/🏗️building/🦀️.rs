//! 🏗️ Model-neutral building geometry and validation.

use super::geometry::{self, Frame, P2, P3, COINCIDENCE_M, PLANARITY_M};
use crate::model::SurfaceClass;

/// 🆕️ First id of an entity a plan adds; the reducer swaps it for a document id.
pub const NEW_ID: u32 = 1 << 31;

/// 🚧️ What lies on the far side of a face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boundary {
    Outdoor,
    Ground,
    OtherSide,
    Adiabatic,
    Interzone(u32),
}

/// 🏠️ One thermal zone.
#[derive(Clone, Debug, PartialEq)]
pub struct Zone {
    pub id: u32,
    pub name: String,
    pub volume: f64,
}

/// 🧱️ One surface polygon; `like` names the surface a new one takes its construction from.
#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub id: u32,
    pub zone: u32,
    pub name: String,
    pub class: SurfaceClass,
    pub boundary: Boundary,
    pub sun: bool,
    pub wind: bool,
    pub ring: Vec<P3>,
    pub like: Option<u32>,
}

/// 🪟️ One window; `authored` says whether the document stores its polygon or derives it from area, height and sill.
#[derive(Clone, Debug, PartialEq)]
pub struct Aperture {
    pub id: u32,
    pub surface: u32,
    pub name: String,
    pub ring: Vec<P3>,
    pub area: f64,
    pub height: f64,
    pub sill: f64,
    pub authored: bool,
}

/// 🏢️ The geometry of one energy model.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Building {
    pub zones: Vec<Zone>,
    pub faces: Vec<Face>,
    pub apertures: Vec<Aperture>,
    pub pairs: Vec<(u32, u32)>,
    pub concealed: Vec<u32>,
}

/// 🚫️ Why a gesture or a typed action changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    TooFewPoints,
    SelfIntersecting,
    TooSmall,
    BadHeight,
    NotFinite,
    NotPlanar,
    WindowOutside,
    WindowOverlaps,
    WindowTooSmall,
    NoWall,
    NotAWall,
    RatioOutOfRange,
    RatioTooLarge,
    ZoneOverlaps,
    HiddenZoneOverlaps,
    NothingSelected,
    NoSuchCorner,
}

/// 🧱️ Whether a ring stands upright.
pub fn upright(ring: &[P3]) -> bool { geometry::normal(ring).is_some_and(|n| n[2].abs() < 0.1) }

/// 👣️ The plan outline of a zone's floor faces and the zone's height range.
fn footprints(building: &Building, zone: u32) -> (Vec<Vec<P2>>, [f64; 2]) {
    let mut range = [f64::INFINITY, f64::NEG_INFINITY];
    let mut floors = Vec::new();
    for face in building.faces.iter().filter(|face| face.zone == zone) {
        for point in &face.ring { range = [range[0].min(point[2]), range[1].max(point[2])]; }
        if geometry::normal(&face.ring).is_some_and(|n| n[2] < -0.9) { floors.push(face.ring.iter().map(|point| [point[0], point[1]]).collect()); }
    }
    (floors, range)
}

/// 🚧️ Whether two zones occupy common space, judged by their floor outlines and height ranges.
pub fn zones_overlap(building: &Building, a: u32, b: u32) -> bool {
    let ((floors_a, range_a), (floors_b, range_b)) = (footprints(building, a), footprints(building, b));
    range_a[1].min(range_b[1]) - range_a[0].max(range_b[0]) > COINCIDENCE_M && floors_a.iter().any(|ring| floors_b.iter().any(|other| geometry::overlaps(ring, other)))
}

impl Building {
    /// 🔎️ One face by id.
    pub fn face(&self, id: u32) -> Option<&Face> { self.faces.iter().find(|face| face.id == id) }
    /// 🔎️ One window by id.
    pub fn aperture(&self, id: u32) -> Option<&Aperture> { self.apertures.iter().find(|window| window.id == id) }
    /// 🪟️ The windows of one face.
    pub fn apertures_of(&self, face: u32) -> impl Iterator<Item = &Aperture> { self.apertures.iter().filter(move |window| window.surface == face) }
    /// 🧊️ The volume a zone's faces enclose.
    pub fn enclosed(&self, zone: u32) -> f64 { geometry::enclosed_volume(self.faces.iter().filter(|face| face.zone == zone).map(|face| face.ring.as_slice())) }
    /// ⚖️ The first rule `self` breaks in what it changed against `before`; data that was already invalid stays editable.
    pub fn refusal(&self, before: &Self) -> Option<Refusal> {
        let changed: Vec<&Face> = self.faces.iter().filter(|face| before.face(face.id).is_none_or(|old| old.ring != face.ring)).collect();
        for face in &changed {
            if !geometry::finite(&face.ring) { return Some(Refusal::NotFinite); }
            let Some(frame) = Frame::of(&face.ring) else { return Some(Refusal::TooSmall) };
            if face.ring.iter().any(|point| frame.height(*point).abs() > PLANARITY_M) { return Some(Refusal::NotPlanar); }
            let flat = frame.flatten(&face.ring);
            if geometry::signed_area(&flat).abs() < geometry::MINIMUM_AREA_M2 { return Some(Refusal::TooSmall); }
            let turned = before.face(face.id).and_then(|old| geometry::normal(&old.ring)).is_some_and(|was| geometry::dot(was, frame.n) < 0.0);
            if turned || !geometry::simple(&flat) { return Some(Refusal::SelfIntersecting); }
        }
        for window in &self.apertures {
            let moved = before.aperture(window.id).is_none_or(|old| old.ring != window.ring || old.surface != window.surface);
            if !moved && !changed.iter().any(|face| face.id == window.surface) { continue; }
            if !geometry::finite(&window.ring) { return Some(Refusal::NotFinite); }
            let Some(host) = self.face(window.surface) else { continue };
            let Some(frame) = Frame::of(&host.ring) else { continue };
            let outer = frame.flatten(&host.ring);
            if !window.authored {
                let bounds = geometry::Rect::around(&outer);
                if window.sill + window.height > bounds.height() + PLANARITY_M || window.area > geometry::area(&host.ring) + PLANARITY_M { return Some(Refusal::WindowOutside); }
                continue;
            }
            let inner = frame.flatten(&window.ring);
            if geometry::area(&window.ring) < geometry::MINIMUM_AREA_M2 { return Some(Refusal::WindowTooSmall); }
            if window.ring.iter().any(|point| frame.height(*point).abs() > PLANARITY_M) || !geometry::contains(&outer, &inner) { return Some(Refusal::WindowOutside); }
            if self.apertures_of(host.id).any(|other| other.id != window.id && other.authored && geometry::overlaps(&inner, &frame.flatten(&other.ring))) { return Some(Refusal::WindowOverlaps); }
        }
        let touched: std::collections::BTreeSet<u32> = changed.iter().map(|face| face.zone).collect();
        let overlapping: Vec<u32> = touched.iter().flat_map(|zone| self.zones.iter().filter(move |other| other.id != *zone && zones_overlap(self, *zone, other.id) && !zones_overlap(before, *zone, other.id)).map(|other| other.id)).collect();
        (!overlapping.is_empty()).then(|| if overlapping.iter().all(|id| before.concealed.contains(id)) { Refusal::HiddenZoneOverlaps } else { Refusal::ZoneOverlaps })
    }

}
