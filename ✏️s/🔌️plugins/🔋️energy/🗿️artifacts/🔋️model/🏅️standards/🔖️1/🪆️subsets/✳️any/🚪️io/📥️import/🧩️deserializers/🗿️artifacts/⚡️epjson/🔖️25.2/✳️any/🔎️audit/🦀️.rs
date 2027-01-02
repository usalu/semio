//! 🔎️ The field audit: every field of a decoded object type that the decoder neither reads nor can ignore without changing the result is noticed.

use super::*;

/// 📏️ One object type, the fields the decoder reads and the field values that equal what the model does anyway.
struct FieldRule {
    kind: &'static str,
    read: &'static [&'static str],
    neutral: &'static [(&'static str, &'static str)],
}

const LAYERS: &[&str] = &["outside_layer", "layer_2", "layer_3", "layer_4", "layer_5", "layer_6", "layer_7", "layer_8", "layer_9", "layer_10"];
const ABSORPTANCES: [&str; 3] = ["thermal_absorptance", "solar_absorptance", "visible_absorptance"];

const RULES: &[FieldRule] = &[
    FieldRule { kind: "Version", read: &["version_identifier"], neutral: &[] },
    FieldRule { kind: "SimulationControl", read: &["do_zone_sizing_calculation"], neutral: &[("do_system_sizing_calculation", "No"), ("do_plant_sizing_calculation", "No"), ("run_simulation_for_sizing_periods", "No"), ("run_simulation_for_weather_file_run_periods", "Yes")] },
    FieldRule { kind: "Building", read: &["north_axis"], neutral: &[("terrain", "Country"), ("solar_distribution", "FullInteriorAndExterior")] },
    FieldRule { kind: "ShadowCalculation", read: &[], neutral: &[("shading_calculation_method", "PolygonClipping"), ("shading_calculation_update_frequency_method", "Periodic"), ("shading_calculation_update_frequency", "1")] },
    FieldRule { kind: "Site:Location", read: &["latitude", "longitude", "time_zone", "elevation"], neutral: &[] },
    FieldRule { kind: "Site:GroundTemperature:BuildingSurface", read: &["january_ground_temperature", "february_ground_temperature", "march_ground_temperature", "april_ground_temperature", "may_ground_temperature", "june_ground_temperature", "july_ground_temperature", "august_ground_temperature", "september_ground_temperature", "october_ground_temperature", "november_ground_temperature", "december_ground_temperature"], neutral: &[] },
    FieldRule { kind: "GlobalGeometryRules", read: &["starting_vertex_position", "vertex_entry_direction", "coordinate_system", "daylighting_reference_point_coordinate_system", "rectangular_surface_coordinate_system"], neutral: &[] },
    FieldRule { kind: "Timestep", read: &[], neutral: &[("number_of_timesteps_per_hour", "6")] },
    FieldRule { kind: "RunPeriod", read: &["begin_month", "begin_day_of_month", "begin_year", "end_month", "end_day_of_month"], neutral: &[("use_weather_file_holidays_and_special_days", "No"), ("use_weather_file_daylight_saving_period", "No"), ("apply_weekend_holiday_rule", "No"), ("use_weather_file_rain_indicators", "Yes"), ("use_weather_file_snow_indicators", "Yes")] },
    FieldRule { kind: "ScheduleTypeLimits", read: &["lower_limit_value", "upper_limit_value", "numeric_type", "unit_type"], neutral: &[] },
    FieldRule { kind: "Schedule:Constant", read: &["schedule_type_limits_name", "hourly_value"], neutral: &[] },
    FieldRule { kind: "Schedule:Compact", read: &["schedule_type_limits_name", "data"], neutral: &[] },
    FieldRule { kind: "Material", read: &["roughness", "thickness", "conductivity", "density", "specific_heat", ABSORPTANCES[0], ABSORPTANCES[1], ABSORPTANCES[2]], neutral: &[] },
    FieldRule { kind: "Material:NoMass", read: &["roughness", "thermal_resistance", ABSORPTANCES[0], ABSORPTANCES[1], ABSORPTANCES[2]], neutral: &[] },
    FieldRule { kind: "WindowMaterial:Glazing", read: &["thickness", "conductivity", "solar_transmittance_at_normal_incidence", "front_side_solar_reflectance_at_normal_incidence", "back_side_solar_reflectance_at_normal_incidence", "visible_transmittance_at_normal_incidence", "front_side_visible_reflectance_at_normal_incidence", "back_side_visible_reflectance_at_normal_incidence", "infrared_transmittance_at_normal_incidence", "front_side_infrared_hemispherical_emissivity", "back_side_infrared_hemispherical_emissivity"], neutral: &[("optical_data_type", "SpectralAverage")] },
    FieldRule { kind: "WindowMaterial:Gas", read: &["gas_type", "thickness"], neutral: &[] },
    FieldRule { kind: "WindowMaterial:SimpleGlazingSystem", read: &["u_factor", "solar_heat_gain_coefficient", "visible_transmittance"], neutral: &[] },
    FieldRule { kind: "Construction", read: LAYERS, neutral: &[] },
    FieldRule { kind: "Zone", read: &["volume", "multiplier", "part_of_total_floor_area", "direction_of_relative_north", "x_origin", "y_origin", "z_origin"], neutral: &[("ceiling_height", "Autocalculate"), ("floor_area", "Autocalculate"), ("type", "1")] },
    FieldRule { kind: "Space", read: &["zone_name", "floor_area"], neutral: &[("ceiling_height", "Autocalculate"), ("volume", "Autocalculate")] },
    FieldRule { kind: "BuildingSurface:Detailed", read: &["surface_type", "construction_name", "zone_name", "outside_boundary_condition", "outside_boundary_condition_object", "sun_exposure", "wind_exposure", "vertices", "number_of_vertices"], neutral: &[("view_factor_to_ground", "Autocalculate")] },
    FieldRule { kind: "FenestrationSurface:Detailed", read: &["surface_type", "construction_name", "building_surface_name", "outside_boundary_condition_object", "number_of_vertices"], neutral: &[("view_factor_to_ground", "Autocalculate"), ("multiplier", "1")] },
    FieldRule { kind: "Shading:Building:Detailed", read: &["vertices", "number_of_vertices", "transmittance_schedule_name"], neutral: &[] },
    FieldRule { kind: "Shading:Overhang:Projection", read: &["window_or_door_name", "height_above_window_or_door", "depth_as_fraction_of_window_door_height"], neutral: &[("tilt_angle_from_window_door", "90"), ("left_extension_from_window_door_width", "0"), ("right_extension_from_window_door_width", "0")] },
    FieldRule { kind: "Shading:Fin:Projection", read: &["window_or_door_name", "left_extension_from_window_door", "left_depth_as_fraction_of_window_door_width", "right_extension_from_window_door", "right_depth_as_fraction_of_window_door_width"], neutral: &[("left_distance_above_top_of_window", "0"), ("left_distance_below_bottom_of_window", "0"), ("left_tilt_angle_from_window_door", "90"), ("right_distance_above_top_of_window", "0"), ("right_distance_below_bottom_of_window", "0"), ("right_tilt_angle_from_window_door", "90")] },
    FieldRule { kind: "ZoneList", read: &["zones"], neutral: &[] },
    FieldRule { kind: "ZoneInfiltration:DesignFlowRate", read: &["zone_or_zonelist_or_space_or_spacelist_name", "schedule_name", "design_flow_rate_calculation_method", "air_changes_per_hour", "flow_rate_per_exterior_surface_area", "constant_term_coefficient", "temperature_term_coefficient", "velocity_term_coefficient", "velocity_squared_term_coefficient"], neutral: &[("density_basis", "Outdoor")] },
    FieldRule { kind: "People", read: &["zone_or_zonelist_or_space_or_spacelist_name", "number_of_people_schedule_name", "number_of_people_calculation_method", "number_of_people", "people_per_floor_area", "floor_area_per_person", "fraction_radiant", "sensible_heat_fraction", "activity_level_schedule_name"], neutral: &[] },
    FieldRule { kind: "Lights", read: &["zone_or_zonelist_or_space_or_spacelist_name", "schedule_name", "design_level_calculation_method", "lighting_level", "watts_per_floor_area", "watts_per_person", "return_air_fraction", "fraction_radiant", "fraction_visible"], neutral: &[("fraction_replaceable", "1")] },
    FieldRule { kind: "ElectricEquipment", read: &["zone_or_zonelist_or_space_or_spacelist_name", "schedule_name", "design_level_calculation_method", "design_level", "watts_per_floor_area", "watts_per_person", "fraction_latent", "fraction_radiant"], neutral: &[("fraction_lost", "0")] },
    FieldRule { kind: "ThermostatSetpoint:DualSetpoint", read: &["heating_setpoint_temperature_schedule_name", "cooling_setpoint_temperature_schedule_name"], neutral: &[] },
    FieldRule { kind: "ZoneControl:Thermostat", read: &["zone_or_zonelist_name", "control_type_schedule_name", "control_1_object_type", "control_1_name"], neutral: &[] },
    FieldRule { kind: "ZoneHVAC:IdealLoadsAirSystem", read: &["zone_supply_air_node_name", "maximum_heating_supply_air_temperature", "minimum_cooling_supply_air_temperature", "heating_limit", "maximum_sensible_heating_capacity", "cooling_limit", "maximum_total_cooling_capacity"], neutral: &[("dehumidification_control_type", "None")] },
    FieldRule { kind: "ZoneHVAC:EquipmentList", read: &["equipment"], neutral: &[("load_distribution_scheme", "SequentialLoad")] },
    FieldRule { kind: "ZoneHVAC:EquipmentConnections", read: &["zone_name", "zone_conditioning_equipment_list_name", "zone_air_inlet_node_or_nodelist_name", "zone_air_node_name", "zone_return_air_node_or_nodelist_name"], neutral: &[] },
    FieldRule { kind: "NodeList", read: &["nodes"], neutral: &[] },
    FieldRule { kind: "Sizing:Zone", read: &[], neutral: &[] },
    FieldRule { kind: "Output:Variable", read: &["key_value", "variable_name", "reporting_frequency", "schedule_name"], neutral: &[] },
    FieldRule { kind: "Output:Meter", read: &["key_name", "reporting_frequency"], neutral: &[] },
    FieldRule { kind: "Output:SQLite", read: &[], neutral: &[("option_type", "SimpleAndTabular")] },
];

