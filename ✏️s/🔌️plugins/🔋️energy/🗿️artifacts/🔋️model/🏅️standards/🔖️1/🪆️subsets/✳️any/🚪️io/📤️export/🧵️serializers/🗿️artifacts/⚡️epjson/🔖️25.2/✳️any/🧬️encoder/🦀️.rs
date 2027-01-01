//! 🧬️ The model to epJSON encoder: schedules, materials, constructions, zones, surfaces, gains, hvac and outputs.

use super::*;
use crate::report::notice;
use semio_framework_diagnostic::notice::Notice;

//#region 🔖️Encoder
/// 📤️ Encodes one [`Model`] as an EnergyPlus 25.2 epJSON document, together with everything the
/// covered object subset could not carry.
pub fn encode_model_with_diagnostics(model: &Model) -> (Value, Vec<Notice>) {
    let mut diagnostics = Vec::new();
    let mut document = Object::new();
    let zone_name_of = |id: EntityId| model.zones.iter().find(|zone| zone.id == id).map(|zone| entity_name("Zone", zone.id, &zone.name));
    let material_name_of = |id: EntityId| {
        model
            .materials
            .iter()
            .find(|material| material.id == id)
            .map(|material| entity_name("Material", material.id, &material.name))
            .or_else(|| model.glazing_materials.iter().find(|pane| pane.id == id).map(|pane| entity_name("Glazing", pane.id, &pane.name)))
            .or_else(|| model.gas_materials.iter().find(|gap| gap.id == id).map(|gap| entity_name("Gas", gap.id, &gap.name)))
    };
    let construction_name_of = |id: EntityId| model.constructions.iter().find(|construction| construction.id == id).map(|construction| entity_name("Construction", construction.id, &construction.name));

    document.insert("Version", Value::Object(Object::from_iter([entry("Version 1", [field("version_identifier", EPJSON_VERSION)])])));

    let zone_sizing = !model.sizing_objects.is_empty();
    document.insert(
        "SimulationControl",
        Value::Object(Object::from_iter([entry(
            "SimulationControl 1",
            [
                field("do_zone_sizing_calculation", yes_no(zone_sizing)),
                field("do_system_sizing_calculation", yes_no(false)),
                field("do_plant_sizing_calculation", yes_no(false)),
                field("run_simulation_for_sizing_periods", yes_no(false)),
                field("run_simulation_for_weather_file_run_periods", yes_no(true)),
            ],
        )])),
    );

    let building = entity_name("Building", EntityId(0), &model.name);
    document.insert("Building", Value::Object(Object::from_iter([entry(building.clone(), [field("north_axis", model.site.north_axis_deg), field("terrain", EPJSON_TERRAIN), field("solar_distribution", EPJSON_SOLAR_DISTRIBUTION)])])));
    document.insert(
        "ShadowCalculation",
        Value::Object(Object::from_iter([entry(
            "ShadowCalculation 1",
            [field("shading_calculation_method", "PolygonClipping"), field("shading_calculation_update_frequency_method", "Periodic"), field("shading_calculation_update_frequency", SHADOW_UPDATE_FREQUENCY_DAYS)],
        )])),
    );
    document.insert(
        "Site:Location",
        Value::Object(Object::from_iter([entry(
            format!("{building} Site"),
            [field("latitude", model.site.latitude_deg), field("longitude", model.site.longitude_deg), field("time_zone", model.site.time_zone_hours), field("elevation", model.site.elevation_m)],
        )])),
    );

    if model.surfaces.iter().any(|surface| matches!(surface.outside_boundary_condition, OutsideBoundary::Ground)) {
        const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
        let temperatures = MONTHS.iter().enumerate().map(|(index, month)| field(&format!("{month}_ground_temperature"), model.ground_temperature.building_surface_c[index])).collect::<Vec<_>>();
        document.insert("Site:GroundTemperature:BuildingSurface", Value::Object(Object::from_iter([entry("Site:GroundTemperature:BuildingSurface 1", temperatures)])));
    }

    document.insert(
        "GlobalGeometryRules",
        Value::Object(Object::from_iter([entry("GlobalGeometryRules 1", [field("starting_vertex_position", "UpperLeftCorner"), field("vertex_entry_direction", "Counterclockwise"), field("coordinate_system", "World")])])),
    );
    document.insert("Timestep", Value::Object(Object::from_iter([entry("Timestep 1", [field("number_of_timesteps_per_hour", TIMESTEPS_PER_HOUR)])])));

    let period = &model.run_period;
    document.insert(
        "RunPeriod",
        Value::Object(Object::from_iter([entry(
            "Run Period 1",
            [
                field("begin_month", period.start_month as i64),
                field("begin_day_of_month", period.start_day as i64),
                field("begin_year", period.year as i64),
                field("end_month", period.end_month as i64),
                field("end_day_of_month", period.end_day as i64),
                field("end_year", period.year as i64),
                field("use_weather_file_holidays_and_special_days", yes_no(false)),
                field("use_weather_file_daylight_saving_period", yes_no(false)),
                field("apply_weekend_holiday_rule", yes_no(false)),
                field("use_weather_file_rain_indicators", yes_no(true)),
                field("use_weather_file_snow_indicators", yes_no(true)),
            ],
        )])),
    );

    encode_schedules(model, &mut document, &mut diagnostics);
    encode_materials(model, &mut document, &mut diagnostics);
    encode_constructions(model, &mut document, &material_name_of, &mut diagnostics);
    encode_zones(model, &mut document);
    encode_surfaces(model, &mut document, &zone_name_of, &construction_name_of, &mut diagnostics);
    encode_gains(model, &mut document, &zone_name_of, &mut diagnostics);
    encode_hvac(model, &mut document, &zone_name_of, &mut diagnostics);
    encode_shading(model, &mut document);
    encode_outputs(model, &mut document);
    report_unwritten(model, &mut diagnostics);
    (Value::Object(document), diagnostics)
}

/// 📤️ [`encode_model_with_diagnostics`] without the diagnostics channel.
pub fn encode_model(model: &Model) -> Value {
    encode_model_with_diagnostics(model).0
}

