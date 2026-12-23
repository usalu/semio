//! 🛬️ semio hubs -> model. Nothing absent from the source is made up: constructions, schedules and loads stay empty, a surface refers to the
//! missing construction `0`, and every gap is named by a diagnostic.

use crate::export::semio::loss;
use crate::model::{EntityId, Fenestration, Model, Surface, SurfaceClass, OutsideBoundary, Zone};
use semio_framework_diagnostic::Diagnostic;
use std::collections::BTreeSet;

#[path = "🏛️model/🦀️.rs"]
pub mod building;
#[path = "🔺️mesh/🦀️.rs"]
pub mod mesh;

/// 🆔️ Entity ids that keep a source number when it is free.
#[derive(Default)]
pub struct EntityIds(BTreeSet<u32>);

impl EntityIds {
    pub fn take(&mut self, wanted: Option<u32>) -> EntityId {
        let mut id = wanted.filter(|id| *id != 0).unwrap_or(1);
        while !self.0.insert(id) {
            id += 1;
        }
        EntityId(id)
    }
}

/// 📐️ Half the length of the Newell vector: the area of a planar ring.
pub fn area(ring: &[[f64; 3]]) -> f64 {
    let mut sum = [0.0; 3];
    for (index, a) in ring.iter().enumerate() {
        let b = ring[(index + 1) % ring.len()];
        sum[0] += (a[1] - b[1]) * (a[2] + b[2]);
        sum[1] += (a[2] - b[2]) * (a[0] + b[0]);
        sum[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    (sum[0] * sum[0] + sum[1] * sum[1] + sum[2] * sum[2]).sqrt() / 2.0
}

/// 🧱️ A surface as far as geometry states it.
pub fn surface(id: EntityId, name: String, zone: EntityId, class: SurfaceClass, vertices: Vec<[f64; 3]>) -> Surface {
    Surface { id, name, zone_id: zone, class, vertices_m: vertices, construction_id: EntityId(0), outside_boundary_condition: OutsideBoundary::OutdoorAir, sun_exposed: false, wind_exposed: false, multiplier: 1 }
}

/// 🪟️ A window as far as geometry states it: optics and frame data stay zero.
pub fn window(id: EntityId, name: String, host: EntityId, vertices: Vec<[f64; 3]>) -> Fenestration {
    Fenestration {
        id,
        name,
        surface_id: host,
        u_value_w_m2k: 0.0,
        shgc: 0.0,
        vlt: 0.0,
        area_m2: area(&vertices),
        height_m: 0.0,
        sill_height_m: 0.0,
        frame_conductance_w_k: 0.0,
        divider_conductance_w_k: 0.0,
        overhang_depth_m: 0.0,
        overhang_offset_m: 0.0,
        fin_depth_m: 0.0,
        fin_offset_m: 0.0,
        glazing_construction_id: None,
        vertices_m: vertices,
    }
}

/// 🏠️ A zone whose thermal attributes the source may not state.
pub fn zone(id: EntityId, name: String) -> Zone {
    Zone { id, name, volume_m3: 0.0, multiplier: 1, conditioned: false, part_of_total_floor_area: true }
}

/// 🚨️ The gaps every geometry import leaves.
pub fn gaps(model: &Model) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    if !model.surfaces.is_empty() {
        diagnostics.push(loss("energy.import.constructions-missing", format!("{} surfaces have no construction: the source states none", model.surfaces.len())));
    }
    if !model.zones.is_empty() {
        diagnostics.push(loss("energy.import.loads-missing", "schedules, internal gains and HVAC are absent: the source states none"));
    }
    diagnostics
}
