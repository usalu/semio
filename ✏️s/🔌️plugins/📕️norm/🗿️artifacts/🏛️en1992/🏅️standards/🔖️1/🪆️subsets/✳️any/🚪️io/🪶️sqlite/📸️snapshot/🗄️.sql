CREATE TABLE en1992_document (
 id INTEGER PRIMARY KEY CHECK(id=1), annex TEXT NOT NULL CHECK(annex IN ('En','De')), title TEXT NOT NULL, design_working_life_years REAL, delta_c_dev REAL, cement_type TEXT NOT NULL CHECK(cement_type IN ('S','N','R')), reliability_class TEXT NOT NULL CHECK(reliability_class IN ('RC1','RC2','RC3')),
 design_working_life_years_ieee754_bits INTEGER NOT NULL, design_working_life_years_ieee754_class TEXT NOT NULL CHECK(design_working_life_years_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 delta_c_dev_ieee754_bits INTEGER NOT NULL, delta_c_dev_ieee754_class TEXT NOT NULL CHECK(delta_c_dev_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1992_concrete_grade (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1992_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, name TEXT NOT NULL, f_ck REAL,
 f_ck_ieee754_bits INTEGER NOT NULL, f_ck_ieee754_class TEXT NOT NULL CHECK(f_ck_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1992_reinforcement_grade (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1992_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, name TEXT NOT NULL, f_yk REAL, e_s REAL, ductility TEXT NOT NULL CHECK(ductility IN ('a','b','c')), k REAL, eps_uk REAL,
 f_yk_ieee754_bits INTEGER NOT NULL, f_yk_ieee754_class TEXT NOT NULL CHECK(f_yk_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 e_s_ieee754_bits INTEGER NOT NULL, e_s_ieee754_class TEXT NOT NULL CHECK(e_s_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 k_ieee754_bits INTEGER NOT NULL, k_ieee754_class TEXT NOT NULL CHECK(k_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 eps_uk_ieee754_bits INTEGER NOT NULL, eps_uk_ieee754_class TEXT NOT NULL CHECK(eps_uk_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1992_prestress_steel (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1992_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, name TEXT NOT NULL, f_pk REAL, f_p0_1k REAL,
 f_pk_ieee754_bits INTEGER NOT NULL, f_pk_ieee754_class TEXT NOT NULL CHECK(f_pk_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 f_p0_1k_ieee754_bits INTEGER NOT NULL, f_p0_1k_ieee754_class TEXT NOT NULL CHECK(f_p0_1k_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1992_member (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1992_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, label_en TEXT NOT NULL, label_de TEXT NOT NULL,
 kind TEXT NOT NULL CHECK(kind IN ('Beam','Slab','Column','Wall','FlatSlab','RibbedSlab','TensionMember','Bridge','LiquidRetaining')),
 concrete_grade_id TEXT NOT NULL, reinforcement_grade_id TEXT NOT NULL, prestress_steel_id TEXT NOT NULL,
 exposure TEXT NOT NULL CHECK(exposure IN ('X0','Xc1','Xc2','Xc3','Xc4','Xd1','Xd2','Xd3','Xs1','Xs2','Xs3','Xf1','Xf2','Xf3','Xf4','Xa1','Xa2','Xa3')),
 width REAL, height REAL, effective_depth REAL, cover REAL, span REAL,
 support TEXT NOT NULL CHECK(support IN ('SimplySupported','Continuous','Cantilever','Fixed')), buckling_length REAL,
 use_fem INTEGER NOT NULL CHECK(use_fem IN (0,1)), udl REAL, deflection_sensitive INTEGER NOT NULL CHECK(deflection_sensitive IN (0,1)), tightness TEXT CHECK(tightness IN ('Tc0','Tc1','Tc2')),
 hd_over_h REAL, liquid_sigma_s REAL, liquid_rho_p_eff REAL, liquid_f_ct_eff REAL, liquid_s_r_max REAL, bridge_sigma_c REAL, bridge_delta_sigma_s REAL, relative_humidity REAL, bearing_width REAL,
 width_ieee754_bits INTEGER NOT NULL, width_ieee754_class TEXT NOT NULL CHECK(width_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 height_ieee754_bits INTEGER NOT NULL, height_ieee754_class TEXT NOT NULL CHECK(height_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 effective_depth_ieee754_bits INTEGER NOT NULL, effective_depth_ieee754_class TEXT NOT NULL CHECK(effective_depth_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 cover_ieee754_bits INTEGER NOT NULL, cover_ieee754_class TEXT NOT NULL CHECK(cover_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 span_ieee754_bits INTEGER NOT NULL, span_ieee754_class TEXT NOT NULL CHECK(span_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 buckling_length_ieee754_bits INTEGER NOT NULL, buckling_length_ieee754_class TEXT NOT NULL CHECK(buckling_length_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 udl_ieee754_bits INTEGER NOT NULL, udl_ieee754_class TEXT NOT NULL CHECK(udl_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 hd_over_h_ieee754_bits INTEGER NOT NULL, hd_over_h_ieee754_class TEXT NOT NULL CHECK(hd_over_h_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 liquid_sigma_s_ieee754_bits INTEGER NOT NULL, liquid_sigma_s_ieee754_class TEXT NOT NULL CHECK(liquid_sigma_s_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 liquid_rho_p_eff_ieee754_bits INTEGER NOT NULL, liquid_rho_p_eff_ieee754_class TEXT NOT NULL CHECK(liquid_rho_p_eff_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 liquid_f_ct_eff_ieee754_bits INTEGER NOT NULL, liquid_f_ct_eff_ieee754_class TEXT NOT NULL CHECK(liquid_f_ct_eff_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 liquid_s_r_max_ieee754_bits INTEGER NOT NULL, liquid_s_r_max_ieee754_class TEXT NOT NULL CHECK(liquid_s_r_max_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 bridge_sigma_c_ieee754_bits INTEGER NOT NULL, bridge_sigma_c_ieee754_class TEXT NOT NULL CHECK(bridge_sigma_c_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 bridge_delta_sigma_s_ieee754_bits INTEGER NOT NULL, bridge_delta_sigma_s_ieee754_class TEXT NOT NULL CHECK(bridge_delta_sigma_s_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 relative_humidity_ieee754_bits INTEGER NOT NULL, relative_humidity_ieee754_class TEXT NOT NULL CHECK(relative_humidity_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 bearing_width_ieee754_bits INTEGER NOT NULL, bearing_width_ieee754_class TEXT NOT NULL CHECK(bearing_width_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1992_bar_layer (
 id INTEGER PRIMARY KEY, member_id INTEGER NOT NULL REFERENCES en1992_member(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL,
 diameter REAL, count INTEGER NOT NULL CHECK(count BETWEEN 0 AND 4294967295), position TEXT NOT NULL CHECK(position IN ('Bottom','Top','Tension','Compression')), anchorage_length REAL, lap_length REAL, bond_condition TEXT NOT NULL CHECK(bond_condition IN ('Good','Poor')), aggregate_size REAL, lap_share REAL,
 diameter_ieee754_bits INTEGER NOT NULL, diameter_ieee754_class TEXT NOT NULL CHECK(diameter_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 anchorage_length_ieee754_bits INTEGER NOT NULL, anchorage_length_ieee754_class TEXT NOT NULL CHECK(anchorage_length_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 lap_length_ieee754_bits INTEGER NOT NULL, lap_length_ieee754_class TEXT NOT NULL CHECK(lap_length_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 aggregate_size_ieee754_bits INTEGER NOT NULL, aggregate_size_ieee754_class TEXT NOT NULL CHECK(aggregate_size_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 lap_share_ieee754_bits INTEGER NOT NULL, lap_share_ieee754_class TEXT NOT NULL CHECK(lap_share_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1992_stirrups (
 id INTEGER PRIMARY KEY REFERENCES en1992_member(id), diameter REAL, spacing REAL, legs INTEGER NOT NULL CHECK(legs BETWEEN 0 AND 4294967295),
 diameter_ieee754_bits INTEGER NOT NULL, diameter_ieee754_class TEXT NOT NULL CHECK(diameter_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 spacing_ieee754_bits INTEGER NOT NULL, spacing_ieee754_class TEXT NOT NULL CHECK(spacing_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1992_punching (
 id INTEGER PRIMARY KEY REFERENCES en1992_member(id), column_width REAL, column_depth REAL, column_position TEXT NOT NULL CHECK(column_position IN ('Interior','Edge','Corner','WallEnd')), asw REAL, beta_method TEXT NOT NULL CHECK(beta_method IN ('Simplified','UnbalancedMoments')), moment_c1 REAL, moment_c2 REAL,
 column_width_ieee754_bits INTEGER NOT NULL, column_width_ieee754_class TEXT NOT NULL CHECK(column_width_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 column_depth_ieee754_bits INTEGER NOT NULL, column_depth_ieee754_class TEXT NOT NULL CHECK(column_depth_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 asw_ieee754_bits INTEGER NOT NULL, asw_ieee754_class TEXT NOT NULL CHECK(asw_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 moment_c1_ieee754_bits INTEGER NOT NULL, moment_c1_ieee754_class TEXT NOT NULL CHECK(moment_c1_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 moment_c2_ieee754_bits INTEGER NOT NULL, moment_c2_ieee754_class TEXT NOT NULL CHECK(moment_c2_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1992_prestress (
 id INTEGER PRIMARY KEY REFERENCES en1992_member(id), force REAL, area REAL, eccentricity REAL, loss_ratio REAL,
 force_ieee754_bits INTEGER NOT NULL, force_ieee754_class TEXT NOT NULL CHECK(force_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 area_ieee754_bits INTEGER NOT NULL, area_ieee754_class TEXT NOT NULL CHECK(area_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 eccentricity_ieee754_bits INTEGER NOT NULL, eccentricity_ieee754_class TEXT NOT NULL CHECK(eccentricity_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 loss_ratio_ieee754_bits INTEGER NOT NULL, loss_ratio_ieee754_class TEXT NOT NULL CHECK(loss_ratio_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1992_fire (
 id INTEGER PRIMARY KEY REFERENCES en1992_member(id), rating TEXT NOT NULL CHECK(rating IN ('R30','R60','R90','R120')), axis_distance REAL, slab_system TEXT NOT NULL CHECK(slab_system IN ('OneWay','TwoWay')),
 axis_distance_ieee754_bits INTEGER NOT NULL, axis_distance_ieee754_class TEXT NOT NULL CHECK(axis_distance_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1992_member_action (
 id INTEGER PRIMARY KEY, member_id INTEGER NOT NULL REFERENCES en1992_member(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, kind TEXT NOT NULL CHECK(kind IN ('Permanent','Imposed','Snow','Wind','Accidental','Prestress')), category TEXT NOT NULL CHECK(category IN ('SelfWeight','Office','Residential','Congregation','Shopping','Storage','Snow','SnowHigh','Wind','Temperature','Accidental')), source TEXT NOT NULL CHECK(source IN ('Udl','Point','External')),
 g_k_line REAL, q_k_line REAL, point_force REAL, m_k REAL, n_k REAL, v_k REAL, t_k REAL, v_k_punch REAL,
 g_k_line_ieee754_bits INTEGER NOT NULL, g_k_line_ieee754_class TEXT NOT NULL CHECK(g_k_line_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 q_k_line_ieee754_bits INTEGER NOT NULL, q_k_line_ieee754_class TEXT NOT NULL CHECK(q_k_line_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 point_force_ieee754_bits INTEGER NOT NULL, point_force_ieee754_class TEXT NOT NULL CHECK(point_force_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 m_k_ieee754_bits INTEGER NOT NULL, m_k_ieee754_class TEXT NOT NULL CHECK(m_k_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 n_k_ieee754_bits INTEGER NOT NULL, n_k_ieee754_class TEXT NOT NULL CHECK(n_k_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 v_k_ieee754_bits INTEGER NOT NULL, v_k_ieee754_class TEXT NOT NULL CHECK(v_k_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 t_k_ieee754_bits INTEGER NOT NULL, t_k_ieee754_class TEXT NOT NULL CHECK(t_k_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 v_k_punch_ieee754_bits INTEGER NOT NULL, v_k_punch_ieee754_class TEXT NOT NULL CHECK(v_k_punch_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1992_anchor (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1992_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, h_ef REAL,
 cracked INTEGER NOT NULL CHECK(cracked IN (0,1)), f_uk REAL, f_yk REAL, a_s REAL, d REAL, c1 REAL, f_ck REAL, head_diameter REAL,
 h_ef_ieee754_bits INTEGER NOT NULL, h_ef_ieee754_class TEXT NOT NULL CHECK(h_ef_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 f_uk_ieee754_bits INTEGER NOT NULL, f_uk_ieee754_class TEXT NOT NULL CHECK(f_uk_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 f_yk_ieee754_bits INTEGER NOT NULL, f_yk_ieee754_class TEXT NOT NULL CHECK(f_yk_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 a_s_ieee754_bits INTEGER NOT NULL, a_s_ieee754_class TEXT NOT NULL CHECK(a_s_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 d_ieee754_bits INTEGER NOT NULL, d_ieee754_class TEXT NOT NULL CHECK(d_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 c1_ieee754_bits INTEGER NOT NULL, c1_ieee754_class TEXT NOT NULL CHECK(c1_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 f_ck_ieee754_bits INTEGER NOT NULL, f_ck_ieee754_class TEXT NOT NULL CHECK(f_ck_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 head_diameter_ieee754_bits INTEGER NOT NULL, head_diameter_ieee754_class TEXT NOT NULL CHECK(head_diameter_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1992_anchor_action (
 id INTEGER PRIMARY KEY, anchor_id INTEGER NOT NULL REFERENCES en1992_anchor(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, kind TEXT NOT NULL CHECK(kind IN ('Permanent','Imposed','Snow','Wind','Accidental','Prestress')), category TEXT NOT NULL CHECK(category IN ('SelfWeight','Office','Residential','Congregation','Shopping','Storage','Snow','SnowHigh','Wind','Temperature','Accidental')), source TEXT NOT NULL CHECK(source IN ('Udl','Point','External')),
 g_k_line REAL, q_k_line REAL, point_force REAL, m_k REAL, n_k REAL, v_k REAL, t_k REAL, v_k_punch REAL,
 g_k_line_ieee754_bits INTEGER NOT NULL, g_k_line_ieee754_class TEXT NOT NULL CHECK(g_k_line_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 q_k_line_ieee754_bits INTEGER NOT NULL, q_k_line_ieee754_class TEXT NOT NULL CHECK(q_k_line_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 point_force_ieee754_bits INTEGER NOT NULL, point_force_ieee754_class TEXT NOT NULL CHECK(point_force_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 m_k_ieee754_bits INTEGER NOT NULL, m_k_ieee754_class TEXT NOT NULL CHECK(m_k_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 n_k_ieee754_bits INTEGER NOT NULL, n_k_ieee754_class TEXT NOT NULL CHECK(n_k_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 v_k_ieee754_bits INTEGER NOT NULL, v_k_ieee754_class TEXT NOT NULL CHECK(v_k_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 t_k_ieee754_bits INTEGER NOT NULL, t_k_ieee754_class TEXT NOT NULL CHECK(t_k_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 v_k_punch_ieee754_bits INTEGER NOT NULL, v_k_punch_ieee754_class TEXT NOT NULL CHECK(v_k_punch_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1992_section_point (
 id INTEGER PRIMARY KEY, member_id INTEGER NOT NULL REFERENCES en1992_member(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, y REAL, z REAL,
 y_ieee754_bits INTEGER NOT NULL, y_ieee754_class TEXT NOT NULL CHECK(y_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 z_ieee754_bits INTEGER NOT NULL, z_ieee754_class TEXT NOT NULL CHECK(z_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1992_bar_point (
 id INTEGER PRIMARY KEY, member_id INTEGER NOT NULL REFERENCES en1992_member(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, layer_id TEXT NOT NULL, y REAL, z REAL, diameter REAL, length REAL, bend TEXT NOT NULL CHECK(bend IN ('Auto','Straight','Hook','UHook')),
 y_ieee754_bits INTEGER NOT NULL, y_ieee754_class TEXT NOT NULL CHECK(y_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 z_ieee754_bits INTEGER NOT NULL, z_ieee754_class TEXT NOT NULL CHECK(z_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 diameter_ieee754_bits INTEGER NOT NULL, diameter_ieee754_class TEXT NOT NULL CHECK(diameter_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 length_ieee754_bits INTEGER NOT NULL, length_ieee754_class TEXT NOT NULL CHECK(length_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1992_tendon_point (
 id INTEGER PRIMARY KEY, member_id INTEGER NOT NULL REFERENCES en1992_member(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, x REAL, y REAL, z REAL,
 x_ieee754_bits INTEGER NOT NULL, x_ieee754_class TEXT NOT NULL CHECK(x_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 y_ieee754_bits INTEGER NOT NULL, y_ieee754_class TEXT NOT NULL CHECK(y_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 z_ieee754_bits INTEGER NOT NULL, z_ieee754_class TEXT NOT NULL CHECK(z_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1992_stud_row (
 id INTEGER PRIMARY KEY, member_id INTEGER NOT NULL REFERENCES en1992_member(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, angle REAL, count INTEGER NOT NULL CHECK(count BETWEEN 0 AND 4294967295), spacing_first REAL, spacing_radial REAL, diameter REAL,
 angle_ieee754_bits INTEGER NOT NULL, angle_ieee754_class TEXT NOT NULL CHECK(angle_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 spacing_first_ieee754_bits INTEGER NOT NULL, spacing_first_ieee754_class TEXT NOT NULL CHECK(spacing_first_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 spacing_radial_ieee754_bits INTEGER NOT NULL, spacing_radial_ieee754_class TEXT NOT NULL CHECK(spacing_radial_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 diameter_ieee754_bits INTEGER NOT NULL, diameter_ieee754_class TEXT NOT NULL CHECK(diameter_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1992_placement (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1992_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, x REAL, y REAL, z REAL, yaw REAL,
 x_ieee754_bits INTEGER NOT NULL, x_ieee754_class TEXT NOT NULL CHECK(x_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 y_ieee754_bits INTEGER NOT NULL, y_ieee754_class TEXT NOT NULL CHECK(y_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 z_ieee754_bits INTEGER NOT NULL, z_ieee754_class TEXT NOT NULL CHECK(z_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 yaw_ieee754_bits INTEGER NOT NULL, yaw_ieee754_class TEXT NOT NULL CHECK(yaw_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1992_case (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES en1992_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0),
 logical_id TEXT NOT NULL, label_en TEXT NOT NULL, label_de TEXT NOT NULL, entry_id TEXT NOT NULL
);
CREATE TABLE en1992_case_number (
 id INTEGER PRIMARY KEY, case_id INTEGER NOT NULL REFERENCES en1992_case(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0),
 logical_id TEXT NOT NULL, value REAL,
 value_ieee754_bits INTEGER NOT NULL, value_ieee754_class TEXT NOT NULL CHECK(value_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
CREATE TABLE en1992_case_text (
 id INTEGER PRIMARY KEY, case_id INTEGER NOT NULL REFERENCES en1992_case(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0),
 logical_id TEXT NOT NULL, value TEXT NOT NULL
);
CREATE TABLE en1992_opening (
 id INTEGER PRIMARY KEY, member_id INTEGER NOT NULL REFERENCES en1992_member(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), logical_id TEXT NOT NULL, x REAL, y REAL, width REAL, depth REAL,
 x_ieee754_bits INTEGER NOT NULL, x_ieee754_class TEXT NOT NULL CHECK(x_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 y_ieee754_bits INTEGER NOT NULL, y_ieee754_class TEXT NOT NULL CHECK(y_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 width_ieee754_bits INTEGER NOT NULL, width_ieee754_class TEXT NOT NULL CHECK(width_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity')),
 depth_ieee754_bits INTEGER NOT NULL, depth_ieee754_class TEXT NOT NULL CHECK(depth_ieee754_class IN ('finite','nan','positiveInfinity','negativeInfinity'))
);