fn encode_schedules(model: &Model, document: &mut Object, diagnostics: &mut Vec<Notice>) {
    let schedules = &model.schedules;
    let mut limits = vec![entry(SCHEDULE_LIMITS_ANY, [field("numeric_type", "Continuous"), field("unit_type", "Dimensionless")])];
    let thermostat = !model.thermostats.is_empty();
    if thermostat {
        limits.push(entry(SCHEDULE_LIMITS_CONTROL, [field("lower_limit_value", 0.0), field("upper_limit_value", 4.0), field("numeric_type", "Discrete"), field("unit_type", "Control")]));
    }
    document.insert("ScheduleTypeLimits", Value::Object(Object::from_iter(limits)));

    let mut constants: Vec<(String, Value)> = schedules.constants.iter().map(|constant| entry(schedule_name(constant.id), [field("schedule_type_limits_name", SCHEDULE_LIMITS_ANY), field("hourly_value", constant.value)])).collect();
    if thermostat {
        constants.push(entry(DUAL_SETPOINT_CONTROL_SCHEDULE, [field("schedule_type_limits_name", SCHEDULE_LIMITS_CONTROL), field("hourly_value", 4.0)]));
    }
    if !constants.is_empty() {
        document.insert("Schedule:Constant", Value::Object(Object::from_iter(constants)));
    }

    let compact: Vec<(String, Value)> = schedules
        .daily
        .iter()
        .map(|daily| {
            let mut data = vec![compact_row("Through: 12/31"), compact_row("For: AllDays")];
            data.extend(day_rows(schedules, daily.id, daily.id, diagnostics));
            entry(schedule_name(daily.id), [field("schedule_type_limits_name", SCHEDULE_LIMITS_ANY), ("data".to_string(), Value::Array(data))])
        })
        .collect();
    let mut compact = compact;
    for weekly in &schedules.weekly {
        let mut data = vec![compact_row("Through: 12/31")];
        for (slot, day) in WEEKDAY_NAMES.iter().enumerate() {
            data.push(compact_row(&format!("For: {day}")));
            data.extend(day_rows(schedules, weekly.daily_schedule_ids[slot], weekly.id, diagnostics));
        }
        data.push(compact_row("For: AllOtherDays"));
        data.extend(day_rows(schedules, weekly.daily_schedule_ids[0], weekly.id, diagnostics));
        compact.push(entry(schedule_name(weekly.id), [field("schedule_type_limits_name", SCHEDULE_LIMITS_ANY), ("data".to_string(), Value::Array(data))]));
    }
    for annual in &schedules.annual {
        if !annual.holiday_dates.is_empty() {
            diagnostics.push(notice("epjson.schedule.holidays-dropped", "Schedule", &schedule_name(annual.id), "the holiday dates are not written; holidays follow the date rules", "die Feiertage werden nicht geschrieben; an Feiertagen gelten die Datumsregeln"));
        }
        let mut data = Vec::new();
        for (month, day, daily) in year_spans(annual) {
            data.push(compact_row(&format!("Through: {month}/{day}")));
            data.push(compact_row("For: AllDays"));
            data.extend(day_rows(schedules, daily, annual.id, diagnostics));
        }
        compact.push(entry(schedule_name(annual.id), [field("schedule_type_limits_name", SCHEDULE_LIMITS_ANY), ("data".to_string(), Value::Array(data))]));
    }
    if !compact.is_empty() {
        document.insert("Schedule:Compact", Value::Object(Object::from_iter(compact)));
    }

    for series in &schedules.time_series {
        diagnostics.push(notice("epjson.schedule.time-series-unsupported", "Schedule", &schedule_name(series.id), "a time-series schedule is not written; Schedule:File needs a separate CSV file", "eine Zeitreihe wird nicht geschrieben; Schedule:File braucht eine eigene CSV-Datei"));
    }
}

/// 📅️ EnergyPlus day names in the slot order of a [`crate::schedule::WeeklySchedule`].
pub const WEEKDAY_NAMES: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];

fn compact_row(text: &str) -> Value {
    Value::Object(Object::from_iter([field("field", text)]))
}

/// 🕰️ The `Until:` rows of one day profile, which is a day schedule or a constant.
fn day_rows(schedules: &crate::schedule::ScheduleSet, id: ScheduleId, owner: ScheduleId, diagnostics: &mut Vec<Notice>) -> Vec<Value> {
    let hourly = match (schedules.daily.iter().find(|daily| daily.id == id), schedules.constant_value(id)) {
        (Some(daily), _) => daily.hourly_values.map(|value| daily.limits.map_or(value, |limit| value.clamp(limit.min, limit.max))),
        (None, Some(value)) => [value; 24],
        (None, None) => {
            diagnostics.push(notice("epjson.schedule.day-unsupported", "Schedule", &schedule_name(owner), format!("it refers to day schedule {}, which the model does not define", id.0), format!("er verweist auf den Tagesgang {}, den das Modell nicht enthält", id.0)));
            [0.0; 24]
        }
    };
    hourly.iter().enumerate().flat_map(|(hour, value)| [compact_row(&format!("Until: {:02}:00", hour + 1)), compact_row(&semio_framework_pack_json_float::format_f64(*value))]).collect()
}

/// 🗓️ The `(end month, end day, day schedule)` spans that cover a non-leap year in order; the first matching rule of a date wins, as in the engine.
fn year_spans(annual: &crate::schedule::AnnualSchedule) -> Vec<(u8, u8, ScheduleId)> {
    let mut spans: Vec<(u8, u8, ScheduleId)> = Vec::new();
    for (month, days) in [31u8, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31].into_iter().enumerate() {
        let month = month as u8 + 1;
        for day in 1..=days {
            let daily = annual
                .rules
                .iter()
                .find(|rule| {
                    let (start, end, date) = ((rule.start_month, rule.start_day), (rule.end_month, rule.end_day), (month, day));
                    if start <= end { date >= start && date <= end } else { date >= start || date <= end }
                })
                .map_or(annual.default_daily_schedule_id, |rule| rule.daily_schedule_id);
            match spans.last_mut() {
                Some(last) if last.2 == daily => (last.0, last.1) = (month, day),
                _ => spans.push((month, day, daily)),
            }
        }
    }
    spans
}

