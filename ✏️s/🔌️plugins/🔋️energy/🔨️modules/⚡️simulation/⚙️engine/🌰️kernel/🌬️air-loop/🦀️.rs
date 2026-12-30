//! 🌬️ Central single-duct constant-volume air system: supply air, terminal coupling, reheat, purchases and coverage.
//!
//! Supply air enters each terminal zone's air balance implicitly, as ventilation air does: `m·cp` is added to the
//! diagonal and `m·cp·T_supply` to the right-hand side. Return air, mixed air and zone-reset setpoints use the zone
//! states of the previous step.
//!
//! 🔗️ EnergyPlus Engineering Reference: "Summary of Predictor-Corrector Procedure", "Setpoint Managers",
//! "Outdoor Air Controller", "Air-to-Air Sensible and Latent Effectiveness Heat Exchanger", "Fan System Model",
//! "Heating Coils", "Single Speed DX Cooling Coil".

use crate::coils::{heating_coil_output_w, CoilAirState, HeatingCoil};
use crate::coverage::{CollectionCoverage, CoverageFinding, CoverageLevel};
use crate::model::{AirEconomizerDesign, AirHeatingCoilDesign, AirSystemDesign, AirTerminalDesign, EntityId, HeatSourceKind, Model, SetpointManagerKind};
use crate::props::{humidity_ratio_from_rh, latent_heat_vaporization, moist_air_enthalpy_j_per_kg, sensible_air_exchange_w};
use crate::results::ledger::{Carrier, EndUse, Ledger};
use crate::units::CP_DRY_AIR;
use crate::zone_hvac::UnitFan;
use serde::{Deserialize, Serialize};
use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

// #region 🔖️Step
/// 🏠️ One terminal zone as the previous step left it. `delivered_w` is the signed heat this system gave the zone,
/// `conductance_w_k` the zone's last known `required / (setpoint - free temperature)` without the supply air, zero
/// while unknown.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct AirZoneState {
    pub zone_id: EntityId,
    pub multiplier: u32,
    pub temperature_c: f64,
    pub humidity_ratio: f64,
    pub delivered_w: f64,
    pub conductance_w_k: f64,
    pub heating_setpoint_c: Option<f64>,
    pub cooling_setpoint_c: Option<f64>,
}

/// 📥️ Everything a step reads beside the design; `zones` follows the design's terminals.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct AirStepInput {
    pub available: bool,
    pub outdoor_temperature_c: f64,
    pub outdoor_humidity_ratio: f64,
    pub pressure_pa: f64,
    pub standard_air_density_kg_m3: f64,
    pub scheduled_setpoint_c: Option<f64>,
    pub minimum_outdoor_flow_m3_s: f64,
    pub zones: Vec<AirZoneState>,
}

/// 🧾️ Mean powers bought by the system or by one terminal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct AirPurchases {
    pub fan_w: f64,
    pub heating_electric_w: f64,
    pub heating_gas_w: f64,
    pub cooling_electric_w: f64,
}

impl AirPurchases {
    /// 🧾️ The list the ledger books and the electrical balance sums.
    pub fn purchases(&self) -> [(Carrier, EndUse, f64); 4] {
        [(Carrier::Electricity, EndUse::Fans, self.fan_w), (Carrier::Electricity, EndUse::Heating, self.heating_electric_w), (Carrier::NaturalGas, EndUse::Heating, self.heating_gas_w), (Carrier::Electricity, EndUse::Cooling, self.cooling_electric_w)]
    }

    /// 📒️ Books every purchase in the open hour.
    pub fn book(&self, ledger: &mut Ledger) {
        for (carrier, end_use, watts) in self.purchases() {
            ledger.book(carrier, end_use, watts);
        }
    }
}

/// 🚪️ Supply air at one terminal per zone instance; a zone at temperature `T` receives `source_w - conductance_w_k * T`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct AirZoneSupply {
    pub zone_id: EntityId,
    pub mass_flow_kg_s: f64,
    pub conductance_w_k: f64,
    pub source_w: f64,
}

