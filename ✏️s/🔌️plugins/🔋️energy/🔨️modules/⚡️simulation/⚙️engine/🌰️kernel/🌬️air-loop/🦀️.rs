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
use crate::heat_recovery::{heat_recovery_exchange_w, HeatExchangerType, HeatRecoveryUnit, HxAirstream};
use crate::model::{AirEconomizerDesign, AirHeatingCoilDesign, AirSystemDesign, AirTerminalDesign, EntityId, HeatSourceKind, Model, SetpointManagerKind};
use crate::props::moist_air_enthalpy_j_per_kg;
use crate::results::ledger::{Carrier, EndUse, Ledger};
use crate::units::{CP_DRY_AIR, RHO_AIR_REF};
use crate::zone_hvac::UnitFan;
use serde::{Deserialize, Serialize};

// #region 🔖️Step
/// 🏠️ One terminal zone as the previous step left it. `delivered_w` is the signed heat this system gave the zone,
/// `conductance_w_k` the zone's last known `required / (setpoint - free temperature)` without the supply air, zero
/// while unknown.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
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
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AirStepInput {
    pub available: bool,
    pub outdoor_temperature_c: f64,
    pub outdoor_humidity_ratio: f64,
    pub pressure_pa: f64,
    pub scheduled_setpoint_c: Option<f64>,
    pub minimum_outdoor_flow_m3_s: f64,
    pub zones: Vec<AirZoneState>,
}

/// 🧾️ Mean powers bought by the system or by one terminal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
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
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AirZoneSupply {
    pub zone_id: EntityId,
    pub mass_flow_kg_s: f64,
    pub conductance_w_k: f64,
    pub source_w: f64,
}

/// 📤️ The central system over one step.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CentralAir {
    pub setpoint_c: f64,
    pub supply_temperature_c: f64,
    pub mixed_air_temperature_c: f64,
    pub outdoor_air_fraction: f64,
    pub heat_recovery_w: f64,
    pub heating_coil_w: f64,
    pub cooling_coil_total_w: f64,
    pub cooling_coil_sensible_w: f64,
    pub purchases: AirPurchases,
    pub zones: Vec<AirZoneSupply>,
}

/// 🎯️ The supply temperature the setpoint manager asks for.
fn supply_setpoint_c(design: &AirSystemDesign, kind: SetpointManagerKind, input: &AirStepInput) -> Option<f64> {
    let (low, high) = (design.minimum_supply_temperature_c, design.maximum_supply_temperature_c);
    let needed = |warmest: bool| {
        design.terminals.iter().zip(&input.zones).filter_map(move |(terminal, zone)| {
            let setpoint = if warmest { zone.cooling_setpoint_c } else { zone.heating_setpoint_c }?;
            let load = zone.delivered_w + zone.conductance_w_k * (setpoint - zone.temperature_c);
            let wanted = if warmest { load < 0.0 } else { load > 0.0 };
            wanted.then(|| setpoint + load / (terminal.supply_flow_m3_s * RHO_AIR_REF * CP_DRY_AIR))
        })
    };
    match kind {
        SetpointManagerKind::Scheduled => input.scheduled_setpoint_c,
        SetpointManagerKind::OutdoorAirReset { low_outdoor_c, high_outdoor_c, low_setpoint_c, high_setpoint_c } => {
            let share = ((input.outdoor_temperature_c - low_outdoor_c) / (high_outdoor_c - low_outdoor_c)).clamp(0.0, 1.0);
            Some(low_setpoint_c + share * (high_setpoint_c - low_setpoint_c))
        }
        SetpointManagerKind::WarmestZone => Some(needed(true).fold(high, f64::min).max(low)),
        SetpointManagerKind::ColdestZone => Some(needed(false).fold(low, f64::max).min(high)),
    }
}

