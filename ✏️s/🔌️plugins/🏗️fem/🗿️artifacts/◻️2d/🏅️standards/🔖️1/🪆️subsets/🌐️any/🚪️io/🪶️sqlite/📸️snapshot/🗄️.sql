CREATE TABLE fem2d_document (
 id INTEGER PRIMARY KEY CHECK(id=1), modal_count TEXT NOT NULL, buckling_count TEXT NOT NULL, deformation_scale REAL,
 deformation_scale_ieee754_bits INTEGER NOT NULL, deformation_scale_numeric_class TEXT NOT NULL CHECK(deformation_scale_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);
CREATE TABLE fem2d_node (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES fem2d_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), authored_id TEXT NOT NULL, x REAL, y REAL,
 x_ieee754_bits INTEGER NOT NULL, x_numeric_class TEXT NOT NULL CHECK(x_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 y_ieee754_bits INTEGER NOT NULL, y_numeric_class TEXT NOT NULL CHECK(y_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);
CREATE TABLE fem2d_element (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES fem2d_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0),
 kind TEXT NOT NULL CHECK(kind IN ('bar','beam')), authored_id TEXT NOT NULL, start_node_id TEXT NOT NULL, end_node_id TEXT NOT NULL, material_id TEXT NOT NULL, section_id TEXT NOT NULL
);
CREATE TABLE fem2d_region (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES fem2d_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), authored_id TEXT NOT NULL, name TEXT NOT NULL,
 thickness REAL, material_id TEXT NOT NULL, mesh_size REAL,
 thickness_ieee754_bits INTEGER NOT NULL, thickness_numeric_class TEXT NOT NULL CHECK(thickness_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 mesh_size_ieee754_bits INTEGER NOT NULL, mesh_size_numeric_class TEXT NOT NULL CHECK(mesh_size_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);
CREATE TABLE fem2d_outline_vertex (
 id INTEGER PRIMARY KEY, region_id INTEGER NOT NULL REFERENCES fem2d_region(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), x REAL, y REAL,
 x_ieee754_bits INTEGER NOT NULL, x_numeric_class TEXT NOT NULL CHECK(x_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 y_ieee754_bits INTEGER NOT NULL, y_numeric_class TEXT NOT NULL CHECK(y_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);
CREATE TABLE fem2d_hole (id INTEGER PRIMARY KEY, region_id INTEGER NOT NULL REFERENCES fem2d_region(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0));
CREATE TABLE fem2d_hole_vertex (
 id INTEGER PRIMARY KEY, hole_id INTEGER NOT NULL REFERENCES fem2d_hole(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), x REAL, y REAL,
 x_ieee754_bits INTEGER NOT NULL, x_numeric_class TEXT NOT NULL CHECK(x_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 y_ieee754_bits INTEGER NOT NULL, y_numeric_class TEXT NOT NULL CHECK(y_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);
CREATE TABLE fem2d_material (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES fem2d_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), authored_id TEXT NOT NULL, name TEXT NOT NULL, e REAL, nu REAL, rho REAL, alpha REAL,
 e_ieee754_bits INTEGER NOT NULL, e_numeric_class TEXT NOT NULL CHECK(e_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 nu_ieee754_bits INTEGER NOT NULL, nu_numeric_class TEXT NOT NULL CHECK(nu_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 rho_ieee754_bits INTEGER NOT NULL, rho_numeric_class TEXT NOT NULL CHECK(rho_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 alpha_ieee754_bits INTEGER NOT NULL, alpha_numeric_class TEXT NOT NULL CHECK(alpha_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);
CREATE TABLE fem2d_section (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES fem2d_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), authored_id TEXT NOT NULL, name TEXT NOT NULL, area REAL, iy REAL,
 area_ieee754_bits INTEGER NOT NULL, area_numeric_class TEXT NOT NULL CHECK(area_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 iy_ieee754_bits INTEGER NOT NULL, iy_numeric_class TEXT NOT NULL CHECK(iy_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);
CREATE TABLE fem2d_support (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES fem2d_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), authored_id TEXT NOT NULL, node_id TEXT NOT NULL, spring_tx REAL, spring_ty REAL, spring_rz REAL, edge_region_id TEXT NOT NULL, edge_index TEXT NOT NULL, edge_end_node_id TEXT NOT NULL,
 spring_tx_ieee754_bits INTEGER NOT NULL, spring_tx_numeric_class TEXT NOT NULL CHECK(spring_tx_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 spring_ty_ieee754_bits INTEGER NOT NULL, spring_ty_numeric_class TEXT NOT NULL CHECK(spring_ty_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 spring_rz_ieee754_bits INTEGER NOT NULL, spring_rz_numeric_class TEXT NOT NULL CHECK(spring_rz_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);
CREATE TABLE fem2d_support_dof (
 id INTEGER PRIMARY KEY, support_id INTEGER NOT NULL REFERENCES fem2d_support(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), dof TEXT NOT NULL CHECK(dof IN ('Tx','Ty','Tz','Rx','Ry','Rz'))
);
CREATE TABLE fem2d_load_case (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES fem2d_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), authored_id TEXT NOT NULL, name TEXT NOT NULL, self_weight INTEGER NOT NULL CHECK(self_weight IN (0,1))
);
CREATE TABLE fem2d_load (
 id INTEGER PRIMARY KEY, load_case_id INTEGER NOT NULL REFERENCES fem2d_load_case(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), authored_id TEXT NOT NULL, kind TEXT NOT NULL CHECK(kind IN ('nodal','memberUdl','area','edge','point','thermal','memberThermal','prescribed'))
);
CREATE TABLE fem2d_nodal_load (
 id INTEGER PRIMARY KEY REFERENCES fem2d_load(id), node_id TEXT NOT NULL, dof TEXT NOT NULL CHECK(dof IN ('Tx','Ty','Tz','Rx','Ry','Rz')), value REAL,
 value_ieee754_bits INTEGER NOT NULL, value_numeric_class TEXT NOT NULL CHECK(value_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);
CREATE TABLE fem2d_member_udl (
 id INTEGER PRIMARY KEY REFERENCES fem2d_load(id), element_id TEXT NOT NULL, wx REAL, wy REAL,
 wx_ieee754_bits INTEGER NOT NULL, wx_numeric_class TEXT NOT NULL CHECK(wx_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 wy_ieee754_bits INTEGER NOT NULL, wy_numeric_class TEXT NOT NULL CHECK(wy_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);
CREATE TABLE fem2d_area_load (
 id INTEGER PRIMARY KEY REFERENCES fem2d_load(id), region_id TEXT NOT NULL, pressure REAL,
 pressure_ieee754_bits INTEGER NOT NULL, pressure_numeric_class TEXT NOT NULL CHECK(pressure_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);
CREATE TABLE fem2d_combination (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES fem2d_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), authored_id TEXT NOT NULL, name TEXT NOT NULL
);
CREATE TABLE fem2d_combination_term (
 id INTEGER PRIMARY KEY, combination_id INTEGER NOT NULL REFERENCES fem2d_combination(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), case_id TEXT NOT NULL, factor REAL,
 factor_ieee754_bits INTEGER NOT NULL, factor_numeric_class TEXT NOT NULL CHECK(factor_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);
CREATE TABLE fem2d_edge_load (
 id INTEGER PRIMARY KEY REFERENCES fem2d_load(id), region_id TEXT NOT NULL, edge TEXT NOT NULL, fx0 REAL, fy0 REAL, fx1 REAL, fy1 REAL,
 fx0_ieee754_bits INTEGER NOT NULL, fx0_numeric_class TEXT NOT NULL CHECK(fx0_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 fy0_ieee754_bits INTEGER NOT NULL, fy0_numeric_class TEXT NOT NULL CHECK(fy0_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 fx1_ieee754_bits INTEGER NOT NULL, fx1_numeric_class TEXT NOT NULL CHECK(fx1_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 fy1_ieee754_bits INTEGER NOT NULL, fy1_numeric_class TEXT NOT NULL CHECK(fy1_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);
CREATE TABLE fem2d_point_load (
 id INTEGER PRIMARY KEY REFERENCES fem2d_load(id), region_id TEXT NOT NULL, x REAL, y REAL, fx REAL, fy REAL,
 x_ieee754_bits INTEGER NOT NULL, x_numeric_class TEXT NOT NULL CHECK(x_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 y_ieee754_bits INTEGER NOT NULL, y_numeric_class TEXT NOT NULL CHECK(y_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 fx_ieee754_bits INTEGER NOT NULL, fx_numeric_class TEXT NOT NULL CHECK(fx_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 fy_ieee754_bits INTEGER NOT NULL, fy_numeric_class TEXT NOT NULL CHECK(fy_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);
CREATE TABLE fem2d_thermal_load (
 id INTEGER PRIMARY KEY REFERENCES fem2d_load(id), region_id TEXT NOT NULL, delta_t REAL,
 delta_t_ieee754_bits INTEGER NOT NULL, delta_t_numeric_class TEXT NOT NULL CHECK(delta_t_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);
CREATE TABLE fem2d_member_thermal_load (
 id INTEGER PRIMARY KEY REFERENCES fem2d_load(id), element_id TEXT NOT NULL, delta_t REAL,
 delta_t_ieee754_bits INTEGER NOT NULL, delta_t_numeric_class TEXT NOT NULL CHECK(delta_t_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);
CREATE TABLE fem2d_prescribed_displacement (
 id INTEGER PRIMARY KEY REFERENCES fem2d_load(id), node_id TEXT NOT NULL, dof TEXT NOT NULL CHECK(dof IN ('Tx','Ty','Tz','Rx','Ry','Rz')), value REAL,
 value_ieee754_bits INTEGER NOT NULL, value_numeric_class TEXT NOT NULL CHECK(value_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);
CREATE TABLE fem2d_solver (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES fem2d_document(id), solver TEXT NOT NULL, has_tolerance INTEGER NOT NULL CHECK(has_tolerance IN (0,1)), tolerance REAL, max_iterations TEXT NOT NULL, preconditioner TEXT NOT NULL, has_residual_limit INTEGER NOT NULL CHECK(has_residual_limit IN (0,1)), residual_limit REAL, has_eigen_tolerance INTEGER NOT NULL CHECK(has_eigen_tolerance IN (0,1)), eigen_tolerance REAL, eigen_max_iterations TEXT NOT NULL, formulation TEXT NOT NULL,
 tolerance_ieee754_bits INTEGER NOT NULL, tolerance_numeric_class TEXT NOT NULL CHECK(tolerance_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 residual_limit_ieee754_bits INTEGER NOT NULL, residual_limit_numeric_class TEXT NOT NULL CHECK(residual_limit_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 eigen_tolerance_ieee754_bits INTEGER NOT NULL, eigen_tolerance_numeric_class TEXT NOT NULL CHECK(eigen_tolerance_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 UNIQUE(document_id)
);
CREATE TABLE fem2d_mesh (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES fem2d_document(id), element_order TEXT NOT NULL, has_size INTEGER NOT NULL CHECK(has_size IN (0,1)), size REAL, min_size REAL, max_size REAL, growth_rate REAL, min_angle REAL, max_elements TEXT NOT NULL, smoothing_iterations TEXT NOT NULL, singularity_mode TEXT NOT NULL, corner_angle REAL, size_ratio REAL, has_radius INTEGER NOT NULL CHECK(has_radius IN (0,1)), radius REAL, point_loads INTEGER NOT NULL CHECK(point_loads IN (0,1)), point_supports INTEGER NOT NULL CHECK(point_supports IN (0,1)), adaptive_enabled INTEGER NOT NULL CHECK(adaptive_enabled IN (0,1)), target_error REAL, adaptive_iterations TEXT NOT NULL, singular_reach REAL, pass_growth REAL,
 size_ieee754_bits INTEGER NOT NULL, size_numeric_class TEXT NOT NULL CHECK(size_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 min_size_ieee754_bits INTEGER NOT NULL, min_size_numeric_class TEXT NOT NULL CHECK(min_size_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 max_size_ieee754_bits INTEGER NOT NULL, max_size_numeric_class TEXT NOT NULL CHECK(max_size_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 growth_rate_ieee754_bits INTEGER NOT NULL, growth_rate_numeric_class TEXT NOT NULL CHECK(growth_rate_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 min_angle_ieee754_bits INTEGER NOT NULL, min_angle_numeric_class TEXT NOT NULL CHECK(min_angle_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 corner_angle_ieee754_bits INTEGER NOT NULL, corner_angle_numeric_class TEXT NOT NULL CHECK(corner_angle_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 size_ratio_ieee754_bits INTEGER NOT NULL, size_ratio_numeric_class TEXT NOT NULL CHECK(size_ratio_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 radius_ieee754_bits INTEGER NOT NULL, radius_numeric_class TEXT NOT NULL CHECK(radius_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 target_error_ieee754_bits INTEGER NOT NULL, target_error_numeric_class TEXT NOT NULL CHECK(target_error_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 singular_reach_ieee754_bits INTEGER NOT NULL, singular_reach_numeric_class TEXT NOT NULL CHECK(singular_reach_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 pass_growth_ieee754_bits INTEGER NOT NULL, pass_growth_numeric_class TEXT NOT NULL CHECK(pass_growth_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 UNIQUE(document_id)
);
CREATE TABLE fem2d_mesh_size (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES fem2d_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), authored_id TEXT NOT NULL, target_kind TEXT NOT NULL CHECK(target_kind IN ('node','element','region','point')), target_id TEXT NOT NULL, x REAL, y REAL, size REAL, has_radius INTEGER NOT NULL CHECK(has_radius IN (0,1)), radius REAL,
 x_ieee754_bits INTEGER NOT NULL, x_numeric_class TEXT NOT NULL CHECK(x_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 y_ieee754_bits INTEGER NOT NULL, y_numeric_class TEXT NOT NULL CHECK(y_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 size_ieee754_bits INTEGER NOT NULL, size_numeric_class TEXT NOT NULL CHECK(size_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 radius_ieee754_bits INTEGER NOT NULL, radius_numeric_class TEXT NOT NULL CHECK(radius_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 UNIQUE(document_id,ordinal)
);