/// 📤️ The central system over one step.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct CentralAir {
    pub setpoint_c: f64,
    pub supply_temperature_c: f64,
    pub supply_humidity_ratio: f64,
    pub mixed_air_temperature_c: f64,
    pub outdoor_air_fraction: f64,
    pub heat_recovery_w: f64,
    pub heating_coil_w: f64,
    pub cooling_coil_total_w: f64,
    pub cooling_coil_sensible_w: f64,
    pub cooling_coil_latent_w: f64,
    pub condensate_kg_s: f64,
    pub purchases: AirPurchases,
    pub zones: Vec<AirZoneSupply>,
}

/// ♻️ Outdoor air temperature behind the exchanger with balanced relief flow.
fn recovered_temperature_c(effectiveness: f64, input: &AirStepInput, return_c: f64, _return_w: f64, mass_flow_kg_s: f64) -> f64 {
    let mass_flow = mass_flow_kg_s.max(0.0);
    if mass_flow < 1.0e-9 { return input.outdoor_temperature_c; }
    let capacity = mass_flow * CP_DRY_AIR;
    let mut effectiveness = effectiveness.clamp(0.0, 0.95);
    if input.outdoor_temperature_c < f64::MIN && return_c > input.outdoor_temperature_c { effectiveness *= 0.5; }
    input.outdoor_temperature_c + sensible_air_exchange_w(effectiveness, capacity, return_c - input.outdoor_temperature_c) / capacity
}

/// 🌬️ One step of the supply side: setpoint, heat recovery and economizer, coils and fan. `None` when the input does
/// not fit the design or a scheduled setpoint is missing.
pub fn central_air_step(design: &AirSystemDesign, manager: SetpointManagerKind, input: &AirStepInput) -> Option<CentralAir> {
    let mut work = AirStepWork::new(design, manager, input)?;
    while !work.advance(design, manager, input).ok()? {}
    Some(work.finish())
}

