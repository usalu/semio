//! 🔗️ Admission and cross-reference rules of the zone unit, hot water, plant and air system inputs, shared by the
//! model validation and the mutations.
//!
//! 🔗️ EnergyPlus Engineering Reference, "Plant/Condenser Loop Load Distribution", "Water Thermal Tanks" and "Air Loops".

use super::*;

// #region 🔖️Texts
/// 🗣️ Refusal codes of these rules with their English and German texts; `air-design-*` field codes are the air loop's.
pub const HVAC_REFERENCE_TEXTS: &[(&str, &str, &str)] = &[
    ("zone-equipment-design", "The zone unit design has impossible values.", "Die Auslegung des Zonengeräts hat unmögliche Werte."),
    ("zone-equipment-design-label", "The design does not fit the equipment type: baseboard, radiant and ERV units are baseboard designs, all others forced-air designs.", "Die Auslegung passt nicht zum Gerätetyp: Sockelheizung, Flächenheizung und ERV sind Sockelauslegungen, alle anderen Umluftauslegungen."),
    ("shw-volume", "The tank volume must be greater than zero.", "Das Speichervolumen muss größer als null sein."),
    ("shw-loss-coefficient", "The heat loss coefficient must not be negative.", "Der Wärmeverlustkoeffizient darf nicht negativ sein."),
    ("shw-efficiency", "The efficiency must be greater than zero and at most one.", "Der Wirkungsgrad muss größer als null und höchstens eins sein."),
    ("shw-cop", "The coefficient of performance must be at least one.", "Die Leistungszahl muss mindestens eins sein."),
    ("shw-capacity", "The heating capacity must be greater than zero.", "Die Heizleistung muss größer als null sein."),
    ("shw-setpoint", "The setpoint must lie between 0 and 100 °C.", "Die Solltemperatur muss zwischen 0 und 100 °C liegen."),
    ("shw-mains-temperature", "The mains water temperature must be at least 0 °C and below the setpoint.", "Die Kaltwassertemperatur muss mindestens 0 °C betragen und unter der Solltemperatur liegen."),
    ("shw-ambient-temperature", "The temperature around the tank must be a number.", "Die Umgebungstemperatur des Speichers muss eine Zahl sein."),
    ("shw-peak-draw", "The peak draw must not be negative.", "Die maximale Zapfung darf nicht negativ sein."),
    ("plant-equipment-design", "The plant equipment has an impossible capacity, efficiency, part-load limit, temperature range or an all-zero curve.", "Der Erzeuger hat eine unmögliche Leistung, Effizienz, Teillastgrenze, einen unmöglichen Temperaturbereich oder eine Kurve nur aus Nullen."),
    ("loop-pump-loop", "The pump names no existing plant loop.", "Die Pumpe nennt keinen vorhandenen Anlagenkreis."),
    ("loop-pump-design", "The pump needs a positive head, an efficiency from 0.1 to 1 and a curve that is not all zero.", "Die Pumpe braucht eine positive Förderhöhe, einen Wirkungsgrad von 0,1 bis 1 und eine Kurve, die nicht nur aus Nullen besteht."),
    ("plant-connection-unit", "The connection names no existing zone unit.", "Der Anschluss nennt kein vorhandenes Zonengerät."),
    ("plant-connection-empty", "The connection needs a heating loop or a cooling loop.", "Der Anschluss braucht einen Heiz- oder einen Kühlkreis."),
    ("plant-connection-loop", "A coil connects to an existing loop of its own kind.", "Ein Register wird an einen vorhandenen Kreis seiner Art angeschlossen."),
    ("plant-loop-flow", "The design flow must be greater than zero.", "Der Auslegungsmassenstrom muss größer als null sein."),
    ("plant-loop-temperatures", "A heating loop supplies warmer than it returns, a cooling loop colder.", "Ein Heizkreis hat einen wärmeren Vorlauf als Rücklauf, ein Kühlkreis einen kälteren."),
    ("plant-loop-equipment", "Boilers and heat pumps serve heating loops, chillers cooling loops, and the equipment must exist.", "Kessel und Wärmepumpen versorgen Heizkreise, Kältemaschinen Kühlkreise, und der Erzeuger muss vorhanden sein."),
    ("air-design-duplicate", "The air loop already has a design.", "Der Luftkreislauf hat bereits eine Auslegung."),
    ("air-design-schedule", "The availability schedule does not exist.", "Der Verfügbarkeitszeitplan ist nicht vorhanden."),
];

/// 🌐️ The text of one code in `en` or `de`.
pub fn hvac_reference_text(code: &str, language: &str) -> Option<&'static str> {
    let (_, english, german) = HVAC_REFERENCE_TEXTS.iter().find(|(candidate, _, _)| *candidate == code)?;
    match language {
        "en" => Some(english),
        "de" => Some(german),
        _ => None,
    }
}
// #endregion 🔖️Texts

