//! 🗺️ Arranging whole zones: copy, linear array, mirror, rotate and storeys from one floor. A pure step from one
//! [`Building`] to the next with every adjacency matched afterwards; the reducer spells the difference as one batch.

use super::{checked, exposed_class, match_zones, GROUND_LEVEL_M};
use super::super::building::{Aperture, Boundary, Building, Face, Refusal, Zone};
use super::super::geometry::{self, P2, P3, COINCIDENCE_M};
use semio_ui_locale::Locale;

/// 🔢️ Most copies of one command.
pub const MAXIMUM_COPIES: u32 = 100;
/// 🏘️ Most zones one command may add.
pub const MAXIMUM_NEW_ZONES: usize = 200;

/// 🧭️ One arrangement of zones; angles are degrees counter-clockwise seen from above, lengths metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arrangement {
    Copy { offset: P3 },
    Array { count: u32, offset: P3 },
    Mirror { from: P2, to: P2, in_place: bool },
    Rotate { degrees: f64, pivot: Option<P2>, in_place: bool },
    Storeys { count: u32, height: f64 },
}

/// 🚫️ Why an arrangement changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrangeRefusal {
    NoZone,
    CountOutOfRange,
    ZeroOffset,
    BadMirrorLine,
    BadAngle,
    TooManyZones,
    Geometry(Refusal),
}

impl ArrangeRefusal {
    /// 🆔️ Stable fault code.
    pub fn code(self) -> &'static str {
        match self {
            Self::NoZone => "energy.arrange.no-zone",
            Self::CountOutOfRange => "energy.arrange.count-out-of-range",
            Self::ZeroOffset => "energy.arrange.zero-offset",
            Self::BadMirrorLine => "energy.arrange.bad-mirror-line",
            Self::BadAngle => "energy.arrange.bad-angle",
            Self::TooManyZones => "energy.arrange.too-many-zones",
            Self::Geometry(refusal) => refusal.code(),
        }
    }
    /// 💬️ The localized message.
    pub fn message(self, locale: Locale) -> &'static str {
        let (en, de) = match self {
            Self::NoZone => ("Select a zone first.", "Zuerst eine Zone auswählen."),
            Self::CountOutOfRange => ("The number of copies must be between 1 and 100.", "Die Anzahl der Kopien muss zwischen 1 und 100 liegen."),
            Self::ZeroOffset => ("The offset must not be zero.", "Der Versatz darf nicht null sein."),
            Self::BadMirrorLine => ("The two points of the mirror line must be apart.", "Die beiden Punkte der Spiegelachse müssen auseinanderliegen."),
            Self::BadAngle => ("The angle must not be a multiple of 360°.", "Der Winkel darf kein Vielfaches von 360° sein."),
            Self::TooManyZones => ("One step can add at most 200 zones.", "Ein Schritt kann höchstens 200 Zonen hinzufügen."),
            Self::Geometry(refusal) => return refusal.message(locale),
        };
        match locale { Locale::En => en, Locale::De => de }
    }
}

/// 🧩️ The arranged building, which new zone and window came from which, and what matching did.
#[derive(Clone, Debug, PartialEq)]
pub struct Arranged {
    pub building: Building,
    pub zones: Vec<(u32, u32)>,
    pub windows: Vec<(u32, u32)>,
    pub paired: usize,
    pub skipped: usize,
}

fn rounded(value: f64) -> f64 { (value * 1e9).round() / 1e9 + 0.0 }

fn mapped(ring: &[P3], map: &dyn Fn(P3) -> P3, mirrored: bool) -> Vec<P3> {
    let mut ring: Vec<P3> = ring.iter().map(|point| map(*point).map(rounded)).collect();
    if mirrored { ring.reverse(); }
    ring
}

fn points<'a>(building: &'a Building, zones: &'a [u32]) -> impl Iterator<Item = P3> + 'a {
    building.faces.iter().filter(move |face| zones.contains(&face.zone)).flat_map(|face| face.ring.iter().copied())
}

fn bounds(building: &Building, zones: &[u32]) -> (P3, P3) {
    points(building, zones).fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(low, high), point| (std::array::from_fn(|axis| low[axis].min(point[axis])), std::array::from_fn(|axis| high[axis].max(point[axis]))))
}

/// 🏢️ The zones standing on the lowest floor level of the building.
pub fn ground_floor(building: &Building) -> Vec<u32> {
    let all: Vec<u32> = building.zones.iter().map(|zone| zone.id).collect();
    let low = bounds(building, &all).0[2];
    all.into_iter().filter(|zone| bounds(building, &[*zone]).0[2] - low < COINCIDENCE_M).collect()
}

fn append(after: &mut Arranged, before: &Building, sources: &[u32], map: &dyn Fn(P3) -> P3, mirrored: bool) {
    for source in sources {
        let Some(zone) = before.zones.iter().find(|zone| zone.id == *source) else { continue };
        let id = after.building.next_id();
        after.building.zones.push(Zone { id, ..zone.clone() });
        after.zones.push((id, *source));
        for face in before.faces.iter().filter(|face| face.zone == *source) {
            let host = after.building.next_id();
            let ring = mapped(&face.ring, map, mirrored);
            let lifted = face.boundary == Boundary::Ground && ring.iter().all(|point| point[2] > GROUND_LEVEL_M);
            let released = matches!(face.boundary, Boundary::Interzone(_));
            let boundary = if released || lifted { Boundary::Outdoor } else { face.boundary };
            let (sun, wind) = if boundary == face.boundary { (face.sun, face.wind) } else { (true, true) };
            let class = if released { exposed_class(face.class) } else { face.class };
            after.building.faces.push(Face { id: host, zone: id, class, boundary, sun, wind, ring, like: Some(face.id), ..face.clone() });
            for window in before.apertures_of(face.id) {
                let copy = after.building.next_id();
                after.building.apertures.push(Aperture { id: copy, surface: host, ring: mapped(&window.ring, map, mirrored), ..window.clone() });
                after.windows.push((copy, window.id));
            }
        }
    }
}

