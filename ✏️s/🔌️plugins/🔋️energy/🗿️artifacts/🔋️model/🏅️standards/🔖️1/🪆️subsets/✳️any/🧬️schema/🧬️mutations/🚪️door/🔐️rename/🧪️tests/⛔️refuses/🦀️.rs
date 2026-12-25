//! 🧪️ `rename-door` fixture — `⛔️refuses`: refuses a name another door has.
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
    model.doors.push(crate::model::Door { id: crate::model::EntityId(7), name: "DOOR SOUTH".into(), surface_id: crate::model::EntityId(3), construction_id: crate::model::EntityId(2), area_m2: 1.89, height_m: 2.1, sill_height_m: 0.0, vertices_m: Vec::new() });
    model.doors.push(crate::model::Door { id: crate::model::EntityId(9), name: "DOOR NORTH".into(), surface_id: crate::model::EntityId(4), construction_id: crate::model::EntityId(2), area_m2: 1.89, height_m: 2.1, sill_height_m: 0.0, vertices_m: Vec::new() });
    (snapshot(model), super::rename_door(crate::model::EntityId(7), "DOOR NORTH".into()))
}

fn case() -> Case {
    Case::load("rename-door", "🚪️door/🔐️rename/⛔️refuses", scenario)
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
