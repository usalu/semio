//! ↩️ Inverse of `MoveSelection`, computed from BASE: every value the move rewrites is written back verbatim. No
//! coordinate is computed, so the restored vertices equal the old ones bit for bit, which `-offset` could not give.

use crate::kernel::{self, Change};
use crate::model::EntityId;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op move answers with no steps. The aggregate applies the steps last to first: surfaces before the
/// windows that must lie on them, adjacency rows by ascending base index.
pub fn inverse<Op>(payload: &super::MoveSelection, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::surface_properties_mutations::ReplaceSurfaceVertices>
        + From<crate::surface_properties_mutations::ChangeSurfaceClass>
        + From<crate::boundary_mutations::ChangeSurfaceBoundaryCondition>
        + From<crate::boundary_mutations::ChangeSurfaceSunExposed>
        + From<crate::boundary_mutations::ChangeSurfaceWindExposed>
        + From<crate::boundary_mutations::ConnectSurfaces>
        + From<crate::fenestration_geometry_mutations::ReplaceFenestrationVertices>
        + From<crate::fenestration_geometry_mutations::ChangeFenestrationSillHeight>
        + From<crate::fenestration_geometry_mutations::ChangeFenestrationHeight>
        + From<crate::fenestration_geometry_mutations::ChangeFenestrationArea>
        + From<crate::zone_mutations::ChangeZoneVolume>,
{
    let ids: Vec<u32> = payload.ids.iter().map(|id| id.0).collect();
    let Ok(changes) = kernel::changes(&base.model, &ids, payload.offset_m) else { return Ok(Vec::new()) };
    let model = &base.model;
    let surface = |id: u32| model.surfaces.iter().find(|row| row.id.0 == id);
    let window = |id: u32| model.fenestrations.iter().find(|row| row.id.0 == id);
    let mut steps: Vec<(u8, usize, Op)> = changes
        .into_iter()
        .filter_map(|change| {
            Some(match change {
                Change::Ring(id, _) => (0, 0, crate::surface_properties_mutations::replace_surface_vertices(EntityId(id), surface(id)?.vertices_m.clone())),
                Change::Class(id, _) => (1, 0, crate::surface_properties_mutations::change_surface_class(EntityId(id), surface(id)?.class)),
                Change::Boundary(id, _) => {
                    let was = surface(id)?.outside_boundary_condition;
                    (1, 0, crate::boundary_mutations::change_surface_boundary_condition(EntityId(id), was.kind(), was.interzone_partner()))
                }
                Change::Sun(id, _) => (2, 0, crate::boundary_mutations::change_surface_sun_exposed(EntityId(id), surface(id)?.sun_exposed)),
                Change::Wind(id, _) => (2, 0, crate::boundary_mutations::change_surface_wind_exposed(EntityId(id), surface(id)?.wind_exposed)),
                Change::Polygon(id, _) => (3, 0, crate::fenestration_geometry_mutations::replace_fenestration_vertices(EntityId(id), window(id)?.vertices_m.clone())),
                Change::Sill(id, _) => (3, 0, crate::fenestration_geometry_mutations::change_fenestration_sill_height(EntityId(id), window(id)?.sill_height_m)),
                Change::Height(id, _) => (3, 0, crate::fenestration_geometry_mutations::change_fenestration_height(EntityId(id), window(id)?.height_m)),
                Change::Area(id, _) => (3, 0, crate::fenestration_geometry_mutations::change_fenestration_area(EntityId(id), window(id)?.area_m2)),
                Change::Unpair(a, b) => {
                    let index = model.adjacency_pairs.iter().position(|pair| (pair.surface_a_id.0, pair.surface_b_id.0) == (a, b))?;
                    (4, index, crate::boundary_mutations::connect_surfaces(EntityId(a), EntityId(b), Some(u32::try_from(index).ok()?)))
                }
                Change::Volume(id, _) => (5, 0, crate::zone_mutations::change_zone_volume(EntityId(id), model.zones.iter().find(|zone| zone.id.0 == id)?.volume_m3)),
            })
        })
        .collect();
    steps.sort_by_key(|step| (step.0, step.1));
    Ok(steps.into_iter().rev().map(|step| step.2).collect())
}
//#endregion 🔖️Inverse