fn replace(after: &mut Building, sources: &[u32], map: &dyn Fn(P3) -> P3, mirrored: bool) {
    let hosts: Vec<u32> = after.faces.iter().filter(|face| sources.contains(&face.zone)).map(|face| face.id).collect();
    for face in after.faces.iter_mut().filter(|face| hosts.contains(&face.id)) { face.ring = mapped(&face.ring, map, mirrored); }
    for window in after.apertures.iter_mut().filter(|window| hosts.contains(&window.surface)) { window.ring = mapped(&window.ring, map, mirrored); }
}

fn without(before: &Building, sources: &[u32]) -> Building {
    let mut rest = before.clone();
    rest.faces.retain(|face| !sources.contains(&face.zone));
    rest.apertures.retain(|window| rest.faces.iter().any(|face| face.id == window.surface));
    rest
}

fn translated(offset: P3, times: u32) -> impl Fn(P3) -> P3 { move |point| geometry::add(point, geometry::scale(offset, f64::from(times))) }

/// 🗺️ Arranges the zones `sources`; without sources, storeys take the ground floor.
pub fn arrange(before: &Building, arrangement: &Arrangement, sources: &[u32]) -> Result<Arranged, ArrangeRefusal> {
    let mut sources: Vec<u32> = sources.iter().copied().filter(|id| before.zones.iter().any(|zone| zone.id == *id)).collect();
    sources.sort_unstable();
    sources.dedup();
    if sources.is_empty() && matches!(arrangement, Arrangement::Storeys { .. }) { sources = ground_floor(before); }
    if sources.is_empty() { return Err(ArrangeRefusal::NoZone); }
    let finite = |values: &[f64]| if values.iter().all(|value| value.is_finite()) { Ok(()) } else { Err(ArrangeRefusal::Geometry(Refusal::NotFinite)) };
    let counted = |count: u32| {
        if !(1..=MAXIMUM_COPIES).contains(&count) { return Err(ArrangeRefusal::CountOutOfRange); }
        if count as usize * sources.len() > MAXIMUM_NEW_ZONES { return Err(ArrangeRefusal::TooManyZones); }
        Ok(())
    };
    let mut after = Arranged { building: before.clone(), zones: Vec::new(), windows: Vec::new(), paired: 0, skipped: 0 };
    let mut moved = false;
    match *arrangement {
        Arrangement::Copy { offset } | Arrangement::Array { offset, .. } => {
            let count = match *arrangement { Arrangement::Array { count, .. } => count, _ => 1 };
            finite(&offset)?;
            counted(count)?;
            if geometry::length(offset) < COINCIDENCE_M { return Err(ArrangeRefusal::ZeroOffset); }
            for times in 1..=count { append(&mut after, before, &sources, &translated(offset, times), false); }
        }
        Arrangement::Storeys { count, height } => {
            finite(&[height])?;
            counted(count)?;
            let (low, high) = bounds(before, &sources);
            let height = if height == 0.0 { high[2] - low[2] } else { height };
            if !(0.1..=1000.0).contains(&height) { return Err(ArrangeRefusal::Geometry(Refusal::BadHeight)); }
            for times in 1..=count { append(&mut after, before, &sources, &translated([0.0, 0.0, height], times), false); }
        }
        Arrangement::Mirror { from, to, in_place } => {
            finite(&[from[0], from[1], to[0], to[1]])?;
            let length = geometry::apart(from, to);
            if length < COINCIDENCE_M { return Err(ArrangeRefusal::BadMirrorLine); }
            let along = [(to[0] - from[0]) / length, (to[1] - from[1]) / length];
            let map = move |point: P3| {
                let offset = [point[0] - from[0], point[1] - from[1]];
                let reach = offset[0] * along[0] + offset[1] * along[1];
                [from[0] + 2.0 * reach * along[0] - offset[0], from[1] + 2.0 * reach * along[1] - offset[1], point[2]]
            };
            moved = in_place;
            if in_place { replace(&mut after.building, &sources, &map, true); } else { counted(1)?; append(&mut after, before, &sources, &map, true); }
        }
        Arrangement::Rotate { degrees, pivot, in_place } => {
            finite(&[degrees])?;
            if (degrees % 360.0).abs() < 1e-9 { return Err(ArrangeRefusal::BadAngle); }
            let (low, high) = bounds(before, &sources);
            let pivot = pivot.unwrap_or([(low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0]);
            finite(&pivot)?;
            let (sin, cos) = degrees.to_radians().sin_cos();
            let map = move |point: P3| {
                let (x, y) = (point[0] - pivot[0], point[1] - pivot[1]);
                [pivot[0] + x * cos - y * sin, pivot[1] + x * sin + y * cos, point[2]]
            };
            moved = in_place;
            if in_place { replace(&mut after.building, &sources, &map, false); } else { counted(1)?; append(&mut after, before, &sources, &map, false); }
        }
    }
    let rest = if moved { without(before, &sources) } else { before.clone() };
    let matched = match_zones(&checked(std::mem::take(&mut after.building), &rest).map_err(ArrangeRefusal::Geometry)?);
    (after.building, after.paired, after.skipped) = (matched.building, matched.paired, matched.skipped);
    Ok(after)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
