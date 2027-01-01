//! 🧾️ The one declaration of which model content a run honours, approximates or ignores, and the findings every run reports from it.

extern crate semio_s_plugin_energy_engine_error as error;
extern crate semio_s_plugin_energy_engine_model as model;

use crate::error::{Diagnostics, Error};
use crate::model::{EntityId, Fenestration, Model, OutsideBoundary, RoomAirModelType, ZoneEquipmentType};
use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};
use serde::{Deserialize, Serialize};
use CoverageLevel::{Approximated, Honoured, Ignored};

// #region 🔖️Declaration
/// 🚦️ How far a run takes modelled content into account.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToValueDerive, FromValueDerive)]
pub enum CoverageLevel {
    Honoured,
    Approximated,
    Ignored,
}

/// 🧾️ One model collection with the fate of each of its fields; `id` and `name` are identity and not listed.
#[derive(Clone, Copy, Debug)]
pub struct CollectionCoverage {
    pub collection: &'static str,
    pub level: CoverageLevel,
    pub honoured: &'static [&'static str],
    pub approximated: &'static [&'static str],
    pub ignored: &'static [&'static str],
}

const fn row(collection: &'static str, level: CoverageLevel, honoured: &'static [&'static str], approximated: &'static [&'static str], ignored: &'static [&'static str]) -> CollectionCoverage {
    CollectionCoverage { collection, level, honoured, approximated, ignored }
}

/// 📋️ What a run honours today. Every collection of [`Model`] appears exactly once.
pub const DECLARATION: &[CollectionCoverage] = &[
    row("zones", Honoured, &["volume_m3"], &["multiplier"], &["conditioned", "part_of_total_floor_area"]),
    row("spaces", Ignored, &[], &[], &["zone_id", "floor_area_m2"]),
    row("surfaces", Honoured, &["zone_id", "class", "vertices_m", "construction_id", "outside_boundary_condition", "sun_exposed", "wind_exposed"], &[], &["multiplier"]),
    row("fenestrations", Honoured, &["surface_id", "u_value_w_m2k", "shgc", "area_m2", "height_m", "sill_height_m", "overhang_depth_m", "overhang_offset_m", "fin_depth_m", "fin_offset_m", "glazing_construction_id", "vertices_m"], &[], &["vlt", "frame_conductance_w_k", "divider_conductance_w_k"]),
    row("materials", Honoured, &["roughness", "thickness_m", "conductivity_w_m_k", "density_kg_m3", "specific_heat_j_kg_k", "thermal_absorptance", "solar_absorptance"], &[], &["visible_absorptance"]),
    row("glazing_materials", Honoured, &["thickness_m", "conductivity_w_m_k", "solar_transmittance", "solar_reflectance_front", "solar_reflectance_back", "infrared_transmittance", "infrared_emissivity_front", "infrared_emissivity_back"], &[], &["visible_transmittance", "visible_reflectance_front", "visible_reflectance_back"]),
    row("gas_materials", Honoured, &["thickness_m", "gas"], &[], &[]),
    row("constructions", Honoured, &["layer_material_ids"], &[], &[]),
    row("people", Approximated, &["zone_id", "schedule_id", "people_per_area", "radiant_fraction"], &[], &["activity_schedule_id", "sensible_fraction", "latent_fraction"]),
    row("lighting", Honoured, &["zone_id", "schedule_id", "watts_per_area", "radiant_fraction"], &["return_air_fraction", "visible_fraction"], &[]),
    row("equipment", Honoured, &["zone_id", "schedule_id", "watts_per_area", "radiant_fraction", "latent_fraction"], &[], &[]),
    row("thermostats", Honoured, &["zone_id", "heating_setpoint_schedule_id", "cooling_setpoint_schedule_id"], &[], &["heating_throttle_range_k", "cooling_throttle_range_k"]),
    row("humidistats", Ignored, &[], &[], &["zone_id", "humidifying_setpoint_schedule_id", "dehumidifying_setpoint_schedule_id", "humidifying_throttle_range", "dehumidifying_throttle_range"]),
    row("setpoint_managers", Approximated, &[], &["kind", "schedule_id"], &[]),
    row("ideal_loads", Honoured, &["zone_id", "max_heating_capacity_w", "max_cooling_capacity_w"], &[], &["max_heating_supply_air_temp_c", "min_cooling_supply_air_temp_c", "outdoor_air_per_person_m3_s", "outdoor_air_per_area_m3_s_m2"]),
    row("zone_equipment", Approximated, &["zone_id"], &["equipment_type", "heating_capacity_w"], &["priority", "cooling_capacity_w"]),
    row("air_loops", Approximated, &[], &["design_supply_air_flow_m3_s", "terminal_zone_ids"], &["supply_node_id", "return_node_id"]),
    row("air_system_designs", Approximated, &["air_loop_id", "availability_schedule_id", "setpoint_manager_id", "minimum_supply_temperature_c", "maximum_supply_temperature_c", "fan_pressure_pa", "fan_efficiency", "heating", "economizer", "terminals"], &["cooling", "heat_recovery_effectiveness"], &[]),
    row("plant_loops", Approximated, &[], &["supply_temperature_c", "return_temperature_c", "design_flow_kg_s", "equipment_ids"], &["loop_type"]),
    row("outdoor_air_systems", Approximated, &[], &["air_loop_id", "min_oa_flow_m3_s", "economizer_enabled"], &[]),
    row("infiltrations", Honoured, &["zone_id", "schedule_id", "method", "design_flow_ach", "flow_per_exterior_area_m3_s_m2", "effective_leakage_area_m2", "discharge_coefficient", "stack_height_m", "constant_term_coefficient", "temperature_term_coefficient", "velocity_term_coefficient", "velocity_squared_term_coefficient"], &[], &[]),
    row("mechanical_ventilations", Honoured, &["zone_id", "schedule_id", "design_flow_m3_s", "fan_total_efficiency", "fan_delta_pressure_pa"], &[], &[]),
    row("shading_surfaces", Honoured, &["vertices_m"], &[], &["transmittance_schedule_id"]),
    row("space_lists", Ignored, &[], &[], &["space_ids"]),
    row("thermal_enclosures", Ignored, &[], &[], &["zone_ids"]),
    row("adjacency_pairs", Ignored, &[], &[], &["surface_a_id", "surface_b_id"]),
    row("airflow_network", Approximated, &[], &["zone_node_ids"], &["outdoor_node_id", "link_ids"]),
    row("electrical_load_centers", Ignored, &[], &[], &["generator_ids", "pv_ids", "battery_ids"]),
    row("pv_systems", Honoured, &["dc_capacity_w", "area_m2", "tilt_deg", "azimuth_deg", "module_efficiency", "inverter_efficiency", "temperature_coefficient", "faiman_heat_loss_constant_w_m2k", "faiman_heat_loss_wind_w_s_m3k", "mounting"], &[], &[]),
    row("battery_storage", Honoured, &["capacity_kwh", "max_charge_w", "max_discharge_w", "round_trip_efficiency"], &[], &[]),
    row("shw_systems", Approximated, &["schedule_id"], &["heater_capacity_w"], &["storage_volume_m3", "setpoint_c"]),
    row("solar_thermal_systems", Ignored, &[], &[], &["collector_area_m2", "efficiency", "storage_volume_m3", "tilt_deg", "azimuth_deg"]),
    row("refrigeration_systems", Approximated, &["defrost_schedule_id"], &["design_load_w"], &["case_count"]),
    row("water_systems", Approximated, &["schedule_id"], &["peak_flow_l_s"], &["fixture_count"]),
    row("faults", Approximated, &["target_equipment_id", "severity"], &[], &["fault_type", "start_schedule_id"]),
    row("output_variables", Honoured, &["key", "reporting_frequency"], &[], &[]),
    row("sizing_objects", Ignored, &[], &[], &["zone_id", "sizing_type", "design_day_type"]),
    row("daylight_zones", Approximated, &["zone_id", "illuminance_target_lux"], &["window_transmittance"], &["glare_limit"]),
    row("room_air_models", Ignored, &[], &[], &["zone_id", "model"]),
];
// #endregion 🔖️Declaration

// #region 🔖️Findings
/// 🔎️ One piece of modelled content a run will not take at face value, with the entities it concerns.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToValueDerive, FromValueDerive)]
pub struct CoverageFinding {
    pub code: String,
    pub collection: String,
    pub level: CoverageLevel,
    pub entities: Vec<String>,
}

/// 🌐️ Every finding code with its English and German text. There is no default language.
pub const COVERAGE_TEXTS: &[(&str, &str, &str)] = &[
    ("zone-multiplier", "The zone multiplier scales the air volume and the run totals, not the surfaces, gains or loads the zone is solved with.", "Der Zonenmultiplikator skaliert das Luftvolumen und die Laufsummen, nicht die Flächen, Gewinne oder Lasten, mit denen die Zone gelöst wird."),
    ("zone-floor-area-flag", "The zone is excluded from the total floor area but the flag has no effect.", "Die Zone ist von der Gesamtfläche ausgenommen, die Markierung hat aber keine Wirkung."),
    ("zone-unconditioned-flag", "The zone is marked unconditioned but the flag has no effect.", "Die Zone ist als unkonditioniert markiert, die Markierung hat aber keine Wirkung."),
    ("space", "Spaces are ignored.", "Räume werden ignoriert."),
    ("surface-multiplier", "The surface multiplier is ignored.", "Der Flächenmultiplikator wird ignoriert."),
    ("surface-other-side", "Other-side temperature is taken as the zone air temperature.", "Die Gegenseitentemperatur wird als Zonenlufttemperatur angenommen."),
    ("window-frame", "Window frame and divider conductance are ignored.", "Rahmen- und Sprossenleitwerte der Fenster werden ignoriert."),
    ("daylight-window-transmittance", "Daylighting uses the daylight zone transmittance, not the window's visible transmittance.", "Die Tageslichtrechnung verwendet den Transmissionsgrad der Tageslichtzone, nicht den des Fensters."),
    ("daylight-glazing-optics", "Daylighting ignores the visible optics of the glazing.", "Die Tageslichtrechnung ignoriert die optischen Werte der Verglasung im sichtbaren Bereich."),
    ("lighting-visible-fraction", "Visible lighting heat is treated as convective.", "Sichtbare Beleuchtungswärme wird als konvektiv behandelt."),
    ("people", "People are simulated at office activity; activity schedule and heat fractions are ignored.", "Personen werden mit Büroaktivität simuliert; Aktivitätszeitplan und Wärmeanteile werden ignoriert."),
    ("lighting-return-air", "Lighting heat sent to return air leaves the building.", "In die Abluft abgegebene Beleuchtungswärme verlässt das Gebäude."),
    ("thermostat-throttle", "Thermostats are ideal; the throttling range is ignored.", "Thermostate sind ideal; der Regelbereich wird ignoriert."),
    ("humidistat", "Humidistats are ignored; humidity is not controlled.", "Hygrostate werden ignoriert; die Feuchte wird nicht geregelt."),
    ("setpoint-manager", "Setpoint managers without an authored air system are ignored.", "Sollwertregler ohne ausgelegte Lüftungsanlage werden ignoriert."),
    ("ideal-loads-outdoor-air", "Outdoor air of ideal loads systems is ignored.", "Die Außenluft idealer Lastsysteme wird ignoriert."),
    ("ideal-loads-supply-temperature", "Supply air temperature limits of ideal loads systems are ignored.", "Die Zulufttemperaturgrenzen idealer Lastsysteme werden ignoriert."),
    ("zone-equipment-cooling-capacity", "The cooling capacity of zone equipment is ignored; it does not cool.", "Die Kühlleistung der Zonengeräte wird ignoriert; sie kühlen nicht."),
    ("zone-equipment-priority", "Equipment priorities are ignored; units run in list order.", "Geräteprioritäten werden ignoriert; die Geräte laufen in Listenreihenfolge."),
    ("zone-equipment-fan-coil-inert", "Fan coils have no coils and deliver nothing.", "Gebläsekonvektoren haben keine Register und liefern nichts."),
    ("zone-equipment-as-electric-baseboard", "The equipment is simulated as an electric baseboard with its heating capacity.", "Das Gerät wird als elektrische Sockelleistenheizung mit seiner Heizleistung simuliert."),
    ("zone-without-thermostat", "The zone has a heating or cooling system but no thermostat, so it is never conditioned.", "Die Zone hat eine Heizung oder Kühlung, aber keinen Thermostat, und wird daher nie konditioniert."),
    ("air-loop", "Air loops without a system design are ignored.", "Luftkreisläufe ohne Anlagenauslegung werden ignoriert."),
    ("air-loop-sensible", "Air systems use constant-volume supply and previous-step return conditions; ducts, plenums and relief fans are not modelled.", "Lüftungsanlagen verwenden konstanten Volumenstrom und Abluftzustände des vorigen Zeitschritts; Kanäle, Plenen und Fortluftventilatoren werden nicht abgebildet."),
    ("air-loop-cooling-constant", "Cooling coils use rated capacity, COP and sensible heat ratio.", "Kühlregister verwenden Nennleistung, COP und sensiblen Wärmeanteil."),
    ("air-loop-heat-recovery", "Heat recovery is sensible only, without frost control or drive power.", "Die Wärmerückgewinnung ist nur sensibel, ohne Frostschutz und Antriebsleistung."),
    ("plant-loop", "Plant loops use a fixed pump, one capped load and no equipment models.", "Anlagenkreisläufe verwenden eine feste Pumpe, eine begrenzte Last und keine Erzeugermodelle."),
    ("outdoor-air-system", "Outdoor air systems without an authored air system are ignored.", "Außenluftsysteme ohne ausgelegte Lüftungsanlage werden ignoriert."),
    ("shading-transmittance", "Shading transmittance schedules are ignored; shading is opaque.", "Transmissionszeitpläne der Verschattung werden ignoriert; die Verschattung ist opak."),
    ("space-list", "Space lists are ignored.", "Raumlisten werden ignoriert."),
    ("thermal-enclosure", "Thermal enclosures are ignored; every zone is its own enclosure.", "Thermische Hüllen werden ignoriert; jede Zone ist ihre eigene Hülle."),
    ("adjacency-pair", "The adjacency pair has no matching interzone boundary and is ignored.", "Das Nachbarschaftspaar hat keine passende Zwischenzonen-Randbedingung und wird ignoriert."),
    ("airflow-network", "The airflow network is replaced by a fixed wind and stack formula.", "Das Luftströmungsnetz wird durch eine feste Wind- und Auftriebsformel ersetzt."),
    ("electrical-load-center", "Electrical load centres are ignored; all generation and storage share one bus.", "Elektrische Lastzentren werden ignoriert; Erzeugung und Speicher teilen sich eine Schiene."),
    ("service-hot-water", "Hot water is a fixed 30 % of heater capacity times schedule.", "Warmwasser ist pauschal 30 % der Heizleistung mal Zeitplan."),
    ("solar-thermal", "Solar thermal systems are ignored.", "Solarthermische Anlagen werden ignoriert."),
    ("refrigeration", "Refrigeration is design load times schedule without compressor performance.", "Kälteanlagen sind Auslegungslast mal Zeitplan ohne Verdichterkennwerte."),
    ("water", "Water use is a fixed pumping factor times peak flow.", "Wassernutzung ist ein fester Pumpfaktor mal Spitzenvolumenstrom."),
    ("fault", "The fault only scales the load of an ideal loads system; type and start are ignored.", "Der Fehler skaliert nur die Last eines idealen Lastsystems; Art und Beginn werden ignoriert."),
    ("fault-without-target", "The fault does not target an ideal loads system and is ignored.", "Der Fehler zielt auf kein ideales Lastsystem und wird ignoriert."),
    ("sizing-object", "Sizing objects are ignored.", "Auslegungsobjekte werden ignoriert."),
    ("daylight-zone", "Daylighting is a simplified factor; the glare limit is ignored.", "Tageslicht ist ein vereinfachter Faktor; die Blendungsgrenze wird ignoriert."),
    ("room-air-model", "Room air models are ignored; zone air is well mixed.", "Raumluftmodelle werden ignoriert; die Zonenluft ist ideal durchmischt."),
];

/// 🌐️ The text of a finding code in `en` or `de`.
pub fn coverage_text(code: &str, language: &str) -> Option<&'static str> {
    let (_, english, german) = COVERAGE_TEXTS.iter().find(|(candidate, _, _)| *candidate == code)?;
    match language {
        "en" => Some(english),
        "de" => Some(german),
        _ => None,
    }
}

struct Findings<'a> {
    model: &'a Model,
    findings: Vec<CoverageFinding>,
}

impl Findings<'_> {
    fn zone(&self, id: EntityId) -> String {
        self.model.zones.iter().find(|zone| zone.id == id).map_or_else(|| format!("#{}", id.0), |zone| zone.name.clone())
    }

    fn of_zone(&self, zone: EntityId, id: EntityId) -> String {
        format!("{} #{}", self.zone(zone), id.0)
    }

    fn add(&mut self, code: &str, collection: &str, level: CoverageLevel, entities: impl IntoIterator<Item = String>) {
        let entities: Vec<String> = entities.into_iter().collect();
        if !entities.is_empty() {
            self.findings.push(CoverageFinding { code: code.to_owned(), collection: collection.to_owned(), level, entities });
        }
    }
}