fn central_air_at_flow(design: &AirSystemDesign, input: &AirStepInput, setpoint_c: f64, flow_m3_s: f64, mut return_c: f64, mut return_w: f64) -> CentralAir {
    return_c /= flow_m3_s;
    return_w /= flow_m3_s;
    let mass_flow = flow_m3_s * input.standard_air_density_kg_m3;
    let capacity_rate = mass_flow * CP_DRY_AIR;
    let fan_w = UnitFan { flow_m3_s, pressure_rise_pa: design.fan_pressure_pa, total_efficiency: design.fan_efficiency }.power_w();
    let fan_rise_k = fan_w / capacity_rate;
    let target_c = setpoint_c - fan_rise_k;

    let minimum = (input.minimum_outdoor_flow_m3_s / flow_m3_s).clamp(0.0, 1.0);
    let outdoor_c = input.outdoor_temperature_c;
    let recovered_c = match design.heat_recovery_effectiveness {
        Some(effectiveness) if minimum > 0.0 => recovered_temperature_c(effectiveness, input, return_c, return_w, mass_flow * minimum),
        _ => outdoor_c,
    };
    let mix = |fraction: f64, inlet_c: f64| return_c + fraction * (inlet_c - return_c);
    let (mut fraction, mut inlet_c) = (minimum, recovered_c);
    if mix(minimum, recovered_c) > target_c && outdoor_c < return_c {
        if mix(minimum, outdoor_c) <= target_c {
            inlet_c = return_c + (target_c - return_c) / minimum;
        } else {
            inlet_c = outdoor_c;
            let open = match design.economizer {
                None => false,
                Some(AirEconomizerDesign::DifferentialDryBulb) => true,
                Some(AirEconomizerDesign::DifferentialEnthalpy) => moist_air_enthalpy_j_per_kg(outdoor_c, input.outdoor_humidity_ratio) < moist_air_enthalpy_j_per_kg(return_c, return_w),
                Some(AirEconomizerDesign::FixedDryBulb { lockout_c }) => outdoor_c < lockout_c,
            };
            if open {
                fraction = ((return_c - target_c) / (return_c - outdoor_c)).clamp(minimum, 1.0);
            }
        }
    }
    let mixed_c = mix(fraction, inlet_c);
    let mixed_w = return_w + fraction * (input.outdoor_humidity_ratio - return_w);

    let mut out = CentralAir { setpoint_c, mixed_air_temperature_c: mixed_c, outdoor_air_fraction: fraction, heat_recovery_w: fraction * capacity_rate * (inlet_c - outdoor_c), ..CentralAir::default() };
    out.purchases.fan_w = fan_w;
    let mut coil_c = mixed_c;
    let mut coil_w = mixed_w;
    if let Some(coil) = design.heating.filter(|_| target_c > mixed_c) {
        let heated = heat(coil, mixed_c, mixed_w, mass_flow, input.pressure_pa, capacity_rate * (target_c - mixed_c));
        coil_c = heated.outlet_c;
        out.heating_coil_w = heated.heat_w;
        out.purchases.heating_electric_w = heated.electric_w;
        out.purchases.heating_gas_w = heated.gas_w;
    } else if let Some(coil) = design.cooling.filter(|_| target_c < mixed_c) {
        let mut sensible = (capacity_rate * (mixed_c - target_c)).min(coil.capacity_w * coil.sensible_heat_ratio);
        coil_c = mixed_c - sensible / capacity_rate;
        let mut latent=(sensible / coil.sensible_heat_ratio-sensible).min(mixed_w.max(0.0)*mass_flow*latent_heat_vaporization(coil_c));
        out.condensate_kg_s=latent/latent_heat_vaporization(coil_c);
        coil_w=(mixed_w-out.condensate_kg_s/mass_flow).max(0.0);
        if coil_w>humidity_ratio_from_rh(coil_c,1.0,input.pressure_pa) {
            let inlet_h=moist_air_enthalpy_j_per_kg(mixed_c,mixed_w);
            let target_h=inlet_h-(sensible+latent)/mass_flow;
            let mut low=-100.0_f64;let mut high=mixed_c.max(200.0);
            for _ in 0..48 {let middle=(low+high)*0.5;let humidity=mixed_w.min(humidity_ratio_from_rh(middle,1.0,input.pressure_pa));if moist_air_enthalpy_j_per_kg(middle,humidity)<target_h{low=middle;}else{high=middle;}}
            coil_c=high;coil_w=mixed_w.min(humidity_ratio_from_rh(coil_c,1.0,input.pressure_pa));
            let total=(mass_flow*(inlet_h-moist_air_enthalpy_j_per_kg(coil_c,coil_w))).clamp(0.0,coil.capacity_w);
            sensible=(capacity_rate*(mixed_c-coil_c)).clamp(0.0,total);latent=total-sensible;out.condensate_kg_s=mass_flow*(mixed_w-coil_w).max(0.0);
        }
        out.cooling_coil_sensible_w = sensible;
        out.cooling_coil_latent_w=latent;
        out.cooling_coil_total_w = sensible + latent;
        out.purchases.cooling_electric_w = out.cooling_coil_total_w / coil.cop;
    }
    out.supply_temperature_c = coil_c + fan_rise_k;
    out.supply_humidity_ratio = coil_w;
    out
}

/// ⏱️ Cooperative central-air calculation; each advance visits at most one terminal.
#[derive(Clone, Debug, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct AirStepWork {
    cursor: usize,
    supplying: bool,
    flow_m3_s: f64,
    return_c: f64,
    return_w: f64,
    setpoint_c: f64,
    output: CentralAir,
    restoration: Option<AirOutputRestoration>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
struct AirOutputRestoration {
    zones: Vec<AirZoneSupply>,
}

