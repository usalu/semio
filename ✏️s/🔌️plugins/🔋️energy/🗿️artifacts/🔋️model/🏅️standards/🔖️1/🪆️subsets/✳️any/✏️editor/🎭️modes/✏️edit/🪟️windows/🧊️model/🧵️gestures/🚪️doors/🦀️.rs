//! 🚪️ Doors of the direct-editing building: an opening of the same geometry as a window that stands on the floor, its
//! planners (drag, click, typed values) and the one-sided rule of openings between zones.

use super::building::{Aperture, Boundary, Building, Face, Refusal};
use super::geometry::{self, Frame, Rect, P2, P3};
use super::plan::{self, MINIMUM_WINDOW_M};
use crate::scene::EnergySceneModel;
use semio_ui_locale::Locale;

/// 🧰️ The utility that draws a door on the selected wall.
pub const DRAW_DOOR_UTILITY: &str = "draw-door";
/// 📏️ Width of a clicked or unsized door.
pub const DEFAULT_WIDTH_M: f64 = 0.9;
/// 📏️ Height of a clicked or unsized door.
pub const DEFAULT_HEIGHT_M: f64 = 2.1;
/// 🧲️ A drawn door whose lower edge is this close to the floor stands on it.
pub const THRESHOLD_SNAP_M: f64 = 0.25;

/// 🕳️ What an opening is; it decides which family of the document it is written to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ApertureKind {
    #[default]
    Window,
    Door,
}

impl ApertureKind {
    /// 🗂️ The catalogue family of the kind.
    pub fn family(self) -> &'static str {
        match self { Self::Window => "fenestrations", Self::Door => "doors" }
    }
}

/// 👁️ The doors of a model on the faces that host them; a door without a polygon gets the one the scene draws.
pub fn read(model: &impl EnergySceneModel, faces: &[Face]) -> Vec<Aperture> {
    model
        .doors()
        .filter_map(|door| {
            let host = faces.iter().find(|face| face.id == door.surface_id.0)?;
            let frame = Frame::of(&host.ring)?;
            let ring = if door.vertices_m.is_empty() { crate::scene::model_door_polygon(model, door)?.iter().map(|point| frame.lift(frame.flat(*point))).collect() } else { door.vertices_m.to_vec() };
            Some(Aperture { id: door.id.0, kind: ApertureKind::Door, surface: host.id, name: door.name.to_string(), ring, area: door.area_m2, height: door.height_m, sill: door.sill_height_m, authored: !door.vertices_m.is_empty() })
        })
        .collect()
}

/// 🤝️ Whether the other side of an interzone wall already carries openings.
pub fn paired(building: &Building, wall: u32) -> bool {
    matches!(building.face(wall).map(|face| face.boundary), Some(Boundary::Interzone(partner)) if building.apertures_of(partner).next().is_some())
}

fn placed(before: &Building, wall: u32, frame: &Frame, rect: Rect, floor: f64, locale: Locale) -> Result<Building, Refusal> {
    if rect.width() < MINIMUM_WINDOW_M || rect.height() < MINIMUM_WINDOW_M { return Err(Refusal::WindowTooSmall); }
    let mut after = before.clone();
    let id = after.next_id();
    let word = match locale { Locale::En => "Door", Locale::De => "Tür" };
    let name = (1..).map(|number| format!("{word} {number}")).find(|name| !after.apertures.iter().any(|other| &other.name == name)).unwrap_or_else(|| word.to_string());
    let ring: Vec<P3> = rect.ring().iter().map(|point| frame.lift(*point)).collect();
    after.apertures.push(Aperture { id, kind: ApertureKind::Door, surface: wall, name, area: geometry::area(&ring), height: rect.height(), sill: (rect.min[1] - floor).max(0.0), ring, authored: true });
    match after.refusal(before) { Some(refusal) => Err(refusal), None => Ok(after) }
}

/// ✋️ A door as the rectangle between two points of the wall's plane, cut to the wall and dropped to a near floor.
pub fn door_between(before: &Building, wall: u32, a: P3, b: P3, locale: Locale) -> Result<Building, Refusal> {
    let (frame, _, bounds) = plan::wall_frame(before, wall)?;
    let clamp = |point: P2| [point[0].clamp(bounds.min[0], bounds.max[0]), point[1].clamp(bounds.min[1], bounds.max[1])];
    let mut rect = Rect::spanning(clamp(frame.flat(a)), clamp(frame.flat(b)));
    if rect.min[1] - bounds.min[1] <= THRESHOLD_SNAP_M { rect.min[1] = bounds.min[1]; }
    placed(before, wall, &frame, rect, bounds.min[1], locale)
}

/// 👆️ A default door on the floor, centred at the clicked point and kept inside the wall.
pub fn door_click(before: &Building, wall: u32, at: P3, locale: Locale) -> Result<Building, Refusal> {
    let (frame, _, bounds) = plan::wall_frame(before, wall)?;
    let (width, height) = (DEFAULT_WIDTH_M.min(bounds.width()), DEFAULT_HEIGHT_M.min(bounds.height()));
    let left = (frame.flat(at)[0] - width / 2.0).clamp(bounds.min[0], (bounds.max[0] - width).max(bounds.min[0]));
    placed(before, wall, &frame, Rect { min: [left, bounds.min[1]], max: [left + width, bounds.min[1] + height] }, bounds.min[1], locale)
}

/// ⌨️ A door from typed sizes: `offset` from the wall's left edge seen from outside (`None` centres it), `sill` above
/// the floor.
pub fn door_at(before: &Building, wall: u32, width: f64, height: f64, sill: f64, offset: Option<f64>, locale: Locale) -> Result<Building, Refusal> {
    let (frame, _, bounds) = plan::wall_frame(before, wall)?;
    if ![width, height, sill, offset.unwrap_or(0.0)].iter().all(|value| value.is_finite()) { return Err(Refusal::NotFinite); }
    let left = bounds.min[0] + offset.unwrap_or((bounds.width() - width) / 2.0);
    let low = bounds.min[1] + sill;
    placed(before, wall, &frame, Rect { min: [left, low], max: [left + width, low + height] }, bounds.min[1], locale)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
