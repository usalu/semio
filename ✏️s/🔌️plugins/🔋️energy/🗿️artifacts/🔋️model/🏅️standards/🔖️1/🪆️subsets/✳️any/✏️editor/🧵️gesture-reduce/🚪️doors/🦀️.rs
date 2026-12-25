//! 🚪️ The document spelling of door edits: the direct-editing planners treat doors and windows alike, and here an edit
//! of a door becomes `door` mutations.

use super::*;
use crate::windows::model::gestures::doors::ApertureKind;

/// 🗑️ Deletes an opening of either kind.
pub(crate) fn delete(kind: ApertureKind, id: EntityId) -> EnergyModelMutation {
    match kind { ApertureKind::Window => crate::fenestration_mutations::delete_fenestration(id), ApertureKind::Door => crate::door_mutations::delete_door(id) }
}

/// 🧲️ Moves an opening of either kind to another surface.
pub(crate) fn rehost(kind: ApertureKind, id: EntityId, surface: EntityId) -> EnergyModelMutation {
    match kind { ApertureKind::Window => crate::fenestration_mutations::change_fenestration_surface(id, surface), ApertureKind::Door => crate::door_mutations::change_door_surface(id, surface) }
}

/// 🔶️ Replaces the polygon of an opening of either kind.
pub(crate) fn replace_vertices(kind: ApertureKind, id: EntityId, ring: Vec<[f64; 3]>) -> EnergyModelMutation {
    match kind { ApertureKind::Window => crate::fenestration_geometry_mutations::replace_fenestration_vertices(id, ring), ApertureKind::Door => crate::door_mutations::replace_door_vertices(id, ring) }
}

fn construction(rows: &crate::snapshot::state::EnergyRowsView<'_>, next: &mut u32, locale: Locale, steps: &mut Vec<EnergyModelMutation>) -> EntityId {
    if let Some(door) = rows.doors.get(0) {
        return door.construction_id;
    }
    let [material_name, construction_name] = match locale { Locale::En => ["Door panel", "Door construction"], Locale::De => ["Türblatt", "Türkonstruktion"] };
    if let Some(found) = rows.constructions.iter().find(|construction| construction.name == construction_name) {
        return found.id;
    }
    let (material, construction) = (EntityId(*next), EntityId(*next + 1));
    *next += 2;
    steps.push(crate::material_mutations::create_material(rows.materials.len() as u32, material, material_name.to_string(), crate::model::SurfaceRoughness::MediumSmooth, 0.044, 0.15, 600.0, 1600.0, 0.9, 0.7, 0.7));
    steps.push(crate::construction_mutations::create_construction(rows.constructions.len() as u32, construction, construction_name.to_string(), vec![material]));
    construction
}

/// 🧾️ The mutations of one edit when it concerns a door, else `None`. `shared` keeps the construction of the doors this
/// batch creates.
pub(super) fn steps(edit: &Edit, before: &Building, rows: &crate::snapshot::state::EnergyRowsView<'_>, ids: &mut HashMap<u32, EntityId>, next: &mut u32, shared: &mut Option<EntityId>, locale: Locale) -> Option<Vec<EnergyModelMutation>> {
    let door = |id: u32| before.aperture(id).filter(|opening| opening.kind == ApertureKind::Door);
    let known = |id: u32, ids: &HashMap<u32, EntityId>| ids.get(&id).copied().unwrap_or(EntityId(id));
    let mut steps = Vec::new();
    match edit {
        Edit::CreateWindow(opening) if opening.kind == ApertureKind::Door => {
            let built = match *shared { Some(built) => built, None => construction(rows, next, locale, &mut steps) };
            *shared = Some(built);
            let id = EntityId(*next);
            *next += 1;
            ids.insert(opening.id, id);
            steps.push(crate::door_mutations::create_door(id, opening.name.clone(), known(opening.surface, ids), built, opening.area, opening.height, opening.sill, opening.ring.clone(), None));
        }
        Edit::RemoveWindow(id) if door(*id).is_some() => steps.push(delete(ApertureKind::Door, EntityId(*id))),
        Edit::Rehost { window, surface } if door(*window).is_some() => steps.push(rehost(ApertureKind::Door, EntityId(*window), known(*surface, ids))),
        Edit::Window { id, ring, area, height, sill } if door(*id).is_some() => {
            let old = door(*id)?;
            let entity = EntityId(*id);
            if (old.area - area).abs() > 1e-9 { steps.push(crate::door_mutations::change_door_area(entity, *area)); }
            if (old.height - height).abs() > 1e-9 { steps.push(crate::door_mutations::change_door_height(entity, *height)); }
            if (old.sill - sill).abs() > 1e-9 { steps.push(crate::door_mutations::change_door_sill_height(entity, *sill)); }
            if &old.ring != ring || !old.authored { steps.push(replace_vertices(ApertureKind::Door, entity, ring.clone())); }
        }
        _ => return None,
    }
    Some(steps)
}
