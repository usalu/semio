//! 🧪️ `create-gas-material` fixture — `⛔️refuses`: refuses a taken id.

use crate::fixtures::{self, snapshot, zone, Case};
use crate::mutations::EnergyModelMutation;
use crate::snapshot::reference::EnergyModelSnapshot;

#[allow(unused_mut)]
fn scenario() -> (EnergyModelSnapshot, EnergyModelMutation) {
    let mut model = crate::model::Model { name: "BESTEST 600".into(), ..crate::model::Model::default() };
    model.zones.push(zone(1, "ZONE ONE"));
    model.gas_materials.push(crate::model::GasMaterial { id: crate::model::EntityId(1), name: "FIRST".into(), thickness_m: 0.0127, gas: crate::model::GasKind::Argon });
    model.gas_materials.push(crate::model::GasMaterial { id: crate::model::EntityId(2), name: "SECOND".into(), thickness_m: 0.0127, gas: crate::model::GasKind::Argon });
    (snapshot(model), super::create_gas_material(2, crate::model::EntityId(1), "THIRD".to_string(), 0.0127, crate::model::GasKind::Argon))
}

fn case() -> Case {
    Case::load("create-gas-material", "🥂️window-layer/🫧️create-gas/⛔️refuses", scenario)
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
