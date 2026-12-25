//! 🧪️ `delete-glazing-material` fixture — `⛔️refuses`: refuses while a construction still references it.

use crate::fixtures::{self, snapshot, zone, Case};
use crate::mutations::EnergyModelMutation;
use crate::snapshot::reference::EnergyModelSnapshot;

#[allow(unused_mut)]
fn scenario() -> (EnergyModelSnapshot, EnergyModelMutation) {
    let mut model = crate::model::Model { name: "BESTEST 600".into(), ..crate::model::Model::default() };
    model.zones.push(zone(1, "ZONE ONE"));
    model.glazing_materials.push(crate::model::GlazingMaterial { id: crate::model::EntityId(1), name: "FIRST".into(), thickness_m: 0.006, conductivity_w_m_k: 0.9, solar_transmittance: 0.6, solar_reflectance_front: 0.17, solar_reflectance_back: 0.22, visible_transmittance: 0.84, visible_reflectance_front: 0.055, visible_reflectance_back: 0.078, infrared_transmittance: 0.0, infrared_emissivity_front: 0.84, infrared_emissivity_back: 0.1 });
    model.glazing_materials.push(crate::model::GlazingMaterial { id: crate::model::EntityId(2), name: "SECOND".into(), thickness_m: 0.006, conductivity_w_m_k: 0.9, solar_transmittance: 0.6, solar_reflectance_front: 0.17, solar_reflectance_back: 0.22, visible_transmittance: 0.84, visible_reflectance_front: 0.055, visible_reflectance_back: 0.078, infrared_transmittance: 0.0, infrared_emissivity_front: 0.84, infrared_emissivity_back: 0.1 });
    model.constructions.push(crate::model::Construction { id: crate::model::EntityId(10), name: "STACK".into(), layer_material_ids: vec![crate::model::EntityId(1)] });
    (snapshot(model), super::delete_glazing_material(crate::model::EntityId(1)))
}

fn case() -> Case {
    Case::load("delete-glazing-material", "🥂️window-layer/🫗️delete-glazing/⛔️refuses", scenario)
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
async fn semantic_descriptor_and_inverse_are_complete() {
    fixtures::assert_semantics(&case()).await;
}

#[semio_framework_async_macros::async_test]
async fn inverse_and_absorb_laws_hold() {
    fixtures::assert_laws(&case()).await;
}

#[semio_framework_async_macros::async_test]
async fn inverse_diffs_sum_to_the_negative_diff() {
    fixtures::assert_inverse_sum(&case());
}
