//! 🧭 Detached typed CAV admission candidate; must be combined with atomic writer preflight.
use super::*;
use crate::model::{HeatSourceKind, SetpointManagerKind};

pub struct CavAdmission {
    pub prefix: String,
    pub zone_name: String,
    pub availability_schedule_name: String,
    pub setpoint_schedule_name: String,
    pub setpoint_limits_name: String,
    pub always_on_schedule_name: String,
    pub flow_m3_s: f64,
    pub fan_pressure_pa: f64,
    pub fan_efficiency: f64,
    pub heating_capacity_w: f64,
    pub heating_efficiency: f64,
    pub minimum_supply_temperature_c: f64,
    pub maximum_supply_temperature_c: f64,
    pub constant_supply_temperature_c: f64,
}

impl CavAdmission {
    pub fn plan(&self) -> CavPlan<'_> {
        CavPlan { prefix: &self.prefix, zone_name: &self.zone_name, availability_schedule_name: &self.availability_schedule_name,
            always_on_schedule_name: &self.always_on_schedule_name, setpoint_schedule_name: &self.setpoint_schedule_name,
            setpoint_limits_name: &self.setpoint_limits_name, flow_m3_s: self.flow_m3_s, fan_pressure_pa: self.fan_pressure_pa,
            fan_efficiency: self.fan_efficiency, heating_capacity_w: self.heating_capacity_w, heating_efficiency: self.heating_efficiency,
            minimum_supply_temperature_c: self.minimum_supply_temperature_c, maximum_supply_temperature_c: self.maximum_supply_temperature_c,
            constant_supply_temperature_c: self.constant_supply_temperature_c }
    }
}

/// 🔎 Resolves one conservative physical reference subset; output publication still requires collision and identity admission.
pub fn admit_cav(model: &Model) -> Result<CavAdmission, &'static str> {
    let [design] = model.air_system_designs.as_slice() else { return Err("cav.design-count") };
    let [air] = model.air_loops.as_slice() else { return Err("cav.loop-count") };
    let [zone] = model.zones.as_slice() else { return Err("cav.zone-count") };
    let [manager] = model.setpoint_managers.as_slice() else { return Err("cav.manager-count") };
    let [terminal] = design.terminals.as_slice() else { return Err("cav.terminal-count") };
    if design.air_loop_id != air.id || design.setpoint_manager_id != manager.id || terminal.zone_id != zone.id || air.terminal_zone_ids.as_slice() != [zone.id] { return Err("cav.reference"); }
    if design.id.0 != 6001 || air.id.0 != 6000 || zone.id.0 != 1 || manager.id.0 != 6002 || zone.multiplier != 1 || air.supply_node_id != 1 || air.return_node_id != 2 { return Err("cav.zone-or-node"); }
    if !matches!(manager.kind,SetpointManagerKind::Scheduled) { return Err("cav.manager-kind"); }
    let setpoint_id = manager.schedule_id.ok_or("cav.manager-schedule")?;
    if setpoint_id == design.availability_schedule_id { return Err("cav.schedule-shared"); }
    if !model.schedules.daily.is_empty() || !model.schedules.weekly.is_empty() || !model.schedules.annual.is_empty() || !model.schedules.time_series.is_empty() { return Err("cav.schedule-kind"); }
    let mut schedule_ids = std::collections::BTreeSet::new();
    if model.schedules.constants.iter().any(|row| !schedule_ids.insert(row.id.0)) { return Err("cav.schedule-duplicate"); }
    if model.schedules.constants.iter().any(|row| !row.value.is_finite()) { return Err("cav.schedule-nonfinite"); }
    let constant = |id| {
        let mut found = model.schedules.constants.iter().filter(|row| row.id == id);
        let value = found.next()?.value;
        if found.next().is_some() || !value.is_finite() { None } else { Some(value) }
    };
    let temperature = constant(setpoint_id).ok_or("cav.setpoint-schedule")?;
    let availability = constant(design.availability_schedule_id).ok_or("cav.availability-schedule")?;
    if availability != 1.0 { return Err("cav.availability"); }
    let always_id = model.schedules.constants.iter().filter(|row| row.id != setpoint_id && row.id != design.availability_schedule_id && row.value == 1.0).map(|row| row.id).min_by_key(|id| id.0).ok_or("cav.always-schedule")?;
    if !model.thermostats.is_empty()
        || !model.people.is_empty() || !model.lighting.is_empty() || !model.equipment.is_empty() || !model.infiltrations.is_empty()
        || !model.shading_surfaces.is_empty() || !model.humidistats.is_empty() || !model.shw_systems.is_empty()
        || !model.refrigeration_systems.is_empty() || !model.water_systems.is_empty() || !model.solar_thermal_systems.is_empty()
        || !model.electrical_load_centers.is_empty() || !model.pv_systems.is_empty() || !model.battery_storage.is_empty()
        || !model.mechanical_ventilations.is_empty() || model.airflow_network.is_some() { return Err("cav.schedule-consumers"); }
    if !model.ideal_loads.is_empty() || !model.zone_equipment.is_empty() || !model.outdoor_air_systems.is_empty() || !model.plant_loops.is_empty()
        || !model.faults.is_empty() || design.cooling.is_some() || design.economizer.is_some() || design.heat_recovery_effectiveness.is_some() || terminal.reheat.is_some() { return Err("cav.unsupported-equipment"); }
    let heat = design.heating.as_ref().ok_or("cav.heating-missing")?;
    if !matches!(heat.source,HeatSourceKind::Electricity) || !heat.capacity_w.is_finite() || heat.capacity_w <= 0.0 || !heat.efficiency.is_finite() || heat.efficiency <= 0.0 || heat.efficiency > 1.0 { return Err("cav.heating"); }
    if !air.design_supply_air_flow_m3_s.is_finite() || air.design_supply_air_flow_m3_s <= 0.0 || terminal.supply_flow_m3_s != air.design_supply_air_flow_m3_s
        || !design.fan_pressure_pa.is_finite() || design.fan_pressure_pa < 0.0 || !design.fan_efficiency.is_finite() || design.fan_efficiency <= 0.0 || design.fan_efficiency > 1.0 { return Err("cav.fan-or-flow"); }
    if !design.minimum_supply_temperature_c.is_finite() || !design.maximum_supply_temperature_c.is_finite() || temperature < design.minimum_supply_temperature_c || temperature > design.maximum_supply_temperature_c { return Err("cav.bounds"); }
    let prefix = air.name.strip_suffix(" Loop").filter(|value| !value.trim().is_empty()).ok_or("cav.name")?.to_string();
    let zone_name = zone.name.clone();
    if zone_name.trim().is_empty() || !prefix.is_ascii() || !zone_name.is_ascii() || manager.name != format!("{} supply setpoint", air.name) { return Err("cav.name"); }
    Ok(CavAdmission { setpoint_schedule_name:schedule_name(setpoint_id), availability_schedule_name:schedule_name(design.availability_schedule_id),
        setpoint_limits_name:format!("{prefix} Supply Temperature Limits"), always_on_schedule_name:schedule_name(always_id), prefix,zone_name,
        flow_m3_s:air.design_supply_air_flow_m3_s,fan_pressure_pa:design.fan_pressure_pa,fan_efficiency:design.fan_efficiency,
        heating_capacity_w:heat.capacity_w,heating_efficiency:heat.efficiency,minimum_supply_temperature_c:design.minimum_supply_temperature_c,
        maximum_supply_temperature_c:design.maximum_supply_temperature_c,constant_supply_temperature_c:temperature })
}
