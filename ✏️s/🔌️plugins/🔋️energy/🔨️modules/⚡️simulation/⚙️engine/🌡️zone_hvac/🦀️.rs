//! 🏠️ Zone equipment: convective baseboards and cycling forced-air units with heating source, DX cooling, fan and outdoor air.

extern crate semio_s_plugin_energy_engine_units as units;

use crate::units::{CP_DRY_AIR, RHO_AIR_REF};
use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};
use serde::{Deserialize, Serialize};

// #region 🔖️ZoneEquipment
/// 🔥️ What a heater consumes to deliver its heat.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub enum HeatSource {
    Electric { efficiency: f64 },
    Gas { efficiency: f64 },
    HeatPump { cop: f64 },
}

/// 🔥️ Heating section of a zone unit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct Heater {
    pub capacity_w: f64,
    pub source: HeatSource,
}

/// ❄️ Direct-expansion cooling section with total capacity, electric COP and sensible heat ratio.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct DxCooler {
    pub capacity_w: f64,
    pub cop: f64,
    pub sensible_heat_ratio: f64,
}

/// 🌀️ Fan whose whole electric power ends up in the air stream.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct UnitFan {
    pub flow_m3_s: f64,
    pub pressure_rise_pa: f64,
    pub total_efficiency: f64,
}

impl UnitFan {
    /// ⚡️ Electric power at full flow [W].
    pub fn power_w(&self) -> f64 {
        if self.total_efficiency > 0.0 {
            self.flow_m3_s.max(0.0) * self.pressure_rise_pa.max(0.0) / self.total_efficiency
        } else {
            0.0
        }
    }
}

/// 🏠️ Zone-level HVAC equipment. A forced-air unit covers unit heaters, fan coils, packaged terminal and VRF units.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub enum ZoneEquipment {
    Baseboard { heater: Heater },
    ForcedAir { heater: Option<Heater>, cooler: Option<DxCooler>, fan: UnitFan, outdoor_air_m3_s: f64 },
}

/// 📥️ Remaining zone loads and the air temperatures the unit draws from.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct ZoneEquipmentRequest {
    pub zone_temperature_c: f64,
    pub outdoor_temperature_c: f64,
    pub heating_load_w: f64,
    pub cooling_load_w: f64,
}

/// 📤️ Timestep-average result. Delivered heat is coil plus fan heat minus the outdoor air load; delivered cooling is sensible coil minus fan heat plus the outdoor air benefit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct ZoneEquipmentOutput {
    pub delivered_heating_w: f64,
    pub delivered_cooling_w: f64,
    pub part_load_ratio: f64,
    pub heating_coil_w: f64,
    pub cooling_coil_sensible_w: f64,
    pub outdoor_air_loss_w: f64,
    pub fan_w: f64,
    pub electric_heating_w: f64,
    pub compressor_w: f64,
    pub gas_w: f64,
}
// #endregion 🔖️ZoneEquipment

// #region 🔖️Simulate
impl Heater {
    fn consume(&self, coil_w: f64, output: &mut ZoneEquipmentOutput) {
        match self.source {
            HeatSource::Electric { efficiency } => output.electric_heating_w = coil_w / efficiency.max(0.01),
            HeatSource::Gas { efficiency } => output.gas_w = coil_w / efficiency.max(0.01),
            HeatSource::HeatPump { cop } => output.compressor_w = coil_w / cop.max(0.5),
        }
    }
}

fn part_load(load_w: f64, net_capacity_w: f64) -> f64 {
    if load_w > 0.0 && net_capacity_w > 0.0 {
        (load_w / net_capacity_w).min(1.0)
    } else {
        0.0
    }
}

impl ZoneEquipment {
    /// 🏠️ Meet as much of the remaining load as the unit can; fan, coils and outdoor air cycle together.
    pub fn simulate(&self, request: &ZoneEquipmentRequest) -> ZoneEquipmentOutput {
        let mut output = ZoneEquipmentOutput::default();
        match *self {
            ZoneEquipment::Baseboard { heater } => {
                let capacity = heater.capacity_w.max(0.0);
                output.part_load_ratio = part_load(request.heating_load_w, capacity);
                output.heating_coil_w = output.part_load_ratio * capacity;
                output.delivered_heating_w = output.heating_coil_w;
                heater.consume(output.heating_coil_w, &mut output);
            }
            ZoneEquipment::ForcedAir { heater, cooler, fan, outdoor_air_m3_s } => {
                let fan_w = fan.power_w();
                let ventilation_w = outdoor_air_m3_s.clamp(0.0, fan.flow_m3_s.max(0.0)) * RHO_AIR_REF * CP_DRY_AIR * (request.zone_temperature_c - request.outdoor_temperature_c);
                if let Some(heater) = heater.filter(|_| request.heating_load_w > 0.0) {
                    let capacity = heater.capacity_w.max(0.0);
                    let net = capacity + fan_w - ventilation_w;
                    let ratio = part_load(request.heating_load_w, net);
                    output.part_load_ratio = ratio;
                    output.heating_coil_w = ratio * capacity;
                    output.delivered_heating_w = ratio * net.max(0.0);
                    output.outdoor_air_loss_w = ratio * ventilation_w;
                    output.fan_w = ratio * fan_w;
                    heater.consume(output.heating_coil_w, &mut output);
                } else if let Some(cooler) = cooler.filter(|_| request.cooling_load_w > 0.0) {
                    let capacity = cooler.capacity_w.max(0.0);
                    let sensible = capacity * cooler.sensible_heat_ratio.clamp(0.0, 1.0);
                    let net = sensible - fan_w + ventilation_w;
                    let ratio = part_load(request.cooling_load_w, net);
                    output.part_load_ratio = ratio;
                    output.cooling_coil_sensible_w = ratio * sensible;
                    output.delivered_cooling_w = ratio * net.max(0.0);
                    output.outdoor_air_loss_w = ratio * ventilation_w;
                    output.fan_w = ratio * fan_w;
                    output.compressor_w = ratio * capacity / cooler.cop.max(0.5);
                }
            }
        }
        output
    }
}
// #endregion 🔖️Simulate

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
