//! 🧪️ `create-door` fixture — `✅️adds-glazed`: adds a glazed door with its own polygon.
//!
//! The committed `(before, mutation, after, diff, outcome)` vector beside the suite is the specification; the
//! independent Python implementation of the door ticket produced it.

use crate::fixtures::{self, snapshot, zone, Case};
use crate::mutations::EnergyModelMutation;
use crate::snapshot::reference::EnergyModelSnapshot;

fn scenario() -> (EnergyModelSnapshot, EnergyModelMutation) {
    let mut model = crate::model::Model { name: "BESTEST 600".into(), ..crate::model::Model::default() };
    model.zones.push(zone(1, "ZONE ONE"));
    model.surfaces.push(fixtures::surface(3, "WALL SOUTH", 1, 2));
    model.surfaces.push(fixtures::surface(4, "WALL NORTH", 1, 2));
    model.materials.push(fixtures::material(1, "PLASTERBOARD"));
    model.glazing_materials.push(fixtures::glazing_material(5, "PANE"));
    model.constructions.push(fixtures::construction(2, "SOLID", 1));
    model.constructions.push(fixtures::construction(6, "GLASS", 5));
    (snapshot(model), super::create_door(crate::model::EntityId(7), "DOOR SOUTH".into(), crate::model::EntityId(3), crate::model::EntityId(6), 1.89, 2.1, 0.0, vec![[1.0, 0.0, 0.0], [1.9, 0.0, 0.0], [1.9, 0.0, 2.1], [1.0, 0.0, 2.1]], None))
}

fn case() -> Case {
    Case::load("create-door", "🚪️door/🛎️create/✅️adds-glazed", scenario)
}

#[semio_framework_async_macros::async_test]
async fn writes_the_committed_vector_when_requested() {
    fixtures::write_when_requested(&case());
}

#[semio_framework_async_macros::async_test]
async fn forward_reaches_the_committed_after_snapshot() {
    fixtures::assert_forward(&case());
}

#[semio_framework_async_macros::async_test]
async fn inverse_restores_the_committed_before_snapshot() {
    fixtures::assert_inverse(&case());
}

#[semio_framework_async_macros::async_test]
async fn committed_documents_are_canonical() {
    fixtures::assert_canonical(&case());
}

#[semio_framework_async_macros::async_test]
async fn declared_outcome_holds() {
    fixtures::assert_outcome(&case());
}

#[semio_framework_async_macros::async_test]
async fn produces_the_committed_diff() {
    fixtures::assert_diff(&case());
}

#[semio_framework_async_macros::async_test]
async fn committed_diff_is_canonical() {
    fixtures::assert_diff_canonical(&case());
}

#[semio_framework_async_macros::async_test]
async fn committed_diff_alone_carries_before_to_after() {
    fixtures::assert_diff_applies(&case());
}

#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_the_negative_diff() {
    fixtures::assert_inverse_sum(&case());
}

#[semio_framework_async_macros::async_test]
async fn semantic_descriptor_and_inverse_are_complete() {
    fixtures::assert_semantics(&case()).await;
}

#[semio_framework_async_macros::async_test]
async fn inverse_and_absorb_laws_hold() {
    fixtures::assert_laws(&case()).await;
}
