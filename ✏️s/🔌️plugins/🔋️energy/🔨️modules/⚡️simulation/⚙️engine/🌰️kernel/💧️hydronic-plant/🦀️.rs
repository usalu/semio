//! 💧️ One hydronic loop over one hour: sequential equipment dispatch, variable-speed pump and the energy to book;
//! the zone coil side of the connection; coverage rows and findings in English and German.
//!
//! 🔗️ EnergyPlus Engineering Reference: "Plant/Condenser Loop Load Distribution" (sequential), "Boilers",
//! "Electric Chiller Model Based on Condenser Entering Temperature", "Electric Input to Output Ratio (EIR) Plant
//! Loop Heat Pumps" and "Pumps" (variable speed).

use crate::coverage::{CollectionCoverage, CoverageFinding, CoverageLevel};
use crate::curves::PerformanceCurve;
use crate::model::{BoilerFuel, CompressionRating, EntityId, LoopPump, PlantConnection, PlantEquipment, PlantEquipmentDesign, PlantLoopConfig, PlantLoopType, ZoneEquipmentAssignment};
use crate::plant::{PlantStream, Pump};
use crate::props::water_cp_j_per_kg_k;
use crate::results::ledger::{Carrier, EndUse};
use crate::zone_hvac::{DxCooler, Heater, ZoneEquipment, ZoneEquipmentOutput};
use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};
use serde::{Deserialize, Serialize};

// #region 🔖️Step
/// 📤️ What one unit delivered and drew in the hour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitLoad {
    pub equipment_id: EntityId,
    pub load_w: f64,
    pub part_load_ratio: f64,
    pub input_w: f64,
    pub carrier: Carrier,
}

/// 📤️ Mean powers of one loop over one hour; loads are magnitudes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LoopOutput {
    pub served_w: f64,
    pub unmet_w: f64,
    pub mass_flow_kg_s: f64,
    pub pump_w: f64,
    pub units: Vec<UnitLoad>,
}

impl LoopOutput {
    /// 🧾️ Everything the loop bought, ready for [`crate::results::ledger::Ledger::book`].
    pub fn purchases(&self, loop_type: PlantLoopType) -> impl Iterator<Item = (Carrier, EndUse, f64)> + '_ {
        let end_use = if loop_type == PlantLoopType::Cooling { EndUse::Cooling } else { EndUse::Heating };
        std::iter::once((Carrier::Electricity, EndUse::Pumps, self.pump_w)).chain(self.units.iter().map(move |unit| (unit.carrier, end_use, unit.input_w)))
    }
}

/// 🏭️ A loop whose configuration, pump and equipment are complete and admissible.
#[derive(Clone, Debug)]
pub struct LoopPlant<'a> {
    pub config: &'a PlantLoopConfig,
    pub pump: &'a LoopPump,
    pub equipment: Vec<&'a PlantEquipment>,
}

fn fraction(value: f64) -> bool {
    (0.0..=1.0).contains(&value)
}

fn loop_fits(config: &PlantLoopConfig) -> bool {
    let delta_k = config.supply_temperature_c - config.return_temperature_c;
    config.design_flow_kg_s > 0.0 && match config.loop_type {
        PlantLoopType::Heating => delta_k > 0.0,
        PlantLoopType::Cooling => delta_k < 0.0,
        PlantLoopType::Condenser => false,
    }
}

fn pump_fits(pump: &LoopPump) -> bool {
    pump.head_pa > 0.0 && (0.1..=1.0).contains(&pump.total_efficiency) && pump.part_load_curve.iter().all(|c| c.is_finite()) && pump.part_load_curve.iter().any(|c| *c != 0.0)
}

