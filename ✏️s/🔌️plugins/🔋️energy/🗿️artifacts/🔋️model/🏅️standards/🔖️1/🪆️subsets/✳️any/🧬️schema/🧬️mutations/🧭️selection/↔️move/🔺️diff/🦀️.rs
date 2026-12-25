//! 🔺️ Sparse diff of `MoveSelection`: the kernel's changes of BASE spelled as row patches.

use crate::diff::{AdjacencyPairPatch, FenestrationPatch, ModelPatch, ReferenceEnergyModelDiff as EnergyModelDiff, SurfacePatch, ZonePatch};
use crate::diff_patch::{FieldPatch, Rows};
use crate::kernel::building::Refusal;
use crate::kernel::{self, Change, Rejection};
use crate::model::EntityId;
use crate::snapshot::reference::EnergyModelSnapshot;
use semio_ui_locale::Locale;

//#region 🔖️Diff
pub fn diff(payload: &super::MoveSelection, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {
    let targets = || payload.ids.iter().map(|id| id.0.to_string()).collect::<Vec<_>>();
    let ids: Vec<u32> = payload.ids.iter().map(|id| id.0).collect();
    let changes = match kernel::changes(&base.model, &ids, payload.offset_m) {
        Ok(changes) => changes,
        Err(Rejection::Empty) => return protocol::MutationOutcome::fatal("mutation.invariant", "A move names at least one zone, surface or window.", targets()),
        Err(Rejection::Missing(id)) => return protocol::MutationOutcome::error("mutation.target-missing", format!("No zone, surface or window {id} exists."), targets()),
        Err(Rejection::Unrestorable(id)) => return protocol::MutationOutcome::error("mutation.target-mismatch", format!("Window {id} is invalid before the move, so the move could not be undone."), targets()),
        Err(Rejection::Refused(Refusal::NotFinite)) => return protocol::MutationOutcome::fatal("mutation.invariant", "A move needs a finite offset.", targets()),
        Err(Rejection::Refused(reason)) => return protocol::MutationOutcome::error("mutation.target-mismatch", reason.message(Locale::En), targets()),
    };
    if changes.is_empty() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The offset moves nothing.".to_string());
    }
    let mut patch = ModelPatch::default();
    let mut unpaired = std::collections::BTreeSet::new();
    let surface = |row: SurfacePatch| ModelPatch { surfaces: Rows::modifying(row), ..Default::default() };
    let window = |row: FenestrationPatch| ModelPatch { fenestrations: Rows::modifying(row), ..Default::default() };
    for change in changes {
        patch.absorb(match change {
            Change::Ring(id, ring) => surface(SurfacePatch { vertices_m: Some(ring), ..SurfacePatch::of(EntityId(id)) }),
            Change::Boundary(id, boundary) => surface(SurfacePatch { outside_boundary_condition: Some(boundary), ..SurfacePatch::of(EntityId(id)) }),
            Change::Class(id, class) => surface(SurfacePatch { class: Some(class), ..SurfacePatch::of(EntityId(id)) }),
            Change::Sun(id, sun) => surface(SurfacePatch { sun_exposed: Some(sun), ..SurfacePatch::of(EntityId(id)) }),
            Change::Wind(id, wind) => surface(SurfacePatch { wind_exposed: Some(wind), ..SurfacePatch::of(EntityId(id)) }),
            Change::Polygon(id, ring) => window(FenestrationPatch { vertices_m: Some(ring), ..FenestrationPatch::of(EntityId(id)) }),
            Change::Sill(id, sill) => window(FenestrationPatch { sill_height_m: Some(sill), ..FenestrationPatch::of(EntityId(id)) }),
            Change::Height(id, height) => window(FenestrationPatch { height_m: Some(height), ..FenestrationPatch::of(EntityId(id)) }),
            Change::Area(id, area) => window(FenestrationPatch { area_m2: Some(area), ..FenestrationPatch::of(EntityId(id)) }),
            Change::Volume(id, volume) => ModelPatch { zones: Rows::modifying(ZonePatch { volume_m3: Some(volume), ..ZonePatch::of(EntityId(id)) }), ..Default::default() },
            Change::Unpair(a, b) => {
                unpaired.insert((a, b));
                continue;
            }
        });
    }
    if !unpaired.is_empty() {
        patch.adjacency_pairs = Rows::<AdjacencyPairPatch>::removing_where(&base.model.adjacency_pairs, |pair| unpaired.contains(&(pair.surface_a_id.0, pair.surface_b_id.0)));
    }
    protocol::MutationOutcome::new(EnergyModelDiff::of(patch))
}
//#endregion 🔖️Diff