fn encode_materials(model: &Model, document: &mut Object, diagnostics: &mut Vec<Notice>) {
    let mut massive: Vec<(String, Value)> = Vec::new();
    let mut massless: Vec<(String, Value)> = Vec::new();
    for material in &model.materials {
        let name = entity_name("Material", material.id, &material.name);
        let optical = [field("thermal_absorptance", material.thermal_absorptance), field("solar_absorptance", material.solar_absorptance), field("visible_absorptance", material.visible_absorptance)];
        if is_massless(material) {
            let resistance = if material.conductivity_w_m_k > 0.0 { material.thickness_m / material.conductivity_w_m_k } else { 0.001 };
            if resistance < 0.001 {
                diagnostics.push(notice("epjson.material.resistance-raised", "Material:NoMass", &name, "the thermal resistance is raised to the EnergyPlus minimum of 0.001 m2K/W", "der Wärmedurchlasswiderstand wird auf das EnergyPlus-Minimum 0,001 m2K/W angehoben"));
            }
            massless.push(entry(name, [field("roughness", roughness_name(material.roughness)), field("thermal_resistance", resistance.max(0.001))].into_iter().chain(optical)));
        } else {
            massive.push(entry(
                name,
                [field("roughness", roughness_name(material.roughness)), field("thickness", material.thickness_m), field("conductivity", material.conductivity_w_m_k), field("density", material.density_kg_m3), field("specific_heat", material.specific_heat_j_kg_k)]
                    .into_iter()
                    .chain(optical),
            ));
        }
    }
    if !massive.is_empty() {
        document.insert("Material", Value::Object(Object::from_iter(massive)));
    }
    if !massless.is_empty() {
        document.insert("Material:NoMass", Value::Object(Object::from_iter(massless)));
    }
    let panes: Vec<(String, Value)> = model
        .glazing_materials
        .iter()
        .map(|pane| {
            entry(
                entity_name("Glazing", pane.id, &pane.name),
                [
                    field("optical_data_type", "SpectralAverage"),
                    field("thickness", pane.thickness_m),
                    field("solar_transmittance_at_normal_incidence", pane.solar_transmittance),
                    field("front_side_solar_reflectance_at_normal_incidence", pane.solar_reflectance_front),
                    field("back_side_solar_reflectance_at_normal_incidence", pane.solar_reflectance_back),
                    field("visible_transmittance_at_normal_incidence", pane.visible_transmittance),
                    field("front_side_visible_reflectance_at_normal_incidence", pane.visible_reflectance_front),
                    field("back_side_visible_reflectance_at_normal_incidence", pane.visible_reflectance_back),
                    field("infrared_transmittance_at_normal_incidence", pane.infrared_transmittance),
                    field("front_side_infrared_hemispherical_emissivity", pane.infrared_emissivity_front),
                    field("back_side_infrared_hemispherical_emissivity", pane.infrared_emissivity_back),
                    field("conductivity", pane.conductivity_w_m_k),
                ],
            )
        })
        .collect();
    if !panes.is_empty() {
        document.insert("WindowMaterial:Glazing", Value::Object(Object::from_iter(panes)));
    }
    let gaps: Vec<(String, Value)> = model.gas_materials.iter().map(|gap| entry(entity_name("Gas", gap.id, &gap.name), [field("gas_type", gas_kind_name(gap.gas)), field("thickness", gap.thickness_m)])).collect();
    if !gaps.is_empty() {
        document.insert("WindowMaterial:Gas", Value::Object(Object::from_iter(gaps)));
    }
}

/// 🪨️ EnergyPlus's spelling of one surface roughness.
pub fn roughness_name(roughness: crate::model::SurfaceRoughness) -> &'static str {
    use crate::model::SurfaceRoughness;
    match roughness {
        SurfaceRoughness::VeryRough => "VeryRough",
        SurfaceRoughness::Rough => "Rough",
        SurfaceRoughness::MediumRough => "MediumRough",
        SurfaceRoughness::MediumSmooth => "MediumSmooth",
        SurfaceRoughness::Smooth => "Smooth",
        SurfaceRoughness::VerySmooth => "VerySmooth",
    }
}

/// 🌫️ EnergyPlus's `WindowMaterial:Gas` `gas_type` spelling of one [`GasKind`].
pub fn gas_kind_name(gas: GasKind) -> &'static str {
    match gas {
        GasKind::Air => "Air",
        GasKind::Argon => "Argon",
        GasKind::Krypton => "Krypton",
        GasKind::Xenon => "Xenon",
    }
}

fn encode_constructions(model: &Model, document: &mut Object, material_name_of: &dyn Fn(EntityId) -> Option<String>, diagnostics: &mut Vec<Notice>) {
    const LAYER_KEYS: [&str; 10] = ["outside_layer", "layer_2", "layer_3", "layer_4", "layer_5", "layer_6", "layer_7", "layer_8", "layer_9", "layer_10"];
    let mut glazing: Vec<(String, Value)> = Vec::new();
    let mut constructions: Vec<(String, Value)> = Vec::new();
    for construction in &model.constructions {
        let name = entity_name("Construction", construction.id, &construction.name);
        if construction.layer_material_ids.len() > LAYER_KEYS.len() {
            diagnostics.push(notice("epjson.construction.too-many-layers", "Construction", &name, format!("only {} of {} layers are written", LAYER_KEYS.len(), construction.layer_material_ids.len()), format!("nur {} von {} Schichten werden geschrieben", LAYER_KEYS.len(), construction.layer_material_ids.len())));
        }
        let layers: Vec<(String, Value)> = construction
            .layer_material_ids
            .iter()
            .take(LAYER_KEYS.len())
            .enumerate()
            .filter_map(|(index, id)| match material_name_of(*id) {
                Some(material) => Some(field(LAYER_KEYS[index], material)),
                None => {
                    diagnostics.push(notice("epjson.construction.unknown-layer", "Construction", &name, format!("layer {index} refers to material {}, which the model does not define", id.0), format!("Schicht {index} verweist auf das Material {}, das das Modell nicht enthält", id.0)));
                    None
                }
            })
            .collect();
        constructions.push(entry(name, layers));
    }
    for window in &model.fenestrations {
        let name = entity_name("Fenestration", window.id, &window.name);
        let material = glazing_material_name(&name);
        glazing.push(entry(material.clone(), [field("u_factor", window.u_value_w_m2k), field("solar_heat_gain_coefficient", window.shgc), field("visible_transmittance", window.vlt)]));
        if glazing_stack(model, window).is_none() {
            if let Some(missing) = window.glazing_construction_id {
                diagnostics.push(notice("epjson.fenestration.dangling-glazing-construction", "FenestrationSurface:Detailed", &name, format!("glazing construction {} is missing; the window is written with its simple glazing values", missing.0), format!("der Verglasungsaufbau {} fehlt; das Fenster wird mit seinen einfachen Verglasungswerten geschrieben", missing.0)));
            }
            constructions.push(entry(glazing_construction_name(&name), [field("outside_layer", material)]));
        }
        if window.frame_conductance_w_k > 0.0 || window.divider_conductance_w_k > 0.0 {
            diagnostics.push(notice("epjson.fenestration.frame-dropped", "FenestrationSurface:Detailed", &name, "the frame and divider conductance is not written", "der Leitwert von Rahmen und Sprossen wird nicht geschrieben"));
        }
    }
    if !glazing.is_empty() {
        document.insert("WindowMaterial:SimpleGlazingSystem", Value::Object(Object::from_iter(glazing)));
    }
    if !constructions.is_empty() {
        document.insert("Construction", Value::Object(Object::from_iter(constructions)));
    }
}