impl AirStepWork {
    pub(super) fn retained_signature(&self)->u64 {self.cursor as u64 ^ ((self.supplying as u64)<<63) ^ self.restoration.as_ref().map_or(0,|value|((value.zones.len() as u64)+1)<<32)}
    /// 📥️ Reserves terminal output for an unbounded caller.
    pub fn new(design: &AirSystemDesign, manager: SetpointManagerKind, input: &AirStepInput) -> Option<Self> {
        let grant = semio_framework_value::RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX };
        Self::admit(design, manager, input, grant).ok()?.map(|(work, _)| work)
    }

    /// 📥️ Reserves output only when the caller funds its retained capacity.
    pub fn admit(design: &AirSystemDesign, manager: SetpointManagerKind, input: &AirStepInput, grant: semio_framework_value::RetainedCloneGrant) -> Result<Option<(Self, semio_framework_value::RetainedCloneProgress)>, ()> {
        if design.terminals.len() != input.zones.len() { return Err(()); }
        if !input.standard_air_density_kg_m3.is_finite() || input.standard_air_density_kg_m3 <= 0.0 || !input.outdoor_temperature_c.is_finite() || !input.outdoor_humidity_ratio.is_finite() || input.outdoor_humidity_ratio<0.0 || !input.pressure_pa.is_finite() || input.pressure_pa<=0.0 || !input.minimum_outdoor_flow_m3_s.is_finite() || input.minimum_outdoor_flow_m3_s<0.0 {return Err(());}
        let setpoint_c = match manager {
            SetpointManagerKind::Scheduled => input.scheduled_setpoint_c.ok_or(())?,
            SetpointManagerKind::OutdoorAirReset { low_outdoor_c, high_outdoor_c, low_setpoint_c, high_setpoint_c } => {
                let share = ((input.outdoor_temperature_c - low_outdoor_c) / (high_outdoor_c - low_outdoor_c)).clamp(0.0, 1.0);
                low_setpoint_c + share * (high_setpoint_c - low_setpoint_c)
            }
            SetpointManagerKind::WarmestZone => design.maximum_supply_temperature_c,
            SetpointManagerKind::ColdestZone => design.minimum_supply_temperature_c,
        };
        if !setpoint_c.is_finite() || !design.minimum_supply_temperature_c.is_finite() || !design.maximum_supply_temperature_c.is_finite()
            || design.minimum_supply_temperature_c > design.maximum_supply_temperature_c { return Err(()); }
        let setpoint_c = setpoint_c.clamp(design.minimum_supply_temperature_c, design.maximum_supply_temperature_c);
        let bytes = design.terminals.len().checked_mul(std::mem::size_of::<AirZoneSupply>()).ok_or(())?;
        if grant.maximum_items < 1 || grant.maximum_depth < 1 || grant.maximum_capacity_bytes < bytes { return Ok(None); }
        let mut output = CentralAir::default();
        output.zones.try_reserve_exact(design.terminals.len()).map_err(|_| ())?;
        let capacity = output.zones.capacity().checked_mul(std::mem::size_of::<AirZoneSupply>()).ok_or(())?;
        if capacity > grant.maximum_capacity_bytes { return Err(()); }
        let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: capacity, ..Default::default() };
        Ok(Some((Self { cursor: 0, supplying: false, flow_m3_s: 0.0, return_c: 0.0, return_w: 0.0, setpoint_c, output, restoration: None }, progress)))
    }

    /// 🔄️ Reduces or publishes one terminal and returns true when complete. The design, manager and input must remain unchanged across turns.
    pub fn advance(&mut self, design: &AirSystemDesign, manager: SetpointManagerKind, input: &AirStepInput) -> Result<bool, ()> {
        if self.cursor < design.terminals.len() {
            let terminal = &design.terminals[self.cursor];
            let zone = &input.zones[self.cursor];
            if terminal.zone_id != zone.zone_id || !terminal.supply_flow_m3_s.is_finite() || terminal.supply_flow_m3_s<=0.0 || !zone.temperature_c.is_finite() || !zone.humidity_ratio.is_finite() || zone.humidity_ratio<0.0 || !zone.delivered_w.is_finite() || !zone.conductance_w_k.is_finite() || zone.conductance_w_k<0.0 || zone.heating_setpoint_c.is_some_and(|value|!value.is_finite()) || zone.cooling_setpoint_c.is_some_and(|value|!value.is_finite()) { return Err(()); }
            if self.supplying {
                let mass_flow_kg_s = if input.available && self.flow_m3_s > 0.0 { terminal.supply_flow_m3_s * input.standard_air_density_kg_m3 } else { 0.0 };
                let conductance_w_k = mass_flow_kg_s * CP_DRY_AIR;
                self.output.zones.push(AirZoneSupply { zone_id: zone.zone_id, mass_flow_kg_s, conductance_w_k, source_w: conductance_w_k * self.output.supply_temperature_c });
            } else {
                let flow = terminal.supply_flow_m3_s * f64::from(zone.multiplier.max(1));
                self.flow_m3_s += flow;
                self.return_c += flow * zone.temperature_c;
                self.return_w += flow * zone.humidity_ratio;
                let setpoint = match manager { SetpointManagerKind::WarmestZone => zone.cooling_setpoint_c, SetpointManagerKind::ColdestZone => zone.heating_setpoint_c, _ => None };
                if let Some(setpoint) = setpoint {
                    let load = zone.delivered_w + zone.conductance_w_k * (setpoint - zone.temperature_c);
                    let required = setpoint + load / (terminal.supply_flow_m3_s * input.standard_air_density_kg_m3 * CP_DRY_AIR);
                    match manager {
                        SetpointManagerKind::WarmestZone if load < 0.0 => self.setpoint_c = self.setpoint_c.min(required).max(design.minimum_supply_temperature_c),
                        SetpointManagerKind::ColdestZone if load > 0.0 => self.setpoint_c = self.setpoint_c.max(required).min(design.maximum_supply_temperature_c),
                        _ => {}
                    }
                }
            }
            self.cursor += 1;
            return Ok(false);
        }
        if !self.supplying {
            let mut output = if input.available && self.flow_m3_s > 0.0 {
                central_air_at_flow(design, input, self.setpoint_c, self.flow_m3_s, self.return_c, self.return_w)
            } else {
                CentralAir { setpoint_c: self.setpoint_c, ..CentralAir::default() }
            };
            output.zones = std::mem::take(&mut self.output.zones);
            self.output = output;
            self.cursor = 0;
            self.supplying = true;
            return Ok(false);
        }
        Ok(true)
    }

    /// ⏱️ Advances one funded terminal or scalar step.
    pub fn advance_funded(&mut self, design: &AirSystemDesign, manager: SetpointManagerKind, input: &AirStepInput, grant: semio_framework_value::RetainedCloneGrant) -> Result<(bool, semio_framework_value::RetainedCloneProgress), ()> {
        let publishing = self.supplying && self.cursor < design.terminals.len();
        if self.restoration.is_some() || (publishing && self.output.zones.capacity() < design.terminals.len()) {
            return self.restore_output(design.terminals.len(), grant);
        }
        let copy = if publishing { std::mem::size_of::<AirZoneSupply>() } else { 0 };
        if grant.maximum_items < 1 || grant.maximum_depth < 1 || grant.maximum_copy_bytes < copy { return Ok((false, Default::default())); }
        let done = self.advance(design, manager, input)?;
        Ok((done, semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
    }

    fn restore_output(&mut self, count: usize, grant: semio_framework_value::RetainedCloneGrant) -> Result<(bool, semio_framework_value::RetainedCloneProgress), ()> {
        use semio_framework_value::RetainedCloneProgress;
        if grant.maximum_items < 1 || grant.maximum_depth < 1 { return Ok((false, Default::default())); }
        if self.output.zones.len() > count { return Err(()); }
        if self.restoration.is_none() {
            let bytes = count.checked_mul(std::mem::size_of::<AirZoneSupply>()).ok_or(())?;
            if grant.maximum_capacity_bytes < bytes { return Ok((false, Default::default())); }
        }
        let restoration = self.restoration.get_or_insert_with(|| AirOutputRestoration { zones: Vec::new() });
        if restoration.zones.len() > self.output.zones.len() { return Err(()); }
        if restoration.zones.capacity() < count {
            if restoration.zones.pop().is_some() {
                return Ok((false, RetainedCloneProgress { copied_items: 1, ..Default::default() }));
            }
            let old = restoration.zones.capacity().checked_mul(std::mem::size_of::<AirZoneSupply>()).ok_or(())?;
            if old > 0 {
                if grant.maximum_release_bytes < old { return Ok((false, Default::default())); }
                restoration.zones = Vec::new();
                return Ok((false, RetainedCloneProgress { copied_items: 1, released_bytes: old, ..Default::default() }));
            }
            let bytes = count.checked_mul(std::mem::size_of::<AirZoneSupply>()).ok_or(())?;
            if grant.maximum_capacity_bytes < bytes { return Ok((false, Default::default())); }
            restoration.zones.try_reserve_exact(count).map_err(|_| ())?;
            let capacity = restoration.zones.capacity().checked_mul(std::mem::size_of::<AirZoneSupply>()).ok_or(())?;
            if capacity > grant.maximum_capacity_bytes { return Err(()); }
            return Ok((false, RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: capacity, ..Default::default() }));
        }
        if let Some(zone) = self.output.zones.get(restoration.zones.len()) {
            let bytes = std::mem::size_of::<AirZoneSupply>();
            if grant.maximum_copy_bytes < bytes { return Ok((false, Default::default())); }
            restoration.zones.push(*zone);
            return Ok((false, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }));
        }
        let old = self.output.zones.capacity().checked_mul(std::mem::size_of::<AirZoneSupply>()).ok_or(())?;
        if grant.maximum_release_bytes < old { return Ok((false, Default::default())); }
        self.output.zones = std::mem::take(&mut restoration.zones);
        self.restoration = None;
        Ok((false, RetainedCloneProgress { copied_items: 1, released_bytes: old, ..Default::default() }))
    }

    /// 🧹️ Retires one output terminal or its funded backing per turn.
    pub fn close_demand(&self)->semio_framework_value::RetirementDemand {
        let release_bytes=if let Some(restoration)=&self.restoration {if restoration.zones.is_empty(){restoration.zones.capacity().saturating_mul(std::mem::size_of::<AirZoneSupply>())}else{0}}else if self.output.zones.is_empty(){self.output.zones.capacity().saturating_mul(std::mem::size_of::<AirZoneSupply>())}else{0};
        semio_framework_value::RetirementDemand{release_bytes,depth:1,..Default::default()}
    }

    /// 🧹️ Retires one output terminal or its funded backing per turn.
    pub fn close_funded(&mut self, grant: semio_framework_value::RetainedCloneGrant) -> (bool, semio_framework_value::RetainedCloneProgress) {
        if grant.maximum_items < 1 || grant.maximum_depth < 1 { return (false, Default::default()); }
        if let Some(restoration) = &mut self.restoration {
            if restoration.zones.pop().is_some() {
                return (false, semio_framework_value::RetainedCloneProgress { copied_items: 1, ..Default::default() });
            }
            let bytes = restoration.zones.capacity().saturating_mul(std::mem::size_of::<AirZoneSupply>());
            if grant.maximum_release_bytes < bytes { return (false, Default::default()); }
            self.restoration = None;
            return (false, semio_framework_value::RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() });
        }
        if self.output.zones.pop().is_some() {
            return (false, semio_framework_value::RetainedCloneProgress { copied_items: 1, ..Default::default() });
        }
        let bytes = self.output.zones.capacity().saturating_mul(std::mem::size_of::<AirZoneSupply>());
        if grant.maximum_release_bytes < bytes { return (false, Default::default()); }
        self.output.zones = Vec::new();
        (true, semio_framework_value::RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() })
    }

    /// 📤️ Takes the completed result.
    pub fn finish(self) -> CentralAir { self.output }
}