fn design_fits(design: &PlantEquipmentDesign) -> bool {
    match design {
        PlantEquipmentDesign::Boiler { nominal_capacity_w, nominal_efficiency, min_part_load_ratio, efficiency_curve, .. } => {
            *nominal_capacity_w > 0.0 && *nominal_efficiency > 0.0 && *nominal_efficiency <= 1.1 && fraction(*min_part_load_ratio) && efficiency_curve.iter().all(|c| c.is_finite()) && efficiency_curve.iter().any(|c| *c != 0.0)
        }
        PlantEquipmentDesign::Chiller { rating } | PlantEquipmentDesign::HeatPump { rating } => {
            rating.reference_capacity_w > 0.0
                && rating.reference_cop > 0.0
                && fraction(rating.min_part_load_ratio)
                && fraction(rating.min_unload_ratio)
                && rating.min_part_load_ratio <= rating.min_unload_ratio
                && rating.source_temperature_min_c < rating.source_temperature_max_c
                && rating.capacity_curve.iter().chain(&rating.eir_temperature_curve).chain(&rating.eir_part_load_curve).all(|c| c.is_finite())
                && rating.capacity_curve.iter().any(|c| *c != 0.0)
                && rating.eir_temperature_curve.iter().any(|c| *c != 0.0)
                && rating.eir_part_load_curve.iter().any(|c| *c != 0.0)
        }
    }
}

fn serves(design: &PlantEquipmentDesign, loop_type: PlantLoopType) -> bool {
    match design {
        PlantEquipmentDesign::Boiler { .. } | PlantEquipmentDesign::HeatPump { .. } => loop_type == PlantLoopType::Heating,
        PlantEquipmentDesign::Chiller { .. } => loop_type == PlantLoopType::Cooling,
    }
}

fn surface(coefficients: [f64; 6], leaving_c: f64, source_c: f64) -> f64 {
    PerformanceCurve::Biquadratic { coeffs: coefficients }.evaluate_2d(leaving_c, source_c)
}

fn source_c(rating: &CompressionRating, outdoor_c: f64) -> f64 {
    outdoor_c.clamp(rating.source_temperature_min_c, rating.source_temperature_max_c)
}

fn available_w(design: &PlantEquipmentDesign, leaving_c: f64, outdoor_c: f64) -> f64 {
    match design {
        PlantEquipmentDesign::Boiler { nominal_capacity_w, .. } => *nominal_capacity_w,
        PlantEquipmentDesign::Chiller { rating } | PlantEquipmentDesign::HeatPump { rating } => (rating.reference_capacity_w * surface(rating.capacity_curve, leaving_c, source_c(rating, outdoor_c))).max(0.0),
    }
}

/// 🔌️ Part-load ratio, purchased power and carrier of one unit meeting `load_w` of its `available_w`.
fn draw_unit(design: &PlantEquipmentDesign, load_w: f64, available_w: f64, leaving_c: f64, outdoor_c: f64) -> (f64, f64, Carrier) {
    let part_load = load_w / available_w;
    match design {
        PlantEquipmentDesign::Boiler { fuel, nominal_efficiency, min_part_load_ratio, efficiency_curve, .. } => {
            let efficiency = nominal_efficiency * PerformanceCurve::Cubic { coeffs: *efficiency_curve }.evaluate(part_load.max(*min_part_load_ratio));
            let carrier = match fuel {
                BoilerFuel::NaturalGas => Carrier::NaturalGas,
                BoilerFuel::Electricity => Carrier::Electricity,
                BoilerFuel::OtherFuel => Carrier::OtherFuel,
            };
            (part_load, if efficiency > 0.0 { load_w / efficiency } else { 0.0 }, carrier)
        }
        PlantEquipmentDesign::Chiller { rating } | PlantEquipmentDesign::HeatPump { rating } => {
            let cycling = if part_load < rating.min_part_load_ratio { part_load / rating.min_part_load_ratio } else { 1.0 };
            let eir_part_load = PerformanceCurve::Quadratic { coeffs: rating.eir_part_load_curve }.evaluate(part_load.max(rating.min_unload_ratio));
            let eir_temperature = surface(rating.eir_temperature_curve, leaving_c, source_c(rating, outdoor_c));
            (part_load, (available_w / rating.reference_cop * eir_temperature * eir_part_load * cycling).max(0.0), Carrier::Electricity)
        }
    }
}