/// 🧾️ Every object type this codec decodes; an object of any other type is noticed and skipped.
pub fn known_object_types() -> impl Iterator<Item = &'static str> {
    RULES.iter().map(|rule| rule.kind)
}

fn neutral(value: &Value, expected: &str) -> bool {
    match value {
        Value::String(text) => text.is_empty() || text.eq_ignore_ascii_case(expected),
        Value::Null => true,
        _ => value.as_f64().zip(expected.parse::<f64>().ok()).is_some_and(|(actual, expected)| actual == expected),
    }
}

fn shown(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        _ => semio_framework_pack_json::to_string(value),
    }
}

/// 🚨️ Notices unknown object types and unread fields of the whole document.
pub(super) fn audit(root: &Object, notices: &mut Vec<Notice>) {
    for (kind, group) in root.iter() {
        let Some(objects) = group.as_object() else { continue };
        let Some(rule) = RULES.iter().find(|rule| rule.kind == kind) else {
            for (name, _) in objects.iter() {
                notices.push(notice("epjson.object.unknown-type", kind, name, "this object type is not supported and is skipped", "dieser Objekttyp wird nicht unterstützt und übersprungen"));
            }
            continue;
        };
        for (name, fields) in objects.iter() {
            let Some(fields) = fields.as_object() else { continue };
            let ignored: Vec<String> = fields
                .iter()
                .filter(|(key, value)| {
                    let vertex = rule.kind == "FenestrationSurface:Detailed" && key.starts_with("vertex_");
                    !vertex && !rule.read.contains(key) && !rule.neutral.iter().any(|(field, expected)| field == key && neutral(value, expected))
                })
                .map(|(key, value)| format!("{key} = {}", shown(value)))
                .collect();
            if !ignored.is_empty() {
                let listed = ignored.join(", ");
                notices.push(notice("epjson.field.ignored", kind, name, format!("these settings are not carried into the model: {listed}"), format!("diese Einstellungen werden nicht ins Modell übernommen: {listed}")));
            }
        }
    }
}
