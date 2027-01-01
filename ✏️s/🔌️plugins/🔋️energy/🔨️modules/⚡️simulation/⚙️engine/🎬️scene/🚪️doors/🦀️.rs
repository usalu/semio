//! 🚪️ Doors in the world scene: a wood-brown panel lifted off its host like a window, sharing the host's bays with the
//! windows.

use super::*;
use crate::model::Door;

/// 🎨️ Door swatch.
pub const ENERGY_SCENE_DOOR_COLOR: [f64; 3] = [0.545, 0.369, 0.235];
/// 🪪️ Mesh-id prefix of doors.
pub const ENERGY_SCENE_DOOR_MESH_PREFIX: &str = "energy-door-";
/// 🏷️ `objectKind` of a door instance, the interaction granularity id.
pub const ENERGY_SCENE_OBJECT_KIND_DOOR: &str = "door";

/// 🪪️ A door target has its own identity space.
pub fn door_target_id(id: EntityId) -> String { format!("d{}", id.0) }

/// 🚪️ Door placement borrows the original polygon and reads only its authored scalar dimensions.
#[derive(Clone, Copy)]
pub struct EnergySceneDoor<'a> {
    pub id: EntityId,
    pub surface_id: EntityId,
    pub name: &'a str,
    pub area_m2: f64,
    pub height_m: f64,
    pub sill_height_m: f64,
    pub vertices_m: &'a [[f64; 3]],
}

impl<'a> From<&'a Door> for EnergySceneDoor<'a> {
    fn from(row: &'a Door) -> Self {
        Self { id: row.id, surface_id: row.surface_id, name: &row.name, area_m2: row.area_m2, height_m: row.height_m, sill_height_m: row.sill_height_m, vertices_m: &row.vertices_m }
    }
}

/// 🚪️ The rendered polygon of a door: its own vertices, else the rectangle in its bay after the host's windows.
pub fn model_door_polygon<'a>(model: &impl EnergySceneModel, door: impl Into<EnergySceneDoor<'a>>) -> Option<Vec<[f64; 3]>> {
    let door = door.into();
    let host = model.surfaces().find(|surface| surface.id == door.surface_id)?;
    let windows = model.fenestrations().filter(|window| window.surface_id == door.surface_id).count();
    let (mut count, mut index) = (windows, windows);
    for sibling in model.doors().filter(|sibling| sibling.surface_id == door.surface_id) {
        if sibling.id == door.id { index = count; }
        count += 1;
    }
    let polygon = crate::precompute::place_aperture(host.vertices_m, door.vertices_m, door.area_m2, door.height_m, door.sill_height_m, index, count.max(1));
    lift_off_host(host.vertices_m, polygon)
}

pub(super) fn push_doors(model: &impl EnergySceneModel, style: &EnergySceneStyle<'_>, hosts: &HashMap<u32, &[[f64; 3]]>, counts: &HashMap<u32, usize>, window_counts: &HashMap<u32, usize>, meshes: &mut Vec<Value>, instances: &mut Vec<Value>) {
    let mut ranks = window_counts.clone();
    for door in model.doors() {
        let rank = ranks.entry(door.surface_id.0).or_insert(0);
        let index = *rank;
        *rank += 1;
        let Some(host) = hosts.get(&door.surface_id.0).filter(|host| host.len() >= 3) else { continue };
        let aperture = crate::precompute::place_aperture(host, door.vertices_m, door.area_m2, door.height_m, door.sill_height_m, index, counts[&door.surface_id.0]);
        let Some(polygon) = lift_off_host(host, aperture) else { continue };
        let target_id = door_target_id(door.id);
        let color = style.paint(door.id, &target_id, ENERGY_SCENE_DOOR_COLOR);
        let mesh_id = format!("{ENERGY_SCENE_DOOR_MESH_PREFIX}{}", door.id.0);
        let Some(mesh) = polygon_mesh(&mesh_id, &polygon, color) else { continue };
        meshes.push(mesh);
        let mut record = instance(&target_id, &mesh_id, door.name, ENERGY_SCENE_OBJECT_KIND_DOOR, style.is_selected(&target_id), style.is_hovered(&target_id));
        record["interactionGranularityId"] = Value::String(ENERGY_SCENE_OBJECT_KIND_DOOR.to_string());
        instances.push(record);
    }
}

pub(super) fn hash_doors<H: std::hash::Hasher>(model: &impl EnergySceneModel, hasher: &mut H) {
    use std::hash::Hash;
    for door in model.doors() {
        door.id.0.hash(hasher);
        door.surface_id.0.hash(hasher);
        for scalar in [door.area_m2, door.height_m, door.sill_height_m] {
            scalar.to_bits().hash(hasher);
        }
        hash_vertices(door.vertices_m, hasher);
    }
}