/// ♻️ Outdoor air temperature behind the exchanger with balanced relief flow.
fn recovered_temperature_c(effectiveness: f64, input: &AirStepInput, return_c: f64, return_w: f64, mass_flow_kg_s: f64) -> f64 {
    let unit = HeatRecoveryUnit { hx_type: HeatExchangerType::CounterFlow, sensible_effectiveness: effectiveness, latent_effectiveness: 0.0, frost_control_temp_c: f64::MIN, defrost_power_w: 0.0 };
    let outdoor = HxAirstream { temperature_c: input.outdoor_temperature_c, humidity_ratio: input.outdoor_humidity_ratio, mass_flow_kg_s, pressure_pa: input.pressure_pa };
    let relief = HxAirstream { temperature_c: return_c, humidity_ratio: return_w, mass_flow_kg_s, pressure_pa: input.pressure_pa };
    heat_recovery_exchange_w(&unit, &outdoor, &relief).supply_out.temperature_c
}

/// 🌬️ One step of the supply side: setpoint, heat recovery and economizer, coils and fan. `None` when the input does
/// not fit the design or a scheduled setpoint is missing.
pub fn central_air_step(design: &AirSystemDesign, manager: SetpointManagerKind, input: &AirStepInput) -> Option<CentralAir> {
    if design.terminals.len() != input.zones.len() || design.terminals.iter().zip(&input.zones).any(|(terminal, zone)| terminal.zone_id != zone.zone_id) {
        return None;
    }
    let setpoint_c = supply_setpoint_c(design, manager, input)?;
    let (mut flow_m3_s, mut return_c, mut return_w) = (0.0, 0.0, 0.0);
    for (terminal, zone) in design.terminals.iter().zip(&input.zones) {
        let flow = terminal.supply_flow_m3_s * f64::from(zone.multiplier.max(1));
        flow_m3_s += flow;
        return_c += flow * zone.temperature_c;
        return_w += flow * zone.humidity_ratio;
    }
    if !input.available || flow_m3_s <= 0.0 {
        let zones = input.zones.iter().map(|zone| AirZoneSupply { zone_id: zone.zone_id, mass_flow_kg_s: 0.0, conductance_w_k: 0.0, source_w: 0.0 }).collect();
        return Some(CentralAir { setpoint_c, zones, ..CentralAir::default() });
    }
    let mut out = central_air_at_flow(design, input, setpoint_c, flow_m3_s, return_c, return_w);
    out.zones = design
        .terminals
        .iter()
        .map(|terminal| {
            let mass_flow_kg_s = terminal.supply_flow_m3_s * RHO_AIR_REF;
            let conductance_w_k = mass_flow_kg_s * CP_DRY_AIR;
            AirZoneSupply { zone_id: terminal.zone_id, mass_flow_kg_s, conductance_w_k, source_w: conductance_w_k * out.supply_temperature_c }
        })
        .collect();
    Some(out)
}
fn central_air_at_flow(design: &AirSystemDesign, input: &AirStepInput, setpoint_c: f64, flow_m3_s: f64, mut return_c: f64, mut return_w: f64) -> CentralAir {
    return_c /= flow_m3_s;
    return_w /= flow_m3_s;
    let mass_flow = flow_m3_s * RHO_AIR_REF;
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

    let mut out = CentralAir { setpoint_c, mixed_air_temperature_c: mixed_c, outdoor_air_fraction: fraction, heat_recovery_w: fraction * capacity_rate * (inlet_c - outdoor_c), ..CentralAir::default() };
    out.purchases.fan_w = fan_w;
    let mut coil_c = mixed_c;
    if let Some(coil) = design.heating.filter(|_| target_c > mixed_c) {
        let heated = heat(coil, mixed_c, return_w, mass_flow, input.pressure_pa, capacity_rate * (target_c - mixed_c));
        coil_c = heated.outlet_c;
        out.heating_coil_w = heated.heat_w;
        out.purchases.heating_electric_w = heated.electric_w;
        out.purchases.heating_gas_w = heated.gas_w;
    } else if let Some(coil) = design.cooling.filter(|_| target_c < mixed_c) {
        let sensible = (capacity_rate * (mixed_c - target_c)).min(coil.capacity_w * coil.sensible_heat_ratio);
        coil_c = mixed_c - sensible / capacity_rate;
        out.cooling_coil_sensible_w = sensible;
        out.cooling_coil_total_w = sensible / coil.sensible_heat_ratio;
        out.purchases.cooling_electric_w = out.cooling_coil_total_w / coil.cop;
    }
    out.supply_temperature_c = coil_c + fan_rise_k;
    out
}

