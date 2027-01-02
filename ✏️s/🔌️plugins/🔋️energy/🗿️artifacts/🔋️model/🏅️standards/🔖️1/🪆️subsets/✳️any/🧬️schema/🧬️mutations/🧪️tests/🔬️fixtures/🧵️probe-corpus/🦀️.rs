//! 🧵️ Wire probes of the energy mutation fixtures: one representative value per declared variant for the codec round trip. See [`super`].

use crate::air_loop_mutations::{add_air_loop_terminal_zone, create_air_loop, delete_air_loop, remove_air_loop_terminal_zone, rename_air_loop};
use crate::air_loop_nodes_mutations::{change_air_loop_design_supply_air_flow, change_air_loop_return_node, change_air_loop_supply_node};
use crate::battery_mutations::{change_battery_capacity, change_battery_max_charge, change_battery_max_discharge, change_battery_round_trip_efficiency, create_battery, delete_battery};
use crate::boundary_mutations::{change_surface_boundary_condition, change_surface_sun_exposed, change_surface_wind_exposed, connect_surfaces, disconnect_surfaces};
use crate::construction_mutations::{add_construction_layer, create_construction, delete_construction, remove_construction_layer, rename_construction, reorder_construction_layers};
use crate::day_schedule_mutations::{change_daily_schedule_interpolation, change_daily_schedule_limits, create_daily_schedule, delete_daily_schedule, replace_daily_schedule_hourly_values};
use crate::daylight_zone_mutations::{change_daylight_zone_glare_limit, change_daylight_zone_illuminance_target, change_daylight_zone_window_transmittance, change_daylight_zone_zone, create_daylight_zone, delete_daylight_zone};
use crate::enclosure_mutations::{add_thermal_enclosure_zone, create_thermal_enclosure, delete_thermal_enclosure, remove_thermal_enclosure_zone, rename_thermal_enclosure};
use crate::equipment_gain_mutations::{
    change_equipment_gain_latent_fraction, change_equipment_gain_radiant_fraction, change_equipment_gain_schedule, change_equipment_gain_watts_per_area, change_equipment_gain_zone, create_equipment_gain, delete_equipment_gain,
};
use crate::fault_mutations::{change_fault_severity, change_fault_start_schedule, change_fault_target_equipment, change_fault_type, create_fault, delete_fault};
use crate::fenestration_mutations::{change_fenestration_surface, create_fenestration, delete_fenestration, rename_fenestration};
use crate::fenestration_geometry_mutations::{change_fenestration_area, change_fenestration_height, change_fenestration_sill_height, replace_fenestration_vertices};
use crate::finish_mutations::{change_material_roughness, change_material_solar_absorptance, change_material_thermal_absorptance, change_material_visible_absorptance};
use crate::fixed_schedule_mutations::{change_constant_schedule_value, create_constant_schedule, delete_constant_schedule};
use crate::glazing_mutations::{
    bind_fenestration_glazing_construction, change_fenestration_divider_conductance, change_fenestration_frame_conductance, change_fenestration_shgc, change_fenestration_u_value, change_fenestration_vlt, clear_fenestration_glazing_construction,
};
use crate::humidistat_mutations::{
    change_humidistat_dehumidifying_setpoint_schedule, change_humidistat_dehumidifying_throttle_range, change_humidistat_humidifying_setpoint_schedule, change_humidistat_humidifying_throttle_range, change_humidistat_zone, create_humidistat,
    delete_humidistat,
};
use crate::ideal_loads_mutations::{change_ideal_loads_system_outdoor_air_per_area, change_ideal_loads_system_outdoor_air_per_person, change_ideal_loads_system_zone, create_ideal_loads_system, delete_ideal_loads_system};
use crate::ideal_loads_limits_mutations::{change_ideal_loads_system_max_cooling_capacity, change_ideal_loads_system_max_heating_capacity, change_ideal_loads_system_max_heating_supply_air_temp, change_ideal_loads_system_min_cooling_supply_air_temp};
use crate::infiltration_mutations::{change_infiltration_design_flow_ach, change_infiltration_flow_per_exterior_area, change_infiltration_method, change_infiltration_schedule, change_infiltration_zone, create_infiltration, delete_infiltration};
use crate::leakage_mutations::{
    change_infiltration_constant_term_coefficient, change_infiltration_discharge_coefficient, change_infiltration_effective_leakage_area, change_infiltration_stack_height, change_infiltration_temperature_term_coefficient,
    change_infiltration_velocity_squared_term_coefficient, change_infiltration_velocity_term_coefficient,
};
use crate::lighting_gain_mutations::{change_lighting_gain_schedule, change_lighting_gain_zone, create_lighting_gain, delete_lighting_gain};
use crate::lighting_gain_emission_mutations::{change_lighting_gain_radiant_fraction, change_lighting_gain_return_air_fraction, change_lighting_gain_visible_fraction, change_lighting_gain_watts_per_area};
use crate::load_center_mutations::{
    add_electrical_load_center_battery, add_electrical_load_center_pv, create_electrical_load_center, delete_electrical_load_center, remove_electrical_load_center_battery, remove_electrical_load_center_pv, rename_electrical_load_center,
};
use crate::material_mutations::{change_material_conductivity, change_material_density, change_material_specific_heat, change_material_thickness, create_material, delete_material, rename_material};
use crate::model_mutations::{connect_referenced_model, disconnect_referenced_model};
use crate::model_mutations::{change_model_version, rename_model};
use crate::model_simulation_mutations::{replace_airflow_network};
use crate::model_weather_mutations::{bind_weather_file, unbind_weather_file};
use crate::model_simulation_mutations::{add_output_variable, remove_output_variable};
use crate::mutations::EnergyModelMutation;
use crate::outdoor_air_mutations::{change_outdoor_air_system_air_loop, change_outdoor_air_system_economizer_enabled, change_outdoor_air_system_min_oa_flow, create_outdoor_air_system, delete_outdoor_air_system};
use crate::people_gain_mutations::{change_people_gain_activity_schedule, change_people_gain_people_per_area, change_people_gain_schedule, change_people_gain_zone, create_people_gain, delete_people_gain};
use crate::people_gain_fractions_mutations::{change_people_gain_latent_fraction, change_people_gain_radiant_fraction, change_people_gain_sensible_fraction};
use crate::plant_loop_mutations::{add_plant_loop_equipment, change_plant_loop_type, create_plant_loop, delete_plant_loop, remove_plant_loop_equipment, rename_plant_loop};
use crate::plant_loop_design_mutations::{change_plant_loop_design_flow, change_plant_loop_return_temperature, change_plant_loop_supply_temperature};
use crate::pv_system_mutations::{change_pv_system_area, change_pv_system_azimuth, change_pv_system_mounting, change_pv_system_tilt, create_pv_system, delete_pv_system};
use crate::pv_system_performance_mutations::{change_pv_system_dc_capacity, change_pv_system_faiman_heat_loss_constant, change_pv_system_faiman_heat_loss_wind, change_pv_system_inverter_efficiency, change_pv_system_module_efficiency, change_pv_system_temperature_coefficient};
use crate::refrigeration_mutations::{change_refrigeration_system_case_count, change_refrigeration_system_defrost_schedule, change_refrigeration_system_design_load, create_refrigeration_system, delete_refrigeration_system};
use crate::room_air_mutations::{change_room_air_model, create_room_air_model_assignment, delete_room_air_model_assignment};
use crate::run_mutations::{change_run_end_day, change_run_end_month, change_run_start_day, change_run_start_month, change_run_year};
use crate::setpoint_mutations::{change_setpoint_manager_schedule, create_setpoint_manager, delete_setpoint_manager, rename_setpoint_manager, replace_setpoint_manager_kind};
use crate::shading_device_mutations::{change_fenestration_fin_depth, change_fenestration_fin_offset, change_fenestration_overhang_depth, change_fenestration_overhang_offset};
use crate::shading_mutations::{change_shading_surface_transmittance_schedule, create_shading_surface, delete_shading_surface, rename_shading_surface, replace_shading_surface_vertices};
use crate::shw_system_mutations::{change_shw_system_heater_capacity, change_shw_system_schedule, change_shw_system_setpoint, change_shw_system_storage_volume, create_shw_system, delete_shw_system};
use crate::site_mutations::{change_site_elevation, change_site_latitude, change_site_longitude, change_site_north_axis, change_site_time_zone};
use crate::site_ground_mutations::{change_ground_building, change_ground_deep, change_ground_shallow};
use crate::sizing_mutations::{change_sizing_object_design_day_type, change_sizing_object_sizing_type, change_sizing_object_zone, create_sizing_object, delete_sizing_object};
use crate::solar_thermal_mutations::{
    change_solar_thermal_system_azimuth, change_solar_thermal_system_collector_area, change_solar_thermal_system_efficiency, change_solar_thermal_system_storage_volume, change_solar_thermal_system_tilt, create_solar_thermal_system,
    delete_solar_thermal_system,
};
use crate::space_list_mutations::{add_space_list_member, create_space_list, delete_space_list, remove_space_list_member, rename_space_list};
use crate::space_mutations::{change_space_floor_area, change_space_zone, create_space, delete_space, rename_space};
use crate::surface_mutations::{change_surface_zone, create_surface, delete_surface, rename_surface};
use crate::surface_properties_mutations::{change_surface_class, change_surface_construction, change_surface_multiplier, replace_surface_vertices};
use crate::thermostat_mutations::{
    change_thermostat_cooling_setpoint_schedule, change_thermostat_cooling_throttle_range, change_thermostat_heating_setpoint_schedule, change_thermostat_heating_throttle_range, change_thermostat_zone, create_thermostat, delete_thermostat,
};
use crate::time_series_mutations::{change_time_series_schedule_timestep, create_time_series_schedule, delete_time_series_schedule, replace_time_series_schedule_values};
use crate::ventilation_mutations::{
    change_mechanical_ventilation_design_flow, change_mechanical_ventilation_fan_delta_pressure, change_mechanical_ventilation_fan_total_efficiency, change_mechanical_ventilation_schedule, change_mechanical_ventilation_zone,
    create_mechanical_ventilation, delete_mechanical_ventilation,
};
use crate::water_system_mutations::{change_water_system_fixture_count, change_water_system_peak_flow, change_water_system_schedule, create_water_system, delete_water_system};
use crate::week_schedule_mutations::{change_weekly_schedule_day, create_weekly_schedule, delete_weekly_schedule};
use crate::window_layer_gas_mutations::{change_gas_material_gas, change_gas_material_thickness, rename_gas_material, create_gas_material, delete_gas_material};
use crate::window_layer_mutations::{change_glazing_material_conductivity, change_glazing_material_thickness, rename_glazing_material, create_glazing_material, delete_glazing_material};
use crate::window_layer_optics_mutations::{change_glazing_material_infrared_emissivity, change_glazing_material_infrared_transmittance, change_glazing_material_solar_reflectance_back, change_glazing_material_solar_reflectance_front, change_glazing_material_solar_transmittance};
use crate::window_layer_optics_visible_mutations::{change_glazing_material_visible_reflectance_back, change_glazing_material_visible_reflectance_front, change_glazing_material_visible_transmittance};
use crate::year_schedule_mutations::{change_annual_schedule_default_daily_schedule, create_annual_schedule, delete_annual_schedule, insert_annual_schedule_rule, remove_annual_schedule_rule, reorder_annual_schedule_rules};
use crate::year_schedule_holidays_mutations::{add_annual_schedule_holiday, change_annual_schedule_holiday_daily_schedule, remove_annual_schedule_holiday};
use crate::zone_equipment_mutations::{
    change_zone_equipment_cooling_capacity, change_zone_equipment_heating_capacity, change_zone_equipment_priority, change_zone_equipment_type, change_zone_equipment_zone, create_zone_equipment, delete_zone_equipment,
};
use crate::zone_mutations::{change_zone_conditioned, change_zone_floor_area_participation, change_zone_multiplier, change_zone_volume, create_zone, delete_zone, rename_zone};