// #region 🔖️Admission
fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

fn not_negative(value: f64) -> bool {
    value.is_finite() && value >= 0.0
}

fn fraction(value: f64) -> bool {
    (0.0..=1.0).contains(&value)
}

fn curve(coefficients: &[f64]) -> bool {
    coefficients.iter().all(|value| value.is_finite()) && coefficients.iter().any(|value| *value != 0.0)
}

/// 🧯️ Whether a zone unit design is admissible and fits the equipment type label.
pub fn zone_equipment_design_refusal(equipment_type: ZoneEquipmentType, design: ZoneEquipmentDesign) -> Option<&'static str> {
    if ZoneEquipmentDesign::from_parts(design.parts()).is_none() {
        return Some("zone-equipment-design");
    }
    let baseboard = matches!(equipment_type, ZoneEquipmentType::Baseboard | ZoneEquipmentType::Radiant | ZoneEquipmentType::Erv);
    (baseboard != matches!(design, ZoneEquipmentDesign::Baseboard { .. })).then_some("zone-equipment-design-label")
}

impl ShwSystemConfig {
    /// ✅️ The first inadmissible field, in schema order.
    pub fn refusal(&self) -> Option<&'static str> {
        let efficiency = match self.source {
            HeatSourceKind::HeatPump => (self.efficiency.is_finite() && self.efficiency >= 1.0, "shw-cop"),
            HeatSourceKind::Electricity | HeatSourceKind::NaturalGas => (self.efficiency > 0.0 && self.efficiency <= 1.0, "shw-efficiency"),
        };
        [
            (positive(self.storage_volume_m3), "shw-volume"),
            (not_negative(self.ua_w_per_k), "shw-loss-coefficient"),
            efficiency,
            (positive(self.heater_capacity_w), "shw-capacity"),
            (self.setpoint_c > 0.0 && self.setpoint_c < 100.0, "shw-setpoint"),
            (self.mains_temperature_c >= 0.0 && self.mains_temperature_c < self.setpoint_c, "shw-mains-temperature"),
            (self.ambient_temperature_c.is_finite(), "shw-ambient-temperature"),
            (not_negative(self.peak_draw_l_s), "shw-peak-draw"),
        ]
        .into_iter()
        .find_map(|(holds, code)| (!holds).then_some(code))
    }
}

impl PlantEquipment {
    /// ✅️ A positive rating with possible efficiencies, ordered part-load limits and usable curves.
    pub fn refusal(&self) -> Option<&'static str> {
        let admissible = match &self.design {
            PlantEquipmentDesign::Boiler { nominal_capacity_w, nominal_efficiency, min_part_load_ratio, efficiency_curve, .. } => positive(*nominal_capacity_w) && *nominal_efficiency > 0.0 && *nominal_efficiency <= 1.1 && fraction(*min_part_load_ratio) && curve(efficiency_curve),
            PlantEquipmentDesign::Chiller { rating } | PlantEquipmentDesign::HeatPump { rating } => {
                positive(rating.reference_capacity_w)
                    && positive(rating.reference_cop)
                    && fraction(rating.min_part_load_ratio)
                    && fraction(rating.min_unload_ratio)
                    && rating.min_part_load_ratio <= rating.min_unload_ratio
                    && rating.source_temperature_min_c.is_finite()
                    && rating.source_temperature_max_c.is_finite()
                    && rating.source_temperature_min_c < rating.source_temperature_max_c
                    && curve(&rating.capacity_curve)
                    && curve(&rating.eir_temperature_curve)
                    && curve(&rating.eir_part_load_curve)
            }
        };
        (!admissible).then_some("plant-equipment-design")
    }

    /// 🔀️ Whether this equipment can be dispatched on a loop of this kind.
    pub fn serves(&self, loop_type: PlantLoopType) -> bool {
        match self.design {
            PlantEquipmentDesign::Boiler { .. } | PlantEquipmentDesign::HeatPump { .. } => loop_type == PlantLoopType::Heating,
            PlantEquipmentDesign::Chiller { .. } => loop_type == PlantLoopType::Cooling,
        }
    }
}

impl LoopPump {
    /// ✅️ An existing loop, a positive head, a possible total efficiency and a usable power curve.
    pub fn refusal(&self, model: &Model) -> Option<&'static str> {
        if !model.plant_loops.iter().any(|plant_loop| plant_loop.id == self.loop_id) {
            return Some("loop-pump-loop");
        }
        (!(positive(self.head_pa) && (0.1..=1.0).contains(&self.total_efficiency) && curve(&self.part_load_curve))).then_some("loop-pump-design")
    }
}