// #endregion 🔖️Step

// #region 🔖️Terminal
struct Heated {
    outlet_c: f64,
    heat_w: f64,
    electric_w: f64,
    gas_w: f64,
}

fn heat(coil: AirHeatingCoilDesign, inlet_c: f64, humidity_ratio: f64, mass_flow_kg_s: f64, pressure_pa: f64, load_w: f64) -> Heated {
    let AirHeatingCoilDesign { source, efficiency, capacity_w } = coil;
    let rated = match source {
        HeatSourceKind::NaturalGas => HeatingCoil::Gas { capacity_w, efficiency },
        HeatSourceKind::Electricity | HeatSourceKind::HeatPump => HeatingCoil::Electric { capacity_w, efficiency },
    };
    let output = heating_coil_output_w(&rated, &CoilAirState { temperature_c: inlet_c, humidity_ratio, mass_flow_kg_s, pressure_pa }, load_w);
    Heated { outlet_c: output.outlet.temperature_c, heat_w: output.total_heating_w, electric_w: output.electric_power_w, gas_w: output.gas_consumption_w }
}

/// 🔥️ Terminal reheat against the heat one zone instance still needs after its supply air; returns the heat delivered
/// and what it bought, before the zone multiplier.
pub fn terminal_reheat(terminal: &AirTerminalDesign, supply: &AirZoneSupply, supply_temperature_c: f64, pressure_pa: f64, remaining_heating_w: f64) -> (f64, AirPurchases) {
    let Some(coil) = terminal.reheat else { return (0.0, AirPurchases::default()) };
    let heated = heat(coil, supply_temperature_c, 0.0, supply.mass_flow_kg_s, pressure_pa, remaining_heating_w);
    (heated.heat_w, AirPurchases { heating_electric_w: heated.electric_w, heating_gas_w: heated.gas_w, ..AirPurchases::default() })
}
// #endregion 🔖️Terminal

