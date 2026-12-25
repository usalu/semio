//! 🧪️ `change-shw-system-ambient-temperature` fixture — `⛔️refuses`: refuses an unknown system.

use crate::fixtures::{self, snapshot, zone, Case};
use crate::mutations::EnergyModelMutation;
use crate::snapshot::reference::EnergyModelSnapshot;

fn scenario() -> (EnergyModelSnapshot, EnergyModelMutation) {
    let mut model = crate::model::Model { name: "BESTEST 600".into(), ..crate::model::Model::default() };
    model.zones.push(zone(1, "ZONE ONE"));
    model.schedules.constants.push(crate::schedule::ConstantSchedule { id: crate::schedule::ScheduleId(1), value: 1.0 });
    model.shw_systems.push(crate::model::ShwSystemConfig { id: crate::model::EntityId(400), heater_capacity_w: 4500.0, storage_volume_m3: 0.3, setpoint_c: 55.0, schedule_id: crate::schedule::ScheduleId(1), ua_w_per_k: 1.5, source: crate::model::HeatSourceKind::Electricity, efficiency: 1.0, mains_temperature_c: 10.0, ambient_temperature_c: 20.0, peak_draw_l_s: 0.1 });
    (snapshot(model), super::change_shw_system_ambient_temperature(crate::model::EntityId(999), 15.0))
}

fn case() -> Case {
    Case::load("change-shw-system-ambient-temperature", "🚿️shw-system/🌡️change-ambient-temperature/⛔️refuses", scenario)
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
