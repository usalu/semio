//! 🪟️ Committed compound geometry vector and its canonical forward and inverse laws.
use crate::fixtures::{self, snapshot, zone, Case};
use crate::model::EntityId;
use crate::mutations::EnergyModelMutation;
use crate::snapshot::reference::EnergyModelSnapshot;
use crate::surface_mutations::{CompoundApertureVertices, ReplaceSurfaceWithApertures};

fn scenario() -> (EnergyModelSnapshot, EnergyModelMutation) {
    let mut model = crate::model::Model { name: "BESTEST 600".into(), ..Default::default() };
    model.zones.push(zone(1, "ZONE ONE"));
    model.surfaces.push(fixtures::surface(3, "WALL SOUTH", 1, 2));
    let mut a = fixtures::window(4, "WINDOW A", 3);
    let mut b = fixtures::window(5, "WINDOW B", 3);
    a.vertices_m = vec![[1.0, 0.0, 0.5], [3.0, 0.0, 0.5], [3.0, 0.0, 2.0], [1.0, 0.0, 2.0]];
    b.vertices_m = vec![[1.0, 0.0, 0.5], [3.0, 0.0, 0.5], [3.0, 0.0, 2.0], [1.0, 0.0, 2.0]];
    model.fenestrations.extend([a, b]);
    (snapshot(model), ReplaceSurfaceWithApertures { id: EntityId(3), new_vertices_m: vec![[0.0, 1.0, 0.0], [8.0, 1.0, 0.0], [8.0, 1.0, 2.7], [0.0, 1.0, 2.7]], apertures: [CompoundApertureVertices { id: EntityId(5), new_vertices_m: vec![[1.0, 1.0, 0.5], [3.0, 1.0, 0.5], [3.0, 1.0, 2.0], [1.0, 1.0, 2.0]] }, CompoundApertureVertices { id: EntityId(4), new_vertices_m: vec![[1.0, 1.0, 0.5], [3.0, 1.0, 0.5], [3.0, 1.0, 2.0], [1.0, 1.0, 2.0]] }].into_iter().collect() }.into())
}
fn case() -> Case { Case::load("replace-surface-with-apertures", "🧱️surface/🪟️compound-vertices/✅️moves", scenario) }
#[semio_framework_async_macros::async_test] async fn writes_the_committed_vector_when_requested() { fixtures::write_when_requested(&case()); }
#[semio_framework_async_macros::async_test] async fn forward_reaches_the_committed_after_snapshot() { fixtures::assert_forward(&case()); }
#[semio_framework_async_macros::async_test] async fn inverse_restores_the_committed_before_snapshot() { fixtures::assert_inverse(&case()); }
#[semio_framework_async_macros::async_test] async fn committed_documents_are_canonical() { fixtures::assert_canonical(&case()); }
#[semio_framework_async_macros::async_test] async fn declared_outcome_holds() { fixtures::assert_outcome(&case()); }
#[semio_framework_async_macros::async_test] async fn produces_the_committed_diff() { fixtures::assert_diff(&case()); }
#[semio_framework_async_macros::async_test] async fn committed_diff_is_canonical() { fixtures::assert_diff_canonical(&case()); }
#[semio_framework_async_macros::async_test] async fn committed_diff_alone_carries_before_to_after() { fixtures::assert_diff_applies(&case()); }
#[semio_framework_async_macros::async_test] async fn semantic_descriptor_and_inverse_are_complete() { fixtures::assert_semantics(&case()).await; }
#[semio_framework_async_macros::async_test] async fn inverse_and_absorb_laws_hold() { fixtures::assert_laws(&case()).await; }
#[semio_framework_async_macros::async_test] async fn inverse_diffs_sum_to_the_negative_diff() { fixtures::assert_inverse_sum(&case()); }
