CREATE TABLE din18599_document (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  building_category TEXT NOT NULL CHECK (building_category IN ('Residential','NonResidential')),
  attachment TEXT NOT NULL CHECK (attachment IN ('Detached','SemiDetached','EndTerrace','MidTerrace')),
  use_class TEXT NOT NULL CHECK (use_class IN ('Residential','Office','School','ResidentialUpToTwoDwellings','ResidentialMultifamily')),
  method TEXT NOT NULL CHECK (method IN ('DetailedMonthly','Tabular')),
  net_floor_area_m2 REAL, heated_volume_m3 REAL, geg_qp_factor REAL, delta_u_wb_w_m2k REAL,
  automation_class TEXT NOT NULL CHECK (automation_class IN ('A','B','C','D')),
  construction_state TEXT NOT NULL CHECK (construction_state IN ('NewBuilding','ExistingBuilding')),
  net_floor_area_m2_ieee754_bits INTEGER NOT NULL, net_floor_area_m2_ieee754_class TEXT NOT NULL CHECK(net_floor_area_m2_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  heated_volume_m3_ieee754_bits INTEGER NOT NULL, heated_volume_m3_ieee754_class TEXT NOT NULL CHECK(heated_volume_m3_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  geg_qp_factor_ieee754_bits INTEGER NOT NULL, geg_qp_factor_ieee754_class TEXT NOT NULL CHECK(geg_qp_factor_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  delta_u_wb_w_m2k_ieee754_bits INTEGER NOT NULL, delta_u_wb_w_m2k_ieee754_class TEXT NOT NULL CHECK(delta_u_wb_w_m2k_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE din18599_climate_child (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  document_id INTEGER NOT NULL REFERENCES din18599_document(id),
  child_id TEXT NOT NULL, artifact_id TEXT NOT NULL,
  artifact_kind TEXT NOT NULL, standard TEXT NOT NULL, subset TEXT NOT NULL
);
CREATE TABLE din18599_zone (
  id INTEGER PRIMARY KEY,
  document_id INTEGER NOT NULL REFERENCES din18599_document(id),
  ordinal INTEGER NOT NULL CHECK (ordinal >= 0),
  logical_id TEXT NOT NULL, label_en TEXT NOT NULL, label_de TEXT NOT NULL,
  usage_profile TEXT NOT NULL CHECK (usage_profile IN ('WFH','Office','School')),
  area_m2 REAL, volume_m3 REAL, theta_i_heat_c REAL, theta_i_cool_c REAL,
  occupants INTEGER NOT NULL CHECK (occupants BETWEEN 0 AND 4294967295),
  internal_gains_w_m2 REAL, lighting_power_w_m2 REAL,
  thermal_mass_class TEXT NOT NULL CHECK (thermal_mass_class IN ('Light','Medium','Heavy','Custom')),
  c_wirk_wh_m2k REAL,
  fan_schedule TEXT CHECK (fan_schedule IN ('individualOffice2018','groupOffice2018','classroomOrKindergarten2018')),
  occupancy_profile TEXT CHECK (occupancy_profile IN ('individualOffice2018','groupOffice2018','openPlanOffice2018','meetingAndSeminar2018','serviceCounterHall2018','retail2018','refrigeratedFoodRetail2018','schoolClassroom2018','lectureHallAuditorium2018','patientBedroom2018','hotelRoom2018','canteen2018','restaurant2018','commercialKitchen2018','kitchenSupport2018','washrooms2018','otherOccupiedRoom2018','ancillaryRoom2018','circulation2018','storageTechnicalArchive2018','dataCentre2018','industrialHeavyWork2018','industrialMediumWork2018','industrialLightWork2018','spectatorArea2018','theatreFoyer2018','theatreStage2018','exhibitionAndCongress2018','museumConservation2018','libraryReading2018','libraryOpenAccess2018','libraryStorage2018','sportsHall2018','privateCarPark2018','publicCarPark2018','sauna2018','fitness2018','laboratory2018','diagnosisTreatment2018','specialistCare2018','generalCareCirculation2018','healthcarePractice2018','logisticsHall2018')),
  area_m2_ieee754_bits INTEGER NOT NULL, area_m2_ieee754_class TEXT NOT NULL CHECK(area_m2_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  volume_m3_ieee754_bits INTEGER NOT NULL, volume_m3_ieee754_class TEXT NOT NULL CHECK(volume_m3_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  theta_i_heat_c_ieee754_bits INTEGER NOT NULL, theta_i_heat_c_ieee754_class TEXT NOT NULL CHECK(theta_i_heat_c_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  theta_i_cool_c_ieee754_bits INTEGER NOT NULL, theta_i_cool_c_ieee754_class TEXT NOT NULL CHECK(theta_i_cool_c_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  internal_gains_w_m2_ieee754_bits INTEGER NOT NULL, internal_gains_w_m2_ieee754_class TEXT NOT NULL CHECK(internal_gains_w_m2_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  lighting_power_w_m2_ieee754_bits INTEGER NOT NULL, lighting_power_w_m2_ieee754_class TEXT NOT NULL CHECK(lighting_power_w_m2_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  c_wirk_wh_m2k_ieee754_bits INTEGER NOT NULL, c_wirk_wh_m2k_ieee754_class TEXT NOT NULL CHECK(c_wirk_wh_m2k_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE din18599_element (
  id INTEGER PRIMARY KEY,
  document_id INTEGER NOT NULL REFERENCES din18599_document(id),
  ordinal INTEGER NOT NULL CHECK (ordinal >= 0),
  logical_id TEXT NOT NULL, label_en TEXT NOT NULL, label_de TEXT NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('Wall','Roof','Floor','Door','Window','CurtainWall','RoofGlazing','RoofDome','GlazedDoor','GroundSlabPerimeter','GroundSlabInterior','RoofWindow','RooflightStrip')),
  zone_logical_id TEXT NOT NULL,
  area_m2 REAL, u_value_w_m2k REAL, orientation_deg REAL, tilt_deg REAL, g_value REAL, fc REAL, transparent_area_ratio REAL,
  adjacency TEXT NOT NULL CHECK (adjacency IN ('Outdoor','Ground','Unheated','Heated','UnheatedAttic')),
  area_m2_ieee754_bits INTEGER NOT NULL, area_m2_ieee754_class TEXT NOT NULL CHECK(area_m2_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  u_value_w_m2k_ieee754_bits INTEGER NOT NULL, u_value_w_m2k_ieee754_class TEXT NOT NULL CHECK(u_value_w_m2k_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  orientation_deg_ieee754_bits INTEGER NOT NULL, orientation_deg_ieee754_class TEXT NOT NULL CHECK(orientation_deg_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  tilt_deg_ieee754_bits INTEGER NOT NULL, tilt_deg_ieee754_class TEXT NOT NULL CHECK(tilt_deg_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  g_value_ieee754_bits INTEGER NOT NULL, g_value_ieee754_class TEXT NOT NULL CHECK(g_value_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  fc_ieee754_bits INTEGER NOT NULL, fc_ieee754_class TEXT NOT NULL CHECK(fc_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  transparent_area_ratio_ieee754_bits INTEGER, transparent_area_ratio_ieee754_class TEXT,
  CHECK ((transparent_area_ratio IS NULL AND transparent_area_ratio_ieee754_bits IS NULL AND transparent_area_ratio_ieee754_class IS NULL) OR
         (transparent_area_ratio_ieee754_bits IS NOT NULL AND transparent_area_ratio_ieee754_class IS NOT NULL AND transparent_area_ratio_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')))
);
CREATE TABLE din18599_heating (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  document_id INTEGER NOT NULL REFERENCES din18599_document(id),
  generation_efficiency REAL, distribution_efficiency REAL, storage_efficiency REAL, transfer_efficiency REAL,
  energy_carrier TEXT NOT NULL,
  generation_efficiency_ieee754_bits INTEGER NOT NULL, generation_efficiency_ieee754_class TEXT NOT NULL CHECK(generation_efficiency_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  distribution_efficiency_ieee754_bits INTEGER NOT NULL, distribution_efficiency_ieee754_class TEXT NOT NULL CHECK(distribution_efficiency_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  storage_efficiency_ieee754_bits INTEGER NOT NULL, storage_efficiency_ieee754_class TEXT NOT NULL CHECK(storage_efficiency_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  transfer_efficiency_ieee754_bits INTEGER NOT NULL, transfer_efficiency_ieee754_class TEXT NOT NULL CHECK(transfer_efficiency_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE din18599_dhw (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  document_id INTEGER NOT NULL REFERENCES din18599_document(id),
  specific_demand_kwh_person_a REAL, storage_loss_kwh_a REAL, distribution_loss_kwh_a REAL,
  energy_carrier TEXT NOT NULL,
  dwelling_count INTEGER NOT NULL CHECK (dwelling_count BETWEEN 0 AND 4294967295),
  specific_demand_kwh_person_a_ieee754_bits INTEGER NOT NULL, specific_demand_kwh_person_a_ieee754_class TEXT NOT NULL CHECK(specific_demand_kwh_person_a_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  storage_loss_kwh_a_ieee754_bits INTEGER NOT NULL, storage_loss_kwh_a_ieee754_class TEXT NOT NULL CHECK(storage_loss_kwh_a_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  distribution_loss_kwh_a_ieee754_bits INTEGER NOT NULL, distribution_loss_kwh_a_ieee754_class TEXT NOT NULL CHECK(distribution_loss_kwh_a_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE din18599_ventilation (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  document_id INTEGER NOT NULL REFERENCES din18599_document(id),
  airflow_m3_h REAL, heat_recovery_eta REAL, fan_power_w REAL,
  airflow_m3_h_ieee754_bits INTEGER NOT NULL, airflow_m3_h_ieee754_class TEXT NOT NULL CHECK(airflow_m3_h_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  heat_recovery_eta_ieee754_bits INTEGER NOT NULL, heat_recovery_eta_ieee754_class TEXT NOT NULL CHECK(heat_recovery_eta_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  fan_power_w_ieee754_bits INTEGER NOT NULL, fan_power_w_ieee754_class TEXT NOT NULL CHECK(fan_power_w_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE din18599_cooling (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  document_id INTEGER NOT NULL REFERENCES din18599_document(id)
);
CREATE TABLE din18599_cooling_plant (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  cooling_id INTEGER NOT NULL REFERENCES din18599_cooling(id),
  eer REAL, energy_carrier TEXT NOT NULL,
  eer_ieee754_bits INTEGER NOT NULL, eer_ieee754_class TEXT NOT NULL CHECK(eer_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE din18599_lighting (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  document_id INTEGER NOT NULL REFERENCES din18599_document(id),
  control_factor REAL,
  control_factor_ieee754_bits INTEGER NOT NULL, control_factor_ieee754_class TEXT NOT NULL CHECK(control_factor_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE din18599_renewables (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  document_id INTEGER NOT NULL REFERENCES din18599_document(id),
  pv_area_m2 REAL, pv_efficiency REAL, solar_thermal_kwh_a REAL,
  pv_area_m2_ieee754_bits INTEGER NOT NULL, pv_area_m2_ieee754_class TEXT NOT NULL CHECK(pv_area_m2_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  pv_efficiency_ieee754_bits INTEGER NOT NULL, pv_efficiency_ieee754_class TEXT NOT NULL CHECK(pv_efficiency_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  solar_thermal_kwh_a_ieee754_bits INTEGER NOT NULL, solar_thermal_kwh_a_ieee754_class TEXT NOT NULL CHECK(solar_thermal_kwh_a_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE din18599_climate_month (
  id INTEGER PRIMARY KEY CHECK (id BETWEEN 1 AND 12),
  document_id INTEGER NOT NULL REFERENCES din18599_document(id),
  theta_e_c REAL, g_h_w_m2 REAL,
  theta_e_c_ieee754_bits INTEGER NOT NULL, theta_e_c_ieee754_class TEXT NOT NULL CHECK(theta_e_c_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  g_h_w_m2_ieee754_bits INTEGER NOT NULL, g_h_w_m2_ieee754_class TEXT NOT NULL CHECK(g_h_w_m2_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE din18599_pv_monthly (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  renewables_id INTEGER NOT NULL REFERENCES din18599_renewables(id),
  mean_peak_power_kw REAL, performance_factor REAL,
  operating_mode TEXT NOT NULL CHECK (operating_mode IN ('siteUse','fullGridExport')),
  mean_peak_power_kw_ieee754_bits INTEGER NOT NULL, mean_peak_power_kw_ieee754_class TEXT NOT NULL CHECK(mean_peak_power_kw_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  performance_factor_ieee754_bits INTEGER NOT NULL, performance_factor_ieee754_class TEXT NOT NULL CHECK(performance_factor_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE din18599_pv_month (
  id INTEGER PRIMARY KEY CHECK (id BETWEEN 1 AND 12),
  pv_monthly_id INTEGER NOT NULL REFERENCES din18599_pv_monthly(id),
  plane_irradiation_kwh_m2 REAL,
  plane_irradiation_kwh_m2_ieee754_bits INTEGER NOT NULL, plane_irradiation_kwh_m2_ieee754_class TEXT NOT NULL CHECK(plane_irradiation_kwh_m2_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE din18599_bridge_correction (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  document_id INTEGER NOT NULL REFERENCES din18599_document(id),
  category TEXT NOT NULL CHECK (category IN ('A','B')),
  coverage_confirmed INTEGER NOT NULL CHECK (coverage_confirmed IN (0,1))
);
CREATE TABLE din18599_bridge_evidence (
  id INTEGER PRIMARY KEY,
  document_id INTEGER NOT NULL REFERENCES din18599_bridge_correction(id),
  ordinal INTEGER NOT NULL CHECK (ordinal >= 0),
  logical_id TEXT NOT NULL, source TEXT NOT NULL,
  length_m REAL, actual_psi_w_mk REAL, reference_psi_w_mk REAL,
  length_m_ieee754_bits INTEGER NOT NULL, length_m_ieee754_class TEXT NOT NULL CHECK(length_m_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  actual_psi_w_mk_ieee754_bits INTEGER NOT NULL, actual_psi_w_mk_ieee754_class TEXT NOT NULL CHECK(actual_psi_w_mk_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
  reference_psi_w_mk_ieee754_bits INTEGER, reference_psi_w_mk_ieee754_class TEXT,
  CHECK ((reference_psi_w_mk IS NULL AND reference_psi_w_mk_ieee754_bits IS NULL AND reference_psi_w_mk_ieee754_class IS NULL) OR
         (reference_psi_w_mk_ieee754_bits IS NOT NULL AND reference_psi_w_mk_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')))
);
CREATE TABLE din18599_air_treatment (
 id INTEGER PRIMARY KEY CHECK(id=1),document_id INTEGER NOT NULL REFERENCES din18599_document(id),period TEXT NOT NULL CHECK(period IN ('annual','01','02','03','04','05','06','07','08','09','10','11','12')),process TEXT NOT NULL CHECK(process IN ('heating','cooling','humidification','dehumidification')),indicator REAL,airflow REAL,indicator_reference TEXT NOT NULL,airflow_reference TEXT NOT NULL,scope TEXT NOT NULL CHECK(scope IN ('nonResidentialMechanicalOutsideAir')),
 indicator_ieee754_bits INTEGER NOT NULL,indicator_ieee754_class TEXT NOT NULL CHECK(indicator_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),airflow_ieee754_bits INTEGER NOT NULL,airflow_ieee754_class TEXT NOT NULL CHECK(airflow_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE din18599_wind_production (
 id INTEGER PRIMARY KEY CHECK(id=1), renewables_id INTEGER NOT NULL REFERENCES din18599_renewables(id),
 near_building INTEGER NOT NULL CHECK(near_building IN (0,1)), hub_height_m REAL, height_exponent REAL, rated_power_kw REAL,
 wind_source TEXT NOT NULL, power_source TEXT NOT NULL,
 hub_height_m_ieee754_bits INTEGER NOT NULL, hub_height_m_ieee754_class TEXT NOT NULL CHECK(hub_height_m_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 height_exponent_ieee754_bits INTEGER NOT NULL, height_exponent_ieee754_class TEXT NOT NULL CHECK(height_exponent_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 rated_power_kw_ieee754_bits INTEGER NOT NULL, rated_power_kw_ieee754_class TEXT NOT NULL CHECK(rated_power_kw_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE din18599_wind_month (
 id INTEGER PRIMARY KEY CHECK(id BETWEEN 1 AND 12), wind_id INTEGER NOT NULL REFERENCES din18599_wind_production(id),
 speed REAL, speed_ieee754_bits INTEGER NOT NULL, speed_ieee754_class TEXT NOT NULL CHECK(speed_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE din18599_wind_class (
 id INTEGER PRIMARY KEY, wind_id INTEGER NOT NULL REFERENCES din18599_wind_production(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0),
 upper_mps REAL, net_power_kw REAL, upper_mps_ieee754_bits INTEGER, upper_mps_ieee754_class TEXT,
 net_power_kw_ieee754_bits INTEGER NOT NULL, net_power_kw_ieee754_class TEXT NOT NULL CHECK(net_power_kw_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 CHECK ((upper_mps IS NULL AND upper_mps_ieee754_bits IS NULL AND upper_mps_ieee754_class IS NULL) OR
        (upper_mps_ieee754_bits IS NOT NULL AND upper_mps_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')))
);
CREATE TABLE din18599_facade_daylight (
 id INTEGER PRIMARY KEY, zone_id INTEGER NOT NULL REFERENCES din18599_zone(id),
 room_depth REAL, room_width REAL, opening_width REAL, lintel_height REAL, work_plane_height REAL,
 allow_extended_depth INTEGER NOT NULL CHECK(allow_extended_depth IN (0,1)), reference TEXT NOT NULL,
 room_depth_ieee754_bits INTEGER NOT NULL, room_depth_ieee754_class TEXT NOT NULL CHECK(room_depth_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 room_width_ieee754_bits INTEGER NOT NULL, room_width_ieee754_class TEXT NOT NULL CHECK(room_width_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 opening_width_ieee754_bits INTEGER NOT NULL, opening_width_ieee754_class TEXT NOT NULL CHECK(opening_width_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 lintel_height_ieee754_bits INTEGER NOT NULL, lintel_height_ieee754_class TEXT NOT NULL CHECK(lintel_height_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 work_plane_height_ieee754_bits INTEGER NOT NULL, work_plane_height_ieee754_class TEXT NOT NULL CHECK(work_plane_height_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE din18599_lighting_room_index (
 id INTEGER PRIMARY KEY, zone_id INTEGER NOT NULL REFERENCES din18599_zone(id),
 room_length REAL, room_width REAL, luminaire_height REAL, work_plane_height REAL, reference TEXT NOT NULL,
 room_length_ieee754_bits INTEGER NOT NULL, room_length_ieee754_class TEXT NOT NULL CHECK(room_length_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 room_width_ieee754_bits INTEGER NOT NULL, room_width_ieee754_class TEXT NOT NULL CHECK(room_width_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 luminaire_height_ieee754_bits INTEGER NOT NULL, luminaire_height_ieee754_class TEXT NOT NULL CHECK(luminaire_height_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 work_plane_height_ieee754_bits INTEGER NOT NULL, work_plane_height_ieee754_class TEXT NOT NULL CHECK(work_plane_height_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);

CREATE TABLE din18599_cogeneration (
 id INTEGER PRIMARY KEY CHECK(id=1), renewables_id INTEGER NOT NULL REFERENCES din18599_renewables(id),
 heat_led INTEGER NOT NULL CHECK(heat_led IN (0,1)),
 annual_delivered_heat_kwh REAL, network_efficiency REAL, cogeneration_heat_share REAL, electricity_to_heat_ratio REAL, cogeneration_total_efficiency REAL, peak_heat_efficiency REAL,
 reference TEXT NOT NULL,
 annual_delivered_heat_kwh_ieee754_bits INTEGER NOT NULL, annual_delivered_heat_kwh_ieee754_class TEXT NOT NULL CHECK(annual_delivered_heat_kwh_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 network_efficiency_ieee754_bits INTEGER NOT NULL, network_efficiency_ieee754_class TEXT NOT NULL CHECK(network_efficiency_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 cogeneration_heat_share_ieee754_bits INTEGER NOT NULL, cogeneration_heat_share_ieee754_class TEXT NOT NULL CHECK(cogeneration_heat_share_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 electricity_to_heat_ratio_ieee754_bits INTEGER NOT NULL, electricity_to_heat_ratio_ieee754_class TEXT NOT NULL CHECK(electricity_to_heat_ratio_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 cogeneration_total_efficiency_ieee754_bits INTEGER NOT NULL, cogeneration_total_efficiency_ieee754_class TEXT NOT NULL CHECK(cogeneration_total_efficiency_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 peak_heat_efficiency_ieee754_bits INTEGER NOT NULL, peak_heat_efficiency_ieee754_class TEXT NOT NULL CHECK(peak_heat_efficiency_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE din18599_stated_zero (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES din18599_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0),
 path TEXT NOT NULL, reason TEXT NOT NULL
);
