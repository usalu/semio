//! 🏗️ The part of the energy model the direct-editing gestures read and change, its refusals, its validity rules and the
//! difference of two states spelled as edits. Every planner answers a whole new [`Building`]; [`Building::edits`] is the
//! one place that turns it into changes, and [`Building::refusal`] the one place that accepts or rejects it.

use super::geometry::{self, Frame, P2, P3, COINCIDENCE_M, PLANARITY_M};
use crate::model::SurfaceClass;
use crate::scene::EnergySceneModel;
use semio_ui_locale::Locale;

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

/// ✏️ One change of the document, in the order the reducer must apply them.
#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    CreateZone(Zone),
    CreateFace(Face),
    Vertices { face: u32, ring: Vec<P3> },
    RemoveWindow(u32),
    Rehost { window: u32, surface: u32 },
    Window { id: u32, ring: Vec<P3>, area: f64, height: f64, sill: f64 },
    CreateWindow(Aperture),
    Disconnect(u32, u32),
    Boundary { face: u32, boundary: Boundary },
    Class { face: u32, class: SurfaceClass },
    Exposure { face: u32, sun: bool, wind: bool },
    Connect(u32, u32),
    Volume { zone: u32, volume: f64 },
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

impl Refusal {
    /// 🔤️ Every refusal, for lookups by code.
    pub const ALL: [Self; 17] = [Self::TooFewPoints, Self::SelfIntersecting, Self::TooSmall, Self::BadHeight, Self::NotFinite, Self::NotPlanar, Self::WindowOutside, Self::WindowOverlaps, Self::WindowTooSmall, Self::NoWall, Self::NotAWall, Self::RatioOutOfRange, Self::RatioTooLarge, Self::ZoneOverlaps, Self::HiddenZoneOverlaps, Self::NothingSelected, Self::NoSuchCorner];
    /// 🆔️ Stable fault code.
    pub fn code(self) -> &'static str {
        match self {
            Self::TooFewPoints => "energy.gesture.too-few-points",
            Self::SelfIntersecting => "energy.gesture.self-intersecting",
            Self::TooSmall => "energy.gesture.too-small",
            Self::BadHeight => "energy.gesture.bad-height",
            Self::NotFinite => "energy.gesture.not-finite",
            Self::NotPlanar => "energy.gesture.not-planar",
            Self::WindowOutside => "energy.gesture.window-outside",
            Self::WindowOverlaps => "energy.gesture.window-overlaps",
            Self::WindowTooSmall => "energy.gesture.window-too-small",
            Self::NoWall => "energy.gesture.no-wall",
            Self::NotAWall => "energy.gesture.not-a-wall",
            Self::RatioOutOfRange => "energy.gesture.ratio-out-of-range",
            Self::RatioTooLarge => "energy.gesture.ratio-too-large",
            Self::ZoneOverlaps => "energy.gesture.zone-overlaps",
            Self::HiddenZoneOverlaps => "energy.gesture.hidden-zone-overlaps",
            Self::NothingSelected => "energy.gesture.nothing-selected",
            Self::NoSuchCorner => "energy.gesture.no-such-corner",
        }
    }
    /// 💬️ The localized message.
    pub fn message(self, locale: Locale) -> &'static str {
        let (en, de) = match self {
            Self::TooFewPoints => ("A footprint needs at least three points.", "Ein Grundriss braucht mindestens drei Punkte."),
            Self::SelfIntersecting => ("The outline crosses or touches itself.", "Der Umriss kreuzt oder berührt sich selbst."),
            Self::TooSmall => ("The shape is too small.", "Die Form ist zu klein."),
            Self::BadHeight => ("The height must be between 0.1 m and 1000 m.", "Die Höhe muss zwischen 0,1 m und 1000 m liegen."),
            Self::NotFinite => ("Enter finite numbers.", "Bitte endliche Zahlen eingeben."),
            Self::NotPlanar => ("The surface would no longer be flat.", "Die Fläche wäre nicht mehr eben."),
            Self::WindowOutside => ("The window must stay inside its wall.", "Das Fenster muss innerhalb seiner Wand bleiben."),
            Self::WindowOverlaps => ("Windows must not overlap.", "Fenster dürfen sich nicht überschneiden."),
            Self::WindowTooSmall => ("The window is too small.", "Das Fenster ist zu klein."),
            Self::NoWall => ("Select a wall first.", "Zuerst eine Wand auswählen."),
            Self::NotAWall => ("Windows belong on upright walls.", "Fenster gehören in aufrechte Wände."),
            Self::RatioOutOfRange => ("The window-to-wall ratio must be above 0 and at most 0.95.", "Der Fensterflächenanteil muss über 0 und höchstens 0,95 liegen."),
            Self::RatioTooLarge => ("This wall is too small for that window-to-wall ratio.", "Diese Wand ist für diesen Fensterflächenanteil zu klein."),
            Self::ZoneOverlaps => ("Zones must not overlap.", "Zonen dürfen sich nicht überschneiden."),
            Self::HiddenZoneOverlaps => ("A hidden zone overlaps here.", "Hier überlappt eine ausgeblendete Zone."),
            Self::NothingSelected => ("Select a zone, surface or window first.", "Zuerst eine Zone, Fläche oder ein Fenster auswählen."),
            Self::NoSuchCorner => ("This surface has no such corner.", "Diese Fläche hat keinen solchen Eckpunkt."),
        };
        match locale { Locale::En => en, Locale::De => de }
    }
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
    /// 👁️ Reads the geometry of a model; boundaries and adjacency stay at their defaults until the caller adds them.
    pub fn of(model: &impl EnergySceneModel) -> Self {
        let zones = model.zones().map(|zone| Zone { id: zone.id.0, name: zone.name.to_string(), volume: 0.0 }).collect();
        let faces: Vec<Face> = model.surfaces().map(|surface| Face { id: surface.id.0, zone: surface.zone_id.0, name: surface.name.to_string(), class: surface.class, boundary: Boundary::Outdoor, sun: true, wind: true, ring: surface.vertices_m.to_vec(), like: None }).collect();
        let apertures = model
            .fenestrations()
            .filter_map(|window| {
                let host = faces.iter().find(|face| face.id == window.surface_id.0)?;
                let frame = Frame::of(&host.ring)?;
                let lifted = crate::scene::model_fenestration_polygon(model, window)?;
                let ring = if window.vertices_m.is_empty() { lifted.iter().map(|point| frame.lift(frame.flat(*point))).collect() } else { window.vertices_m.to_vec() };
                Some(Aperture { id: window.id.0, surface: host.id, name: window.name.to_string(), ring, area: window.area_m2, height: window.height_m, sill: window.sill_height_m, authored: !window.vertices_m.is_empty() })
            })
            .collect();
        Self { zones, faces, apertures, pairs: Vec::new(), concealed: Vec::new() }
    }
    /// 🧲️ The faces a point or a move may snap to: none of a hidden zone.
    pub fn snappable(&self) -> impl Iterator<Item = &Face> + Clone { self.faces.iter().filter(|face| !self.concealed.contains(&face.zone)) }
    /// 🔎️ One face by id.
    pub fn face(&self, id: u32) -> Option<&Face> { self.faces.iter().find(|face| face.id == id) }
    /// 🔎️ One window by id.
    pub fn aperture(&self, id: u32) -> Option<&Aperture> { self.apertures.iter().find(|window| window.id == id) }
    /// 🪟️ The windows of one face.
    pub fn apertures_of(&self, face: u32) -> impl Iterator<Item = &Aperture> { self.apertures.iter().filter(move |window| window.surface == face) }
    /// 🧊️ The volume a zone's faces enclose.
    pub fn enclosed(&self, zone: u32) -> f64 { geometry::enclosed_volume(self.faces.iter().filter(|face| face.zone == zone).map(|face| face.ring.as_slice())) }
    /// 🔢️ The next unused provisional id.
    pub fn next_id(&self) -> u32 {
        self.zones.iter().map(|zone| zone.id).chain(self.faces.iter().map(|face| face.id)).chain(self.apertures.iter().map(|window| window.id)).filter(|id| *id >= NEW_ID).max().map_or(NEW_ID, |id| id + 1)
    }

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

    /// 🧾️ The edits that carry `before` to `self`.
    pub fn edits(&self, before: &Self) -> Vec<Edit> {
        let mut edits: Vec<Edit> = self.zones.iter().filter(|zone| zone.id >= NEW_ID).cloned().map(Edit::CreateZone).collect();
        edits.extend(before.pairs.iter().filter(|pair| !self.pairs.contains(pair)).map(|(a, b)| Edit::Disconnect(*a, *b)));
        edits.extend(self.faces.iter().filter(|face| face.id >= NEW_ID).cloned().map(|face| Edit::CreateFace(Face { boundary: if matches!(face.boundary, Boundary::Interzone(_)) { Boundary::Outdoor } else { face.boundary }, ..face })));
        let mut boundaries = Vec::new();
        for face in &self.faces {
            let old = before.face(face.id);
            if let Some(old) = old {
                if old.ring != face.ring { edits.push(Edit::Vertices { face: face.id, ring: face.ring.clone() }); }
                if old.class != face.class { boundaries.push(Edit::Class { face: face.id, class: face.class }); }
                if (old.sun, old.wind) != (face.sun, face.wind) { boundaries.push(Edit::Exposure { face: face.id, sun: face.sun, wind: face.wind }); }
            }
            let was = old.map_or(if matches!(face.boundary, Boundary::Interzone(_)) { Boundary::Outdoor } else { face.boundary }, |old| old.boundary);
            if was != face.boundary { boundaries.push(Edit::Boundary { face: face.id, boundary: face.boundary }); }
        }
        edits.extend(before.apertures.iter().filter(|window| self.aperture(window.id).is_none()).map(|window| Edit::RemoveWindow(window.id)));
        for window in &self.apertures {
            match before.aperture(window.id) {
                None => edits.push(Edit::CreateWindow(window.clone())),
                Some(old) => {
                    if old.surface != window.surface { edits.push(Edit::Rehost { window: window.id, surface: window.surface }); }
                    if window.authored && (old.ring != window.ring || old.area != window.area || old.height != window.height || old.sill != window.sill) {
                        edits.push(Edit::Window { id: window.id, ring: window.ring.clone(), area: window.area, height: window.height, sill: window.sill });
                    }
                }
            }
        }
        edits.extend(boundaries);
        edits.extend(self.pairs.iter().filter(|pair| !before.pairs.contains(pair)).map(|(a, b)| Edit::Connect(*a, *b)));
        for zone in self.zones.iter().filter(|zone| zone.id < NEW_ID) {
            let (was, now) = (before.enclosed(zone.id), self.enclosed(zone.id));
            if was > COINCIDENCE_M && (now - was).abs() > 1e-6 { edits.push(Edit::Volume { zone: zone.id, volume: zone.volume * now / was }); }
        }
        edits
    }
}