// #region 🔖️Coverage
/// 📋️ The rows that replace `air_loops`, `outdoor_air_systems` and `setpoint_managers` and add `air_system_designs`.
pub const AIR_COVERAGE: &[CollectionCoverage] = &[
    CollectionCoverage { collection: "air_loops", level: CoverageLevel::Approximated, honoured: &[], approximated: &["design_supply_air_flow_m3_s", "terminal_zone_ids"], ignored: &["supply_node_id", "return_node_id"] },
    CollectionCoverage { collection: "outdoor_air_systems", level: CoverageLevel::Approximated, honoured: &[], approximated: &["air_loop_id", "min_oa_flow_m3_s", "economizer_enabled"], ignored: &[] },
    CollectionCoverage { collection: "setpoint_managers", level: CoverageLevel::Approximated, honoured: &[], approximated: &["kind", "schedule_id"], ignored: &[] },
    CollectionCoverage {
        collection: "air_system_designs",
        level: CoverageLevel::Approximated,
        honoured: &["air_loop_id", "availability_schedule_id", "setpoint_manager_id", "minimum_supply_temperature_c", "maximum_supply_temperature_c", "fan_pressure_pa", "fan_efficiency", "heating", "economizer", "terminals"],
        approximated: &["cooling", "heat_recovery_effectiveness"],
        ignored: &[],
    },
];

