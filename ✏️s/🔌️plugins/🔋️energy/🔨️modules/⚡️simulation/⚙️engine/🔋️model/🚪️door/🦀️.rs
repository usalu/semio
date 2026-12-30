//! 🚪️ Doors: the entity, and the laws a run holds its openings to.
//!
//! 🔗️ EnergyPlus Input Output Reference: "FenestrationSurface:Detailed" (surface types `Door` and `GlassDoor`).

use super::*;
use std::collections::HashMap;

/// 📏️ How far the openings of one surface may exceed its area through rounding.
pub const OPENING_AREA_TOLERANCE_M2: f64 = 1e-6;

/// 🚪️ One door of a surface. Its construction decides its thermal effect: opaque layers only make it opaque, a
/// glazing stack makes it glazed. An empty polygon is the rectangle of area, height and sill on the host.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct Door {
    pub id: EntityId,
    pub name: String,
    pub surface_id: EntityId,
    pub construction_id: EntityId,
    pub area_m2: f64,
    pub height_m: f64,
    pub sill_height_m: f64,
    #[serde(default)]
    #[value(default)]
    pub vertices_m: Vec<[f64; 3]>,
}

impl Door {
    /// 📏️ Positive finite area and height, and a sill that is not below the floor.
    pub fn has_valid_properties(&self) -> bool {
        self.area_m2.is_finite() && self.area_m2 > 0.0 && self.height_m.is_finite() && self.height_m > 0.0 && self.sill_height_m.is_finite() && self.sill_height_m >= 0.0
    }

    /// 🔶️ No polygon, or at least three points in the plane of the host.
    pub fn polygon_fits(&self, host: &Surface) -> bool {
        self.vertices_m.is_empty() || (self.vertices_m.len() >= 3 && geometry::polygon_lies_on_plane(&self.vertices_m, &host.vertices_m, FENESTRATION_PLANE_TOLERANCE_M))
    }
}

impl Model {
    /// 🪟️ Whether the door's construction holds a pane, so that it passes sunlight.
    pub fn door_is_glazed(&self, door: &Door) -> bool {
        self.constructions.iter().find(|construction| construction.id == door.construction_id).is_some_and(|construction| construction.layer_material_ids.iter().any(|layer| self.glazing_materials.iter().any(|pane| pane.id == *layer)))
    }

    /// 🧱️ All layers opaque, or one to [`MAX_PANES`] panes alternating with gas gaps.
    pub fn door_construction_is_valid(&self, construction: &Construction) -> bool {
        let pane = |id: &EntityId| self.glazing_materials.iter().any(|glazing| glazing.id == *id);
        let gas = |id: &EntityId| self.gas_materials.iter().any(|gas| gas.id == *id);
        let layers = &construction.layer_material_ids;
        if layers.iter().any(|id| pane(id) || gas(id)) {
            layers.len() % 2 == 1 && layers.len() < 2 * MAX_PANES && layers.iter().enumerate().all(|(index, id)| if index % 2 == 0 { pane(id) } else { gas(id) })
        } else {
            !layers.is_empty() && layers.iter().all(|id| self.materials.iter().any(|material| material.id == *id))
        }
    }

    /// 🕳️ Whether a window or a door sits in the surface.
    pub fn has_openings(&self, surface: EntityId) -> bool {
        self.fenestrations.iter().any(|window| window.surface_id == surface) || self.doors.iter().any(|door| door.surface_id == surface)
    }

    /// 🚫️ Every door and opening law the model breaks: per door the first broken one, then per surface the area
    /// and the interzone pair. An opening of an interzone surface applies to both sides, so only one may carry any.
    pub fn door_refusals(&self) -> Vec<ModelRefusal> {
        if self.doors.is_empty() { return Vec::new(); }
        let refusal = |rule, entity: EntityId| ModelRefusal { rule, entity: entity.0 };
        let mut taken: HashSet<EntityId> = self.surfaces.iter().map(|surface| surface.id).chain(self.fenestrations.iter().map(|window| window.id)).collect();
        let surfaces: HashMap<_, _> = self.surfaces.iter().map(|surface| (surface.id, surface)).collect();
        let constructions: HashMap<_, _> = self.constructions.iter().map(|construction| (construction.id, construction)).collect();
        let mut valid_constructions = HashMap::new();
        let mut door_area = HashMap::<EntityId, f64>::new();
        let mut window_area = HashMap::<EntityId, f64>::new();
        for window in &self.fenestrations {
            *window_area.entry(window.surface_id).or_default() += window.area_m2;
        }
        let mut refusals = Vec::new();
        for door in &self.doors {
            *door_area.entry(door.surface_id).or_default() += door.area_m2;
            let host = surfaces.get(&door.surface_id).copied();
            let rule = if !taken.insert(door.id) {
                Some(ModelRule::DuplicateDoor)
            } else if host.is_none() {
                Some(ModelRule::DoorHost)
            } else if !door.has_valid_properties() {
                Some(ModelRule::DoorProperties)
            } else if !*valid_constructions.entry(door.construction_id).or_insert_with(|| constructions.get(&door.construction_id).is_some_and(|construction| self.door_construction_is_valid(construction))) {
                Some(ModelRule::DoorConstruction)
            } else if host.is_some_and(|host| !door.polygon_fits(host)) {
                Some(ModelRule::DoorPolygon)
            } else {
                None
            };
            refusals.extend(rule.map(|rule| refusal(rule, door.id)));
        }
        let has_opening = |id| door_area.contains_key(&id) || window_area.contains_key(&id);
        for surface in &self.surfaces {
            if let Some(area) = door_area.get(&surface.id) {
                let openings = area + window_area.get(&surface.id).copied().unwrap_or_default();
                if openings > geometry::surface_area_m2(&surface.vertices_m) + OPENING_AREA_TOLERANCE_M2 {
                    refusals.push(refusal(ModelRule::OpeningArea, surface.id));
                }
            }
            if let OutsideBoundary::Interzone(partner) = surface.outside_boundary_condition {
                if surface.id < partner && (door_area.contains_key(&surface.id) || door_area.contains_key(&partner)) && has_opening(surface.id) && has_opening(partner) {
                    refusals.push(refusal(ModelRule::OpeningPair, surface.id));
                }
            }
        }
        refusals
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
