//! 🌬️ Design data of a central single-duct constant-volume air system: what [`ModelAirLoop`] and [`OutdoorAirSystem`] do not state.
//!
//! 🔗️ EnergyPlus Engineering Reference, "Air Loops" and "HVAC System Controls".

use super::*;

// #region 🔖️Design
/// 🔥️ Electric, gas or heat-pump heating coil; a heat pump's efficiency is its coefficient of performance.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct AirHeatingCoilDesign {
    pub source: HeatSourceKind,
    pub efficiency: f64,
    pub capacity_w: f64,
}

/// ❄️ Direct-expansion cooling coil with total capacity, electric COP and sensible heat ratio.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct AirCoolingCoilDesign {
    pub capacity_w: f64,
    pub cop: f64,
    pub sensible_heat_ratio: f64,
}

/// 🌿️ When the outdoor air damper may open beyond its minimum.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum AirEconomizerDesign {
    DifferentialDryBulb,
    DifferentialEnthalpy,
    FixedDryBulb { lockout_c: f64 },
}

/// 🚪️ One terminal zone: its constant supply flow (per zone instance) and optional reheat coil.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct AirTerminalDesign {
    pub zone_id: EntityId,
    pub supply_flow_m3_s: f64,
    pub reheat: Option<AirHeatingCoilDesign>,
}

/// 🏭️ The design of one air loop's supply side.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct AirSystemDesign {
    pub id: EntityId,
    pub air_loop_id: EntityId,
    pub availability_schedule_id: ScheduleId,
    pub setpoint_manager_id: EntityId,
    pub minimum_supply_temperature_c: f64,
    pub maximum_supply_temperature_c: f64,
    pub fan_pressure_pa: f64,
    pub fan_efficiency: f64,
    pub heating: Option<AirHeatingCoilDesign>,
    pub cooling: Option<AirCoolingCoilDesign>,
    pub economizer: Option<AirEconomizerDesign>,
    pub heat_recovery_effectiveness: Option<f64>,
    pub terminals: Vec<AirTerminalDesign>,
}
// #endregion 🔖️Design

// #region 🔖️Validation
fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

impl AirHeatingCoilDesign {
    /// ✅️ A positive capacity and an efficiency possible for the source.
    pub fn is_valid(&self) -> bool {
        let efficiency = match self.source {
            HeatSourceKind::HeatPump => self.efficiency >= 1.0,
            HeatSourceKind::Electricity | HeatSourceKind::NaturalGas => self.efficiency > 0.0 && self.efficiency <= 1.0,
        };
        positive(self.capacity_w) && self.efficiency.is_finite() && efficiency
    }
}

impl AirSystemDesign {
    /// ✅️ Checks the design against the model it belongs to; the error is a finding code.
    pub fn validate(&self, model: &Model) -> Result<(), &'static str> {
        let air_loop = model.air_loops.iter().find(|air_loop| air_loop.id == self.air_loop_id).ok_or("air-design-loop")?;
        let manager = model.setpoint_managers.iter().find(|manager| manager.id == self.setpoint_manager_id).ok_or("air-design-setpoint-manager")?;
        let has_schedule = |id| model.schedules.constants.iter().any(|schedule| schedule.id == id)
            || model.schedules.daily.iter().any(|schedule| schedule.id == id)
            || model.schedules.weekly.iter().any(|schedule| schedule.id == id)
            || model.schedules.annual.iter().any(|schedule| schedule.id == id)
            || model.schedules.time_series.iter().any(|schedule| schedule.id == id);
        if !has_schedule(self.availability_schedule_id) {
            return Err("air-design-availability");
        }
        match manager.kind {
            SetpointManagerKind::Scheduled if !manager.schedule_id.is_some_and(has_schedule) => return Err("air-design-setpoint-manager"),
            SetpointManagerKind::OutdoorAirReset { low_outdoor_c, high_outdoor_c, low_setpoint_c, high_setpoint_c }
                if !low_outdoor_c.is_finite() || !high_outdoor_c.is_finite() || low_outdoor_c >= high_outdoor_c || !low_setpoint_c.is_finite() || !high_setpoint_c.is_finite() => return Err("air-design-setpoint-manager"),
            _ => {}
        }
        if !(self.minimum_supply_temperature_c.is_finite() && self.maximum_supply_temperature_c.is_finite() && self.minimum_supply_temperature_c <= self.maximum_supply_temperature_c) {
            return Err("air-design-temperature-limits");
        }
        if !(positive(self.fan_efficiency) && self.fan_efficiency <= 1.0 && self.fan_pressure_pa.is_finite() && self.fan_pressure_pa >= 0.0) {
            return Err("air-design-fan");
        }
        let cooling = self.cooling.is_none_or(|coil| positive(coil.capacity_w) && positive(coil.cop) && positive(coil.sensible_heat_ratio) && coil.sensible_heat_ratio <= 1.0);
        if !(cooling && self.heating.is_none_or(|coil| coil.is_valid()) && self.terminals.iter().all(|terminal| terminal.reheat.is_none_or(|coil| coil.is_valid()))) {
            return Err("air-design-coil");
        }
        let mut served = HashSet::new();
        let mut total = 0.0;
        for terminal in &self.terminals {
            let zone = model.zones.iter().find(|zone| zone.id == terminal.zone_id).ok_or("air-design-terminals")?;
            if !(served.insert(terminal.zone_id) && air_loop.terminal_zone_ids.contains(&terminal.zone_id) && positive(terminal.supply_flow_m3_s)) {
                return Err("air-design-terminals");
            }
            total += terminal.supply_flow_m3_s * f64::from(zone.multiplier.max(1));
        }
        let design = air_loop.design_supply_air_flow_m3_s;
        if served.is_empty() || served.len() != air_loop.terminal_zone_ids.len() {
            return Err("air-design-terminals");
        }
        if !(positive(design) && (total - design).abs() <= 1.0e-6 * design) {
            return Err("air-design-flow");
        }
        let outdoor: Vec<&OutdoorAirSystem> = model.outdoor_air_systems.iter().filter(|system| system.air_loop_id == self.air_loop_id).collect();
        if outdoor.len() > 1 || outdoor.iter().any(|system| !(system.min_oa_flow_m3_s.is_finite() && system.min_oa_flow_m3_s >= 0.0 && system.min_oa_flow_m3_s <= design)) {
            return Err("air-design-outdoor-air");
        }
        if self.economizer.is_some() != outdoor.iter().any(|system| system.economizer_enabled) || matches!(self.economizer, Some(AirEconomizerDesign::FixedDryBulb { lockout_c }) if !lockout_c.is_finite()) {
            return Err("air-design-economizer");
        }
        if self.heat_recovery_effectiveness.is_some_and(|effectiveness| outdoor.is_empty() || !(positive(effectiveness) && effectiveness <= 0.95)) {
            return Err("air-design-heat-recovery");
        }
        Ok(())
    }
}
// #endregion 🔖️Validation
