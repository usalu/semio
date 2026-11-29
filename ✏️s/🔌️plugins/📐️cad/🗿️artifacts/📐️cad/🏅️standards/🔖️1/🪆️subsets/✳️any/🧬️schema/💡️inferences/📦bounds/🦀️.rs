//! 📦 `bounds` — one named inference: 3d bounding box across every pane's object origins and
//! brep vertex positions, plus object/vertex counts.
//!
//! ⚠️ Ticket `26/08/12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM` wave 3: `CadSnapshot` no longer inlines
//! `objects`/`*Geometry` per pane — that data now lives inside composed `s.stdio.semio.model` CHILD
//! documents (own document, own history; resolving one is a host/composition concern, never
//! something a pure `CadSnapshot`-only function can do — see `🔖️Composition` in
//! `🏪️store/🦀️.rs`). This inference therefore degrades to counting/bounding only the
//! FOUR fixed model-child SLOTS themselves (present vs. absent), not their resolved contents — a
//! real, honest, reduced-fidelity signal (non-zero `object_count` again once a real per-child
//! element/vertex inference exists over the composed children), not a silently wrong one.

use semio_s_artifact_cad_cad_model::geometry::{CadGeometry, CadObject};
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
use semio_framework_value_derive::{FromValue, ToValue};
//#region 📦Bounds
/// 📦 Axis-aligned 3d bounding box.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
pub struct CadBounds {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// 📦 Snapshot-only bounds: `None`, because a `CadSnapshot` carries only child handles. Resolved content goes through [`content_bounds`].
pub(crate) fn scene_bounds(_snapshot: &CadSnapshot) -> Option<CadBounds> {
    None
}

/// 📦 Number of the four fixed model-child SLOTS that are occupied (0..=4) — a real, cheap signal
/// over what `CadSnapshot` itself can see; NOT a count of elements inside those children.
pub(crate) fn object_count(snapshot: &CadSnapshot) -> usize {
    [&snapshot.shape_model, &snapshot.building_model, &snapshot.energy_model, &snapshot.structure_classic_model].into_iter().filter(|slot| slot.is_some()).count()
}

/// 📦 Snapshot-only vertex count: `0`, because a `CadSnapshot` carries only child handles. Resolved content goes through [`content_vertex_count`].
pub(crate) fn vertex_count(_snapshot: &CadSnapshot) -> usize {
    0
}

/// 📦 One resolved pane: its composed objects and optional raw geometry, borrowed.
#[derive(Clone, Copy, Debug, Default)]
pub struct CadPaneContent<'a> {
    pub objects: &'a [CadObject],
    pub geometry: Option<&'a CadGeometry>,
}

fn pane_points<'a>(pane: &'a CadPaneContent<'a>) -> impl Iterator<Item = [f64; 3]> + 'a {
    let origins = pane.objects.iter().map(|object| object.origin);
    let loose = pane.geometry.into_iter().flat_map(|geometry| geometry.vertices.iter().map(|vertex| vertex.position));
    let owned = pane.geometry.into_iter().flat_map(|geometry| geometry.owned_breps.values()).filter_map(|brep| brep.0.as_deref()).flat_map(|brep| brep.vertices.iter().map(|vertex| [vertex.point.x, vertex.point.y, vertex.point.z]));
    origins.chain(loose).chain(owned)
}

/// 📦 Real 3d bounding box over resolved pane content: every object origin, every raw geometry vertex and every owned brep vertex; `None` when the content holds no point or any coordinate is not finite.
pub fn content_bounds(panes: &[CadPaneContent<'_>]) -> Option<CadBounds> {
    let mut bounds: Option<CadBounds> = None;
    for point in panes.iter().flat_map(pane_points) {
        if point.iter().any(|coordinate| !coordinate.is_finite()) {
            return None;
        }
        let current = bounds.get_or_insert(CadBounds { min: point, max: point });
        for axis in 0..3 {
            current.min[axis] = current.min[axis].min(point[axis]);
            current.max[axis] = current.max[axis].max(point[axis]);
        }
    }
    bounds
}

/// 📦 Real vertex count over resolved pane content: raw geometry vertices plus owned brep vertices.
pub fn content_vertex_count(panes: &[CadPaneContent<'_>]) -> usize {
    panes.iter().filter_map(|pane| pane.geometry).map(|geometry| geometry.vertices.len() + geometry.owned_breps.values().filter_map(|brep| brep.0.as_deref()).map(|brep| brep.vertices.len()).sum::<usize>()).sum()
}

/// 📦 Real object count over resolved pane content.
pub fn content_object_count(panes: &[CadPaneContent<'_>]) -> usize {
    panes.iter().map(|pane| pane.objects.len()).sum()
}
//#endregion 📦Bounds

#[cfg(test)]
//#region 🧪️Tests
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