impl PlantConnection {
    /// ✅️ An existing zone unit connected to at least one loop, each of the matching kind.
    pub fn refusal(&self, model: &Model) -> Option<&'static str> {
        if !model.zone_equipment.iter().any(|unit| unit.id == self.equipment_id) {
            return Some("plant-connection-unit");
        }
        if self.heating_loop_id.is_none() && self.cooling_loop_id.is_none() {
            return Some("plant-connection-empty");
        }
        let matches = |loop_id: Option<EntityId>, loop_type: PlantLoopType| loop_id.is_none_or(|id| model.plant_loops.iter().any(|plant_loop| plant_loop.id == id && plant_loop.loop_type == loop_type));
        (!(matches(self.heating_loop_id, PlantLoopType::Heating) && matches(self.cooling_loop_id, PlantLoopType::Cooling))).then_some("plant-connection-loop")
    }
}

impl PlantLoopConfig {
    /// ✅️ A positive design flow and supply and return temperatures ordered for the loop kind.
    pub fn refusal(&self) -> Option<&'static str> {
        if !positive(self.design_flow_kg_s) {
            return Some("plant-loop-flow");
        }
        let delta_k = self.supply_temperature_c - self.return_temperature_c;
        let ordered = match self.loop_type {
            PlantLoopType::Heating => delta_k > 0.0,
            PlantLoopType::Cooling => delta_k < 0.0,
            PlantLoopType::Condenser => delta_k.is_finite(),
        };
        (!(delta_k.is_finite() && ordered)).then_some("plant-loop-temperatures")
    }
}
// #endregion 🔖️Admission

// #region 🔖️References
impl Model {
    /// 🧯️ Every refusal of the zone unit, hot water and plant rows with the row's id, in collection order.
    pub fn hvac_refusals(&self) -> Vec<(&'static str, EntityId)> {
        let mut out = Vec::new();
        out.extend(self.zone_equipment.iter().filter_map(|unit| zone_equipment_design_refusal(unit.equipment_type, unit.design).map(|code| (code, unit.id))));
        out.extend(self.shw_systems.iter().filter_map(|system| system.refusal().map(|code| (code, system.id))));
        out.extend(self.plant_equipment.iter().filter_map(|unit| unit.refusal().map(|code| (code, unit.id))));
        out.extend(self.loop_pumps.iter().filter_map(|pump| pump.refusal(self).map(|code| (code, pump.loop_id))));
        out.extend(self.plant_connections.iter().filter_map(|connection| connection.refusal(self).map(|code| (code, connection.equipment_id))));
        for plant_loop in &self.plant_loops {
            out.extend(plant_loop.refusal().map(|code| (code, plant_loop.id)));
            let serves = |id: &EntityId| self.plant_equipment.iter().any(|unit| unit.id == *id && unit.serves(plant_loop.loop_type));
            if !plant_loop.equipment_ids.iter().all(serves) {
                out.push(("plant-loop-equipment", plant_loop.id));
            }
        }
        out
    }

    /// 🏭️ Loops that list one piece of plant equipment; while any does, deleting it is refused.
    pub fn loops_listing(&self, equipment_id: EntityId) -> Vec<EntityId> {
        self.plant_loops.iter().filter(|plant_loop| plant_loop.equipment_ids.contains(&equipment_id)).map(|plant_loop| plant_loop.id).collect()
    }

    /// 🔗️ Zone units drawing from one loop; deleting the loop clears these sides and removes its pump.
    pub fn units_connected_to(&self, loop_id: EntityId) -> Vec<EntityId> {
        self.plant_connections.iter().filter(|connection| connection.heating_loop_id == Some(loop_id) || connection.cooling_loop_id == Some(loop_id)).map(|connection| connection.equipment_id).collect()
    }

    /// 🕰️ Hot water systems and air system designs that read one schedule; deleting it is refused while any does.
    pub fn hvac_schedule_holders(&self, schedule_id: ScheduleId) -> Vec<EntityId> {
        let systems = self.shw_systems.iter().filter(|system| system.schedule_id == schedule_id).map(|system| system.id);
        systems.chain(self.air_system_designs.iter().filter(|design| design.availability_schedule_id == schedule_id).map(|design| design.id)).collect()
    }

    /// 🌬️ Designs that are admissible here and inadmissible in `after`; a mutation producing `after` is refused.
    pub fn air_designs_broken_by(&self, after: &Model) -> Vec<(&'static str, EntityId)> {
        self.air_system_designs.iter().filter(|design| design.validate(self).is_ok()).filter_map(|design| design.validate(after).err().map(|code| (code, design.id))).collect()
    }

    /// 🧺️ Designs `design` may join: one per loop, an existing availability schedule and the field rules.
    pub fn air_design_refusal(&self, design: &AirSystemDesign, schedule_exists: bool) -> Option<&'static str> {
        if self.air_system_designs.iter().any(|other| other.id != design.id && other.air_loop_id == design.air_loop_id) {
            return Some("air-design-duplicate");
        }
        if !schedule_exists {
            return Some("air-design-schedule");
        }
        design.validate(self).err()
    }
}
// #endregion 🔖️References

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
