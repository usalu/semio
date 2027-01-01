//! 🔺️ Sparse diff builder for `CreateDoor` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::CreateDoor, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    if base.model.doors.iter().any(|item| item.id == payload.id)
        || base.model.surfaces.iter().any(|item| item.id == payload.id)
        || base.model.fenestrations.iter().any(|item| item.id == payload.id) {
        return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("Door {} shares an opening or surface ID.", payload.id.0), [payload.id.0.to_string()]);
    }
    if payload.name.trim().is_empty() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A door name must not be blank.", [payload.id.0.to_string()]);
    }
    if !base.model.surfaces.iter().any(|item| item.id == payload.surface_id) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Surface {} does not exist.", payload.surface_id.0), [payload.id.0.to_string()]);
    }
    if !base.model.constructions.iter().any(|item| item.id == payload.construction_id) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Construction {} does not exist.", payload.construction_id.0), [payload.id.0.to_string()]);
    }
    let construction = base.model.constructions.iter().find(|item| item.id == payload.construction_id).expect("construction already checked");
    if !base.model.door_construction_is_valid(construction) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The door construction has invalid material layers.", [payload.id.0.to_string()]);
    }
    if !payload.vertices_m.is_empty() && payload.vertices_m.len() < 3 || !payload.vertices_m.iter().flatten().all(|coordinate| coordinate.is_finite()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "A door polygon is empty or has at least three finite points.", [payload.id.0.to_string()]);
    }
    if !payload.area_m2.is_finite() || payload.area_m2 <= 0.0 || !payload.height_m.is_finite() || payload.height_m <= 0.0 || !payload.sill_height_m.is_finite() || payload.sill_height_m < 0.0 {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Door {} needs a positive area and height and a sill height of zero or more.", payload.id.0), [payload.id.0.to_string()]);
    }
    let door = crate::model::Door { id: payload.id, name: payload.name.clone(), surface_id: payload.surface_id, construction_id: payload.construction_id, area_m2: payload.area_m2, height_m: payload.height_m, sill_height_m: payload.sill_height_m, vertices_m: payload.vertices_m.clone() };
    let host = base.model.surfaces.iter().find(|item| item.id == payload.surface_id).expect("host already checked");
    if !door.polygon_fits(host) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The door polygon must lie inside its host surface.", [payload.id.0.to_string()]);
    }
    if let crate::model::OutsideBoundary::Interzone(partner) = host.outside_boundary_condition {
        if partner == host.id || base.model.fenestrations.iter().any(|opening| opening.surface_id == partner) || base.model.doors.iter().any(|opening| opening.surface_id == partner) {
            return protocol::MutationOutcome::fatal("mutation.invariant", "Only one side of an interzone pair may own openings.", [payload.id.0.to_string()]);
        }
    }
    let position = payload.index.map_or_else(|| base.model.doors.iter().position(|item| item.id > payload.id).unwrap_or(base.model.doors.len()), |index| index as usize);
    if position > base.model.doors.len() {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Index {} is past the end of the model's {} doors.", position, base.model.doors.len()), [payload.id.0.to_string()]);
    }
    let mut door_area = 0.0;
    for (index, existing) in base.model.doors.iter().enumerate() {
        if index == position { door_area += payload.area_m2; }
        if existing.surface_id == payload.surface_id { door_area += existing.area_m2; }
    }
    if position == base.model.doors.len() { door_area += payload.area_m2; }
    let window_area = base.model.fenestrations.iter().filter(|existing| existing.surface_id == payload.surface_id).map(|existing| existing.area_m2).sum::<f64>();
    let openings = door_area + window_area;
    let limit = semio_s_plugin_energy_engine_geometry::surface_area_m2(&host.vertices_m) + crate::model::OPENING_AREA_TOLERANCE_M2;
    if !openings.is_finite() || !limit.is_finite() || openings > limit {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The openings exceed their host surface area.", [payload.id.0.to_string()]);
    }
    if !door.vertices_m.is_empty() && (
        base.model.fenestrations.iter().any(|existing| existing.surface_id == payload.surface_id && !existing.vertices_m.is_empty() && semio_s_plugin_energy_engine_geometry::authored_openings_may_overlap(&host.vertices_m, &door.vertices_m, &existing.vertices_m))
        || base.model.doors.iter().any(|existing| existing.surface_id == payload.surface_id && !existing.vertices_m.is_empty() && semio_s_plugin_energy_engine_geometry::authored_openings_may_overlap(&host.vertices_m, &door.vertices_m, &existing.vertices_m))
    ) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "Authored openings must not overlap.", [payload.id.0.to_string()]);
    }
    let windows = base.model.fenestrations.iter().filter(|existing| existing.surface_id == payload.surface_id).count();
    let doors = base.model.doors.iter().filter(|existing| existing.surface_id == payload.surface_id).count();
    let normal = semio_s_plugin_energy_engine_geometry::polygon_normal(&host.vertices_m);
    if host.vertices_m.len() < 3 || !normal.into_iter().all(f64::is_finite) || normal == [0.0; 3] {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The door host has no valid plane.", [payload.id.0.to_string()]);
    }
    let mut frame = semio_s_plugin_energy_engine_geometry::ApertureBayFrame::new(host.vertices_m[0], normal);
    for vertex in &host.vertices_m { frame.include(*vertex); }
    let count = windows + doors + 1;
    let mut openings: Vec<(bool, std::borrow::Cow<'_, [[f64; 3]]>)> = Vec::with_capacity(count);
    fn push<'a>(openings: &mut Vec<(bool, std::borrow::Cow<'a, [[f64; 3]]>)>, frame: &semio_s_plugin_energy_engine_geometry::ApertureBayFrame, count: usize, ring: &'a [[f64; 3]], area: f64, height: f64, sill: f64) {
        let implicit = ring.is_empty();
        let geometry = if implicit { std::borrow::Cow::Owned(frame.rectangle(count, openings.len(), area, height, sill).to_vec()) } else { std::borrow::Cow::Borrowed(ring) };
        openings.push((implicit, geometry));
    }
    for window in base.model.fenestrations.iter().filter(|existing| existing.surface_id == payload.surface_id) {
        push(&mut openings, &frame, count, &window.vertices_m, window.area_m2, window.height_m, window.sill_height_m);
    }
    for (index, existing) in base.model.doors.iter().enumerate() {
        if index == position { push(&mut openings, &frame, count, &door.vertices_m, door.area_m2, door.height_m, door.sill_height_m); }
        if existing.surface_id == payload.surface_id { push(&mut openings, &frame, count, &existing.vertices_m, existing.area_m2, existing.height_m, existing.sill_height_m); }
    }
    if position == base.model.doors.len() { push(&mut openings, &frame, count, &door.vertices_m, door.area_m2, door.height_m, door.sill_height_m); }
    fn valid_bays(host: &[[f64; 3]], openings: &[(bool, std::borrow::Cow<'_, [[f64; 3]]>)]) -> bool {
        for (index, (implicit, ring)) in openings.iter().enumerate() {
            if *implicit && !semio_s_plugin_energy_engine_geometry::door_polygon_fits(host, ring, crate::model::FENESTRATION_PLANE_TOLERANCE_M) { return false; }
            for (other_implicit, other) in openings.iter().skip(index + 1) {
                if (*implicit || *other_implicit) && semio_s_plugin_energy_engine_geometry::authored_openings_may_overlap(host, ring, other) { return false; }
            }
        }
        true
    }
    let previous_count = windows + doors;
    let mut previous: Vec<(bool, std::borrow::Cow<'_, [[f64; 3]]>)> = Vec::with_capacity(previous_count);
    for window in base.model.fenestrations.iter().filter(|item| item.surface_id == host.id) { push(&mut previous, &frame, previous_count, &window.vertices_m, window.area_m2, window.height_m, window.sill_height_m); }
    for existing in base.model.doors.iter().filter(|item| item.surface_id == host.id) { push(&mut previous, &frame, previous_count, &existing.vertices_m, existing.area_m2, existing.height_m, existing.sill_height_m); }
    if !valid_bays(&host.vertices_m, &previous) || !valid_bays(&host.vertices_m, &openings) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The opening bays must remain valid for creation and undo.", [payload.id.0.to_string()]);
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { doors: Rows::inserting(position, door), ..Default::default() }))
}
//#endregion 🔖️Diff