/// 🌐️ English and German text of every code of this module. There is no default language.
pub const AIR_TEXTS: &[(&str, &str, &str)] = &[
    ("air-loop", "The air loop has no system design and is ignored.", "Der Luftkreislauf hat keine Anlagenauslegung und wird ignoriert."),
    ("air-loop-invalid", "The air system design is invalid; the air loop is ignored.", "Die Anlagenauslegung ist ungültig; der Luftkreislauf wird ignoriert."),
    ("outdoor-air-system", "The outdoor air system belongs to no simulated air loop and is ignored.", "Das Außenluftsystem gehört zu keinem simulierten Luftkreislauf und wird ignoriert."),
    ("setpoint-manager", "The setpoint manager controls no simulated air loop and is ignored.", "Der Sollwertregler steuert keinen simulierten Luftkreislauf und wird ignoriert."),
    (
        "air-loop-sensible",
        "Air systems use constant-volume supply and previous-step return conditions; ducts, plenums and relief fans are not modelled.",
        "Lüftungsanlagen verwenden konstanten Volumenstrom und Abluftzustände des vorigen Zeitschritts; Kanäle, Plenen und Fortluftventilatoren werden nicht abgebildet.",
    ),
    ("air-loop-cooling-constant", "The cooling coil keeps its rated capacity, COP and sensible heat ratio in all conditions.", "Das Kühlregister behält Nennleistung, COP und sensiblen Wärmeanteil unter allen Bedingungen."),
    ("air-loop-heat-recovery", "Heat recovery is sensible only, without frost control or drive power.", "Die Wärmerückgewinnung ist nur sensibel, ohne Frostschutz und Antriebsleistung."),
    ("air-design-loop", "The design names no existing air loop.", "Die Auslegung nennt keinen vorhandenen Luftkreislauf."),
    ("air-design-availability", "The design needs an existing availability schedule.", "Die Auslegung braucht einen vorhandenen Verfügbarkeitszeitplan."),
    ("air-design-setpoint-manager", "The design needs an existing setpoint manager; a scheduled one needs a schedule.", "Die Auslegung braucht einen vorhandenen Sollwertregler; ein zeitplangeführter braucht einen Zeitplan."),
    ("air-design-temperature-limits", "The minimum supply temperature must not exceed the maximum.", "Die minimale Zulufttemperatur darf die maximale nicht überschreiten."),
    ("air-design-fan", "Fan pressure must not be negative and fan efficiency must lie above 0 and at most 1.", "Der Ventilatordruck darf nicht negativ sein, und der Wirkungsgrad muss über 0 und höchstens 1 liegen."),
    ("air-design-coil", "A coil has an impossible capacity, efficiency, COP or sensible heat ratio.", "Ein Register hat eine unmögliche Leistung, Effizienz, COP oder einen unmöglichen sensiblen Wärmeanteil."),
    ("air-design-terminals", "Each terminal zone of the air loop needs exactly one terminal with a positive flow.", "Jede Endzone des Luftkreislaufs braucht genau einen Auslass mit positivem Volumenstrom."),
    ("air-design-flow", "The terminal flows times the zone multipliers must add up to the loop's design supply flow.", "Die Auslassvolumenströme mal Zonenmultiplikatoren müssen den Auslegungsvolumenstrom des Kreislaufs ergeben."),
    ("air-design-outdoor-air", "A loop takes at most one outdoor air system, with a minimum flow between zero and the supply flow.", "Ein Kreislauf hat höchstens ein Außenluftsystem mit einem Mindestvolumenstrom zwischen null und dem Zuluftstrom."),
    ("air-design-economizer", "An economizer control is required exactly when the outdoor air system enables the economizer.", "Eine Economizer-Regelung ist genau dann nötig, wenn das Außenluftsystem den Economizer aktiviert."),
    ("air-design-heat-recovery", "Heat recovery needs an outdoor air system and an effectiveness above 0 and at most 0.95.", "Die Wärmerückgewinnung braucht ein Außenluftsystem und einen Wirkungsgrad über 0 und höchstens 0,95."),
];