impl<'a> LoopPlant<'a> {
    /// 🔎️ The loop with its pump and equipment, or `None` if anything is missing or inadmissible.
    pub fn resolve(config: &'a PlantLoopConfig, pumps: &'a [LoopPump], equipment: &'a [PlantEquipment]) -> Option<Self> {
        let pump = pumps.iter().find(|pump| pump.loop_id == config.id).filter(|pump| pump_fits(pump))?;
        let units: Vec<&PlantEquipment> = config.equipment_ids.iter().map(|id| equipment.iter().find(|unit| unit.id == *id && design_fits(&unit.design) && serves(&unit.design, config.loop_type))).collect::<Option<_>>()?;
        (loop_fits(config) && !units.is_empty()).then_some(Self { config, pump, equipment: units })
    }

    fn heat_capacity_j_per_kg(&self) -> f64 {
        water_cp_j_per_kg_k(self.config.supply_temperature_c) * (self.config.supply_temperature_c - self.config.return_temperature_c).abs()
    }

    /// 📏️ The largest load the loop can carry: design flow at design temperature difference, or the equipment.
    pub fn capacity_w(&self, outdoor_c: f64) -> f64 {
        let equipment: f64 = self.equipment.iter().map(|unit| available_w(&unit.design, self.config.supply_temperature_c, outdoor_c)).sum();
        equipment.min(self.config.design_flow_kg_s * self.heat_capacity_j_per_kg())
    }

    /// 🔄️ Meets `load_w` (a magnitude) with the equipment in list order and runs the pump for the flow it needs.
    pub fn step(&self, load_w: f64, outdoor_c: f64) -> LoopOutput {
        let load_w = load_w.max(0.0);
        let leaving_c = self.config.supply_temperature_c;
        let mut remaining_w = load_w.min(self.capacity_w(outdoor_c));
        let mut output = LoopOutput::default();
        for unit in &self.equipment {
            let available = available_w(&unit.design, leaving_c, outdoor_c);
            let share_w = remaining_w.min(available);
            if share_w <= 0.0 {
                continue;
            }
            let (part_load_ratio, input_w, carrier) = draw_unit(&unit.design, share_w, available, leaving_c, outdoor_c);
            remaining_w -= share_w;
            output.served_w += share_w;
            output.units.push(UnitLoad { equipment_id: unit.id, load_w: share_w, part_load_ratio, input_w, carrier });
        }
        output.unmet_w = load_w - output.served_w;
        if output.served_w > 0.0 {
            output.mass_flow_kg_s = output.served_w / self.heat_capacity_j_per_kg();
            let design_flow = self.config.design_flow_kg_s;
            let pump = Pump { design_head_pa: self.pump.head_pa, design_flow_kg_s: design_flow, motor_efficiency: self.pump.total_efficiency, part_load_curve: PerformanceCurve::Constant(1.0) };
            let design_power_w = pump.simulate(PlantStream::new(self.config.return_temperature_c, design_flow), design_flow).electrical_power_w;
            let power_fraction = PerformanceCurve::Cubic { coeffs: self.pump.part_load_curve }.evaluate(output.mass_flow_kg_s / design_flow);
            output.pump_w = design_power_w * power_fraction.max(0.0);
        }
        output
    }
}
// #endregion 🔖️Step

// #region 🔖️Coils
/// 🌡️ The unit with each connected coil capped at what its loop still has for it; `None` leaves a section unconnected.
pub fn connect(unit: ZoneEquipment, heating_available_w: Option<f64>, cooling_available_w: Option<f64>) -> ZoneEquipment {
    let heat = |heater: Heater| Heater { capacity_w: heating_available_w.map_or(heater.capacity_w, |limit| heater.capacity_w.min(limit.max(0.0))), ..heater };
    let cool = |cooler: DxCooler| DxCooler { capacity_w: cooling_available_w.map_or(cooler.capacity_w, |limit| cooler.capacity_w.min(limit.max(0.0))), ..cooler };
    match unit {
        ZoneEquipment::Baseboard { heater } => ZoneEquipment::Baseboard { heater: heat(heater) },
        ZoneEquipment::ForcedAir { heater, cooler, fan, outdoor_air_m3_s } => ZoneEquipment::ForcedAir { heater: heater.map(heat), cooler: cooler.map(cool), fan, outdoor_air_m3_s },
    }
}

