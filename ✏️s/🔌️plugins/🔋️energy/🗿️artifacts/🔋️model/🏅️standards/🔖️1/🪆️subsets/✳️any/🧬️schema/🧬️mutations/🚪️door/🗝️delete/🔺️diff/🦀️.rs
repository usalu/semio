//! 🔺️ Sparse diff builder for `DeleteDoor` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{ReferenceEnergyModelDiff as EnergyModelDiff, ModelPatch};
use crate::diff_patch::{Rows};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::DeleteDoor, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    let Some(removed) = base.model.doors.iter().find(|item| item.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Door {} does not exist.", payload.id.0), [payload.id.0.to_string()]);
    };
    let invalid = || protocol::MutationOutcome::error("mutation.target-referenced", "Removing the door would invalidate another opening's bay.", [payload.id.0.to_string()]);
    if removed.name.trim().is_empty() || !removed.has_valid_properties() || !base.model.constructions.iter().find(|construction| construction.id == removed.construction_id).is_some_and(|construction| base.model.door_construction_is_valid(construction)) { return invalid(); }
    let Some(host) = base.model.surfaces.iter().find(|surface| surface.id == removed.surface_id) else { return invalid(); };
    if base.model.surfaces.iter().filter(|item| item.id == host.id).count() != 1
        || base.model.surfaces.iter().any(|item| item.id == removed.id)
        || base.model.fenestrations.iter().any(|item| item.id == removed.id)
        || base.model.doors.iter().filter(|item| item.id == removed.id).count() != 1
        || !removed.polygon_fits(host) { return invalid(); }
    if let crate::model::OutsideBoundary::Interzone(partner) = host.outside_boundary_condition {
        if partner == host.id || base.model.fenestrations.iter().any(|item| item.surface_id == partner) || base.model.doors.iter().any(|item| item.surface_id == partner) { return invalid(); }
    }
    let door_area = base.model.doors.iter().filter(|item| item.surface_id == host.id).map(|item| item.area_m2).sum::<f64>();
    let window_area = base.model.fenestrations.iter().filter(|item| item.surface_id == host.id).map(|item| item.area_m2).sum::<f64>();
    let area = door_area + window_area;
    let limit = semio_s_plugin_energy_engine_geometry::surface_area_m2(&host.vertices_m) + crate::model::OPENING_AREA_TOLERANCE_M2;
    if !area.is_finite() || !limit.is_finite() || area > limit { return invalid(); }
    if !removed.vertices_m.is_empty() && (
        base.model.fenestrations.iter().any(|item| item.surface_id == host.id && !item.vertices_m.is_empty() && semio_s_plugin_energy_engine_geometry::authored_openings_may_overlap(&host.vertices_m, &removed.vertices_m, &item.vertices_m))
        || base.model.doors.iter().any(|item| item.id != removed.id && item.surface_id == host.id && !item.vertices_m.is_empty() && semio_s_plugin_energy_engine_geometry::authored_openings_may_overlap(&host.vertices_m, &removed.vertices_m, &item.vertices_m))
    ) { return invalid(); }
    let normal = semio_s_plugin_energy_engine_geometry::polygon_normal(&host.vertices_m);
    if host.vertices_m.len() < 3 || !normal.into_iter().all(f64::is_finite) || normal == [0.0; 3] { return invalid(); }
    let mut frame = semio_s_plugin_energy_engine_geometry::ApertureBayFrame::new(host.vertices_m[0], normal);
    for vertex in &host.vertices_m { frame.include(*vertex); }
    let windows = base.model.fenestrations.iter().filter(|item| item.surface_id == host.id).count();
    let doors = base.model.doors.iter().filter(|item| item.surface_id == host.id && item.id != removed.id).count();
    let count = windows + doors;
    let mut openings: Vec<(bool, std::borrow::Cow<'_, [[f64; 3]]>)> = Vec::with_capacity(count);
    fn push<'a>(openings: &mut Vec<(bool, std::borrow::Cow<'a, [[f64; 3]]>)>, frame: &semio_s_plugin_energy_engine_geometry::ApertureBayFrame, count: usize, ring: &'a [[f64; 3]], area: f64, height: f64, sill: f64) {
        let implicit = ring.is_empty();
        let geometry = if implicit { std::borrow::Cow::Owned(frame.rectangle(count, openings.len(), area, height, sill).to_vec()) } else { std::borrow::Cow::Borrowed(ring) };
        openings.push((implicit, geometry));
    }
    for window in base.model.fenestrations.iter().filter(|item| item.surface_id == host.id) { push(&mut openings, &frame, count, &window.vertices_m, window.area_m2, window.height_m, window.sill_height_m); }
    for door in base.model.doors.iter().filter(|item| item.surface_id == host.id && item.id != removed.id) { push(&mut openings, &frame, count, &door.vertices_m, door.area_m2, door.height_m, door.sill_height_m); }
    fn valid_bays(host: &[[f64; 3]], openings: &[(bool, std::borrow::Cow<'_, [[f64; 3]]>)]) -> bool {
        for (index, (implicit, ring)) in openings.iter().enumerate() {
            if *implicit && !semio_s_plugin_energy_engine_geometry::door_polygon_fits(host, ring, crate::model::FENESTRATION_PLANE_TOLERANCE_M) { return false; }
            for (other_implicit, other) in openings.iter().skip(index + 1) {
                if (*implicit || *other_implicit) && semio_s_plugin_energy_engine_geometry::authored_openings_may_overlap(host, ring, other) { return false; }
            }
        }
        true
    }
    let previous_count = windows + doors + 1;
    let mut previous: Vec<(bool, std::borrow::Cow<'_, [[f64; 3]]>)> = Vec::with_capacity(previous_count);
    for window in base.model.fenestrations.iter().filter(|item| item.surface_id == host.id) { push(&mut previous, &frame, previous_count, &window.vertices_m, window.area_m2, window.height_m, window.sill_height_m); }
    for door in base.model.doors.iter().filter(|item| item.surface_id == host.id) { push(&mut previous, &frame, previous_count, &door.vertices_m, door.area_m2, door.height_m, door.sill_height_m); }
    if !valid_bays(&host.vertices_m, &previous) || !valid_bays(&host.vertices_m, &openings) { return invalid(); }
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch { doors: Rows::removing(&base.model.doors, &payload.id), ..Default::default() }))
}
//#endregion 🔖️Diff
