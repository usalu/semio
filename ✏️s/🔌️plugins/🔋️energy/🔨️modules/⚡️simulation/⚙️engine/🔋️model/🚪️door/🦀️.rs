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

    /// 🔶️ An implicit rectangle or a simple planar outline contained in the host.
    pub fn polygon_fits(&self, host: &Surface) -> bool {
        geometry::door_polygon_fits(&host.vertices_m, &self.vertices_m, FENESTRATION_PLANE_TOLERANCE_M)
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
        let mut authored = HashMap::<EntityId, Vec<(u8, EntityId, &[[f64; 3]])>>::new();
        for window in &self.fenestrations {
            if door_area.contains_key(&window.surface_id) && !window.vertices_m.is_empty() {
                authored.entry(window.surface_id).or_default().push((0, window.id, window.vertices_m.as_slice()));
            }
        }
        for door in &self.doors {
            if !door.vertices_m.is_empty() {
                authored.entry(door.surface_id).or_default().push((1, door.id, door.vertices_m.as_slice()));
            }
        }
        let has_opening = |id| door_area.contains_key(&id) || window_area.contains_key(&id);
        for surface in &self.surfaces {
            if authored.get(&surface.id).is_some_and(|rings| authored_rectangles_overlap(surface, rings)) {
                refusals.push(refusal(ModelRule::OpeningOverlap, surface.id));
            }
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

/// 🔎️ Tests only rectangles proven in the same host-plane projection.
fn authored_rectangles_overlap(host: &Surface, rings: &[(u8, EntityId, &[[f64; 3]])]) -> bool {
    use std::cmp::{Ordering, Reverse};
    use std::collections::{BTreeMap, BinaryHeap};
    #[derive(Clone, Copy)]
    struct Coordinate(f64);
    impl PartialEq for Coordinate {
        fn eq(&self, other: &Self) -> bool { self.0.total_cmp(&other.0) == Ordering::Equal }
    }
    impl Eq for Coordinate {}
    impl PartialOrd for Coordinate {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
    }
    impl Ord for Coordinate {
        fn cmp(&self, other: &Self) -> Ordering { self.0.total_cmp(&other.0) }
    }
    let Some(origin) = host.vertices_m.first().filter(|_| host.vertices_m.len() >= 3) else { return false };
    let normal = geometry::polygon_normal(&host.vertices_m);
    let Some(axis) = (0..3).max_by(|a, b| normal[*a].abs().total_cmp(&normal[*b].abs())) else { return false };
    if !normal[axis].is_finite() || normal[axis] == 0.0 { return false; }
    let project = |point: &[f64; 3]| [point[(axis + 1) % 3] - origin[(axis + 1) % 3], point[(axis + 2) % 3] - origin[(axis + 2) % 3]];
    let mut host_bounds = geometry::OpeningRectangle { min: [f64::INFINITY; 2], max: [f64::NEG_INFINITY; 2] };
    for point in &host.vertices_m {
        let p = project(point);
        for i in 0..2 {
            host_bounds.min[i] = host_bounds.min[i].min(p[i]);
            host_bounds.max[i] = host_bounds.max[i].max(p[i]);
        }
    }
    let mut rectangles = Vec::new();
    for (family, id, ring) in rings {
        if ring.len() != 4 || ring.iter().any(|point| {
            let distance = (0..3).map(|i| (point[i] - origin[i]) * normal[i]).sum::<f64>();
            !distance.is_finite() || distance.abs() > FENESTRATION_PLANE_TOLERANCE_M
        }) { continue; }
        let points = std::array::from_fn::<_, 4, _>(|index| project(&ring[index]));
        if !points.iter().flatten().all(|coordinate| coordinate.is_finite()) { continue; }
        let min = std::array::from_fn(|i| points.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min));
        let max = std::array::from_fn(|i| points.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max));
        if (0..2).any(|i| min[i] >= max[i] || min[i] < host_bounds.min[i] || max[i] > host_bounds.max[i]) { continue; }
        let mut corners = 0u8;
        let mut valid = true;
        for i in 0..4 {
            let point = points[i];
            let bit = match (point[0] == max[0], point[0] == min[0], point[1] == max[1], point[1] == min[1]) {
                (false, true, false, true) => 1,
                (false, true, true, false) => 2,
                (true, false, false, true) => 4,
                (true, false, true, false) => 8,
                _ => 0,
            };
            let next = points[(i + 1) % 4];
            valid &= bit != 0 && corners & bit == 0 && ((point[0] == next[0]) != (point[1] == next[1]));
            corners |= bit;
        }
        if !valid || corners != 15 { continue; }
        let area = (max[0] - min[0]) * (max[1] - min[1]);
        if !area.is_finite() || area <= 0.0 { continue; }
        rectangles.push(geometry::RectangularOpening { family: *family, id: id.0, bounds: geometry::OpeningRectangle { min, max }, area });
    }
    rectangles.sort_by(|a, b| a.bounds.min[0].total_cmp(&b.bounds.min[0]));
    let mut active = BTreeMap::<(Coordinate, usize), f64>::new();
    let mut expiry = BinaryHeap::<Reverse<(Coordinate, usize)>>::new();
    for (index, current) in rectangles.iter().enumerate() {
        while let Some(Reverse((end, previous))) = expiry.peek().copied() {
            if end.0 > current.bounds.min[0] { break; }
            expiry.pop();
            active.remove(&(Coordinate(rectangles[previous].bounds.min[1]), previous));
        }
        let key = (Coordinate(current.bounds.min[1]), index);
        let before = active.range(..=key).next_back().map(|(key, _)| key.1);
        let after = active.range(key..).next().map(|(key, _)| key.1);
        for previous in before.into_iter().chain(after) {
            let pair = [rectangles[previous], *current];
            let Ok(mut partition) = geometry::OpeningPartition::new(host_bounds) else { continue };
            loop {
                match partition.step(&pair) {
                    Err(geometry::OpeningPartitionError::Overlap { .. }) => return true,
                    Err(_) | Ok(Some(_)) => break,
                    Ok(None) => {}
                }
            }
        }
        active.insert(key, current.bounds.max[1]);
        expiry.push(Reverse((Coordinate(current.bounds.max[0]), index)));
    }
    false
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