//#region 🧵️WireProbes
/// 🧵️ One representative value per declared variant — the codec round-trip corpus, so wire coverage
/// grows with the enum instead of with a hand-maintained list of tests.
pub fn wire_probes() -> Vec<EnergyModelMutation> {
    let mut all = wire_probes_part_1();
    all.extend(wire_probes_part_2());
    all.extend(wire_probes_part_3());
    all.extend(wire_probes_part_4());
    all
}

/// 🧱️ The wire probe slice 1 of 4: one representative value per declared variant of its group.
fn wire_probes_part_1() -> Vec<EnergyModelMutation> {
    vec![
        rename_model("Probe".to_string()),
        change_model_version("2".to_string()),
        change_site_latitude(52.4),
        change_site_longitude(9.7),
        change_site_elevation(55.0),
        change_site_time_zone(1.0),
        change_site_north_axis(15.0),
        change_ground_building(7, 21.5),
        change_ground_shallow(7, 21.5),
        change_ground_deep(8.0),
        change_run_start_month(2),
        change_run_start_day(3),
        change_run_end_month(11),
        change_run_end_day(30),
        change_run_year(2027),
        replace_airflow_network(true, vec![1], vec![1], 0, vec![7]),
        add_output_variable("Zone Mean Air Temperature".to_string(), "ZONE ONE".to_string(), crate::model::OutputReportFrequency::Hourly, None),
        remove_output_variable("Zone Mean Air Temperature".to_string(), "ZONE ONE".to_string(), crate::model::OutputReportFrequency::Hourly),
        bind_weather_file(store::ArtifactLink { target: semio_framework_artifact_reference::ArtifactRef { artifact_id: "hannover".into(), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "epw".into() } }, pin: store::LinkPin::Head, role: "weather".into() }),
        unbind_weather_file(),
        connect_referenced_model(store::ArtifactLink { target: semio_framework_artifact_reference::ArtifactRef { artifact_id: "doc-2".into(), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "model".into() } }, pin: store::LinkPin::Head, role: "model".into() }),
        disconnect_referenced_model(),
        rename_zone(crate::model::EntityId(1), "ZONE 1".to_string()),
        change_zone_volume(crate::model::EntityId(1), 129.6),
        change_zone_multiplier(crate::model::EntityId(1), 4),
        change_zone_conditioned(crate::model::EntityId(1), false),
        change_zone_floor_area_participation(crate::model::EntityId(1), false),
        create_zone(crate::model::EntityId(2), "ZONE TWO".to_string(), 129.6, 1, true, true, None),
        delete_zone(crate::model::EntityId(2)),
        create_space(crate::model::EntityId(2), "SPACE ONE".to_string(), crate::model::EntityId(1), 48.0, None),
        delete_space(crate::model::EntityId(2)),
        rename_space(crate::model::EntityId(2), "SPACE 1".to_string()),
        change_space_floor_area(crate::model::EntityId(2), 48.0),
        change_space_zone(crate::model::EntityId(2), crate::model::EntityId(3)),
        create_surface(
            crate::model::EntityId(3),
            "WALL SOUTH".to_string(),
            crate::model::EntityId(1),
            crate::model::SurfaceClass::ExteriorWall,
            vec![[0.0, 0.0, 0.0], [8.0, 0.0, 0.0], [8.0, 0.0, 2.7]],
            crate::model::EntityId(2),
            crate::model::OutsideBoundaryKind::OutdoorAir,
            None,
            true,
            true,
            1, None,
        ),
        delete_surface(crate::model::EntityId(3)),
        rename_surface(crate::model::EntityId(3), "WALL S".to_string()),
        change_surface_zone(crate::model::EntityId(3), crate::model::EntityId(7)),
        change_surface_class(crate::model::EntityId(3), crate::model::SurfaceClass::Roof),
        replace_surface_vertices(crate::model::EntityId(3), vec![[0.0, 0.0, 0.0], [6.0, 0.0, 0.0], [6.0, 0.0, 2.7]]),
        change_surface_construction(crate::model::EntityId(3), crate::model::EntityId(8)),
        change_surface_boundary_condition(crate::model::EntityId(3), crate::model::OutsideBoundaryKind::Ground, None),
        change_surface_sun_exposed(crate::model::EntityId(3), false),
        change_surface_wind_exposed(crate::model::EntityId(3), false),
        change_surface_multiplier(crate::model::EntityId(3), 4),
        create_fenestration(crate::model::EntityId(5), "WINDOW SOUTH".to_string(), crate::model::EntityId(3), 3.0, 0.787, 0.86, 6.0, 2.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, None, None),
        delete_fenestration(crate::model::EntityId(5)),
        rename_fenestration(crate::model::EntityId(5), "WINDOW S".to_string()),
        change_fenestration_surface(crate::model::EntityId(5), crate::model::EntityId(6)),
        change_fenestration_u_value(crate::model::EntityId(5), 2.74),
        change_fenestration_shgc(crate::model::EntityId(5), 0.76),
        change_fenestration_vlt(crate::model::EntityId(5), 0.84),
        change_fenestration_area(crate::model::EntityId(5), 12.0),
        change_fenestration_frame_conductance(crate::model::EntityId(5), 1.2),
        change_fenestration_divider_conductance(crate::model::EntityId(5), 0.4),
        create_shading_surface(crate::model::EntityId(11), "SITE AWNING".to_string(), vec![[0.0, -2.0, 3.0], [8.0, -2.0, 3.0], [8.0, 0.0, 3.0]], None, None),
        delete_shading_surface(crate::model::EntityId(11)),
        rename_shading_surface(crate::model::EntityId(11), "AWNING".to_string()),
        replace_shading_surface_vertices(crate::model::EntityId(11), vec![[0.0, -3.0, 3.0], [8.0, -3.0, 3.0], [8.0, 0.0, 3.0]]),
        change_shading_surface_transmittance_schedule(crate::model::EntityId(11), Some(crate::schedule::ScheduleId(1))),
        connect_surfaces(crate::model::EntityId(3), crate::model::EntityId(6), None),
        disconnect_surfaces(crate::model::EntityId(3), crate::model::EntityId(6)),
        bind_fenestration_glazing_construction(crate::model::EntityId(5), crate::model::EntityId(7)),
        clear_fenestration_glazing_construction(crate::model::EntityId(5)),
        change_fenestration_height(crate::model::EntityId(5), 2.4),
        change_fenestration_sill_height(crate::model::EntityId(5), 0.9),
        change_fenestration_overhang_depth(crate::model::EntityId(5), 1.0),
        change_fenestration_overhang_offset(crate::model::EntityId(5), 0.5),
        change_fenestration_fin_depth(crate::model::EntityId(5), 1.0),
        change_fenestration_fin_offset(crate::model::EntityId(5), 0.2),
        create_material(2, crate::model::EntityId(3), "CONCRETE SLAB".into(), crate::model::SurfaceRoughness::MediumRough, 0.08, 1.13, 1400.0, 1000.0, 0.9, 0.6, 0.6),
        delete_material(crate::model::EntityId(1)),
        rename_material(crate::model::EntityId(1), "TIMBER FLOORING".to_string()),
        change_material_thickness(crate::model::EntityId(1), 0.02),
        change_material_conductivity(crate::model::EntityId(1), 0.25),
        change_material_density(crate::model::EntityId(1), 1200.0),
        change_material_specific_heat(crate::model::EntityId(1), 1000.0),
        change_material_thermal_absorptance(crate::model::EntityId(1), 0.85),
    ]
}