/// 🚰️ Moves the connected coils' consumption off the zone: clears their purchases in `output` and returns the heating
/// and total cooling coil loads the loops now carry.
pub fn draw(unit: &ZoneEquipment, output: &mut ZoneEquipmentOutput, heating_connected: bool, cooling_connected: bool) -> (f64, f64) {
    let mut drawn = (0.0, 0.0);
    if heating_connected && output.heating_coil_w > 0.0 {
        drawn.0 = output.heating_coil_w;
        output.electric_heating_w = 0.0;
        output.compressor_w = 0.0;
        output.gas_w = 0.0;
    }
    if let ZoneEquipment::ForcedAir { cooler: Some(cooler), .. } = unit {
        if cooling_connected && output.cooling_coil_sensible_w > 0.0 && cooler.sensible_heat_ratio > 0.0 {
            drawn.1 = output.cooling_coil_sensible_w / cooler.sensible_heat_ratio.min(1.0);
            output.compressor_w = 0.0;
        }
    }
    drawn
}

/// 🧮️ Coil loads per loop: what the open balance step has drawn and the sum over the hour's steps.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct LoopLoads {
    pub step_w: Vec<f64>,
    pub hour_w: Vec<f64>,
    pub steps: u32,
}

impl LoopLoads {
    /// 🧮️ Empty accumulators for `loops` loops.
    pub fn new(loops: usize) -> Self {
        Self { step_w: vec![0.0; loops], hour_w: vec![0.0; loops], steps: 0 }
    }

    /// 📏️ What the loop can still deliver in the open step.
    pub fn remaining_w(&self, index: usize, capacity_w: f64) -> f64 {
        (capacity_w - self.step_w[index]).max(0.0)
    }

    /// 🚰️ Adds a coil load, zone multiplier already applied.
    pub fn add(&mut self, index: usize, load_w: f64) {
        self.step_w[index] += load_w;
    }

    /// ⏭️ Closes one balance step after every zone has drawn.
    pub fn close_step(&mut self) {
        for (hour, step) in self.hour_w.iter_mut().zip(&mut self.step_w) {
            *hour += std::mem::take(step);
        }
        self.steps += 1;
    }

    /// 📤️ The hour's mean load of one loop.
    pub fn mean_w(&self, index: usize) -> f64 {
        self.hour_w[index] / f64::from(self.steps.max(1))
    }
}
// #endregion 🔖️Coils

// #region 🔖️Coverage
/// 📋️ Coverage rows of the collections this module adds, and the row that replaces `plant_loops`.
pub const PLANT_DECLARATION: &[CollectionCoverage] = &[
    CollectionCoverage { collection: "plant_loops", level: CoverageLevel::Approximated, honoured: &["loop_type", "design_flow_kg_s", "equipment_ids"], approximated: &["supply_temperature_c", "return_temperature_c"], ignored: &[] },
    CollectionCoverage { collection: "plant_equipment", level: CoverageLevel::Approximated, honoured: &["design"], approximated: &[], ignored: &[] },
    CollectionCoverage { collection: "loop_pumps", level: CoverageLevel::Approximated, honoured: &["loop_id", "head_pa", "total_efficiency", "part_load_curve"], approximated: &[], ignored: &[] },
    CollectionCoverage { collection: "plant_connections", level: CoverageLevel::Honoured, honoured: &["equipment_id", "heating_loop_id", "cooling_loop_id"], approximated: &[], ignored: &[] },
];

