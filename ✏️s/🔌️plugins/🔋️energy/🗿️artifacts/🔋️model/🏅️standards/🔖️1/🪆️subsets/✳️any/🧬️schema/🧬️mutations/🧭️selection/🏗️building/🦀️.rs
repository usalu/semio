//! 🏗️ Building geometry for model selection mutations.

use super::geometry::{self, Frame};
use crate::model::Model;
#[path = "../../../../📐️geometry/🏗️building/🦀️.rs"]
mod common;
pub use common::*;

impl Building {
    /// 👁️ Reads the model geometry, including the derived polygon of every window.
    pub fn of(model: &Model) -> Self {
        let zones = model.zones.iter().map(|zone| Zone { id: zone.id.0, name: zone.name.to_string(), volume: zone.volume_m3 }).collect();
        let faces: Vec<Face> = model.surfaces.iter().map(|surface| Face { id: surface.id.0, zone: surface.zone_id.0, name: surface.name.to_string(), class: surface.class, boundary: Boundary::Outdoor, sun: true, wind: true, ring: surface.vertices_m.to_vec(), like: None }).collect();
        let apertures = model.fenestrations.iter().filter_map(|window| {
            let host = faces.iter().find(|face| face.id == window.surface_id.0)?;
            Frame::of(&host.ring)?;
            let siblings: Vec<_> = model.fenestrations.iter().filter(|other| other.surface_id == window.surface_id).collect();
            let index = siblings.iter().position(|other| other.id == window.id).unwrap_or(0);
            let ring = geometry::place_aperture(&host.ring, &window.vertices_m, window.area_m2, window.height_m, window.sill_height_m, index, siblings.len());
            if ring.len() < 3 { return None; }
            Some(Aperture { id: window.id.0, surface: host.id, name: window.name.to_string(), ring, area: window.area_m2, height: window.height_m, sill: window.sill_height_m, authored: !window.vertices_m.is_empty() })
        }).collect();
        Self { zones, faces, apertures, pairs: Vec::new(), concealed: Vec::new() }
    }
}