fn encode_zones(model: &Model, document: &mut Object) {
    let zones: Vec<(String, Value)> = model
        .zones
        .iter()
        .map(|zone| {
            entry(
                entity_name("Zone", zone.id, &zone.name),
                [
                    field("direction_of_relative_north", 0.0),
                    field("x_origin", 0.0),
                    field("y_origin", 0.0),
                    field("z_origin", 0.0),
                    field("multiplier", zone.multiplier.max(1) as i64),
                    field("volume", zone.volume_m3),
                    field("part_of_total_floor_area", yes_no(zone.part_of_total_floor_area)),
                ],
            )
        })
        .collect();
    if !zones.is_empty() {
        document.insert("Zone", Value::Object(Object::from_iter(zones)));
    }
    let spaces: Vec<(String, Value)> = model
        .spaces
        .iter()
        .filter_map(|space| {
            let zone = model.zones.iter().find(|zone| zone.id == space.zone_id)?;
            Some(entry(entity_name("Space", space.id, &space.name), [field("zone_name", entity_name("Zone", zone.id, &zone.name)), field("floor_area", space.floor_area_m2)]))
        })
        .collect();
    if !spaces.is_empty() {
        document.insert("Space", Value::Object(Object::from_iter(spaces)));
    }
}

fn encode_shading(model: &Model, document: &mut Object) {
    let shades: Vec<(String, Value)> = model
        .shading_surfaces
        .iter()
        .map(|shade| {
            let mut fields = vec![("vertices".to_string(), Value::Array(shade.vertices_m.iter().copied().map(vertex_value).collect()))];
            if let Some(schedule) = shade.transmittance_schedule_id {
                fields.push(field("transmittance_schedule_name", schedule_name(schedule)));
            }
            entry(entity_name("Shading", shade.id, &shade.name), fields)
        })
        .collect();
    if !shades.is_empty() {
        if !document.contains_key("Shading:Building:Detailed") { document.insert("Shading:Building:Detailed", Value::Object(Object::new())); }
        if let Some(Value::Object(combined)) = document.get_mut("Shading:Building:Detailed") {
            for (name, value) in shades { combined.insert(name, value); }
        }
    }
}

/// 🚫️ Reports every entity of a collection the written object subset has no counterpart for.
fn report_unwritten(model: &Model, diagnostics: &mut Vec<Notice>) {
    for design in &model.air_system_designs {
        diagnostics.push(notice(
            "epjson.air-system-design-unsupported", "AirSystemDesign", &design.id.0.to_string(),
            "has no equivalent in this EnergyPlus export. Save the Energy model as JSON to keep its central-air design",
            "hat in diesem EnergyPlus-Export keine Entsprechung. Speichern Sie das Energiemodell als JSON, um die zentrale Lüftungsauslegung zu behalten",
        ));
    }
    for ventilation in &model.mechanical_ventilations {
        diagnostics.push(notice(
            "epjson.mechanical-ventilation-unsupported", "MechanicalVentilation", &ventilation.id.0.to_string(),
            "has no equivalent in this EnergyPlus export. Save the Energy model as JSON to keep its ventilation settings",
            "hat in diesem EnergyPlus-Export keine Entsprechung. Speichern Sie das Energiemodell als JSON, um die Lüftungseinstellungen zu behalten",
        ));
    }
    let mut unwritten = |kind: &str, names: Vec<String>| {
        for name in names {
            diagnostics.push(notice("epjson.entity.not-written", kind, &name, "is not written to the EnergyPlus file", "wird nicht in die EnergyPlus-Datei geschrieben"));
        }
    };
    let id = |value: EntityId| value.0.to_string();
    for space in &model.spaces {
        if !model.zones.iter().any(|zone| zone.id == space.zone_id) {
            unwritten("Space", vec![entity_name("Space", space.id, &space.name)]);
        }
    }
    unwritten("Humidistat", model.humidistats.iter().map(|row| id(row.id)).collect());
    unwritten("SetpointManager", model.setpoint_managers.iter().map(|row| entity_name("SetpointManager", row.id, &row.name)).collect());
    unwritten("ZoneEquipment", model.zone_equipment.iter().map(|row| id(row.id)).collect());
    unwritten("AirLoop", model.air_loops.iter().map(|row| entity_name("AirLoop", row.id, &row.name)).collect());
    unwritten("PlantLoop", model.plant_loops.iter().map(|row| entity_name("PlantLoop", row.id, &row.name)).collect());
    unwritten("OutdoorAirSystem", model.outdoor_air_systems.iter().map(|row| id(row.id)).collect());
    unwritten("SpaceList", model.space_lists.iter().map(|row| entity_name("SpaceList", row.id, &row.name)).collect());
    unwritten("ThermalEnclosure", model.thermal_enclosures.iter().map(|row| entity_name("ThermalEnclosure", row.id, &row.name)).collect());
    unwritten("AirflowNetwork", model.airflow_network.iter().map(|_| "1".to_string()).collect());
    unwritten("ElectricalLoadCenter", model.electrical_load_centers.iter().map(|row| entity_name("ElectricalLoadCenter", row.id, &row.name)).collect());
    unwritten("PvSystem", model.pv_systems.iter().map(|row| id(row.id)).collect());
    unwritten("Battery", model.battery_storage.iter().map(|row| id(row.id)).collect());
    unwritten("ServiceHotWater", model.shw_systems.iter().map(|row| id(row.id)).collect());
    unwritten("SolarThermal", model.solar_thermal_systems.iter().map(|row| id(row.id)).collect());
    unwritten("Refrigeration", model.refrigeration_systems.iter().map(|row| id(row.id)).collect());
    unwritten("WaterSystem", model.water_systems.iter().map(|row| id(row.id)).collect());
    unwritten("Fault", model.faults.iter().map(|row| id(row.id)).collect());
    unwritten("DaylightZone", model.daylight_zones.iter().map(|row| id(row.id)).collect());
    unwritten("RoomAirModel", model.room_air_models.iter().map(|row| id(row.zone_id)).collect());
    for zone in &model.zones {
        if zone.conditioned && !model.ideal_loads.iter().any(|system| system.zone_id == zone.id) {
            diagnostics.push(notice("epjson.zone.conditioning-dropped", "Zone", &entity_name("Zone", zone.id, &zone.name), "is marked conditioned but has no ideal loads system, so EnergyPlus will not condition it", "ist als konditioniert markiert, hat aber kein ideales Lastsystem, EnergyPlus konditioniert sie daher nicht"));
        }
    }
}