/// 🌐️ Every plant finding code with its English and German text. There is no default language.
pub const PLANT_TEXTS: &[(&str, &str, &str)] = &[
    ("plant-loop-simplified", "Plant loops run at fixed temperatures on hourly mean loads; pipe losses, pump heat and water-temperature limits of coils are ignored.", "Anlagenkreisläufe laufen mit festen Temperaturen auf Stundenmittellasten; Rohrverluste, Pumpenwärme und Wassertemperaturgrenzen der Register werden ignoriert."),
    ("plant-loop-condenser", "Condenser loops are ignored; chillers reject their heat to outdoor air.", "Kühlwasserkreisläufe werden ignoriert; Kältemaschinen geben ihre Wärme an die Außenluft ab."),
    ("plant-loop-inoperable", "The loop lacks a valid pump, equipment or temperature difference and delivers nothing.", "Dem Kreislauf fehlt eine gültige Pumpe, ein Erzeuger oder eine Temperaturdifferenz; er liefert nichts."),
    ("plant-equipment-unused", "No loop that runs lists this equipment.", "Kein laufender Kreislauf führt diesen Erzeuger."),
    ("plant-connection-invalid", "The connection names no zone equipment or no loop of the matching type and is ignored.", "Die Verbindung nennt kein Zonengerät oder keinen Kreislauf der passenden Art und wird ignoriert."),
];

/// 🌐️ The text of a plant finding code in `en` or `de`.
pub fn plant_text(code: &str, language: &str) -> Option<&'static str> {
    let (_, english, german) = PLANT_TEXTS.iter().find(|(candidate, _, _)| *candidate == code)?;
    match language {
        "en" => Some(english),
        "de" => Some(german),
        _ => None,
    }
}

/// 🔎️ Everything about the plant inputs a run ignores or approximates.
pub fn plant_findings(loops: &[PlantLoopConfig], equipment: &[PlantEquipment], pumps: &[LoopPump], connections: &[PlantConnection], zone_equipment: &[ZoneEquipmentAssignment]) -> Vec<CoverageFinding> {
    let running: Vec<LoopPlant> = loops.iter().filter_map(|config| LoopPlant::resolve(config, pumps, equipment)).collect();
    let condenser = |config: &&PlantLoopConfig| config.loop_type == PlantLoopType::Condenser;
    let typed = |id: Option<EntityId>, loop_type: PlantLoopType| id.is_none_or(|id| loops.iter().any(|config| config.id == id && config.loop_type == loop_type));
    let mut findings = Vec::new();
    let mut add = |code: &str, collection: &str, level: CoverageLevel, entities: Vec<String>| {
        if !entities.is_empty() {
            findings.push(CoverageFinding { code: code.to_owned(), collection: collection.to_owned(), level, entities });
        }
    };
    add("plant-loop-simplified", "plant_loops", CoverageLevel::Approximated, running.iter().map(|plant| plant.config.name.clone()).collect());
    add("plant-loop-condenser", "plant_loops", CoverageLevel::Ignored, loops.iter().filter(condenser).map(|config| config.name.clone()).collect());
    let inoperable = loops.iter().filter(|config| !condenser(config) && running.iter().all(|plant| plant.config.id != config.id));
    add("plant-loop-inoperable", "plant_loops", CoverageLevel::Ignored, inoperable.map(|config| config.name.clone()).collect());
    let unused = equipment.iter().filter(|unit| running.iter().all(|plant| plant.equipment.iter().all(|used| used.id != unit.id)));
    add("plant-equipment-unused", "plant_equipment", CoverageLevel::Ignored, unused.map(|unit| unit.name.clone()).collect());
    let invalid = connections.iter().filter(|connection| {
        zone_equipment.iter().all(|unit| unit.id != connection.equipment_id) || !typed(connection.heating_loop_id, PlantLoopType::Heating) || !typed(connection.cooling_loop_id, PlantLoopType::Cooling)
    });
    add("plant-connection-invalid", "plant_connections", CoverageLevel::Ignored, invalid.map(|connection| format!("#{}", connection.equipment_id.0)).collect());
    findings
}
// #endregion 🔖️Coverage

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
