//! 🌬️ Detached typed materialization for a prevalidated single-zone EnergyPlus air graph.

use crate::model::{AirHeatingCoilDesign, AirSystemDesign, AirTerminalDesign, EntityId, HeatSourceKind, Model, ModelAirLoop, SetpointManager, SetpointManagerKind};
use crate::schedule::ScheduleId;

/// 🧭️ A candidate whose foreign graph, fields and names have already been admitted by a separate reader.
pub(super) struct Candidate {
    pub name: String,
    pub zone_id: EntityId,
    pub availability_id: ScheduleId,
    pub setpoint_id: ScheduleId,
    pub always_id: ScheduleId,
    pub flow_m3_s: f64,
    pub fan_pressure_pa: f64,
    pub fan_efficiency: f64,
    pub heating_capacity_w: f64,
    pub heating_efficiency: f64,
    pub minimum_c: f64,
    pub maximum_c: f64,
    pub setpoint_c: f64,
}

/// 🧩️ Native values constructed without mutating the model or reserving additional owners.
pub(super) struct Materialized {
    pub air_loop: ModelAirLoop,
    pub manager: SetpointManager,
    pub design: AirSystemDesign,
}

fn unique_constant(model: &Model, id: ScheduleId, expected: f64) -> bool {
    let mut constants = model.schedules.constants.iter().filter(|schedule| schedule.id == id);
    constants.next().is_some_and(|schedule| schedule.value == expected) && constants.next().is_none()
        && !model.schedules.daily.iter().any(|schedule| schedule.id == id)
        && !model.schedules.weekly.iter().any(|schedule| schedule.id == id)
        && !model.schedules.annual.iter().any(|schedule| schedule.id == id)
        && !model.schedules.time_series.iter().any(|schedule| schedule.id == id)
}

/// ✅️ Validates existing native references and constructs the deterministic single-graph values.
pub(super) fn materialize(candidate: &Candidate, model: &Model) -> Result<Materialized, &'static str> {
    if candidate.name.is_empty() || model.zones.len() != 1 || candidate.zone_id != EntityId(1)
        || model.zones[0].id != candidate.zone_id || model.zones[0].multiplier != 1
        || !model.air_loops.is_empty() || !model.air_system_designs.is_empty()
        || !model.setpoint_managers.is_empty() || !model.outdoor_air_systems.is_empty()
        || !model.mechanical_ventilations.is_empty() || !model.ideal_loads.is_empty()
        || !model.thermostats.is_empty() || !model.humidistats.is_empty() || !model.plant_loops.is_empty()
        || !model.zone_equipment.is_empty() { return Err("central-air.context"); }
    let occupied = |id: EntityId| (6000..=6002).contains(&id.0);
    if model.zones.iter().any(|row| occupied(row.id)) || model.spaces.iter().any(|row| occupied(row.id))
        || model.surfaces.iter().any(|row| occupied(row.id)) || model.fenestrations.iter().any(|row| occupied(row.id))
        || model.materials.iter().any(|row| occupied(row.id)) || model.glazing_materials.iter().any(|row| occupied(row.id))
        || model.gas_materials.iter().any(|row| occupied(row.id)) || model.constructions.iter().any(|row| occupied(row.id))
        || model.people.iter().any(|row| occupied(row.id)) || model.lighting.iter().any(|row| occupied(row.id))
        || model.equipment.iter().any(|row| occupied(row.id)) || model.infiltrations.iter().any(|row| occupied(row.id))
        || model.shading_surfaces.iter().any(|row| occupied(row.id)) { return Err("central-air.identity"); }
    let (a, s, y) = (candidate.availability_id, candidate.setpoint_id, candidate.always_id);
    if a == s || a == y || s == y || !unique_constant(model, a, 1.0)
        || !unique_constant(model, s, candidate.setpoint_c) || !unique_constant(model, y, 1.0) {
        return Err("central-air.schedule");
    }
    if ![candidate.flow_m3_s, candidate.fan_pressure_pa, candidate.fan_efficiency, candidate.heating_capacity_w,
         candidate.heating_efficiency, candidate.minimum_c, candidate.maximum_c, candidate.setpoint_c].iter().all(|value| value.is_finite())
        || candidate.flow_m3_s <= 0.0 || candidate.fan_pressure_pa < 0.0 || candidate.fan_efficiency <= 0.0
        || candidate.fan_efficiency > 1.0 || candidate.heating_capacity_w <= 0.0
        || candidate.heating_efficiency <= 0.0 || candidate.heating_efficiency > 1.0
        || candidate.minimum_c > candidate.setpoint_c || candidate.setpoint_c > candidate.maximum_c {
        return Err("central-air.values");
    }
    let air_loop = ModelAirLoop { id: EntityId(6000), name: candidate.name.clone(), supply_node_id: 1, return_node_id: 2,
        design_supply_air_flow_m3_s: candidate.flow_m3_s, terminal_zone_ids: vec![candidate.zone_id] };
    let manager = SetpointManager { id: EntityId(6002), name: format!("{} supply setpoint", candidate.name),
        kind: SetpointManagerKind::Scheduled, schedule_id: Some(s) };
    let design = AirSystemDesign { id: EntityId(6001), air_loop_id: air_loop.id, availability_schedule_id: a,
        setpoint_manager_id: manager.id, minimum_supply_temperature_c: candidate.minimum_c, maximum_supply_temperature_c: candidate.maximum_c,
        fan_pressure_pa: candidate.fan_pressure_pa, fan_efficiency: candidate.fan_efficiency,
        heating: Some(AirHeatingCoilDesign { source: HeatSourceKind::Electricity, efficiency: candidate.heating_efficiency, capacity_w: candidate.heating_capacity_w }),
        cooling: None, economizer: None, heat_recovery_effectiveness: None,
        terminals: vec![AirTerminalDesign { zone_id: candidate.zone_id, supply_flow_m3_s: candidate.flow_m3_s, reheat: None }] };
    Ok(Materialized { air_loop, manager, design })
}