fn encode_surfaces(model: &Model, document: &mut Object, zone_name_of: &dyn Fn(EntityId) -> Option<String>, construction_name_of: &dyn Fn(EntityId) -> Option<String>, diagnostics: &mut Vec<Notice>) {
    let mut surfaces: Vec<(String, Value)> = Vec::new();
    for surface in &model.surfaces {
        let name = entity_name("Surface", surface.id, &surface.name);
        let (Some(zone), Some(construction)) = (zone_name_of(surface.zone_id), construction_name_of(surface.construction_id)) else {
            diagnostics.push(notice("epjson.surface.dangling-reference", "BuildingSurface:Detailed", &name, "not written, its zone or construction is missing", "nicht geschrieben, Zone oder Aufbau fehlt"));
            continue;
        };
        if surface.multiplier > 1 {
            diagnostics.push(notice("epjson.surface.multiplier-dropped", "BuildingSurface:Detailed", &name, "the multiplier is not written, the surface counts once", "der Multiplikator wird nicht geschrieben, die Fläche zählt einmal"));
        }
        let mut fields = vec![
            field("surface_type", surface_type(surface.class)),
            field("construction_name", construction),
            field("zone_name", zone),
            field("outside_boundary_condition", boundary(&surface.outside_boundary_condition)),
            field("sun_exposure", if surface.sun_exposed { "SunExposed" } else { "NoSun" }),
            field("wind_exposure", if surface.wind_exposed { "WindExposed" } else { "NoWind" }),
        ];
        if let OutsideBoundary::Interzone(other) = surface.outside_boundary_condition {
            match model.surfaces.iter().find(|candidate| candidate.id == other) {
                Some(peer) => {
                    fields[3] = field("outside_boundary_condition", "Surface");
                    fields.push(field("outside_boundary_condition_object", entity_name("Surface", peer.id, &peer.name)));
                }
                None => {
                    fields[3] = field("outside_boundary_condition", "Adiabatic");
                    diagnostics.push(notice("epjson.surface.dangling-interzone", "BuildingSurface:Detailed", &name, format!("partner surface {} is missing; written as adiabatic", other.0), format!("die Partnerfläche {} fehlt; als adiabat geschrieben", other.0)));
                }
            }
        }
        fields.push(("vertices".to_string(), Value::Array(upper_left_first(&surface.vertices_m).into_iter().map(vertex_value).collect())));
        surfaces.push(entry(name, fields));
    }
    if !surfaces.is_empty() {
        document.insert("BuildingSurface:Detailed", Value::Object(Object::from_iter(surfaces)));
    }

    let surface_index: std::collections::HashMap<_, _> = model.surfaces.iter().map(|surface| (surface.id, surface)).collect();
    let mut hosted_windows = std::collections::HashMap::<_, Vec<_>>::new();
    for window in &model.fenestrations {
        hosted_windows.entry(window.surface_id).or_default().push(window);
    }
    let mut door_counts = std::collections::HashMap::<_, usize>::new();
    for door in &model.doors {
        *door_counts.entry(door.surface_id).or_default() += 1;
    }
    let mut apertures: Vec<(String, Value)> = Vec::new();
    let mut aperture_names: std::collections::HashSet<String> = model.fenestrations.iter().map(|window| entity_name("Fenestration", window.id, &window.name).to_lowercase()).collect();
    let mut projection_shades: Vec<(String, Value)> = Vec::new();
    let mut shade_names: std::collections::HashSet<String> = model.shading_surfaces.iter().map(|shade| entity_name("Shading", shade.id, &shade.name).to_lowercase()).collect();
    let mut overhangs: Vec<(String, Value)> = Vec::new();
    let mut fins: Vec<(String, Value)> = Vec::new();
    for surface in &model.surfaces {
        let Some(hosted) = hosted_windows.get(&surface.id) else { continue };
        let bay_count = hosted.len() + door_counts.get(&surface.id).copied().unwrap_or_default();
        for (index, window) in hosted.iter().enumerate() {
            let name = entity_name("Fenestration", window.id, &window.name);
            if zone_name_of(surface.zone_id).is_none() || construction_name_of(surface.construction_id).is_none() {
                diagnostics.push(notice("epjson.fenestration.host-unsupported", "FenestrationSurface:Detailed", &name, "not written, its host surface cannot be written", "nicht geschrieben, die Trägerfläche kann nicht geschrieben werden"));
                continue;
            }
            let Some(mut rectangle) = aperture_rectangle(surface, window, index, bay_count) else {
                diagnostics.push(notice("epjson.fenestration.geometry-unsupported", "FenestrationSurface:Detailed", &name, "not written, no rectangle fits the host surface and area", "nicht geschrieben, aus Trägerfläche und Fläche ergibt sich kein Rechteck"));
                continue;
            };
            let Some((triangles, split)) = opening_partition(surface, &mut rectangle) else {
                diagnostics.push(notice("epjson.fenestration.geometry-unsupported", "FenestrationSurface:Detailed", &name, "not written, its polygon is not a simple planar ring on its host", "nicht geschrieben, das Polygon ist kein einfaches ebenes Polygon auf der Trägerfläche"));
                continue;
            };
            let rectangular = convex_quad && (0..4).all(|i| {
                let a = rectangle[i];
                let b = rectangle[(i + 1) % 4];
                let c = rectangle[(i + 2) % 4];
                let ab = std::array::from_fn::<_, 3, _>(|axis| b[axis] - a[axis]);
                let bc = std::array::from_fn::<_, 3, _>(|axis| c[axis] - b[axis]);
                let product = (0..3).map(|axis| ab[axis] * bc[axis]).sum::<f64>();
                let scale = (0..3).map(|axis| ab[axis] * ab[axis]).sum::<f64>().sqrt() * (0..3).map(|axis| bc[axis] * bc[axis]).sum::<f64>().sqrt();
                product.abs() <= 1e-9 * scale
            });
            let ordered = upper_left_first(&rectangle);
            let distance = |a: Vec3, b: Vec3| (0..3).map(|axis| (a[axis] - b[axis]).powi(2)).sum::<f64>().sqrt();
            let (height, width) = (distance(ordered[0], ordered[1]), distance(ordered[1], ordered[2]));
            let host_normal = surface_normal(&surface.vertices_m);
            let aligned = rectangular && host_normal.is_some_and(|normal| {
                let (right, up) = surface_basis(normal);
                let projection = |a: Vec3, b: Vec3, axis: Vec3| (0..3).map(|i| (a[i] - b[i]) * axis[i]).sum::<f64>().abs();
                projection(ordered[0], ordered[1], right) <= 1e-9 * height && projection(ordered[1], ordered[2], up) <= 1e-9 * width
            });
            let dimensions_valid = [window.overhang_depth_m, window.fin_depth_m, window.overhang_offset_m, window.fin_offset_m].iter().all(|value| value.is_finite() && *value >= 0.0);
            let mut casters = Vec::new();
            if !aligned && dimensions_valid && (window.overhang_depth_m > 0.0 || window.fin_depth_m > 0.0) {
                if let Some(mut projection) = host_normal.zip(surface.vertices_m.first().copied()).and_then(|(normal, origin)| crate::thermal_geometry::ApertureProjection::new(normal, origin)) {
                    if rectangle.iter().all(|vertex| projection.include(*vertex)) {
                        for (index, depth, offset) in [(0, window.overhang_depth_m, window.overhang_offset_m), (1, window.fin_depth_m, window.fin_offset_m), (2, window.fin_depth_m, window.fin_offset_m)] {
                            if depth > 0.0 {
                                if let Some(vertices) = projection.caster(index, depth, offset) { casters.push((index, vertices)); }
                            }
                        }
                    }
                }
            }
            let expected = usize::from(window.overhang_depth_m > 0.0) + 2 * usize::from(window.fin_depth_m > 0.0);
            if !dimensions_valid || (!aligned && casters.len() != expected) {
                diagnostics.push(notice("epjson.fenestration.shading-unsupported", "FenestrationSurface:Detailed", &name, "not written, its projected shading has invalid geometry or dimensions", "nicht geschrieben, die Verschattung hat ungültige Geometrie oder Maße"));
                continue;
            }
            for (index, vertices) in casters {
                let mut shade_name = format!("{name} Projection {}", index + 1);
                while !shade_names.insert(shade_name.to_lowercase()) { shade_name.push_str("_"); }
                projection_shades.push(entry(shade_name, [("vertices".to_string(), Value::Array(vertices.into_iter().map(vertex_value).collect()))]));
            }
            let construction = glazing_stack(model, window).map_or_else(|| glazing_construction_name(&name), |stack| entity_name("Construction", stack.id, &stack.name));
            let rings: Vec<Vec<Vec3>> = if split { triangles.iter().map(|triangle| triangle.iter().map(|index| rectangle[*index]).collect()).collect() } else { vec![rectangle] };
            for (index, ring) in rings.iter().enumerate() {
                let part_name = if split {
                    let mut candidate = format!("{name} Triangle {}", index + 1);
                    while !aperture_names.insert(candidate.to_lowercase()) { candidate.push_str("_"); }
                    candidate
                } else { name.clone() };
                let mut fields = vec![field("surface_type", "Window"), field("construction_name", construction.clone()), field("building_surface_name", entity_name("Surface", surface.id, &surface.name))];
                if ring.len() == 3 { fields.push(field("number_of_vertices", 3i64)); }
                for (corner, vertex) in upper_left_first(ring).iter().enumerate() {
                    fields.push(field(&format!("vertex_{}_x_coordinate", corner + 1), vertex[0]));
                    fields.push(field(&format!("vertex_{}_y_coordinate", corner + 1), vertex[1]));
                    fields.push(field(&format!("vertex_{}_z_coordinate", corner + 1), vertex[2]));
                }
                apertures.push(entry(part_name, fields));
            }
            if aligned && window.overhang_depth_m > 0.0 {
                overhangs.push(entry(
                    format!("{name} Overhang"),
                    [
                        field("window_or_door_name", name.clone()),
                        field("height_above_window_or_door", window.overhang_offset_m),
                        field("tilt_angle_from_window_door", 90.0),
                        field("left_extension_from_window_door_width", 0.0),
                        field("right_extension_from_window_door_width", 0.0),
                        field("depth_as_fraction_of_window_door_height", window.overhang_depth_m / height),
                    ],
                ));
            }
            if aligned && window.fin_depth_m > 0.0 {
                fins.push(entry(
                    format!("{name} Fins"),
                    [
                        field("window_or_door_name", name.clone()),
                        field("left_extension_from_window_door", window.fin_offset_m),
                        field("left_distance_above_top_of_window", 0.0),
                        field("left_distance_below_bottom_of_window", 0.0),
                        field("left_tilt_angle_from_window_door", 90.0),
                        field("left_depth_as_fraction_of_window_door_width", window.fin_depth_m / width),
                        field("right_extension_from_window_door", window.fin_offset_m),
                        field("right_distance_above_top_of_window", 0.0),
                        field("right_distance_below_bottom_of_window", 0.0),
                        field("right_tilt_angle_from_window_door", 90.0),
                        field("right_depth_as_fraction_of_window_door_width", window.fin_depth_m / width),
                    ],
                ));
            }
        }
    }
    for window in &model.fenestrations {
        if !surface_index.contains_key(&window.surface_id) {
            diagnostics.push(notice("epjson.fenestration.host-unsupported", "FenestrationSurface:Detailed", &entity_name("Fenestration", window.id, &window.name), "not written, its host surface is missing", "nicht geschrieben, die Trägerfläche fehlt"));
        }
    }
    if !projection_shades.is_empty() {
        document.insert("Shading:Building:Detailed", Value::Object(Object::from_iter(projection_shades)));
    }
    super::openings::encode_openings(model, document, apertures, &surface_index, diagnostics);
    if !overhangs.is_empty() {
        document.insert("Shading:Overhang:Projection", Value::Object(Object::from_iter(overhangs)));
    }
    if !fins.is_empty() {
        document.insert("Shading:Fin:Projection", Value::Object(Object::from_iter(fins)));
    }
}