/// 🌐️ The text of a code in `en` or `de`.
pub fn air_text(code: &str, language: &str) -> Option<&'static str> {
    let (_, english, german) = AIR_TEXTS.iter().find(|(candidate, _, _)| *candidate == code)?;
    match language {
        "en" => Some(english),
        "de" => Some(german),
        _ => None,
    }
}

/// 🔎️ The air system content of `model` a run with `designs` ignores or approximates. A loop takes its first design.
pub fn air_findings(model: &Model, designs: &[AirSystemDesign]) -> Vec<CoverageFinding> {
    let design_of = |loop_id: EntityId| designs.iter().find(|design| design.air_loop_id == loop_id);
    let simulated: Vec<&AirSystemDesign> = model.air_loops.iter().filter_map(|air_loop| design_of(air_loop.id)).filter(|design| design.validate(model).is_ok()).collect();
    let names = |keep: &dyn Fn(EntityId) -> bool| -> Vec<String> { model.air_loops.iter().filter(|air_loop| keep(air_loop.id)).map(|air_loop| air_loop.name.clone()).collect() };
    let runs = |loop_id: EntityId| simulated.iter().any(|design| design.air_loop_id == loop_id);
    let of_loops = |keep: &dyn Fn(&AirSystemDesign) -> bool| names(&|loop_id| simulated.iter().any(|design| design.air_loop_id == loop_id && keep(design)));
    let rows: [(&str, &str, CoverageLevel, Vec<String>); 7] = [
        ("air-loop", "air_loops", CoverageLevel::Ignored, names(&|loop_id| design_of(loop_id).is_none())),
        ("air-loop-invalid", "air_loops", CoverageLevel::Ignored, names(&|loop_id| design_of(loop_id).is_some() && !runs(loop_id))),
        ("outdoor-air-system", "outdoor_air_systems", CoverageLevel::Ignored, model.outdoor_air_systems.iter().filter(|system| !runs(system.air_loop_id)).map(|system| format!("#{}", system.id.0)).collect()),
        ("setpoint-manager", "setpoint_managers", CoverageLevel::Ignored, model.setpoint_managers.iter().filter(|manager| !simulated.iter().any(|design| design.setpoint_manager_id == manager.id)).map(|manager| manager.name.clone()).collect()),
        ("air-loop-sensible", "air_loops", CoverageLevel::Approximated, names(&runs)),
        ("air-loop-cooling-constant", "air_system_designs", CoverageLevel::Approximated, of_loops(&|design| design.cooling.is_some())),
        ("air-loop-heat-recovery", "air_system_designs", CoverageLevel::Approximated, of_loops(&|design| design.heat_recovery_effectiveness.is_some())),
    ];
    rows.into_iter().filter(|row| !row.3.is_empty()).map(|(code, collection, level, entities)| CoverageFinding { code: code.to_owned(), collection: collection.to_owned(), level, entities }).collect()
}
// #endregion 🔖️Coverage

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
