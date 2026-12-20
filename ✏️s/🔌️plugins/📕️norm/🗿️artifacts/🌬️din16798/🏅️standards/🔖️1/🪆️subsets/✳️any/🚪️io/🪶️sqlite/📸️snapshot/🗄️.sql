CREATE TABLE din16798_document (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  annex TEXT NOT NULL CHECK (annex IN ('En','De')),
  theta_rm_c REAL, outdoor_co2_ppm REAL, envelope_n50_h_inv REAL,
  envelope_volume_m3 REAL, cellar_area_m2 REAL, cellar_ventilation_m3_h REAL, night_setback_k REAL,
  theta_rm_c_ieee754_bits INTEGER NOT NULL, theta_rm_c_ieee754_class TEXT NOT NULL,
  outdoor_co2_ppm_ieee754_bits INTEGER NOT NULL, outdoor_co2_ppm_ieee754_class TEXT NOT NULL,
  envelope_n50_h_inv_ieee754_bits INTEGER NOT NULL, envelope_n50_h_inv_ieee754_class TEXT NOT NULL,
  envelope_volume_m3_ieee754_bits INTEGER NOT NULL, envelope_volume_m3_ieee754_class TEXT NOT NULL,
  cellar_area_m2_ieee754_bits INTEGER NOT NULL, cellar_area_m2_ieee754_class TEXT NOT NULL,
  cellar_ventilation_m3_h_ieee754_bits INTEGER NOT NULL, cellar_ventilation_m3_h_ieee754_class TEXT NOT NULL,
  night_setback_k_ieee754_bits INTEGER NOT NULL, night_setback_k_ieee754_class TEXT NOT NULL
);
CREATE TABLE din16798_zone (
  id INTEGER PRIMARY KEY,
  document_id INTEGER NOT NULL REFERENCES din16798_document(id),
  ordinal INTEGER NOT NULL CHECK (ordinal >= 0),
  logical_id TEXT NOT NULL, name TEXT NOT NULL, usage_type TEXT NOT NULL,
  floor_area_m2 REAL, occupants INTEGER NOT NULL CHECK (occupants BETWEEN 0 AND 4294967295),
  comfort_category TEXT NOT NULL, pollution_class TEXT NOT NULL, comfort_model TEXT NOT NULL,
  t_op_winter_c REAL, t_op_summer_c REAL, air_speed_m_s REAL, clothing_clo REAL,
  metabolic_rate_met REAL, rh_percent REAL, outdoor_air_supplied_m3_h REAL,
  co2_ppm REAL, illuminance_lx REAL, noise_db REAL, turbulence_intensity_percent REAL,
  vent_method TEXT NOT NULL, vent_system_logical_id TEXT NOT NULL,
  floor_area_m2_ieee754_bits INTEGER NOT NULL, floor_area_m2_ieee754_class TEXT NOT NULL,
  t_op_winter_c_ieee754_bits INTEGER NOT NULL, t_op_winter_c_ieee754_class TEXT NOT NULL,
  t_op_summer_c_ieee754_bits INTEGER NOT NULL, t_op_summer_c_ieee754_class TEXT NOT NULL,
  air_speed_m_s_ieee754_bits INTEGER NOT NULL, air_speed_m_s_ieee754_class TEXT NOT NULL,
  clothing_clo_ieee754_bits INTEGER NOT NULL, clothing_clo_ieee754_class TEXT NOT NULL,
  metabolic_rate_met_ieee754_bits INTEGER NOT NULL, metabolic_rate_met_ieee754_class TEXT NOT NULL,
  rh_percent_ieee754_bits INTEGER NOT NULL, rh_percent_ieee754_class TEXT NOT NULL,
  outdoor_air_supplied_m3_h_ieee754_bits INTEGER NOT NULL, outdoor_air_supplied_m3_h_ieee754_class TEXT NOT NULL,
  co2_ppm_ieee754_bits INTEGER NOT NULL, co2_ppm_ieee754_class TEXT NOT NULL,
  illuminance_lx_ieee754_bits INTEGER NOT NULL, illuminance_lx_ieee754_class TEXT NOT NULL,
  noise_db_ieee754_bits INTEGER NOT NULL, noise_db_ieee754_class TEXT NOT NULL,
  turbulence_intensity_percent_ieee754_bits INTEGER NOT NULL, turbulence_intensity_percent_ieee754_class TEXT NOT NULL
);
CREATE TABLE din16798_vent_system (
  id INTEGER PRIMARY KEY,
  document_id INTEGER NOT NULL REFERENCES din16798_document(id),
  ordinal INTEGER NOT NULL CHECK (ordinal >= 0),
  logical_id TEXT NOT NULL, name TEXT NOT NULL, system_type TEXT NOT NULL,
  sfp_w_m3_s REAL, sfp_required_class INTEGER NOT NULL CHECK (sfp_required_class BETWEEN 0 AND 255),
  heat_recovery_eta REAL, oda_class TEXT NOT NULL, filter_sup_class TEXT NOT NULL,
  years_since_inspection INTEGER NOT NULL CHECK (years_since_inspection BETWEEN 0 AND 4294967295),
  humidification_required_kg_h REAL, humidification_provided_kg_h REAL,
  fan_q_v_m3_s REAL, fan_t_run_h REAL, duct_class TEXT NOT NULL,
  duct_test_pressure_pa REAL, duct_leakage_m3_s_m2 REAL, design_airflow_m3_h REAL,
  sfp_w_m3_s_ieee754_bits INTEGER NOT NULL, sfp_w_m3_s_ieee754_class TEXT NOT NULL,
  heat_recovery_eta_ieee754_bits INTEGER NOT NULL, heat_recovery_eta_ieee754_class TEXT NOT NULL,
  humidification_required_kg_h_ieee754_bits INTEGER NOT NULL, humidification_required_kg_h_ieee754_class TEXT NOT NULL,
  humidification_provided_kg_h_ieee754_bits INTEGER NOT NULL, humidification_provided_kg_h_ieee754_class TEXT NOT NULL,
  fan_q_v_m3_s_ieee754_bits INTEGER NOT NULL, fan_q_v_m3_s_ieee754_class TEXT NOT NULL,
  fan_t_run_h_ieee754_bits INTEGER NOT NULL, fan_t_run_h_ieee754_class TEXT NOT NULL,
  duct_test_pressure_pa_ieee754_bits INTEGER NOT NULL, duct_test_pressure_pa_ieee754_class TEXT NOT NULL,
  duct_leakage_m3_s_m2_ieee754_bits INTEGER NOT NULL, duct_leakage_m3_s_m2_ieee754_class TEXT NOT NULL,
  design_airflow_m3_h_ieee754_bits INTEGER NOT NULL, design_airflow_m3_h_ieee754_class TEXT NOT NULL
);
CREATE TABLE din16798_unoccupied_ventilation (
  id INTEGER PRIMARY KEY REFERENCES din16798_zone(id),
  operation TEXT NOT NULL CHECK (operation IN ('nonResidentialPurge','nonResidentialReduced','residentialReduced','residentialShutdown')),
  assessed_area_m2 REAL, zone_volume_m3 REAL, minutes_before_occupancy REAL,
  residential_design_rate_l_per_s_m2 REAL, outdoor_air_m3_h REAL,
  assessed_area_m2_ieee754_bits INTEGER NOT NULL, assessed_area_m2_ieee754_class TEXT NOT NULL,
  zone_volume_m3_ieee754_bits INTEGER NOT NULL, zone_volume_m3_ieee754_class TEXT NOT NULL,
  minutes_before_occupancy_ieee754_bits INTEGER NOT NULL, minutes_before_occupancy_ieee754_class TEXT NOT NULL,
  residential_design_rate_l_per_s_m2_ieee754_bits INTEGER NOT NULL, residential_design_rate_l_per_s_m2_ieee754_class TEXT NOT NULL,
  outdoor_air_m3_h_ieee754_bits INTEGER NOT NULL, outdoor_air_m3_h_ieee754_class TEXT NOT NULL
);
CREATE TABLE din16798_hourly_comfort (
  id INTEGER PRIMARY KEY REFERENCES din16798_zone(id),
  simulation_validation TEXT NOT NULL, test_reference_year TEXT NOT NULL,
  reference_point TEXT NOT NULL, reference_height_justification TEXT NOT NULL,
  temperature_stratified INTEGER NOT NULL CHECK (temperature_stratified IN (0,1)),
  adjustable_clothing INTEGER NOT NULL CHECK (adjustable_clothing IN (0,1)),
  reference_height_m REAL,
  reference_height_m_ieee754_bits INTEGER NOT NULL, reference_height_m_ieee754_class TEXT NOT NULL
);
CREATE TABLE din16798_hourly_comfort_sample (
  id INTEGER PRIMARY KEY,
  comfort_id INTEGER NOT NULL REFERENCES din16798_hourly_comfort(id),
  ordinal INTEGER NOT NULL CHECK (ordinal >= 0),
  outdoor_mean_c REAL, operative_c REAL, occupied_fraction REAL,
  outdoor_mean_c_ieee754_bits INTEGER NOT NULL, outdoor_mean_c_ieee754_class TEXT NOT NULL,
  operative_c_ieee754_bits INTEGER NOT NULL, operative_c_ieee754_class TEXT NOT NULL,
  occupied_fraction_ieee754_bits INTEGER NOT NULL, occupied_fraction_ieee754_class TEXT NOT NULL
);
CREATE TABLE din16798_local_thermal_comfort (
  id INTEGER PRIMARY KEY REFERENCES din16798_zone(id),
  occupied_zone_basis TEXT NOT NULL
);
CREATE TABLE din16798_local_thermal_measurement (
  id INTEGER PRIMARY KEY,
  comfort_id INTEGER NOT NULL REFERENCES din16798_local_thermal_comfort(id),
  kind TEXT NOT NULL CHECK (kind IN ('headAirTemperatureC','ankleAirTemperatureC','floorSurfaceTemperatureC','warmCeilingAsymmetryK','coolWallAsymmetryK','coolCeilingAsymmetryK','warmWallAsymmetryK')),
  value REAL, value_ieee754_bits INTEGER NOT NULL, value_ieee754_class TEXT NOT NULL
);
CREATE TABLE din16798_inspection_evidence (
  id INTEGER PRIMARY KEY REFERENCES din16798_vent_system(id),
  original_documents TEXT NOT NULL CHECK (original_documents IN ('unknown','noneAvailable','availableUnassessed','reviewed')),
  subsequent_alterations TEXT NOT NULL CHECK (subsequent_alterations IN ('unknown','noneKnown','noneAvailable','availableUnassessed','reviewed')),
  original_documents_basis TEXT NOT NULL,
  subsequent_alterations_basis TEXT NOT NULL,
  design_documentation TEXT NOT NULL,
  system_characteristics TEXT NOT NULL,
  operations_and_maintenance TEXT NOT NULL,
  visual_survey TEXT NOT NULL,
  inspection_report TEXT NOT NULL,
  recommendations TEXT NOT NULL,
  supply_airflow_reference TEXT NOT NULL, extract_airflow_reference TEXT NOT NULL,
  building_use_periods TEXT NOT NULL, control_operating_periods TEXT NOT NULL, operating_period_comparison TEXT NOT NULL
);
CREATE TABLE din16798_inspection_airflow (
  id INTEGER PRIMARY KEY, inspection_id INTEGER NOT NULL REFERENCES din16798_inspection_evidence(id),
  kind TEXT NOT NULL CHECK (kind IN ('supply','extract','fanPower')),
  value REAL, value_ieee754_bits INTEGER NOT NULL, value_ieee754_class TEXT NOT NULL
);
CREATE TABLE din16798_inspection_optional_text (
  id INTEGER PRIMARY KEY, inspection_id INTEGER NOT NULL REFERENCES din16798_inspection_evidence(id),
  kind TEXT NOT NULL CHECK (kind IN ('fanPowerReference','filterFindings')), value TEXT NOT NULL
);
CREATE TABLE din16798_monthly_fan_evidence (
  id INTEGER PRIMARY KEY REFERENCES din16798_vent_system(id), scope TEXT NOT NULL, reference TEXT NOT NULL,
  year INTEGER NOT NULL CHECK (year BETWEEN 0 AND 4294967295)
);
CREATE TABLE din16798_monthly_fan_measurement (
  id INTEGER PRIMARY KEY, evidence_id INTEGER NOT NULL REFERENCES din16798_monthly_fan_evidence(id),
  kind TEXT NOT NULL CHECK (kind IN ('m01Hours','m02Hours','m03Hours','m04Hours','m05Hours','m06Hours','m07Hours','m08Hours','m09Hours','m10Hours','m11Hours','m12Hours','supplyPowerKw','extractPowerKw','controlFactor')),
  value REAL, value_ieee754_bits INTEGER NOT NULL, value_ieee754_class TEXT NOT NULL
);
CREATE TABLE din16798_envelope_pressure_test (
  id INTEGER PRIMARY KEY REFERENCES din16798_document(id) CHECK (id = 1),
  permeability_m3_h_m2 REAL, reference_area_m2 REAL, reference_pressure_pa REAL, pressure_exponent REAL,
  test_reference TEXT NOT NULL,
  permeability_m3_h_m2_ieee754_bits INTEGER NOT NULL, permeability_m3_h_m2_ieee754_class TEXT NOT NULL,
  reference_area_m2_ieee754_bits INTEGER NOT NULL, reference_area_m2_ieee754_class TEXT NOT NULL,
  reference_pressure_pa_ieee754_bits INTEGER NOT NULL, reference_pressure_pa_ieee754_class TEXT NOT NULL,
  pressure_exponent_ieee754_bits INTEGER NOT NULL, pressure_exponent_ieee754_class TEXT NOT NULL
);
CREATE TABLE din16798_site_wind (
  id INTEGER PRIMARY KEY REFERENCES din16798_document(id) CHECK (id = 1),
  reference_wind_speed_mps REAL, site_roughness_factor REAL, site_topography_factor REAL, meteorological_roughness_factor REAL, meteorological_topography_factor REAL,
  weather_reference TEXT NOT NULL, exposure_reference TEXT NOT NULL,
  reference_wind_speed_mps_ieee754_bits INTEGER NOT NULL, reference_wind_speed_mps_ieee754_class TEXT NOT NULL,
  site_roughness_factor_ieee754_bits INTEGER NOT NULL, site_roughness_factor_ieee754_class TEXT NOT NULL,
  site_topography_factor_ieee754_bits INTEGER NOT NULL, site_topography_factor_ieee754_class TEXT NOT NULL,
  meteorological_roughness_factor_ieee754_bits INTEGER NOT NULL, meteorological_roughness_factor_ieee754_class TEXT NOT NULL,
  meteorological_topography_factor_ieee754_bits INTEGER NOT NULL, meteorological_topography_factor_ieee754_class TEXT NOT NULL
);
CREATE TABLE din16798_steady_pressure (
  id INTEGER PRIMARY KEY REFERENCES din16798_document(id) CHECK (id = 1), zone_id TEXT NOT NULL,
  reference_temperature_k REAL, reference_density_kg_m3 REAL, outside_temperature_k REAL, inside_temperature_k REAL, supply_kg_h REAL, extract_kg_h REAL,
  condition_reference TEXT NOT NULL, site_wind_weather_reference TEXT NOT NULL,
  reference_temperature_k_ieee754_bits INTEGER NOT NULL, reference_temperature_k_ieee754_class TEXT NOT NULL,
  reference_density_kg_m3_ieee754_bits INTEGER NOT NULL, reference_density_kg_m3_ieee754_class TEXT NOT NULL,
  outside_temperature_k_ieee754_bits INTEGER NOT NULL, outside_temperature_k_ieee754_class TEXT NOT NULL,
  inside_temperature_k_ieee754_bits INTEGER NOT NULL, inside_temperature_k_ieee754_class TEXT NOT NULL,
  supply_kg_h_ieee754_bits INTEGER NOT NULL, supply_kg_h_ieee754_class TEXT NOT NULL,
  extract_kg_h_ieee754_bits INTEGER NOT NULL, extract_kg_h_ieee754_class TEXT NOT NULL
);
CREATE TABLE din16798_steady_pressure_path (
  id INTEGER PRIMARY KEY, evidence_id INTEGER NOT NULL REFERENCES din16798_steady_pressure(id), ordinal INTEGER NOT NULL CHECK (ordinal >= 0), logical_id TEXT NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('envelopeLeakage','vent','window')), height_m REAL, wind_pressure_coefficient REAL, flow_coefficient_m3_h_pa_n REAL, pressure_exponent REAL, reference TEXT NOT NULL,
  height_m_ieee754_bits INTEGER NOT NULL, height_m_ieee754_class TEXT NOT NULL,
  wind_pressure_coefficient_ieee754_bits INTEGER NOT NULL, wind_pressure_coefficient_ieee754_class TEXT NOT NULL,
  flow_coefficient_m3_h_pa_n_ieee754_bits INTEGER NOT NULL, flow_coefficient_m3_h_pa_n_ieee754_class TEXT NOT NULL,
  pressure_exponent_ieee754_bits INTEGER NOT NULL, pressure_exponent_ieee754_class TEXT NOT NULL
);