fn encode_gains(model: &Model, document: &mut Object, zone_name_of: &dyn Fn(EntityId) -> Option<String>, diagnostics: &mut Vec<Notice>) {
    let mut infiltrations: Vec<(String, Value)> = Vec::new();
    let wall_exchange = model.infiltrations.iter().any(|row| row.method == InfiltrationMethod::PerExteriorWallArea).then(|| WallInfiltrationExchange::from_document(document)).flatten();
    let wall_zones = wall_exchange.as_ref().map(|exchange| exchange.model_zone_ids(model, |zone| zone_name_of(zone.id).unwrap_or_default(), |surface| entity_name("Surface", surface.id, &surface.name)));
    for infiltration in &model.infiltrations {
        let name = entity_name("Infiltration", infiltration.id, "");
        let Some(zone) = zone_name_of(infiltration.zone_id) else {
            diagnostics.push(notice("epjson.infiltration.dangling-zone", "ZoneInfiltration:DesignFlowRate", &name, "not written, its zone is missing", "nicht geschrieben, die Zone fehlt"));
            continue;
        };
        let (method, magnitude) = match infiltration.method {
            InfiltrationMethod::ScheduledAch => ("AirChanges/Hour", field("air_changes_per_hour", infiltration.design_flow_ach)),
            InfiltrationMethod::PerExteriorArea => ("Flow/ExteriorArea", field("flow_rate_per_exterior_surface_area", infiltration.flow_per_exterior_area_m3_s_m2)),
            InfiltrationMethod::PerExteriorWallArea => {
                let exact = wall_exchange.as_ref().zip(wall_zones.as_ref()).is_some_and(|(exchange, zones)|
                    exchange.supports_schedule(&schedule_name(infiltration.schedule_id)) && zones.get(&zone.trim().to_ascii_lowercase()) == Some(&infiltration.zone_id));
                if !exact {
                    diagnostics.push(notice("epjson.infiltration.wall-basis-unsupported", "ZoneInfiltration:DesignFlowRate", &name, "the exact outside-wall basis or constant fraction schedule could not be written", "die exakte Außenwandfläche oder der konstante Anteilszeitplan konnte nicht geschrieben werden"));
                    continue;
                }
                ("Flow/ExteriorWallArea", field("flow_rate_per_exterior_surface_area", infiltration.flow_per_exterior_area_m3_s_m2))
            }
            InfiltrationMethod::EffectiveLeakageArea | InfiltrationMethod::WindAndStack => {
                diagnostics.push(notice("epjson.infiltration.method-unsupported", "ZoneInfiltration:DesignFlowRate", &name, "the leakage-area and wind-and-stack methods cannot be written", "die Methoden mit Leckagefläche und Wind und Auftrieb können nicht geschrieben werden"));
                continue;
            }
        };
        let [constant, temperature, velocity, velocity_squared] = CONSTANT_DESIGN_FLOW_COEFFICIENTS;
        infiltrations.push(entry(
            format!("{zone} Infiltration {}", infiltration.id.0),
            [
                field("zone_or_zonelist_or_space_or_spacelist_name", zone),
                field("schedule_name", schedule_name(infiltration.schedule_id)),
                field("design_flow_rate_calculation_method", method),
                magnitude,
                field("constant_term_coefficient", constant),
                field("temperature_term_coefficient", temperature),
                field("velocity_term_coefficient", velocity),
                field("velocity_squared_term_coefficient", velocity_squared),
            ],
        ));
    }
    if !infiltrations.is_empty() {
        document.insert("ZoneInfiltration:DesignFlowRate", Value::Object(Object::from_iter(infiltrations)));
    }

    let mut people: Vec<(String, Value)> = Vec::new();
    for occupancy in &model.people {
        let Some(zone) = zone_name_of(occupancy.zone_id) else {
            diagnostics.push(notice("epjson.gain.zone-missing", "People", &occupancy.id.0.to_string(), "not written, its zone is missing", "nicht geschrieben, die Zone fehlt"));
            continue;
        };
        if occupancy.latent_fraction != 0.0 && (occupancy.sensible_fraction + occupancy.latent_fraction - 1.0).abs() > 1e-9 {
            diagnostics.push(notice("epjson.gain.latent-derived", "People", &format!("{zone} People {}", occupancy.id.0), "EnergyPlus derives the latent fraction from the sensible fraction", "EnergyPlus leitet den latenten Anteil aus dem sensiblen ab"));
        }
        people.push(entry(
            format!("{zone} People {}", occupancy.id.0),
            [
                field("zone_or_zonelist_or_space_or_spacelist_name", zone),
                field("number_of_people_schedule_name", schedule_name(occupancy.schedule_id)),
                field("number_of_people_calculation_method", "People/Area"),
                field("people_per_floor_area", occupancy.people_per_area),
                field("fraction_radiant", occupancy.radiant_fraction),
                field("sensible_heat_fraction", occupancy.sensible_fraction),
                field("activity_level_schedule_name", schedule_name(occupancy.activity_schedule_id)),
            ],
        ));
    }
    if !people.is_empty() {
        document.insert("People", Value::Object(Object::from_iter(people)));
    }

    let mut lights: Vec<(String, Value)> = Vec::new();
    for lighting in &model.lighting {
        let Some(zone) = zone_name_of(lighting.zone_id) else {
            diagnostics.push(notice("epjson.gain.zone-missing", "Lights", &lighting.id.0.to_string(), "not written, its zone is missing", "nicht geschrieben, die Zone fehlt"));
            continue;
        };
        lights.push(entry(
            format!("{zone} Lights {}", lighting.id.0),
            [
                field("zone_or_zonelist_or_space_or_spacelist_name", zone),
                field("schedule_name", schedule_name(lighting.schedule_id)),
                field("design_level_calculation_method", "Watts/Area"),
                field("watts_per_floor_area", lighting.watts_per_area),
                field("return_air_fraction", lighting.return_air_fraction),
                field("fraction_radiant", lighting.radiant_fraction),
                field("fraction_visible", lighting.visible_fraction),
            ],
        ));
    }
    if !lights.is_empty() {
        document.insert("Lights", Value::Object(Object::from_iter(lights)));
    }

    let mut equipment: Vec<(String, Value)> = Vec::new();
    for gain in &model.equipment {
        let Some(zone) = zone_name_of(gain.zone_id) else {
            diagnostics.push(notice("epjson.gain.zone-missing", "ElectricEquipment", &gain.id.0.to_string(), "not written, its zone is missing", "nicht geschrieben, die Zone fehlt"));
            continue;
        };
        equipment.push(entry(
            format!("{zone} Equipment {}", gain.id.0),
            [
                field("zone_or_zonelist_or_space_or_spacelist_name", zone),
                field("schedule_name", schedule_name(gain.schedule_id)),
                field("design_level_calculation_method", "Watts/Area"),
                field("watts_per_floor_area", gain.watts_per_area),
                field("fraction_latent", gain.latent_fraction),
                field("fraction_radiant", gain.radiant_fraction),
                field("fraction_lost", 0.0),
            ],
        ));
    }
    if !equipment.is_empty() {
        document.insert("ElectricEquipment", Value::Object(Object::from_iter(equipment)));
    }
}