/// 🪵️ The wire probe slice 2 of 4: one representative value per declared variant of its group.
fn wire_probes_part_2() -> Vec<EnergyModelMutation> {
    vec![
        change_material_solar_absorptance(crate::model::EntityId(1), 0.7),
        change_material_visible_absorptance(crate::model::EntityId(1), 0.75),
        create_construction(2, crate::model::EntityId(12), "ROOF".into(), vec![crate::model::EntityId(2), crate::model::EntityId(1)]),
        delete_construction(crate::model::EntityId(11)),
        rename_construction(crate::model::EntityId(10), "LTWALL INSULATED".to_string()),
        add_construction_layer(crate::model::EntityId(10), 2, crate::model::EntityId(1)),
        remove_construction_layer(crate::model::EntityId(10), 1),
        reorder_construction_layers(crate::model::EntityId(10), vec![crate::model::EntityId(2), crate::model::EntityId(1)]),
        create_people_gain(1, crate::model::EntityId(21), crate::model::EntityId(2), crate::schedule::ScheduleId(1), crate::schedule::ScheduleId(2), 0.1, 0.6, 0.4, 0.3),
        delete_people_gain(crate::model::EntityId(20)),
        change_people_gain_zone(crate::model::EntityId(20), crate::model::EntityId(2)),
        change_people_gain_schedule(crate::model::EntityId(20), crate::schedule::ScheduleId(3)),
        change_people_gain_activity_schedule(crate::model::EntityId(20), crate::schedule::ScheduleId(3)),
        change_people_gain_people_per_area(crate::model::EntityId(20), 0.1),
        change_people_gain_sensible_fraction(crate::model::EntityId(20), 0.7),
        change_people_gain_latent_fraction(crate::model::EntityId(20), 0.3),
        change_people_gain_radiant_fraction(crate::model::EntityId(20), 0.5),
        create_lighting_gain(1, crate::model::EntityId(31), crate::model::EntityId(2), crate::schedule::ScheduleId(1), 8.0, 0.6, 0.2, 0.0),
        delete_lighting_gain(crate::model::EntityId(30)),
        change_lighting_gain_zone(crate::model::EntityId(30), crate::model::EntityId(2)),
        change_lighting_gain_schedule(crate::model::EntityId(30), crate::schedule::ScheduleId(3)),
        change_lighting_gain_watts_per_area(crate::model::EntityId(30), 12.5),
        change_lighting_gain_radiant_fraction(crate::model::EntityId(30), 0.7),
        change_lighting_gain_visible_fraction(crate::model::EntityId(30), 0.25),
        change_lighting_gain_return_air_fraction(crate::model::EntityId(30), 0.1),
        create_equipment_gain(1, crate::model::EntityId(41), crate::model::EntityId(2), crate::schedule::ScheduleId(1), 2.5, 0.5, 0.0),
        delete_equipment_gain(crate::model::EntityId(40)),
        change_equipment_gain_zone(crate::model::EntityId(40), crate::model::EntityId(2)),
        change_equipment_gain_schedule(crate::model::EntityId(40), crate::schedule::ScheduleId(3)),
        change_equipment_gain_watts_per_area(crate::model::EntityId(40), 5.0),
        change_equipment_gain_radiant_fraction(crate::model::EntityId(40), 0.4),
        change_equipment_gain_latent_fraction(crate::model::EntityId(40), 0.2),
        create_infiltration(1, crate::model::EntityId(51), crate::model::EntityId(2), crate::schedule::ScheduleId(1), crate::air_exchange::InfiltrationMethod::ScheduledAch, 0.5, 0.0, 0.0, 1.0, 2.7, 1.0, 0.0, 0.0, 0.0),
        delete_infiltration(crate::model::EntityId(50)),
        change_infiltration_zone(crate::model::EntityId(50), crate::model::EntityId(2)),
        change_infiltration_schedule(crate::model::EntityId(50), crate::schedule::ScheduleId(3)),
        change_infiltration_flow_per_exterior_area(crate::model::EntityId(50), 0.0003),
        change_infiltration_constant_term_coefficient(crate::model::EntityId(50), 0.606),
        change_infiltration_temperature_term_coefficient(crate::model::EntityId(50), 0.03636),
        change_infiltration_velocity_term_coefficient(crate::model::EntityId(50), 0.1177),
        change_infiltration_velocity_squared_term_coefficient(crate::model::EntityId(50), 0.000103),
        create_mechanical_ventilation(1, crate::model::EntityId(61), crate::model::EntityId(2), crate::schedule::ScheduleId(1), 0.08, 0.65, 250.0),
        delete_mechanical_ventilation(crate::model::EntityId(60)),
        change_mechanical_ventilation_zone(crate::model::EntityId(60), crate::model::EntityId(2)),
        change_mechanical_ventilation_schedule(crate::model::EntityId(60), crate::schedule::ScheduleId(3)),
        change_mechanical_ventilation_design_flow(crate::model::EntityId(60), 0.12),
        change_mechanical_ventilation_fan_total_efficiency(crate::model::EntityId(60), 0.8),
        change_mechanical_ventilation_fan_delta_pressure(crate::model::EntityId(60), 500.0),
        change_infiltration_method(crate::model::EntityId(50), crate::air_exchange::InfiltrationMethod::PerExteriorArea),
        change_infiltration_design_flow_ach(crate::model::EntityId(50), 1.0),
        change_infiltration_effective_leakage_area(crate::model::EntityId(50), 0.05),
        change_infiltration_discharge_coefficient(crate::model::EntityId(50), 0.65),
        change_infiltration_stack_height(crate::model::EntityId(50), 3.0),
        create_thermostat(crate::model::EntityId(10), crate::model::EntityId(1), crate::schedule::ScheduleId(1), crate::schedule::ScheduleId(2), 1.0, 1.0, None),
        delete_thermostat(crate::model::EntityId(10)),
        change_thermostat_zone(crate::model::EntityId(10), crate::model::EntityId(2)),
        change_thermostat_heating_setpoint_schedule(crate::model::EntityId(10), crate::schedule::ScheduleId(2)),
        change_thermostat_cooling_setpoint_schedule(crate::model::EntityId(10), crate::schedule::ScheduleId(1)),
        change_thermostat_heating_throttle_range(crate::model::EntityId(10), 2.0),
        change_thermostat_cooling_throttle_range(crate::model::EntityId(10), 2.0),
        create_humidistat(crate::model::EntityId(11), crate::model::EntityId(1), crate::schedule::ScheduleId(1), crate::schedule::ScheduleId(2), 5.0, 5.0, None),
        delete_humidistat(crate::model::EntityId(11)),
        change_humidistat_zone(crate::model::EntityId(11), crate::model::EntityId(2)),
        change_humidistat_humidifying_setpoint_schedule(crate::model::EntityId(11), crate::schedule::ScheduleId(2)),
        change_humidistat_dehumidifying_setpoint_schedule(crate::model::EntityId(11), crate::schedule::ScheduleId(1)),
        change_humidistat_humidifying_throttle_range(crate::model::EntityId(11), 10.0),
        change_humidistat_dehumidifying_throttle_range(crate::model::EntityId(11), 10.0),
        create_ideal_loads_system(crate::model::EntityId(12), crate::model::EntityId(1), 50.0, 13.0, false, 0.0, false, 0.0, 0.0, 0.0, None),
        delete_ideal_loads_system(crate::model::EntityId(12)),
        change_ideal_loads_system_zone(crate::model::EntityId(12), crate::model::EntityId(2)),
        change_ideal_loads_system_max_heating_supply_air_temp(crate::model::EntityId(12), 45.0),
        change_ideal_loads_system_min_cooling_supply_air_temp(crate::model::EntityId(12), 12.0),
        change_ideal_loads_system_max_heating_capacity(crate::model::EntityId(12), true, 4000.0),
        change_ideal_loads_system_max_cooling_capacity(crate::model::EntityId(12), true, 5000.0),
        change_ideal_loads_system_outdoor_air_per_person(crate::model::EntityId(12), 0.0025),
        change_ideal_loads_system_outdoor_air_per_area(crate::model::EntityId(12), 0.0003),
        create_zone_equipment(crate::model::EntityId(13), crate::model::EntityId(1), crate::model::ZoneEquipmentType::Baseboard, 1, 2000.0, 0.0, None),
        delete_zone_equipment(crate::model::EntityId(13)),
        change_zone_equipment_zone(crate::model::EntityId(13), crate::model::EntityId(2)),
        change_zone_equipment_type(crate::model::EntityId(13), crate::model::ZoneEquipmentType::FanCoil),
        change_zone_equipment_priority(crate::model::EntityId(13), 2),
        change_zone_equipment_heating_capacity(crate::model::EntityId(13), 3000.0),
        change_zone_equipment_cooling_capacity(crate::model::EntityId(13), 1500.0),
        create_daylight_zone(crate::model::EntityId(14), crate::model::EntityId(1), 500.0, 22.0, 0.6, None),
        delete_daylight_zone(crate::model::EntityId(14)),
        change_daylight_zone_zone(crate::model::EntityId(14), crate::model::EntityId(2)),
        change_daylight_zone_illuminance_target(crate::model::EntityId(14), 300.0),
        change_daylight_zone_glare_limit(crate::model::EntityId(14), 20.0),
        change_daylight_zone_window_transmittance(crate::model::EntityId(14), 0.5),
        create_sizing_object(crate::model::EntityId(15), crate::model::EntityId(1), crate::model::SizingType::Heating, crate::model::DesignDayType::Heating, None),
    ]
}