/// ⏱️ Cooperative central-air calculation; each advance visits at most one terminal.
pub struct AirStepWork {
    cursor: usize,
    supplying: bool,
    flow_m3_s: f64,
    return_c: f64,
    return_w: f64,
    setpoint_c: f64,
    output: CentralAir,
}

impl AirStepWork {
    /// 📥️ Reserves terminal output before stepping. A caller retaining this work must account for its capacity.
    pub fn new(design: &AirSystemDesign, manager: SetpointManagerKind, input: &AirStepInput) -> Option<Self> {
        if design.terminals.len() != input.zones.len() { return None; }
        let setpoint_c = match manager {
            SetpointManagerKind::Scheduled => input.scheduled_setpoint_c?,
            SetpointManagerKind::OutdoorAirReset { low_outdoor_c, high_outdoor_c, low_setpoint_c, high_setpoint_c } => {
                let share = ((input.outdoor_temperature_c - low_outdoor_c) / (high_outdoor_c - low_outdoor_c)).clamp(0.0, 1.0);
                low_setpoint_c + share * (high_setpoint_c - low_setpoint_c)
            }
            SetpointManagerKind::WarmestZone => design.maximum_supply_temperature_c,
            SetpointManagerKind::ColdestZone => design.minimum_supply_temperature_c,
        };
        let mut output = CentralAir::default();
        output.zones.try_reserve_exact(design.terminals.len()).ok()?;
        Some(Self { cursor: 0, supplying: false, flow_m3_s: 0.0, return_c: 0.0, return_w: 0.0, setpoint_c, output })
    }

    /// 🔄️ Reduces or publishes one terminal and returns true when complete. The design, manager and input must remain unchanged across turns.
    pub fn advance(&mut self, design: &AirSystemDesign, manager: SetpointManagerKind, input: &AirStepInput) -> Result<bool, ()> {
        if self.cursor < design.terminals.len() {
            let terminal = &design.terminals[self.cursor];
            let zone = &input.zones[self.cursor];
            if terminal.zone_id != zone.zone_id { return Err(()); }
            if self.supplying {
                let mass_flow_kg_s = if input.available && self.flow_m3_s > 0.0 { terminal.supply_flow_m3_s * RHO_AIR_REF } else { 0.0 };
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
                    let required = setpoint + load / (terminal.supply_flow_m3_s * RHO_AIR_REF * CP_DRY_AIR);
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
    CollectionCoverage { collection: "air_loops", level: CoverageLevel::Approximated, honoured: &["design_supply_air_flow_m3_s", "terminal_zone_ids"], approximated: &[], ignored: &["supply_node_id", "return_node_id"] },
    CollectionCoverage { collection: "outdoor_air_systems", level: CoverageLevel::Honoured, honoured: &["air_loop_id", "min_oa_flow_m3_s", "economizer_enabled"], approximated: &[], ignored: &[] },
    CollectionCoverage { collection: "setpoint_managers", level: CoverageLevel::Approximated, honoured: &["kind", "schedule_id"], approximated: &[], ignored: &[] },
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
        "Air loops are solved for sensible heat with return air of the previous step; supply air does not change zone humidity, and ducts, return plenums and relief fans are not modelled.",
        "Luftkreisläufe werden sensibel mit der Abluft des vorigen Zeitschritts gerechnet; die Zuluft ändert die Zonenfeuchte nicht, und Kanäle, Abluftplenen und Fortluftventilatoren werden nicht abgebildet.",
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