fn encode_hvac(model: &Model, document: &mut Object, zone_name_of: &dyn Fn(EntityId) -> Option<String>, diagnostics: &mut Vec<Notice>) {
    let mut setpoints: Vec<(String, Value)> = Vec::new();
    let mut controls: Vec<(String, Value)> = Vec::new();
    for thermostat in &model.thermostats {
        let Some(zone) = zone_name_of(thermostat.zone_id) else {
            diagnostics.push(notice("epjson.thermostat.dangling-zone", "ZoneControl:Thermostat", &entity_name("Thermostat", thermostat.id, ""), "not written, its zone is missing", "nicht geschrieben, die Zone fehlt"));
            continue;
        };
        if thermostat.heating_throttle_range_k != 0.0 || thermostat.cooling_throttle_range_k != 0.0 {
            diagnostics.push(notice("epjson.thermostat.throttle-range-dropped", "ZoneControl:Thermostat", &thermostat_name(&zone), "the throttling ranges are not written", "die Regelbereiche werden nicht geschrieben"));
        }
        setpoints.push(entry(
            dual_setpoint_name(&zone),
            [field("heating_setpoint_temperature_schedule_name", schedule_name(thermostat.heating_setpoint_schedule_id)), field("cooling_setpoint_temperature_schedule_name", schedule_name(thermostat.cooling_setpoint_schedule_id))],
        ));
        controls.push(entry(
            thermostat_name(&zone),
            [field("zone_or_zonelist_name", zone.clone()), field("control_type_schedule_name", DUAL_SETPOINT_CONTROL_SCHEDULE), field("control_1_object_type", "ThermostatSetpoint:DualSetpoint"), field("control_1_name", dual_setpoint_name(&zone))],
        ));
    }
    if !setpoints.is_empty() {
        document.insert("ThermostatSetpoint:DualSetpoint", Value::Object(Object::from_iter(setpoints)));
        document.insert("ZoneControl:Thermostat", Value::Object(Object::from_iter(controls)));
    }

    let mut systems: Vec<(String, Value)> = Vec::new();
    let mut lists: Vec<(String, Value)> = Vec::new();
    let mut connections: Vec<(String, Value)> = Vec::new();
    let mut node_lists: Vec<(String, Value)> = Vec::new();
    for ideal in &model.ideal_loads {
        let Some(zone) = zone_name_of(ideal.zone_id) else {
            diagnostics.push(notice("epjson.ideal-loads.dangling-zone", "ZoneHVAC:IdealLoadsAirSystem", &entity_name("IdealLoads", ideal.id, ""), "not written, its zone is missing", "nicht geschrieben, die Zone fehlt"));
            continue;
        };
        if ideal.outdoor_air_per_person_m3_s > 0.0 || ideal.outdoor_air_per_area_m3_s_m2 > 0.0 {
            diagnostics.push(notice("epjson.ideal-loads.outdoor-air-dropped", "ZoneHVAC:IdealLoadsAirSystem", &ideal_loads_name(&zone), "the outdoor air rates are not written, the system runs without outdoor air", "die Außenluftraten werden nicht geschrieben, das System läuft ohne Außenluft"));
        }
        let mut fields =
            vec![field("zone_supply_air_node_name", supply_node_name(&zone)), field("maximum_heating_supply_air_temperature", ideal.max_heating_supply_air_temp_c), field("minimum_cooling_supply_air_temperature", ideal.min_cooling_supply_air_temp_c)];
        match ideal.max_heating_capacity_w {
            Some(capacity) => {
                fields.push(field("heating_limit", "LimitCapacity"));
                fields.push(field("maximum_sensible_heating_capacity", capacity));
            }
            None => fields.push(field("heating_limit", "NoLimit")),
        }
        match ideal.max_cooling_capacity_w {
            Some(capacity) => {
                fields.push(field("cooling_limit", "LimitCapacity"));
                fields.push(field("maximum_total_cooling_capacity", capacity));
            }
            None => fields.push(field("cooling_limit", "NoLimit")),
        }
        fields.push(field("dehumidification_control_type", "None"));
        systems.push(entry(ideal_loads_name(&zone), fields));
        lists.push(entry(
            equipment_list_name(&zone),
            [
                field("load_distribution_scheme", "SequentialLoad"),
                (
                    "equipment".to_string(),
                    Value::Array(vec![Value::Object(Object::from_iter([
                        field("zone_equipment_object_type", "ZoneHVAC:IdealLoadsAirSystem"),
                        field("zone_equipment_name", ideal_loads_name(&zone)),
                        field("zone_equipment_cooling_sequence", 1i64),
                        field("zone_equipment_heating_or_no_load_sequence", 1i64),
                    ]))]),
                ),
            ],
        ));
        node_lists.push(entry(inlet_node_list_name(&zone), [("nodes".to_string(), Value::Array(vec![Value::Object(Object::from_iter([field("node_name", supply_node_name(&zone))]))]))]));
        connections.push(entry(
            zone.clone(),
            [
                field("zone_name", zone.clone()),
                field("zone_conditioning_equipment_list_name", equipment_list_name(&zone)),
                field("zone_air_inlet_node_or_nodelist_name", inlet_node_list_name(&zone)),
                field("zone_air_node_name", zone_air_node_name(&zone)),
                field("zone_return_air_node_or_nodelist_name", return_node_name(&zone)),
            ],
        ));
    }
    if !systems.is_empty() {
        document.insert("ZoneHVAC:IdealLoadsAirSystem", Value::Object(Object::from_iter(systems)));
        document.insert("ZoneHVAC:EquipmentList", Value::Object(Object::from_iter(lists)));
        document.insert("ZoneHVAC:EquipmentConnections", Value::Object(Object::from_iter(connections)));
        document.insert("NodeList", Value::Object(Object::from_iter(node_lists)));
    }

    for object in &model.sizing_objects {
        diagnostics.push(notice("epjson.sizing.settings-approximated", "Sizing:Zone", &zone_name_of(object.zone_id).unwrap_or_else(|| object.id.0.to_string()), "written with fixed design supply temperatures and humidity ratios", "mit festen Auslegungswerten für Zulufttemperatur und Feuchte geschrieben"));
    }
    let sizing: Vec<(String, Value)> = model
        .sizing_objects
        .iter()
        .filter_map(|object| {
            let zone = zone_name_of(object.zone_id)?;
            Some(entry(
                format!("{zone} Sizing {}", object.id.0),
                [
                    field("zone_or_zonelist_name", zone),
                    field("zone_cooling_design_supply_air_temperature", 13.0),
                    field("zone_heating_design_supply_air_temperature", 50.0),
                    field("zone_cooling_design_supply_air_humidity_ratio", 0.0085),
                    field("zone_heating_design_supply_air_humidity_ratio", 0.008),
                ],
            ))
        })
        .collect();
    if !sizing.is_empty() {
        document.insert("Sizing:Zone", Value::Object(Object::from_iter(sizing)));
    }
}

