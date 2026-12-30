CREATE TABLE en1997_document (
 id INTEGER PRIMARY KEY CHECK(id=1), structure_id TEXT NOT NULL, geotechnical_category INTEGER NOT NULL CHECK(geotechnical_category BETWEEN 0 AND 255), design_situation TEXT NOT NULL CHECK(design_situation IN ('persistent','transient','accidental')), design_approach TEXT NOT NULL CHECK(design_approach IN ('da1Str','da1Geo','da2','da2Star','da3','geo3')), annex TEXT NOT NULL CHECK(annex IN ('En','De')),
 groundwater_level REAL, investigation_depth REAL,
 groundwater_level_ieee754_bits INTEGER NOT NULL, groundwater_level_ieee754_class TEXT NOT NULL CHECK(groundwater_level_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 investigation_depth_ieee754_bits INTEGER NOT NULL, investigation_depth_ieee754_class TEXT NOT NULL CHECK(investigation_depth_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_soil_layer (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1997_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, soil_type TEXT NOT NULL CHECK(soil_type IN ('sand','gravel','clay','silt','fill')),
 depth_top REAL, depth_bottom REAL, gamma REAL, gamma_prime REAL, phi_prime_deg REAL, cohesion_effective REAL, cohesion_undrained REAL, oedometric_modulus REAL, poisson_ratio REAL, cpt_qc REAL, spt_n REAL, cpt_nkt REAL,
 depth_top_ieee754_bits INTEGER NOT NULL, depth_top_ieee754_class TEXT NOT NULL CHECK(depth_top_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 depth_bottom_ieee754_bits INTEGER NOT NULL, depth_bottom_ieee754_class TEXT NOT NULL CHECK(depth_bottom_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 gamma_ieee754_bits INTEGER NOT NULL, gamma_ieee754_class TEXT NOT NULL CHECK(gamma_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 gamma_prime_ieee754_bits INTEGER NOT NULL, gamma_prime_ieee754_class TEXT NOT NULL CHECK(gamma_prime_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 phi_prime_deg_ieee754_bits INTEGER NOT NULL, phi_prime_deg_ieee754_class TEXT NOT NULL CHECK(phi_prime_deg_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 cohesion_effective_ieee754_bits INTEGER NOT NULL, cohesion_effective_ieee754_class TEXT NOT NULL CHECK(cohesion_effective_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 cohesion_undrained_ieee754_bits INTEGER NOT NULL, cohesion_undrained_ieee754_class TEXT NOT NULL CHECK(cohesion_undrained_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 oedometric_modulus_ieee754_bits INTEGER NOT NULL, oedometric_modulus_ieee754_class TEXT NOT NULL CHECK(oedometric_modulus_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 poisson_ratio_ieee754_bits INTEGER NOT NULL, poisson_ratio_ieee754_class TEXT NOT NULL CHECK(poisson_ratio_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 cpt_qc_ieee754_bits INTEGER NOT NULL, cpt_qc_ieee754_class TEXT NOT NULL CHECK(cpt_qc_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 spt_n_ieee754_bits INTEGER NOT NULL, spt_n_ieee754_class TEXT NOT NULL CHECK(spt_n_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 cpt_nkt_ieee754_bits INTEGER NOT NULL, cpt_nkt_ieee754_class TEXT NOT NULL CHECK(cpt_nkt_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_footing (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1997_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL,
 width REAL, length REAL, embedment REAL, base_inclination_deg REAL, settlement_limit REAL, base_interface_friction_deg REAL, base_interface_reference TEXT,
 width_ieee754_bits INTEGER NOT NULL, width_ieee754_class TEXT NOT NULL CHECK(width_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 length_ieee754_bits INTEGER NOT NULL, length_ieee754_class TEXT NOT NULL CHECK(length_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 embedment_ieee754_bits INTEGER NOT NULL, embedment_ieee754_class TEXT NOT NULL CHECK(embedment_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 base_inclination_deg_ieee754_bits INTEGER NOT NULL, base_inclination_deg_ieee754_class TEXT NOT NULL CHECK(base_inclination_deg_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 settlement_limit_ieee754_bits INTEGER NOT NULL, settlement_limit_ieee754_class TEXT NOT NULL CHECK(settlement_limit_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 base_interface_friction_deg_ieee754_bits INTEGER, base_interface_friction_deg_ieee754_class TEXT CHECK(base_interface_friction_deg_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_foundation_load_case (
 id INTEGER PRIMARY KEY, footing_id INTEGER NOT NULL REFERENCES en1997_footing(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, design_situation TEXT NOT NULL CHECK(design_situation IN ('persistent','transient','accidental')),
 vertical_permanent REAL, horizontal_permanent REAL, moment_permanent REAL, precaution_reference TEXT, precaution_assessment TEXT, precaution_conclusion TEXT CHECK(precaution_conclusion IN ('adequate','inadequate')), horizontal_permanent_lengthwise REAL, moment_permanent_lengthwise REAL,
 vertical_permanent_ieee754_bits INTEGER NOT NULL, vertical_permanent_ieee754_class TEXT NOT NULL CHECK(vertical_permanent_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 horizontal_permanent_ieee754_bits INTEGER NOT NULL, horizontal_permanent_ieee754_class TEXT NOT NULL CHECK(horizontal_permanent_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 moment_permanent_ieee754_bits INTEGER NOT NULL, moment_permanent_ieee754_class TEXT NOT NULL CHECK(moment_permanent_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 horizontal_permanent_lengthwise_ieee754_bits INTEGER, horizontal_permanent_lengthwise_ieee754_class TEXT CHECK(horizontal_permanent_lengthwise_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 moment_permanent_lengthwise_ieee754_bits INTEGER, moment_permanent_lengthwise_ieee754_class TEXT CHECK(moment_permanent_lengthwise_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_variable_action (
 id INTEGER PRIMARY KEY, load_case_id INTEGER NOT NULL REFERENCES en1997_foundation_load_case(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, category TEXT NOT NULL CHECK(category IN ('residential','office','congregation','retail','storage','trafficLight','trafficHeavy','roof','snow','snowHigh','wind','temperature','roadTraffic','footbridgeCrowd','railTraffic','windBridge','temperatureBridge','other')), vertical REAL, horizontal REAL, moment REAL, horizontal_lengthwise REAL, moment_lengthwise REAL,
 vertical_ieee754_bits INTEGER NOT NULL, vertical_ieee754_class TEXT NOT NULL CHECK(vertical_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 horizontal_ieee754_bits INTEGER NOT NULL, horizontal_ieee754_class TEXT NOT NULL CHECK(horizontal_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 moment_ieee754_bits INTEGER NOT NULL, moment_ieee754_class TEXT NOT NULL CHECK(moment_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 horizontal_lengthwise_ieee754_bits INTEGER, horizontal_lengthwise_ieee754_class TEXT CHECK(horizontal_lengthwise_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 moment_lengthwise_ieee754_bits INTEGER, moment_lengthwise_ieee754_class TEXT CHECK(moment_lengthwise_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_pile (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1997_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, pile_type TEXT NOT NULL CHECK(pile_type IN ('bored','driven','cfa')),
 diameter REAL, length REAL, count INTEGER NOT NULL CHECK(count BETWEEN 0 AND 4294967295), alpha_s REAL, unit_shaft_resistance REAL, unit_base_resistance REAL, compression_permanent REAL, tension_permanent REAL, bending_stiffness_ei REAL, horizontal_subgrade_modulus REAL, lateral_head_load REAL, elastic_modulus REAL, settling_thickness REAL, negative_friction_beta REAL, dynamic_test_count REAL, dynamic_resistance_mean REAL, dynamic_resistance_min REAL, hammer_weight REAL, drop_height REAL, set_per_blow REAL, elastic_compression REAL, hammer_efficiency REAL, concrete_class TEXT NOT NULL CHECK(concrete_class IN ('notGiven','c1215','c1620','c2025','c2530','c3037','c3545','c4050','c4555','c5060')), shaft_mobilisation_settlement REAL,
 diameter_ieee754_bits INTEGER NOT NULL, diameter_ieee754_class TEXT NOT NULL CHECK(diameter_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 length_ieee754_bits INTEGER NOT NULL, length_ieee754_class TEXT NOT NULL CHECK(length_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 alpha_s_ieee754_bits INTEGER NOT NULL, alpha_s_ieee754_class TEXT NOT NULL CHECK(alpha_s_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 unit_shaft_resistance_ieee754_bits INTEGER NOT NULL, unit_shaft_resistance_ieee754_class TEXT NOT NULL CHECK(unit_shaft_resistance_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 unit_base_resistance_ieee754_bits INTEGER NOT NULL, unit_base_resistance_ieee754_class TEXT NOT NULL CHECK(unit_base_resistance_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 compression_permanent_ieee754_bits INTEGER NOT NULL, compression_permanent_ieee754_class TEXT NOT NULL CHECK(compression_permanent_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 tension_permanent_ieee754_bits INTEGER NOT NULL, tension_permanent_ieee754_class TEXT NOT NULL CHECK(tension_permanent_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 bending_stiffness_ei_ieee754_bits INTEGER NOT NULL, bending_stiffness_ei_ieee754_class TEXT NOT NULL CHECK(bending_stiffness_ei_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 horizontal_subgrade_modulus_ieee754_bits INTEGER NOT NULL, horizontal_subgrade_modulus_ieee754_class TEXT NOT NULL CHECK(horizontal_subgrade_modulus_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 lateral_head_load_ieee754_bits INTEGER NOT NULL, lateral_head_load_ieee754_class TEXT NOT NULL CHECK(lateral_head_load_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 elastic_modulus_ieee754_bits INTEGER NOT NULL, elastic_modulus_ieee754_class TEXT NOT NULL CHECK(elastic_modulus_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 settling_thickness_ieee754_bits INTEGER NOT NULL, settling_thickness_ieee754_class TEXT NOT NULL CHECK(settling_thickness_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 negative_friction_beta_ieee754_bits INTEGER NOT NULL, negative_friction_beta_ieee754_class TEXT NOT NULL CHECK(negative_friction_beta_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 dynamic_test_count_ieee754_bits INTEGER NOT NULL, dynamic_test_count_ieee754_class TEXT NOT NULL CHECK(dynamic_test_count_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 dynamic_resistance_mean_ieee754_bits INTEGER NOT NULL, dynamic_resistance_mean_ieee754_class TEXT NOT NULL CHECK(dynamic_resistance_mean_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 dynamic_resistance_min_ieee754_bits INTEGER NOT NULL, dynamic_resistance_min_ieee754_class TEXT NOT NULL CHECK(dynamic_resistance_min_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 hammer_weight_ieee754_bits INTEGER NOT NULL, hammer_weight_ieee754_class TEXT NOT NULL CHECK(hammer_weight_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 drop_height_ieee754_bits INTEGER NOT NULL, drop_height_ieee754_class TEXT NOT NULL CHECK(drop_height_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 set_per_blow_ieee754_bits INTEGER NOT NULL, set_per_blow_ieee754_class TEXT NOT NULL CHECK(set_per_blow_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 elastic_compression_ieee754_bits INTEGER NOT NULL, elastic_compression_ieee754_class TEXT NOT NULL CHECK(elastic_compression_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 hammer_efficiency_ieee754_bits INTEGER NOT NULL, hammer_efficiency_ieee754_class TEXT NOT NULL CHECK(hammer_efficiency_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 shaft_mobilisation_settlement_ieee754_bits INTEGER, shaft_mobilisation_settlement_ieee754_class TEXT CHECK(shaft_mobilisation_settlement_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_pile_variable_action (
 id INTEGER PRIMARY KEY, pile_id INTEGER NOT NULL REFERENCES en1997_pile(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, category TEXT NOT NULL CHECK(category IN ('residential','office','congregation','retail','storage','trafficLight','trafficHeavy','roof','snow','snowHigh','wind','temperature','roadTraffic','footbridgeCrowd','railTraffic','windBridge','temperatureBridge','other')), compression REAL, tension REAL,
 compression_ieee754_bits INTEGER NOT NULL, compression_ieee754_class TEXT NOT NULL CHECK(compression_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 tension_ieee754_bits INTEGER NOT NULL, tension_ieee754_class TEXT NOT NULL CHECK(tension_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_pile_test_profile (
 id INTEGER PRIMARY KEY, pile_id INTEGER NOT NULL REFERENCES en1997_pile(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, shaft_resistance REAL, base_resistance REAL,
 shaft_resistance_ieee754_bits INTEGER NOT NULL, shaft_resistance_ieee754_class TEXT NOT NULL CHECK(shaft_resistance_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 base_resistance_ieee754_bits INTEGER NOT NULL, base_resistance_ieee754_class TEXT NOT NULL CHECK(base_resistance_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_retaining_wall (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1997_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL,
 height REAL, embedment REAL, base_width REAL, stem_thickness REAL, backfill_phi_deg REAL, backfill_gamma REAL, wall_friction_deg REAL, earth_pressure_mode TEXT NOT NULL CHECK(earth_pressure_mode IN ('active','atRest','increasedActive')), wall_movement TEXT NOT NULL CHECK(wall_movement IN ('free','rigid','propped')), ocr REAL, concrete_gamma REAL, surcharge REAL, vertical_permanent REAL, horizontal_permanent REAL, seismic_kh REAL, seismic_kv REAL, reinforcement_spacing REAL, reinforcement_width REAL, reinforcement_friction REAL, backfill_slope_deg REAL, back_batter_deg REAL, base_friction_deg REAL, backfill_saturated_gamma REAL, weight_arm REAL,
 height_ieee754_bits INTEGER NOT NULL, height_ieee754_class TEXT NOT NULL CHECK(height_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 embedment_ieee754_bits INTEGER NOT NULL, embedment_ieee754_class TEXT NOT NULL CHECK(embedment_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 base_width_ieee754_bits INTEGER NOT NULL, base_width_ieee754_class TEXT NOT NULL CHECK(base_width_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 stem_thickness_ieee754_bits INTEGER NOT NULL, stem_thickness_ieee754_class TEXT NOT NULL CHECK(stem_thickness_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 backfill_phi_deg_ieee754_bits INTEGER NOT NULL, backfill_phi_deg_ieee754_class TEXT NOT NULL CHECK(backfill_phi_deg_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 backfill_gamma_ieee754_bits INTEGER NOT NULL, backfill_gamma_ieee754_class TEXT NOT NULL CHECK(backfill_gamma_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 wall_friction_deg_ieee754_bits INTEGER NOT NULL, wall_friction_deg_ieee754_class TEXT NOT NULL CHECK(wall_friction_deg_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 ocr_ieee754_bits INTEGER NOT NULL, ocr_ieee754_class TEXT NOT NULL CHECK(ocr_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 concrete_gamma_ieee754_bits INTEGER NOT NULL, concrete_gamma_ieee754_class TEXT NOT NULL CHECK(concrete_gamma_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 surcharge_ieee754_bits INTEGER NOT NULL, surcharge_ieee754_class TEXT NOT NULL CHECK(surcharge_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 vertical_permanent_ieee754_bits INTEGER NOT NULL, vertical_permanent_ieee754_class TEXT NOT NULL CHECK(vertical_permanent_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 horizontal_permanent_ieee754_bits INTEGER NOT NULL, horizontal_permanent_ieee754_class TEXT NOT NULL CHECK(horizontal_permanent_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 seismic_kh_ieee754_bits INTEGER NOT NULL, seismic_kh_ieee754_class TEXT NOT NULL CHECK(seismic_kh_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 seismic_kv_ieee754_bits INTEGER NOT NULL, seismic_kv_ieee754_class TEXT NOT NULL CHECK(seismic_kv_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 reinforcement_spacing_ieee754_bits INTEGER NOT NULL, reinforcement_spacing_ieee754_class TEXT NOT NULL CHECK(reinforcement_spacing_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 reinforcement_width_ieee754_bits INTEGER NOT NULL, reinforcement_width_ieee754_class TEXT NOT NULL CHECK(reinforcement_width_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 reinforcement_friction_ieee754_bits INTEGER NOT NULL, reinforcement_friction_ieee754_class TEXT NOT NULL CHECK(reinforcement_friction_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 backfill_slope_deg_ieee754_bits INTEGER, backfill_slope_deg_ieee754_class TEXT CHECK(backfill_slope_deg_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 back_batter_deg_ieee754_bits INTEGER, back_batter_deg_ieee754_class TEXT CHECK(back_batter_deg_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 base_friction_deg_ieee754_bits INTEGER, base_friction_deg_ieee754_class TEXT CHECK(base_friction_deg_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 backfill_saturated_gamma_ieee754_bits INTEGER, backfill_saturated_gamma_ieee754_class TEXT CHECK(backfill_saturated_gamma_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 weight_arm_ieee754_bits INTEGER, weight_arm_ieee754_class TEXT CHECK(weight_arm_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_slope (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1997_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, angle_deg REAL, height REAL, length REAL, governing_layer_id TEXT NOT NULL, circle_centre_x REAL, circle_centre_z REAL, circle_radius REAL, width REAL, crest_load REAL,
 angle_deg_ieee754_bits INTEGER NOT NULL, angle_deg_ieee754_class TEXT NOT NULL CHECK(angle_deg_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 height_ieee754_bits INTEGER NOT NULL, height_ieee754_class TEXT NOT NULL CHECK(height_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 length_ieee754_bits INTEGER NOT NULL, length_ieee754_class TEXT NOT NULL CHECK(length_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 circle_centre_x_ieee754_bits INTEGER NOT NULL, circle_centre_x_ieee754_class TEXT NOT NULL CHECK(circle_centre_x_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 circle_centre_z_ieee754_bits INTEGER NOT NULL, circle_centre_z_ieee754_class TEXT NOT NULL CHECK(circle_centre_z_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 circle_radius_ieee754_bits INTEGER NOT NULL, circle_radius_ieee754_class TEXT NOT NULL CHECK(circle_radius_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 width_ieee754_bits INTEGER NOT NULL, width_ieee754_class TEXT NOT NULL CHECK(width_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 crest_load_ieee754_bits INTEGER, crest_load_ieee754_class TEXT CHECK(crest_load_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_uplift_case (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1997_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, permanent_stabilizing REAL, permanent_destabilizing REAL, pore_pressure REAL, total_stress REAL,
 permanent_stabilizing_ieee754_bits INTEGER NOT NULL, permanent_stabilizing_ieee754_class TEXT NOT NULL CHECK(permanent_stabilizing_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 permanent_destabilizing_ieee754_bits INTEGER NOT NULL, permanent_destabilizing_ieee754_class TEXT NOT NULL CHECK(permanent_destabilizing_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 pore_pressure_ieee754_bits INTEGER NOT NULL, pore_pressure_ieee754_class TEXT NOT NULL CHECK(pore_pressure_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 total_stress_ieee754_bits INTEGER NOT NULL, total_stress_ieee754_class TEXT NOT NULL CHECK(total_stress_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_uplift_variable_action (
 id INTEGER PRIMARY KEY, uplift_case_id INTEGER NOT NULL REFERENCES en1997_uplift_case(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, category TEXT NOT NULL CHECK(category IN ('residential','office','congregation','retail','storage','trafficLight','trafficHeavy','roof','snow','snowHigh','wind','temperature','roadTraffic','footbridgeCrowd','railTraffic','windBridge','temperatureBridge','other')), destabilizing REAL,
 destabilizing_ieee754_bits INTEGER NOT NULL, destabilizing_ieee754_class TEXT NOT NULL CHECK(destabilizing_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_anchor (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1997_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, wall_id TEXT NOT NULL, tendon TEXT NOT NULL CHECK(tendon IN ('strand','bar')), head_depth REAL, inclination_deg REAL, free_length REAL, fixed_length REAL, fixed_diameter REAL, bond_stress REAL, design_force REAL, tendon_yield_force REAL, min_free_length REAL, test_factor REAL, spacing REAL,
 head_depth_ieee754_bits INTEGER NOT NULL, head_depth_ieee754_class TEXT NOT NULL CHECK(head_depth_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 inclination_deg_ieee754_bits INTEGER NOT NULL, inclination_deg_ieee754_class TEXT NOT NULL CHECK(inclination_deg_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 free_length_ieee754_bits INTEGER NOT NULL, free_length_ieee754_class TEXT NOT NULL CHECK(free_length_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 fixed_length_ieee754_bits INTEGER NOT NULL, fixed_length_ieee754_class TEXT NOT NULL CHECK(fixed_length_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 fixed_diameter_ieee754_bits INTEGER NOT NULL, fixed_diameter_ieee754_class TEXT NOT NULL CHECK(fixed_diameter_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 bond_stress_ieee754_bits INTEGER NOT NULL, bond_stress_ieee754_class TEXT NOT NULL CHECK(bond_stress_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 design_force_ieee754_bits INTEGER NOT NULL, design_force_ieee754_class TEXT NOT NULL CHECK(design_force_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 tendon_yield_force_ieee754_bits INTEGER NOT NULL, tendon_yield_force_ieee754_class TEXT NOT NULL CHECK(tendon_yield_force_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 min_free_length_ieee754_bits INTEGER NOT NULL, min_free_length_ieee754_class TEXT NOT NULL CHECK(min_free_length_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 test_factor_ieee754_bits INTEGER NOT NULL, test_factor_ieee754_class TEXT NOT NULL CHECK(test_factor_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 spacing_ieee754_bits INTEGER, spacing_ieee754_class TEXT CHECK(spacing_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_anchor_test (
 id INTEGER PRIMARY KEY, anchor_id INTEGER NOT NULL REFERENCES en1997_anchor(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, pull_out_resistance REAL,
 pull_out_resistance_ieee754_bits INTEGER NOT NULL, pull_out_resistance_ieee754_class TEXT NOT NULL CHECK(pull_out_resistance_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_embedded_wall (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1997_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, kind TEXT NOT NULL CHECK(kind IN ('freeEarth','cantilever')), retained_height REAL, embedment REAL, prop_depth REAL, thickness REAL, backfill_gamma REAL, phi_deg REAL, delta_active_deg REAL, delta_passive_deg REAL, surcharge REAL, undrained_strength REAL, passive_mobilisation REAL,
 retained_height_ieee754_bits INTEGER NOT NULL, retained_height_ieee754_class TEXT NOT NULL CHECK(retained_height_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 embedment_ieee754_bits INTEGER NOT NULL, embedment_ieee754_class TEXT NOT NULL CHECK(embedment_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 prop_depth_ieee754_bits INTEGER NOT NULL, prop_depth_ieee754_class TEXT NOT NULL CHECK(prop_depth_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 thickness_ieee754_bits INTEGER NOT NULL, thickness_ieee754_class TEXT NOT NULL CHECK(thickness_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 backfill_gamma_ieee754_bits INTEGER NOT NULL, backfill_gamma_ieee754_class TEXT NOT NULL CHECK(backfill_gamma_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 phi_deg_ieee754_bits INTEGER NOT NULL, phi_deg_ieee754_class TEXT NOT NULL CHECK(phi_deg_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 delta_active_deg_ieee754_bits INTEGER NOT NULL, delta_active_deg_ieee754_class TEXT NOT NULL CHECK(delta_active_deg_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 delta_passive_deg_ieee754_bits INTEGER NOT NULL, delta_passive_deg_ieee754_class TEXT NOT NULL CHECK(delta_passive_deg_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 surcharge_ieee754_bits INTEGER NOT NULL, surcharge_ieee754_class TEXT NOT NULL CHECK(surcharge_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 undrained_strength_ieee754_bits INTEGER NOT NULL, undrained_strength_ieee754_class TEXT NOT NULL CHECK(undrained_strength_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 passive_mobilisation_ieee754_bits INTEGER, passive_mobilisation_ieee754_class TEXT CHECK(passive_mobilisation_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_pile_group (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1997_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, pile_id TEXT NOT NULL, rows INTEGER NOT NULL CHECK(rows BETWEEN 0 AND 4294967295), columns INTEGER NOT NULL CHECK(columns BETWEEN 0 AND 4294967295), spacing REAL, cap_vertical REAL, cap_moment_x REAL, cap_moment_y REAL, single_resistance REAL, shaft_cohesion_sum REAL, base_cohesion REAL, block_bearing_factor REAL,
 spacing_ieee754_bits INTEGER NOT NULL, spacing_ieee754_class TEXT NOT NULL CHECK(spacing_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 cap_vertical_ieee754_bits INTEGER NOT NULL, cap_vertical_ieee754_class TEXT NOT NULL CHECK(cap_vertical_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 cap_moment_x_ieee754_bits INTEGER NOT NULL, cap_moment_x_ieee754_class TEXT NOT NULL CHECK(cap_moment_x_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 cap_moment_y_ieee754_bits INTEGER NOT NULL, cap_moment_y_ieee754_class TEXT NOT NULL CHECK(cap_moment_y_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 single_resistance_ieee754_bits INTEGER NOT NULL, single_resistance_ieee754_class TEXT NOT NULL CHECK(single_resistance_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 shaft_cohesion_sum_ieee754_bits INTEGER NOT NULL, shaft_cohesion_sum_ieee754_class TEXT NOT NULL CHECK(shaft_cohesion_sum_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 base_cohesion_ieee754_bits INTEGER NOT NULL, base_cohesion_ieee754_class TEXT NOT NULL CHECK(base_cohesion_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 block_bearing_factor_ieee754_bits INTEGER, block_bearing_factor_ieee754_class TEXT CHECK(block_bearing_factor_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_lab_test (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1997_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, layer_id TEXT NOT NULL, kind TEXT NOT NULL CHECK(kind IN ('oedometer','triaxial','directShear')), void_ratio REAL, preload_stress REAL, drainage_height REAL, consolidation_time REAL, compression_index REAL, swelling_index REAL, stress_increment REAL, secondary_compression_index REAL, design_life REAL,
 void_ratio_ieee754_bits INTEGER NOT NULL, void_ratio_ieee754_class TEXT NOT NULL CHECK(void_ratio_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 preload_stress_ieee754_bits INTEGER NOT NULL, preload_stress_ieee754_class TEXT NOT NULL CHECK(preload_stress_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 drainage_height_ieee754_bits INTEGER NOT NULL, drainage_height_ieee754_class TEXT NOT NULL CHECK(drainage_height_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 consolidation_time_ieee754_bits INTEGER NOT NULL, consolidation_time_ieee754_class TEXT NOT NULL CHECK(consolidation_time_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 compression_index_ieee754_bits INTEGER NOT NULL, compression_index_ieee754_class TEXT NOT NULL CHECK(compression_index_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 swelling_index_ieee754_bits INTEGER NOT NULL, swelling_index_ieee754_class TEXT NOT NULL CHECK(swelling_index_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 stress_increment_ieee754_bits INTEGER NOT NULL, stress_increment_ieee754_class TEXT NOT NULL CHECK(stress_increment_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 secondary_compression_index_ieee754_bits INTEGER NOT NULL, secondary_compression_index_ieee754_class TEXT NOT NULL CHECK(secondary_compression_index_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 design_life_ieee754_bits INTEGER NOT NULL, design_life_ieee754_class TEXT NOT NULL CHECK(design_life_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_lab_point (
 id INTEGER PRIMARY KEY, lab_test_id INTEGER NOT NULL REFERENCES en1997_lab_test(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, normal_stress REAL, shear_stress REAL,
 normal_stress_ieee754_bits INTEGER NOT NULL, normal_stress_ieee754_class TEXT NOT NULL CHECK(normal_stress_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 shear_stress_ieee754_bits INTEGER NOT NULL, shear_stress_ieee754_class TEXT NOT NULL CHECK(shear_stress_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_layer_water (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1997_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, layer_id TEXT NOT NULL, piezometric_depth REAL, permeability REAL, head_difference REAL, flow_length REAL, well_radius REAL, well_water_depth REAL, influence_radius REAL, well_capacity REAL,
 piezometric_depth_ieee754_bits INTEGER NOT NULL, piezometric_depth_ieee754_class TEXT NOT NULL CHECK(piezometric_depth_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 permeability_ieee754_bits INTEGER NOT NULL, permeability_ieee754_class TEXT NOT NULL CHECK(permeability_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 head_difference_ieee754_bits INTEGER NOT NULL, head_difference_ieee754_class TEXT NOT NULL CHECK(head_difference_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 flow_length_ieee754_bits INTEGER NOT NULL, flow_length_ieee754_class TEXT NOT NULL CHECK(flow_length_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 well_radius_ieee754_bits INTEGER NOT NULL, well_radius_ieee754_class TEXT NOT NULL CHECK(well_radius_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 well_water_depth_ieee754_bits INTEGER NOT NULL, well_water_depth_ieee754_class TEXT NOT NULL CHECK(well_water_depth_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 influence_radius_ieee754_bits INTEGER NOT NULL, influence_radius_ieee754_class TEXT NOT NULL CHECK(influence_radius_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 well_capacity_ieee754_bits INTEGER NOT NULL, well_capacity_ieee754_class TEXT NOT NULL CHECK(well_capacity_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_placement (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1997_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, x REAL, y REAL, z REAL, yaw REAL,
 x_ieee754_bits INTEGER NOT NULL, x_ieee754_class TEXT NOT NULL CHECK(x_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 y_ieee754_bits INTEGER NOT NULL, y_ieee754_class TEXT NOT NULL CHECK(y_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 z_ieee754_bits INTEGER NOT NULL, z_ieee754_class TEXT NOT NULL CHECK(z_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 yaw_ieee754_bits INTEGER NOT NULL, yaw_ieee754_class TEXT NOT NULL CHECK(yaw_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_case (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1997_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, label_en TEXT NOT NULL, label_de TEXT NOT NULL, entry_id TEXT NOT NULL
);
CREATE TABLE en1997_case_number (
 id INTEGER PRIMARY KEY, case_id INTEGER NOT NULL REFERENCES en1997_case(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, value REAL,
 value_ieee754_bits INTEGER NOT NULL, value_ieee754_class TEXT NOT NULL CHECK(value_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_case_text (
 id INTEGER PRIMARY KEY, case_id INTEGER NOT NULL REFERENCES en1997_case(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, value TEXT NOT NULL
);
CREATE TABLE en1997_investigation (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1997_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, position_x REAL, position_y REAL, ground_level REAL, depth REAL, kind TEXT NOT NULL CHECK(kind IN ('borehole','cpt','spt')),
 position_x_ieee754_bits INTEGER NOT NULL, position_x_ieee754_class TEXT NOT NULL CHECK(position_x_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 position_y_ieee754_bits INTEGER NOT NULL, position_y_ieee754_class TEXT NOT NULL CHECK(position_y_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 ground_level_ieee754_bits INTEGER NOT NULL, ground_level_ieee754_class TEXT NOT NULL CHECK(ground_level_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 depth_ieee754_bits INTEGER NOT NULL, depth_ieee754_class TEXT NOT NULL CHECK(depth_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_investigation_reading (
 id INTEGER PRIMARY KEY, investigation_id INTEGER NOT NULL REFERENCES en1997_investigation(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, depth REAL, measurement REAL,
 depth_ieee754_bits INTEGER NOT NULL, depth_ieee754_class TEXT NOT NULL CHECK(depth_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 measurement_ieee754_bits INTEGER NOT NULL, measurement_ieee754_class TEXT NOT NULL CHECK(measurement_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1997_characteristic_basis (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1997_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, layer_id TEXT NOT NULL, parameter TEXT NOT NULL CHECK(parameter IN ('undrainedStrength','frictionAngle')), basis TEXT NOT NULL CHECK(basis IN ('declared','derived'))
);