/// 🔩️ The wire probe slice 3 of 4: one representative value per declared variant of its group.
fn wire_probes_part_3() -> Vec<EnergyModelMutation> {
    vec![
        delete_sizing_object(crate::model::EntityId(15)),
        change_sizing_object_zone(crate::model::EntityId(15), crate::model::EntityId(2)),
        change_sizing_object_sizing_type(crate::model::EntityId(15), crate::model::SizingType::Cooling),
        change_sizing_object_design_day_type(crate::model::EntityId(15), crate::model::DesignDayType::Cooling),
        create_room_air_model_assignment(crate::model::EntityId(1), crate::model::RoomAirModelType::WellMixed, None),
        delete_room_air_model_assignment(crate::model::EntityId(1)),
        change_room_air_model(crate::model::EntityId(1), crate::model::RoomAirModelType::TwoNodeBuoyancy),
        create_setpoint_manager(crate::model::EntityId(16), "SUPPLY SPM".to_string(), crate::model::SetpointManagerKindTag::Scheduled, 0.0, 0.0, 0.0, 0.0, true, crate::schedule::ScheduleId(1), None),
        delete_setpoint_manager(crate::model::EntityId(16)),
        rename_setpoint_manager(crate::model::EntityId(16), "RESET SPM".to_string()),
        replace_setpoint_manager_kind(crate::model::EntityId(16), crate::model::SetpointManagerKindTag::OutdoorAirReset, -10.0, 20.0, 16.0, 12.0),
        change_setpoint_manager_schedule(crate::model::EntityId(16), true, crate::schedule::ScheduleId(2)),
        create_air_loop(crate::model::EntityId(17), "MAIN AIR LOOP".to_string(), 1, 2, 1.2, vec![crate::model::EntityId(1)], None),
        delete_air_loop(crate::model::EntityId(17)),
        rename_air_loop(crate::model::EntityId(17), "PRIMARY AIR LOOP".to_string()),
        change_air_loop_supply_node(crate::model::EntityId(17), 5),
        change_air_loop_return_node(crate::model::EntityId(17), 6),
        change_air_loop_design_supply_air_flow(crate::model::EntityId(17), 1.6),
        add_air_loop_terminal_zone(crate::model::EntityId(17), crate::model::EntityId(2), None),
        remove_air_loop_terminal_zone(crate::model::EntityId(17), crate::model::EntityId(1)),
        create_plant_loop(crate::model::EntityId(18), "HOT WATER LOOP".to_string(), crate::model::PlantLoopType::Heating, 80.0, 60.0, 2.0, Vec::new(), None),
        delete_plant_loop(crate::model::EntityId(18)),
        rename_plant_loop(crate::model::EntityId(18), "BOILER LOOP".to_string()),
        change_plant_loop_type(crate::model::EntityId(18), crate::model::PlantLoopType::Cooling),
        change_plant_loop_supply_temperature(crate::model::EntityId(18), 70.0),
        change_plant_loop_return_temperature(crate::model::EntityId(18), 55.0),
        change_plant_loop_design_flow(crate::model::EntityId(18), 3.0),
        add_plant_loop_equipment(crate::model::EntityId(18), crate::model::EntityId(50), None),
        remove_plant_loop_equipment(crate::model::EntityId(18), crate::model::EntityId(50)),
        create_outdoor_air_system(crate::model::EntityId(19), crate::model::EntityId(17), 0.2, false, None),
        delete_outdoor_air_system(crate::model::EntityId(19)),
        change_outdoor_air_system_air_loop(crate::model::EntityId(19), crate::model::EntityId(20)),
        change_outdoor_air_system_min_oa_flow(crate::model::EntityId(19), 0.35),
        change_outdoor_air_system_economizer_enabled(crate::model::EntityId(19), true),
        create_electrical_load_center(2, crate::model::EntityId(322), "ROOF PANEL".into(), Vec::new(), vec![crate::model::EntityId(301)], Vec::new()),
        delete_electrical_load_center(crate::model::EntityId(321)),
        rename_electrical_load_center(crate::model::EntityId(320), "MAIN DISTRIBUTION".to_string()),
        add_electrical_load_center_pv(crate::model::EntityId(320), 1, crate::model::EntityId(301)),
        remove_electrical_load_center_pv(crate::model::EntityId(320), crate::model::EntityId(300)),
        add_electrical_load_center_battery(crate::model::EntityId(320), 0, crate::model::EntityId(310)),
        remove_electrical_load_center_battery(crate::model::EntityId(321), crate::model::EntityId(310)),
        create_pv_system(2, crate::model::EntityId(302), 8000.0, 44.0, 25.0, 200.0, 0.19, 0.97, -0.004, 25.0, 6.84, crate::model::PhotovoltaicMounting::OpenRack),
        delete_pv_system(crate::model::EntityId(300)),
        change_pv_system_dc_capacity(crate::model::EntityId(300), 7000.0),
        change_pv_system_area(crate::model::EntityId(300), 42.0),
        change_pv_system_tilt(crate::model::EntityId(300), 35.0),
        change_pv_system_azimuth(crate::model::EntityId(300), 170.0),
        change_pv_system_module_efficiency(crate::model::EntityId(300), 0.21),
        change_pv_system_inverter_efficiency(crate::model::EntityId(300), 0.98),
        create_battery(1, crate::model::EntityId(311), 27.0, 7000.0, 7000.0, 0.92),
        delete_battery(crate::model::EntityId(310)),
        change_battery_capacity(crate::model::EntityId(310), 20.0),
        change_battery_max_charge(crate::model::EntityId(310), 7000.0),
        change_battery_max_discharge(crate::model::EntityId(310), 6000.0),
        change_battery_round_trip_efficiency(crate::model::EntityId(310), 0.95),
        create_shw_system(1, crate::model::EntityId(401), 6000.0, 0.2, 60.0, crate::schedule::ScheduleId(2)),
        delete_shw_system(crate::model::EntityId(400)),
        change_shw_system_heater_capacity(crate::model::EntityId(400), 6000.0),
        change_shw_system_storage_volume(crate::model::EntityId(400), 0.2),
        change_shw_system_setpoint(crate::model::EntityId(400), 60.0),
        change_shw_system_schedule(crate::model::EntityId(400), crate::schedule::ScheduleId(2)),
        create_solar_thermal_system(1, crate::model::EntityId(411), 6.0, 0.6, 0.4, 40.0, 190.0),
        delete_solar_thermal_system(crate::model::EntityId(410)),
        change_solar_thermal_system_collector_area(crate::model::EntityId(410), 6.0),
        change_solar_thermal_system_efficiency(crate::model::EntityId(410), 0.62),
        change_solar_thermal_system_storage_volume(crate::model::EntityId(410), 0.5),
        change_solar_thermal_system_tilt(crate::model::EntityId(410), 35.0),
        change_solar_thermal_system_azimuth(crate::model::EntityId(410), 200.0),
        create_refrigeration_system(1, crate::model::EntityId(421), 2, 8000.0, crate::schedule::ScheduleId(2)),
        delete_refrigeration_system(crate::model::EntityId(420)),
        change_refrigeration_system_case_count(crate::model::EntityId(420), 6),
        change_refrigeration_system_design_load(crate::model::EntityId(420), 15000.0),
        change_refrigeration_system_defrost_schedule(crate::model::EntityId(420), crate::schedule::ScheduleId(2)),
        create_water_system(1, crate::model::EntityId(431), 4, 0.15, crate::schedule::ScheduleId(2)),
        delete_water_system(crate::model::EntityId(430)),
        change_water_system_fixture_count(crate::model::EntityId(430), 9),
        change_water_system_peak_flow(crate::model::EntityId(430), 0.4),
        change_water_system_schedule(crate::model::EntityId(430), crate::schedule::ScheduleId(2)),
        create_fault(1, crate::model::EntityId(441), crate::model::EntityId(501), crate::model::FaultType::SensorBias, 0.5, crate::schedule::ScheduleId(2)),
        delete_fault(crate::model::EntityId(440)),
        change_fault_target_equipment(crate::model::EntityId(440), crate::model::EntityId(501)),
        change_fault_type(crate::model::EntityId(440), crate::model::FaultType::SensorBias),
        change_fault_severity(crate::model::EntityId(440), 0.6),
        change_fault_start_schedule(crate::model::EntityId(440), crate::schedule::ScheduleId(2)),
        create_space_list(2, crate::model::EntityId(212), "ATRIUM".into(), vec![crate::model::EntityId(201)]),
        delete_space_list(crate::model::EntityId(211)),
        rename_space_list(crate::model::EntityId(210), "CORE SPACES".to_string()),
        add_space_list_member(crate::model::EntityId(210), 1, crate::model::EntityId(201)),
        remove_space_list_member(crate::model::EntityId(210), crate::model::EntityId(200)),
        create_thermal_enclosure(2, crate::model::EntityId(222), "ROOF BLOCK".into(), vec![crate::model::EntityId(2)]),
    ]
}