/// 🔎️ Everything in `model` that a run ignores or approximates, grouped by cause.
pub fn coverage_findings(model: &Model) -> Vec<CoverageFinding> {
    let mut out = Findings { model, findings: Vec::new() };
    let id = |value: EntityId| format!("#{}", value.0);
    out.add("zone-multiplier", "zones", Approximated, model.zones.iter().filter(|zone| zone.multiplier > 1).map(|zone| zone.name.clone()));
    out.add("zone-unconditioned-flag", "zones", Ignored, model.zones.iter().filter(|zone| !zone.conditioned && model.thermostats.iter().any(|thermostat| thermostat.zone_id == zone.id)).map(|zone| zone.name.clone()));
    out.add("zone-floor-area-flag", "zones", Ignored, model.zones.iter().filter(|zone| !zone.part_of_total_floor_area).map(|zone| zone.name.clone()));
    out.add("space", "spaces", Ignored, model.spaces.iter().map(|space| space.name.clone()));
    out.add("surface-multiplier", "surfaces", Ignored, model.surfaces.iter().filter(|surface| surface.multiplier > 1).map(|surface| surface.name.clone()));
    out.add("surface-other-side", "surfaces", Approximated, model.surfaces.iter().filter(|surface| surface.outside_boundary_condition == OutsideBoundary::OtherSideTemperature).map(|surface| surface.name.clone()));
    out.add("window-frame", "fenestrations", Ignored, model.fenestrations.iter().filter(|window| window.frame_conductance_w_k > 0.0 || window.divider_conductance_w_k > 0.0).map(|window| window.name.clone()));
    let daylit_windows: Vec<&Fenestration> = model.fenestrations.iter().filter(|window| model.surfaces.iter().any(|surface| surface.id == window.surface_id && model.daylight_zones.iter().any(|daylight| daylight.zone_id == surface.zone_id))).collect();
    out.add("daylight-window-transmittance", "fenestrations", Ignored, daylit_windows.iter().map(|window| window.name.clone()));
    let daylit_layers: Vec<EntityId> = daylit_windows.iter().filter_map(|window| window.glazing_construction_id).filter_map(|id| model.constructions.iter().find(|construction| construction.id == id)).flat_map(|construction| construction.layer_material_ids.iter().copied()).collect();
    out.add("daylight-glazing-optics", "glazing_materials", Ignored, model.glazing_materials.iter().filter(|glazing| daylit_layers.contains(&glazing.id)).map(|glazing| glazing.name.clone()));
    let people: Vec<String> = model.people.iter().map(|gain| out.of_zone(gain.zone_id, gain.id)).collect();
    out.add("people", "people", Approximated, people);
    let returned: Vec<String> = model.lighting.iter().filter(|gain| gain.return_air_fraction > 0.0).map(|gain| out.of_zone(gain.zone_id, gain.id)).collect();
    out.add("lighting-return-air", "lighting", Approximated, returned);
    let visible: Vec<String> = model.lighting.iter().filter(|gain| gain.visible_fraction > 0.0).map(|gain| out.of_zone(gain.zone_id, gain.id)).collect();
    out.add("lighting-visible-fraction", "lighting", Approximated, visible);
    let throttled: Vec<String> = model.thermostats.iter().filter(|thermostat| thermostat.heating_throttle_range_k > 0.0 || thermostat.cooling_throttle_range_k > 0.0).map(|thermostat| out.of_zone(thermostat.zone_id, thermostat.id)).collect();
    out.add("thermostat-throttle", "thermostats", Ignored, throttled);
    let humidistats: Vec<String> = model.humidistats.iter().map(|control| out.of_zone(control.zone_id, control.id)).collect();
    out.add("humidistat", "humidistats", Ignored, humidistats);
    out.add("setpoint-manager", "setpoint_managers", Ignored, model.setpoint_managers.iter().filter(|manager|!model.air_system_designs.iter().any(|design|design.setpoint_manager_id==manager.id)).map(|manager| manager.name.clone()));
    let ventilated: Vec<String> = model.ideal_loads.iter().filter(|ideal| ideal.outdoor_air_per_person_m3_s > 0.0 || ideal.outdoor_air_per_area_m3_s_m2 > 0.0).map(|ideal| out.of_zone(ideal.zone_id, ideal.id)).collect();
    out.add("ideal-loads-outdoor-air", "ideal_loads", Ignored, ventilated);
    let supply_limited: Vec<String> = model.ideal_loads.iter().filter(|ideal| ideal.max_heating_supply_air_temp_c != 50.0 || ideal.min_cooling_supply_air_temp_c != 13.0).map(|ideal| out.of_zone(ideal.zone_id, ideal.id)).collect();
    out.add("ideal-loads-supply-temperature", "ideal_loads", Ignored, supply_limited);
    let cooling: Vec<String> = model.zone_equipment.iter().filter(|unit| unit.cooling_capacity_w > 0.0).map(|unit| out.of_zone(unit.zone_id, unit.id)).collect();
    out.add("zone-equipment-cooling-capacity", "zone_equipment", Ignored, cooling);
    let reordered = model.zones.iter().filter(|zone| !model.zone_equipment.iter().filter(|unit| unit.zone_id == zone.id).map(|unit| unit.priority).is_sorted());
    out.add("zone-equipment-priority", "zone_equipment", Ignored, reordered.map(|zone| zone.name.clone()));
    let inert: Vec<String> = model.zone_equipment.iter().filter(|unit| unit.equipment_type == ZoneEquipmentType::FanCoil).map(|unit| out.of_zone(unit.zone_id, unit.id)).collect();
    out.add("zone-equipment-fan-coil-inert", "zone_equipment", Ignored, inert);
    let substituted: Vec<String> = model.zone_equipment.iter().filter(|unit| unit.equipment_type != ZoneEquipmentType::FanCoil).map(|unit| out.of_zone(unit.zone_id, unit.id)).collect();
    out.add("zone-equipment-as-electric-baseboard", "zone_equipment", Approximated, substituted);
    let uncontrolled = model.zones.iter().filter(|zone| {
        (model.ideal_loads.iter().any(|ideal| ideal.zone_id == zone.id) || model.zone_equipment.iter().any(|unit| unit.zone_id == zone.id)) && !model.thermostats.iter().any(|thermostat| thermostat.zone_id == zone.id)
    });
    out.add("zone-without-thermostat", "thermostats", Ignored, uncontrolled.map(|zone| zone.name.clone()));
    out.add("air-loop", "air_loops", Ignored, model.air_loops.iter().filter(|air_loop|!model.air_system_designs.iter().any(|design|design.air_loop_id==air_loop.id)).map(|air_loop| air_loop.name.clone()));
    out.add("air-loop-sensible", "air_loops", Approximated, model.air_loops.iter().filter(|air_loop|model.air_system_designs.iter().any(|design|design.air_loop_id==air_loop.id)).map(|air_loop|air_loop.name.clone()));
    out.add("air-loop-cooling-constant", "air_system_designs", Approximated, model.air_system_designs.iter().filter(|design|design.cooling.is_some()).map(|design|id(design.id)));
    out.add("air-loop-heat-recovery", "air_system_designs", Approximated, model.air_system_designs.iter().filter(|design|design.heat_recovery_effectiveness.is_some()).map(|design|id(design.id)));
    out.add("plant-loop", "plant_loops", Approximated, model.plant_loops.iter().map(|plant| plant.name.clone()));
    out.add("outdoor-air-system", "outdoor_air_systems", Ignored, model.outdoor_air_systems.iter().filter(|system|!model.air_system_designs.iter().any(|design|design.air_loop_id==system.air_loop_id)).map(|system| id(system.id)));
    out.add("shading-transmittance", "shading_surfaces", Ignored, model.shading_surfaces.iter().filter(|shade| shade.transmittance_schedule_id.is_some()).map(|shade| shade.name.clone()));
    out.add("space-list", "space_lists", Ignored, model.space_lists.iter().map(|list| list.name.clone()));
    out.add("thermal-enclosure", "thermal_enclosures", Ignored, model.thermal_enclosures.iter().map(|enclosure| enclosure.name.clone()));
    let unmatched = model.adjacency_pairs.iter().filter(|pair| {
        !model.surfaces.iter().any(|surface| (surface.id == pair.surface_a_id && surface.outside_boundary_condition == OutsideBoundary::Interzone(pair.surface_b_id)) || (surface.id == pair.surface_b_id && surface.outside_boundary_condition == OutsideBoundary::Interzone(pair.surface_a_id)))
    });
    out.add("adjacency-pair", "adjacency_pairs", Ignored, unmatched.map(|pair| format!("#{} + #{}", pair.surface_a_id.0, pair.surface_b_id.0)));
    let networked: Vec<String> = model.airflow_network.iter().flat_map(|network| network.zone_node_ids.iter()).map(|(zone, _)| out.zone(*zone)).collect();
    out.add("airflow-network", "airflow_network", Approximated, networked);
    out.add("electrical-load-center", "electrical_load_centers", Ignored, model.electrical_load_centers.iter().map(|center| center.name.clone()));
    out.add("service-hot-water", "shw_systems", Approximated, model.shw_systems.iter().map(|system| id(system.id)));
    out.add("solar-thermal", "solar_thermal_systems", Ignored, model.solar_thermal_systems.iter().map(|system| id(system.id)));
    out.add("refrigeration", "refrigeration_systems", Approximated, model.refrigeration_systems.iter().map(|system| id(system.id)));
    out.add("water", "water_systems", Approximated, model.water_systems.iter().map(|system| id(system.id)));
    let targeted = |target: EntityId| model.ideal_loads.iter().any(|ideal| ideal.id == target);
    out.add("fault", "faults", Approximated, model.faults.iter().filter(|fault| targeted(fault.target_equipment_id)).map(|fault| id(fault.id)));
    out.add("fault-without-target", "faults", Ignored, model.faults.iter().filter(|fault| !targeted(fault.target_equipment_id)).map(|fault| id(fault.id)));
    let sized: Vec<String> = model.sizing_objects.iter().map(|sizing| out.of_zone(sizing.zone_id, sizing.id)).collect();
    out.add("sizing-object", "sizing_objects", Ignored, sized);
    let daylit: Vec<String> = model.daylight_zones.iter().map(|daylight| out.of_zone(daylight.zone_id, daylight.id)).collect();
    out.add("daylight-zone", "daylight_zones", Approximated, daylit);
    let mixed: Vec<String> = model.room_air_models.iter().filter(|assignment| assignment.model != RoomAirModelType::WellMixed).map(|assignment| out.zone(assignment.zone_id)).collect();
    out.add("room-air-model", "room_air_models", Ignored, mixed);
    out.findings
}

/// 🚨️ The findings as run diagnostics: the message is the finding code, the context its entities.
pub fn coverage_diagnostics(model: &Model) -> Diagnostics {
    Diagnostics { messages: coverage_findings(model).into_iter().map(|finding| Error::warning(finding.code).with_context(finding.entities.join(", "))).collect() }
}
// #endregion 🔖️Findings

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