fn encode_outputs(model: &Model, document: &mut Object) {
    let mut variables: Vec<(String, Value)> = Vec::new();
    for (index, name) in CONTRACT_OUTPUT_VARIABLES.iter().enumerate() {
        variables.push(entry(format!("Output:Variable {}", index + 1), [field("key_value", "*"), field("variable_name", *name), field("reporting_frequency", "Hourly")]));
    }
    for (index, requested) in model.output_variables.iter().enumerate() {
        if is_contract_output(&requested.name, &requested.key, requested.reporting_frequency) {
            continue;
        }
        let frequency = match requested.reporting_frequency {
            crate::model::OutputReportFrequency::Timestep => "Detailed",
            crate::model::OutputReportFrequency::Hourly => "Hourly",
            crate::model::OutputReportFrequency::Daily => "Daily",
            crate::model::OutputReportFrequency::Monthly => "Monthly",
            crate::model::OutputReportFrequency::RunPeriod => "RunPeriod",
        };
        let key = if requested.key.trim().is_empty() { "*".to_string() } else { requested.key.clone() };
        variables.push(entry(format!("Output:Variable {}", CONTRACT_OUTPUT_VARIABLES.len() + index + 1), [field("key_value", key), field("variable_name", requested.name.as_str()), field("reporting_frequency", frequency)]));
    }
    document.insert("Output:Variable", Value::Object(Object::from_iter(variables)));
    document.insert("Output:Meter", Value::Object(Object::from_iter(CONTRACT_OUTPUT_METERS.iter().enumerate().map(|(index, meter)| entry(format!("Output:Meter {}", index + 1), [field("key_name", *meter), field("reporting_frequency", "Hourly")])))));
    document.insert("Output:SQLite", Value::Object(Object::from_iter([entry("Output:SQLite 1", [field("option_type", "SimpleAndTabular")])])));
}
//#endregion 🔖️Encoder