/// ⚙️ The wire probe slice 4 of 4: one representative value per declared variant of its group.
fn wire_probes_part_4() -> Vec<EnergyModelMutation> {
    vec![
        delete_thermal_enclosure(crate::model::EntityId(221)),
        rename_thermal_enclosure(crate::model::EntityId(220), "NORTH ENCLOSURE".to_string()),
        add_thermal_enclosure_zone(crate::model::EntityId(220), 1, crate::model::EntityId(2)),
        remove_thermal_enclosure_zone(crate::model::EntityId(220), crate::model::EntityId(1)),
        create_constant_schedule(2, crate::schedule::ScheduleId(3), 0.75),
        delete_constant_schedule(crate::schedule::ScheduleId(2)),
        change_constant_schedule_value(crate::schedule::ScheduleId(1), 0.25),
        create_daily_schedule(3, crate::schedule::ScheduleId(13), vec![21.0; 24], crate::schedule::ScheduleInterpolation::Continuous, None, None),
        delete_daily_schedule(crate::schedule::ScheduleId(12)),
        replace_daily_schedule_hourly_values(crate::schedule::ScheduleId(10), [22.0; 24]),
        change_daily_schedule_interpolation(crate::schedule::ScheduleId(10), crate::schedule::ScheduleInterpolation::Discrete),
        change_daily_schedule_limits(crate::schedule::ScheduleId(10), Some(0.0), Some(40.0)),
        create_weekly_schedule(1, crate::schedule::ScheduleId(21), vec![crate::schedule::ScheduleId(11); 7]),
        delete_weekly_schedule(crate::schedule::ScheduleId(20)),
        change_weekly_schedule_day(crate::schedule::ScheduleId(20), 2, crate::schedule::ScheduleId(11)),
        create_annual_schedule(1, crate::schedule::ScheduleId(31), crate::schedule::ScheduleId(10), None),
        delete_annual_schedule(crate::schedule::ScheduleId(30)),
        insert_annual_schedule_rule(crate::schedule::ScheduleId(30), 1, 7, 1, 8, 31, crate::schedule::ScheduleId(12)),
        remove_annual_schedule_rule(crate::schedule::ScheduleId(30), 0),
        reorder_annual_schedule_rules(crate::schedule::ScheduleId(30), 0, 1),
        change_annual_schedule_default_daily_schedule(crate::schedule::ScheduleId(30), crate::schedule::ScheduleId(10)),
        change_annual_schedule_holiday_daily_schedule(crate::schedule::ScheduleId(30), Some(crate::schedule::ScheduleId(11))),
        add_annual_schedule_holiday(crate::schedule::ScheduleId(30), 1, 2026, 1, 1),
        remove_annual_schedule_holiday(crate::schedule::ScheduleId(30), 2026, 12, 25),
        create_time_series_schedule(1, crate::schedule::ScheduleId(41), vec![1.0, 0.9], 900),
        delete_time_series_schedule(crate::schedule::ScheduleId(40)),
        replace_time_series_schedule_values(crate::schedule::ScheduleId(40), vec![1.0, 0.8, 0.6, 0.4]),
        change_time_series_schedule_timestep(crate::schedule::ScheduleId(40), 900),
        replace_fenestration_vertices(crate::model::EntityId(4), vec![[1.0, 0.0, 0.5], [4.0, 0.0, 0.5], [4.0, 0.0, 2.0], [2.5, 0.0, 2.5], [1.0, 0.0, 2.0]]),
        change_glazing_material_thickness(crate::model::EntityId(1), 0.004),
        change_glazing_material_conductivity(crate::model::EntityId(1), 1.06),
        change_glazing_material_solar_transmittance(crate::model::EntityId(1), 0.61),
        change_glazing_material_visible_transmittance(crate::model::EntityId(1), 0.74),
        change_glazing_material_infrared_emissivity(crate::model::EntityId(1), 0.84, 0.04),
        rename_glazing_material(crate::model::EntityId(1), "LOW-E 3MM".to_string()),
        change_gas_material_thickness(crate::model::EntityId(2), 0.016),
        change_gas_material_gas(crate::model::EntityId(2), crate::model::GasKind::Argon),
        rename_gas_material(crate::model::EntityId(2), "ARGON GAP 16MM".to_string()),
        create_glazing_material(0, crate::model::EntityId(91), "PROBE PANE".to_string(), 0.006, 0.9, 0.6, 0.17, 0.22, 0.84, 0.055, 0.078, 0.0, 0.84, 0.1),
        delete_glazing_material(crate::model::EntityId(1)),
        create_gas_material(0, crate::model::EntityId(92), "PROBE GAP".to_string(), 0.0127, crate::model::GasKind::Argon),
        delete_gas_material(crate::model::EntityId(2)),
        change_material_roughness(crate::model::EntityId(1), crate::model::SurfaceRoughness::VeryRough),
        change_glazing_material_solar_reflectance_front(crate::model::EntityId(1), 0.18),
        change_glazing_material_solar_reflectance_back(crate::model::EntityId(1), 0.18),
        change_glazing_material_visible_reflectance_front(crate::model::EntityId(1), 0.18),
        change_glazing_material_visible_reflectance_back(crate::model::EntityId(1), 0.18),
        change_glazing_material_infrared_transmittance(crate::model::EntityId(1), 0.18),
        change_pv_system_temperature_coefficient(crate::model::EntityId(302), -0.003),
        change_pv_system_faiman_heat_loss_constant(crate::model::EntityId(302), 30.0),
        change_pv_system_faiman_heat_loss_wind(crate::model::EntityId(302), 8.0),
        change_pv_system_mounting(crate::model::EntityId(302), crate::model::PhotovoltaicMounting::CloseRoof),
    ]
}
//#endregion 🧵️WireProbes
