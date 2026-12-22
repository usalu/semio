//! 📇️ Design-case catalogue of EN 1998 kernel formulas that no snapshot entity reaches: each entry turns an existing pure function into an editable, evaluated case through the shared [`CaseCatalogue`] bridge. See [`super`] and `./📚️inputs/🔣️.json`.

use semio_s_plugin_norm_compliance::design_case::{self, CaseCatalogue, CaseEntry, CaseRow, DesignCase, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, SubjectRef};

pub use semio_s_artifact_norm_en1998_schema_formulas_catalogue_evaluators::evaluators;
pub use semio_s_artifact_norm_en1998_schema_formulas_catalogue_inputs as case_inputs;

use evaluators::{Inputs, Outcome};

/// 🗂️ One catalogue entry with its evaluator.
pub struct Entry {
    pub id: &'static str,
    pub part: &'static str,
    pub clause: &'static str,
    pub en: &'static str,
    pub de: &'static str,
    pub inputs: &'static [&'static str],
    pub eval: fn(&Inputs<'_>) -> Outcome,
}

/// 📋️ The catalogue entries in presentation order.
pub static ENTRIES: &[Entry] = &[
    Entry { id: "C98-01", part: "EN 1998-1", clause: "4.3.3.2.2", en: "Lateral force base shear from the design spectrum", de: "Fundamentschubkraft aus dem Bemessungsspektrum", inputs: &["a_g", "s_soil", "t_b", "t_c", "t_d", "q_factor", "t_1", "mass", "lambda_c", "v_rd"], eval: evaluators::base_shear_design },
    Entry { id: "C98-02", part: "EN 1998-1", clause: "3.2.2.2", en: "Elastic response force with damping correction", de: "Elastische Antwortkraft mit Dämpfungskorrektur", inputs: &["a_g", "s_soil", "t_b", "t_c", "t_d", "t_1", "mass", "xi_percent", "v_rd"], eval: evaluators::elastic_force },
    Entry { id: "C98-03", part: "EN 1998-1", clause: "3.2.2.3", en: "Vertical seismic force from the vertical spectrum", de: "Vertikale Erdbebenkraft aus dem Vertikalspektrum", inputs: &["a_g", "avg_ratio", "t_v", "mass", "f_rd_v"], eval: evaluators::vertical_force },
    Entry { id: "C98-04", part: "EN 1998-1", clause: "4.3.3.3", en: "Modal response spectrum analysis of a three-storey shear building", de: "Antwortspektrenverfahren eines dreigeschossigen Schubbalkens", inputs: &["m_1", "m_2", "m_3", "k_1", "k_2", "k_3", "a_g", "s_soil", "t_b", "t_c", "t_d", "q_factor", "xi_percent", "v_rd"], eval: evaluators::modal_analysis },
    Entry { id: "C98-05", part: "EN 1998-1", clause: "3.1.2", en: "Ground type from the shear wave velocity of three layers", de: "Baugrundklasse aus der Scherwellengeschwindigkeit dreier Schichten", inputs: &["h_1", "h_2", "h_3", "vs_1", "vs_2", "vs_3", "vs_min"], eval: evaluators::ground_velocity },
    Entry { id: "C98-06", part: "EN 1998-5", clause: "4.1.4", en: "Liquefaction safety factor of a sand layer", de: "Sicherheit gegen Bodenverflüssigung einer Sandschicht", inputs: &["n1_60", "fines_percent", "a_max", "sigma_v", "sigma_v_eff", "z_depth", "magnitude", "f_l_min"], eval: evaluators::liquefaction },
    Entry { id: "C98-07", part: "EN 1998-5", clause: "5.4.2", en: "Pile bending moment from inertial loading", de: "Pfahlbiegemoment aus Trägheitsbeanspruchung", inputs: &["e_pile", "d_pile", "l_pile", "k_h", "head_shear", "head_fixity", "z_check", "m_rd"], eval: evaluators::pile_inertial },
    Entry { id: "C98-08", part: "EN 1998-1", clause: "4.4.2.5", en: "Diaphragm chord force at a section", de: "Gurtkraft einer Deckenscheibe in einem Schnitt", inputs: &["f_storey", "gamma_d", "span_dia", "depth_dia", "x_pos", "chord_area", "chord_fd"], eval: evaluators::diaphragm_chord },
    Entry { id: "C98-09", part: "EN 1998-6", clause: "4.2.4 / Annex B", en: "Modal damping of a tower, mast or chimney", de: "Modale Dämpfung eines Turms, Masts oder Schornsteins", inputs: &["tw_damping_source", "tw_action", "xi_percent", "tw_welded_energy", "tw_bolted_energy", "tw_reinforced_energy", "tw_prestressed_energy", "tw_ceramic_energy", "tw_masonry_energy", "tw_liner_steel_energy", "tw_frp_energy", "tw_sway_energy", "tw_rocking_energy", "tw_vertical_energy", "tw_sway_xi", "tw_rocking_xi", "tw_vertical_xi", "a_g", "s_soil", "t_b", "t_c", "t_d", "t_1", "mass", "v_rd"], eval: evaluators::tower_modal_damping },
    Entry { id: "C98-10", part: "EN 1998-6", clause: "4.2.3 / 8.2", en: "Cable stiffness and preload for a steel guyed mast", de: "Abspannseilsteifigkeit und Vorspannung eines Stahlmasts", inputs: &["guy_mast_height", "guy_mass_model", "guy_sag_model", "guy_modulus_basis", "guy_length", "guy_area", "guy_inclination", "guy_wrap_angle", "guy_modulus", "guy_unit_weight", "guy_equilibrium_stress", "guy_preload_stress", "guy_seismic_stress", "q_factor"], eval: evaluators::guyed_mast_cable },
    Entry { id: "C98-11", part: "EN 1998-4:2006", clause: "6.5.2 / Annex B", en: "Seismic wave passage in a buried welded steel pipe", de: "Seismischer Wellendurchgang in einem geschweißten erdverlegten Stahlrohr", inputs: &["pipe_wave_basis", "pipe_peak_velocity", "pipe_peak_a_long", "pipe_speed_long", "pipe_peak_a_trans", "pipe_speed_trans", "pipe_radius", "pipe_thickness", "pipe_modulus", "pipe_available_shear"], eval: evaluators::pipe_wave },
    Entry { id: "C98-12", part: "EN 1998-2:2005+A2:2011", clause: "3.3(1), (4)–(6)", en: "Continuous bridge deck and Set A ground displacement", de: "Durchlaufender Brückenüberbau und Bodenverschiebung nach Satz A", inputs: &["spatial_deck_length", "spatial_length_limit", "spatial_ground_types", "spatial_ground_displacement", "spatial_reference_distance", "spatial_decorrelation"], eval: evaluators::bridge_spatial_set_a },
    Entry { id: "C98-13", part: "EN 1998-2:2005+A2:2011", clause: "3.3(6)", en: "Set B opposite support displacement", de: "Gegenläufige Auflagerverschiebung nach Satz B", inputs: &["spatial_left_spacing", "spatial_right_spacing", "spatial_governing_strain", "spatial_opposite_factor"], eval: evaluators::bridge_spatial_set_b },
    Entry { id: "C98-14", part: "EN 1998-2:2005+A2:2011", clause: "3.3(7)", en: "Combine inertia and spatial effects of bridge response", de: "Überlagerung der Trägheitswirkung und räumlichen Einwirkungen an Brücken", inputs: &["spatial_effect_kind", "spatial_inertia", "spatial_effect_a", "spatial_effect_b"], eval: evaluators::bridge_spatial_effect },
    Entry { id: "C98-15", part: "EN 1998-3:2005+AC1", clause: "A.4.2.2", en: "Concrete jacket adjustment of monolithic resistance", de: "Anpassung des monolithischen Widerstands bei Betonummantelung", inputs: &["retrofit_basis", "retrofit_shear", "retrofit_moment", "retrofit_yield_rotation", "retrofit_ultimate_rotation"], eval: evaluators::retrofit::concrete },
    Entry { id: "C98-16", part: "EN 1998-3:2005+AC1", clause: "A.4.3.2", en: "Steel jacket shear contribution", de: "Schubanteil des Stahlmantels", inputs: &["retrofit_basis", "jacket_depth", "jacket_thickness", "jacket_width_ratio", "jacket_strut_angle", "jacket_strap_angle", "jacket_design_strength"], eval: evaluators::retrofit::steel },
    Entry { id: "C98-17", part: "EN 1998-3:2005+AC1", clause: "A.4.3.3", en: "Clamping of a lap splice by a steel jacket", de: "Klemmung eines Übergreifungsstoßes durch einen Stahlmantel", inputs: &["jacket_splice_location", "jacket_splice_length", "jacket_length", "jacket_bolts_near", "jacket_bolts_far"], eval: evaluators::retrofit::splice },
    Entry { id: "C98-18", part: "EN 1998-3:2005+AC1", clause: "A.4.4.2(1)–(8)", en: "FRP shear strengthening of a concrete member", de: "Querkraftverstärkung eines Betonbauteils mit Faserverbund", inputs: &["frp_basis", "frp_configuration", "frp_layout", "frp_member", "frp_thickness", "frp_modulus", "frp_diameter", "frp_depth", "frp_radius", "frp_web_width", "frp_ultimate", "frp_web_height", "frp_strip_width", "frp_strip_spacing", "frp_strut_angle", "frp_fibre_angle", "frp_concrete_tensile", "frp_debonding_factor", "frp_existing", "frp_web_cap", "frp_shear_span", "frp_cyclic_cap", "frp_demand"], eval: evaluators::retrofit::frp_shear },
    Entry { id: "C98-19", part: "EN 1998-4:2006", clause: "6.5.3(1)P / 6.5.2(2)P", en: "Welded steel pipe under differential ground movement", de: "Geschweißtes Stahlrohr bei unterschiedlichen Bodenbewegungen", inputs: &["pipe_deformation_basis", "pipe_deformation_radius", "pipe_deformation_thickness", "pipe_deformation_tension", "pipe_deformation_compression", "pipe_deformation_global"], eval: evaluators::pipe_deformation },
    Entry { id: "C98-20", part: "EN 1998-4:2006", clause: "6.5.2(3)P–(4)P", en: "Concrete pipe strain and leak-tightness", de: "Dehnungen und Dichtheit eines Betonrohrs", inputs: &["pipe_concrete_basis", "pipe_concrete_compression", "pipe_concrete_compression_limit", "pipe_steel_tension", "pipe_steel_tension_limit", "pipe_steel_compression", "pipe_steel_compression_limit", "pipe_dls_steel_tension", "pipe_dls_steel_limit"], eval: evaluators::pipe_concrete },
    Entry { id: "C98-21", part: "EN 1998-4:2006", clause: "6.5.2(1)P and (5)P", en: "Buried pipe joint under combined movement", de: "Verbindung eines erdverlegten Rohrs unter kombinierter Bewegung", inputs: &["pipe_joint_basis", "pipe_joint_displacement", "pipe_joint_rotation", "pipe_joint_rotation_limit"], eval: evaluators::pipe_joint },
    Entry { id: "C98-22", part: "EN 1998-4:2006", clause: "6.6(6) and (8)", en: "Pipe protection at a fault crossing", de: "Rohrschutz an einer Verwerfungsquerung", inputs: &["pipe_fault_basis", "pipe_fault_soil", "pipe_fault_wall_a", "pipe_fault_wall_b", "pipe_fault_backfill_a", "pipe_fault_backfill_b", "pipe_fault_trench_a", "pipe_fault_trench_b"], eval: evaluators::pipe_fault_crossing },
    Entry { id: "C98-23", part: "EN 1998-4:2006", clause: "3.3(5)–(9) and (11)–(12)", en: "Horizontal seismic pressure on a silo wall", de: "Seismischer Horizontaldruck auf eine Silowand", inputs: &["silo_pressure_basis", "silo_pressure_section", "silo_pressure_wall", "silo_pressure_fill", "silo_pressure_width", "silo_pressure_height", "silo_pressure_slope", "silo_pressure_acceleration", "silo_pressure_weight", "silo_pressure_azimuth", "silo_pressure_static"], eval: evaluators::silo_wall_pressure },
    Entry { id: "C98-24", part: "EN 1998-3:2005+AC:2013", clause: "A.4.4.3(3)–(5)", en: "FRP confinement pressure", de: "Umschnürungsdruck durch Faserverbund", inputs: &["conf_basis", "conf_section", "conf_diameter", "conf_width", "conf_height", "conf_radius", "conf_thickness", "conf_modulus", "conf_strain", "conf_ultimate", "conf_gap"], eval: evaluators::retrofit::confinement },
    Entry { id: "C98-25", part: "EN 1998-3:2005+AC:2013", clause: "A.4.4.2(9)", en: "FRP cyclic hinge shear contribution", de: "Faserverbundanteil an der zyklischen Gelenkquerkraft", inputs: &["cyclic_frp_basis", "cyclic_frp_width", "cyclic_frp_height", "cyclic_frp_depth", "cyclic_frp_length", "cyclic_frp_thickness", "cyclic_frp_ultimate", "cyclic_frp_factor"], eval: evaluators::retrofit::cyclic_frp },
    Entry { id: "C98-26", part: "EN 1998-3:2005+AC:2013", clause: "A.4.4.3(2)", en: "Required FRP confinement pressure", de: "Erforderlicher Faserverbund-Umschnürungsdruck", inputs: &["conf_demand_basis", "conf_target_ductility", "conf_available_ductility", "conf_concrete_mean", "conf_confidence", "conf_concrete_strain", "conf_jacket_strain", "conf_fibre_strain"], eval: evaluators::retrofit::confinement_demand },
    Entry { id: "C98-27", part: "EN 1998-3:2005+AC:2013", clause: "A.4.4.4(1)", en: "FRP clamping of circular lap-splices", de: "Faserverbund-Klemmung eines Rundstützenstoßes", inputs: &["frp_splice_basis", "frp_splice_diameter", "frp_splice_bar_area", "frp_splice_strength", "frp_splice_perimeter", "frp_splice_count", "frp_splice_bar_diameter", "frp_splice_cover", "frp_splice_length", "frp_splice_existing", "frp_splice_modulus"], eval: evaluators::retrofit::frp_splice },
    Entry { id: "C98-28", part: "EN 1998-4:2006", clause: "6.6(10)", en: "Pipeline alignment in potential ground rupture", de: "Rohrleitungsführung im möglichen Bodenbruchbereich", inputs: &["pipe_alignment_basis", "pipe_alignment_route", "pipe_alignment_fittings"], eval: evaluators::pipe_rupture_alignment },
    Entry { id: "C98-29", part: "EN 1998-4:2006", clause: "6.6(5) and (7)", en: "Fault crossing burial and interface friction", de: "Verlegetiefe und Grenzflächenreibung an der Verwerfungsquerung", inputs: &["pipe_burial_basis", "pipe_burial_selected", "pipe_burial_practical", "pipe_burial_friction"], eval: evaluators::pipe_fault_burial },
    Entry { id: "C98-30", part: "EN 1998-4:2006", clause: "3.5.2.3(1)P", en: "Silo anchor connection overstrength", de: "Überfestigkeit der Siloverankerungsanschlüsse", inputs: &["silo_anchor_basis", "silo_anchor_source", "silo_anchor_resistance", "silo_anchor_structure", "silo_anchor_foundation"], eval: evaluators::silo_anchor_connections },
    Entry { id: "C98-31", part: "EN 1998-3:2005+AC:2013", clause: "A.4.4.4(2)", en: "FRP clamping of rounded rectangular lap-splices", de: "Faserverbund-Klemmung eines gerundet rechteckigen Stoßes", inputs: &["rect_splice_basis", "rect_splice_width", "rect_splice_height", "rect_splice_radius", "frp_splice_bar_area", "frp_splice_strength", "frp_splice_perimeter", "frp_splice_count", "frp_splice_bar_diameter", "frp_splice_cover", "frp_splice_length", "frp_splice_existing", "frp_splice_modulus"], eval: evaluators::retrofit::rectangular_frp_splice },
    Entry { id: "C98-32", part: "EN 1998-3:2005+AC:2013", clause: "A.4.4.3(6)", en: "Effective FRP stress and confinement parameter", de: "Wirksame Faserverbundspannung und Umschnürungsparameter", inputs: &["effective_frp_basis", "effective_frp_source", "effective_frp_material", "effective_frp_width", "effective_frp_height", "effective_frp_radius", "effective_frp_thickness", "effective_frp_modulus", "effective_frp_strength", "effective_frp_concrete"], eval: evaluators::retrofit::effective_frp_parameters },
    Entry { id: "C98-33", part: "EN 1998-3:2005+AC:2013", clause: "A.4.4.4(3)", en: "FRP end-lap plastic rotation factor", de: "Plastischer Drehfaktor eines Faserverbund-Endstoßes", inputs: &["lap_rotation_basis", "lap_rotation_source", "lap_rotation_length", "lap_rotation_wrap", "lap_rotation_bar", "lap_rotation_yield", "lap_rotation_concrete", "lap_rotation_confinement", "lap_rotation_bars"], eval: evaluators::retrofit::end_lap_rotation },
    Entry { id: "C98-34", part: "EN 1998-4:2006", clause: "4.5.1.3(3)", en: "Tank wall at pipe attachment", de: "Tankwand am Rohrleitungsanschluss", inputs: &["tank_attachment_basis", "tank_attachment_source", "tank_attachment_factor", "tank_attachment_action", "tank_attachment_elastic"], eval: evaluators::tank_pipe_attachment },
    Entry { id: "C98-35", part: "EN 1998-4:2006", clause: "6.6(3) and (4)", en: "Fault crossing orientation", de: "Orientierung der Verwerfungsquerung", inputs: &["pipe_orientation_basis", "pipe_orientation_source", "pipe_orientation_fault", "pipe_orientation_angle", "pipe_orientation_practical", "pipe_orientation_strike_projection"], eval: evaluators::pipe_fault_orientation },
    Entry { id: "C98-36", part: "EN 1998-4:2006", clause: "4.5.2.3(1) and (2)P", en: "Tank piping displacement and connection yielding", de: "Rohrleitungsverschiebung und Fließbeginn am Tankanschluss", inputs: &["tank_uls_basis", "tank_uls_source", "tank_uls_anchor_distance", "tank_uls_ground_displacement", "tank_uls_applied_displacement", "tank_uls_overstrength", "tank_uls_pipe_resistance", "tank_uls_connection_resistance"], eval: evaluators::tank_piping_uls },
    Entry { id: "C98-37", part: "EN 1998-4:2006", clause: "4.6.1(1)P–(3)P", en: "Secondary containment for tanks", de: "Sekundärumschließung von Tanks", inputs: &["tank_bund_scope", "tank_bund_layout_source", "tank_bund_layout", "tank_bund_consequence", "tank_bund_integrity", "tank_bund_integrity_source"], eval: evaluators::tank_bunding },
    Entry { id: "C98-38", part: "EN 1998-4:2006", clause: "4.6.2(1)P–(3)", en: "Tank freeboard and sloshing protection", de: "Freibord und Schutz gegen Schwappen bei Tanks", inputs: &["tank_slosh_scope", "tank_slosh_source", "tank_slosh_wave", "tank_slosh_freeboard", "tank_slosh_protection", "tank_slosh_protection_source"], eval: evaluators::tank_freeboard },
    Entry { id: "C98-39", part: "EN 1998-4:2006", clause: "A.10.2–A.10.3", en: "Steel tank shell buckling", de: "Schalenbeulen bei Stahltanks", inputs: &["tank_shell_source", "tank_shell_radius", "tank_shell_thickness", "tank_shell_modulus", "tank_shell_yield_stress", "tank_shell_min_pressure", "tank_shell_max_pressure", "tank_shell_quality", "tank_shell_elastic_demand", "tank_shell_plastic_demand"], eval: evaluators::tank_shell_buckling },
    Entry { id: "C98-40", part: "EN 1998-4:2006", clause: "A.9.5 (A.61)", en: "Plastic rotation of the tank base plate", de: "Plastische Rotation der Tankbodenplatte", inputs: &["tank_base_plate_basis", "tank_base_plate_source", "tank_base_plate_radius", "tank_base_plate_separation", "tank_base_plate_uplift", "tank_base_plate_capacity", "tank_base_plate_capacity_source"], eval: evaluators::tank_base_plate_rotation },
    Entry { id: "C98-41", part: "EN 1998-4:2006", clause: "A.10.1", en: "Tank wall-to-bottom corner integrity", de: "Integrität des Tankwand-Boden-Anschlusses", inputs: &["tank_corner_anchorage", "tank_corner_location", "tank_corner_analysis", "tank_corner_criteria", "tank_corner_stress", "tank_corner_strain"], eval: evaluators::tank_corner_integrity },
    Entry { id: "C98-42", part: "EN 1998-4:2006", clause: "A.9.4 (A.60)", en: "Radial membrane stress in the tank floor", de: "Radiale Membranspannung im Tankboden", inputs: &["tank_plate_membrane_basis", "tank_plate_membrane_source", "tank_plate_membrane_radius", "tank_plate_membrane_separation", "tank_plate_membrane_thickness", "tank_plate_membrane_modulus", "tank_plate_membrane_poisson", "tank_plate_membrane_pressure"], eval: evaluators::tank_base_plate_membrane },
    Entry { id: "C98-43", part: "EN 1998-4:2006", clause: "5.5(3)–(4) and 5.6(1)P", en: "Pipeline behaviour factor and support resistance", de: "Verhaltensbeiwert der Rohrleitung und Auflagertragfähigkeit", inputs: &["pipe_seismic_support_scope", "pipe_seismic_support_source", "pipe_seismic_support_radius", "pipe_seismic_support_thickness", "pipe_seismic_support_q", "pipe_seismic_support_force", "pipe_seismic_support_resistance"], eval: evaluators::pipe_support_seismic_factor },
    Entry { id: "C98-44", part: "EN 1998-4:2006", clause: "5.4.2(4)P–(5)P", en: "Pipeline seismic analysis", de: "Erdbebenberechnung für Rohrleitungen", inputs: &["pipe_seismic_analysis_scope", "pipe_seismic_analysis_reference", "pipe_seismic_analysis_length", "pipe_seismic_analysis_geology", "pipe_seismic_analysis_topography", "pipe_seismic_analysis_directions", "pipe_seismic_analysis_variability"], eval: evaluators::pipe_seismic_analysis },
    Entry { id: "C98-45", part: "EN 1998-4:2006", clause: "5.3.3(1)–(2)", en: "Pipeline support differential movement", de: "Relativbewegung von Rohrleitungsauflagern", inputs: &["pipe_differential_support", "pipe_differential_ground", "pipe_differential_reference", "pipe_differential_method", "pipe_differential_relative", "pipe_differential_first_peak", "pipe_differential_second_peak"], eval: evaluators::pipe_support_differential_movement },
    Entry { id: "C98-46", part: "EN 1998-4:2006", clause: "5.6(2)P", en: "Pipeline joint tightness", de: "Dichtheit von Rohrverbindungen", inputs: &["above_ground_joint_scope", "above_ground_joint_id", "above_ground_joint_analysis", "above_ground_joint_basis", "above_ground_joint_axial", "above_ground_joint_rotation", "above_ground_joint_qualification", "above_ground_joint_finding"], eval: evaluators::pipe_joint_tightness },
    Entry { id: "C98-47", part: "EN 1998-4:2006", clause: "5.4.2(3)", en: "Pipeline lateral-force acceleration", de: "Beschleunigung für das Ersatzkraftverfahren der Rohrleitung", inputs: &["pipe_lateral_force_scope", "pipe_lateral_force_reference", "pipe_lateral_force_method", "pipe_lateral_force_peak", "pipe_lateral_force_justified", "pipe_lateral_force_justification"], eval: evaluators::pipe_lateral_force_acceleration },
    Entry { id: "C98-48", part: "EN 1998-4:2006", clause: "5.4.2(4)P", en: "Pipeline orthogonal response envelope", de: "Einhüllende der orthogonalen Rohrleitungsantwort", inputs: &["pipe_orthogonal_method", "pipe_orthogonal_reference", "pipe_orthogonal_force_x", "pipe_orthogonal_force_y", "pipe_orthogonal_moment_x", "pipe_orthogonal_moment_y", "pipe_orthogonal_displacement_x", "pipe_orthogonal_displacement_y", "pipe_orthogonal_stress_x", "pipe_orthogonal_stress_y", "pipe_orthogonal_strain_x", "pipe_orthogonal_strain_y"], eval: evaluators::pipe_orthogonal_response },
    Entry { id: "C98-49", part: "EN 1998-4:2006", clause: "5.4.1(1)P", en: "Pipeline dynamic model review", de: "Überprüfung des dynamischen Rohrleitungsmodells", inputs: &["pipe_dynamic_model_scope", "pipe_dynamic_model_reference", "pipe_dynamic_model_stiffness", "pipe_dynamic_model_damping", "pipe_dynamic_model_mass", "pipe_dynamic_model_degrees_of_freedom", "pipe_dynamic_model_foundation", "pipe_dynamic_model_foundation_reason", "pipe_dynamic_model_fluid", "pipe_dynamic_model_fluid_reason", "pipe_dynamic_model_supports", "pipe_dynamic_model_supports_reason", "pipe_dynamic_model_connections", "pipe_dynamic_model_connections_reason", "pipe_dynamic_model_joints", "pipe_dynamic_model_joints_reason"], eval: evaluators::pipe_dynamic_model_review },
    Entry { id: "C98-50", part: "EN 1998-4:2006", clause: "5.2.1(1)P and (2)", en: "Pipeline minimum operating level", de: "Mindestbetriebsniveau der Rohrleitung", inputs: &["pipe_operating_level_scope", "pipe_operating_level_reference", "pipe_operating_level_basis", "pipe_operating_level_deformation", "pipe_operating_level_yield", "pipe_operating_level_buckling", "pipe_operating_level_equipment", "pipe_operating_level_supply"], eval: evaluators::pipe_minimum_operating_level },
    Entry { id: "C98-51", part: "EN 1998-4:2006", clause: "5.1(2)", en: "Pipeline support layout acceptance", de: "Nachweis der Rohrleitungsauflageranordnung", inputs: &["pipe_layout_scope", "pipe_layout_reference", "pipe_layout_strain_authority", "pipe_layout_strain_reference", "pipe_layout_strain_demand", "pipe_layout_strain_limit", "pipe_layout_equipment_scope", "pipe_layout_equipment_authority", "pipe_layout_equipment_reference", "pipe_layout_force_demand", "pipe_layout_force_limit", "pipe_layout_moment_demand", "pipe_layout_moment_limit"], eval: evaluators::pipe_support_layout_limits },
    Entry { id: "C98-52", part: "EN 1998-4:2006", clause: "5.1(4)P–(5)P", en: "Pipeline system classification", de: "Einordnung des Rohrleitungssystems", inputs: &["pipe_system_class_scope", "pipe_system_class_reference", "pipe_system_class_influence", "pipe_system_class_consequences", "pipe_system_class_redundancy", "pipe_system_class_redundancy_reference"], eval: evaluators::pipe_system_classification },
    Entry { id: "C98-53", part: "EN 1998-4:2006", clause: "6.3.4(1)P and 6.5.1(1)–(2)P", en: "Buried pipeline site screening", de: "Standortbewertung erdverlegter Rohrleitungen", inputs: &["buried_site_screening_scope", "buried_site_screening_reference", "buried_site_screening_ground", "buried_site_screening_fault", "buried_site_screening_fault_model", "buried_site_screening_liquefaction", "buried_site_screening_liquefaction_model", "buried_site_screening_landslide", "buried_site_screening_landslide_model", "buried_site_screening_lateral", "buried_site_screening_lateral_model", "buried_site_screening_other", "buried_site_screening_other_model"], eval: evaluators::buried_pipe_site_screening },
    Entry { id: "C98-54", part: "EN 1998-4:2006", clause: "6.6(9)", en: "Welded steel pipe deformation at a fault crossing", de: "Verformung geschweißter Stahlrohre an einer Verwerfungsquerung", inputs: &["fault_orientation_scope", "fault_orientation_reference", "fault_orientation_axial", "fault_orientation_bending", "fault_orientation_compression"], eval: evaluators::buried_pipe_fault_orientation::evaluate },
    Entry { id: "C98-55", part: "EN 1998-4:2006", clause: "6.3.3(1)P and (3)P / Annex B", en: "Buried pipeline travelling-wave soil deformation", de: "Bodenverformung durch Wellendurchgang bei erdverlegten Rohrleitungen", inputs: &["pipe_ground_wave_basis", "pipe_ground_wave_reference", "pipe_ground_wave_velocity", "pipe_ground_wave_long_speed", "pipe_ground_wave_acceleration", "pipe_ground_wave_trans_speed"], eval: evaluators::buried_pipe_ground_wave::evaluate },
    Entry { id: "C98-56", part: "EN 1998-3:2005+AC:2013", clause: "A.3.3 and A.4.4.2(9)", en: "Assessment-linked FRP cyclic shear", de: "Bewertungsbezogene zyklische FRP-Querkraft", inputs: &["frp_assessment_id", "frp_member_ref", "frp_source", "cyclic_frp_basis", "cyclic_frp_width", "cyclic_frp_height", "cyclic_frp_depth", "cyclic_frp_length", "cyclic_frp_thickness", "cyclic_frp_ultimate", "cyclic_frp_factor"], eval: evaluators::retrofit::assessment_frp },
    Entry { id: "C98-57", part: "EN 1998-4:2006", clause: "6.3.4(1)P / Annex B.1(5)", en: "Buried pipeline rigid fault displacement", de: "Starrer Verwerfungsversatz an erdverlegten Rohrleitungen", inputs: &["pipe_fault_shift_basis", "pipe_fault_shift_reference", "pipe_fault_shift_x", "pipe_fault_shift_y", "pipe_fault_shift_z", "pipe_fault_shift_heading", "pipe_fault_shift_inclination"], eval: evaluators::buried_pipe_fault_displacement::evaluate },
    Entry { id: "C98-58", part: "EN 1998-4:2006", clause: "6.2.1(1)P and 6.3.1(2)P–(3)", en: "Buried pipeline seismic limit state verification", de: "Erdbeben-Grenzzustandsnachweis erdverlegter Rohrleitungen", inputs: &["buried_limit_scope", "buried_limit_reference", "buried_limit_hazard", "buried_limit_ultimate", "buried_limit_ultimate_source", "buried_limit_route", "buried_limit_damage"], eval: evaluators::buried_pipe_limit_states::evaluate },
    Entry { id: "C98-59", part: "EN 1998-4:2006", clause: "6.6(1)", en: "Special fault crossing design decision", de: "Entscheidung über besondere Ausführung der Verwerfungsquerung", inputs: &["fault_design_scope", "fault_design_reference", "fault_design_decision", "fault_design_cost", "fault_design_activity", "fault_design_rupture", "fault_design_environment", "fault_design_other"], eval: evaluators::buried_pipe_fault_design_decision::evaluate },
    Entry { id: "C98-60", part: "EN 1998-4:2006", clause: "6.1(2)–(5)", en: "Buried pipeline system classification", de: "Einordnung des erdverlegten Rohrleitungssystems", inputs: &["buried_system_scope", "buried_system_reference", "buried_system_influence", "buried_system_consequences", "buried_system_division", "buried_system_division_source", "buried_system_reliability"], eval: evaluators::buried_pipe_system_classification::evaluate },
    Entry { id: "C98-61", part: "EN 1998-4:2006", clause: "5.2.2(1)P–(2)P and 6.2.2(1)P–(2)P", en: "Pipeline ultimate seismic action and rupture risk", de: "Erdbebeneinwirkung für den Grenzzustand der Tragfähigkeit und Bruchrisiko der Rohrleitung", inputs: &["pipe_ultimate_risk_scope", "pipe_ultimate_risk_reference", "pipe_ultimate_risk_rupture", "pipe_ultimate_risk_remoteness", "pipe_ultimate_risk_population", "pipe_ultimate_risk_environment", "pipe_ultimate_risk_environment_source", "pipe_ultimate_risk_environment_risk", "pipe_ultimate_risk_action"], eval: evaluators::pipe_ultimate_action_risk::evaluate },
    Entry { id: "C98-62", part: "EN 1998-4:2006", clause: "6.4(1)P / Annex B.2(5)–(6)", en: "Buried pipeline axial response with soil springs", de: "Axiale Beanspruchung erdverlegter Rohrleitungen mit Bodenfedern", inputs: &["pipe_axial_transfer_basis", "pipe_axial_transfer_reference", "pipe_axial_transfer_amplitude", "pipe_axial_transfer_wavelength", "pipe_axial_transfer_rigidity", "pipe_axial_transfer_soil", "pipe_axial_transfer_strain_limit", "pipe_axial_transfer_slip_limit"], eval: evaluators::buried_pipe_axial_wave_transfer::evaluate },
    Entry { id: "C98-63", part: "EN 1998-4:2006", clause: "6.4(1)P / Annex B.2(5)–(6)", en: "Buried pipeline transverse response with soil springs", de: "Querbeanspruchung erdverlegter Rohrleitungen mit Bodenfedern", inputs: &["pipe_transverse_transfer_basis", "pipe_transverse_transfer_reference", "pipe_transverse_transfer_amplitude", "pipe_transverse_transfer_wavelength", "pipe_transverse_transfer_modulus", "pipe_transverse_transfer_section_moment", "pipe_transverse_transfer_soil", "pipe_transverse_transfer_fibre_distance", "pipe_transverse_transfer_strain_limit", "pipe_transverse_transfer_slip_limit"], eval: evaluators::buried_pipe_transverse_wave_transfer::evaluate },
    Entry { id: "C98-64", part: "EN 1998-4:2006", clause: "6.5.2(2)P", en: "Combined axial and bending strain in welded pipe", de: "Kombinierte Axial- und Biegedehnung im geschweißten Rohr", inputs: &["pipe_harmonic_strain_basis", "pipe_harmonic_strain_reference", "pipe_harmonic_strain_radius", "pipe_harmonic_strain_thickness", "pipe_harmonic_strain_axial", "pipe_harmonic_strain_bending", "pipe_harmonic_strain_phase", "pipe_harmonic_strain_elastic_limit", "pipe_harmonic_strain_global", "pipe_harmonic_strain_global_source"], eval: evaluators::buried_pipe_combined_harmonic_strain::evaluate },
    Entry { id: "C98-65", part: "EN 1998-3:2005+AC:2013", clause: "A.4.4.3(6)–(7) / A.1", en: "FRP-wrapped member end chord rotation", de: "Sehnendrehung am faserverbundverstärkten Bauteilende", inputs: &["frp_rotation_basis", "frp_rotation_reference", "frp_rotation_baseline", "frp_rotation_demand", "frp_rotation_gamma", "frp_rotation_outside", "effective_frp_basis", "effective_frp_source", "effective_frp_material", "effective_frp_width", "effective_frp_height", "effective_frp_radius", "effective_frp_thickness", "effective_frp_modulus", "effective_frp_strength", "effective_frp_concrete"], eval: evaluators::retrofit::frp_chord_rotation },
    Entry { id: "C98-66", part: "EN 1998-3:2005+AC:2013", clause: "A.4.4.4(3) / A.3.2.2(4)", en: "FRP-wrapped straight end-lap chord rotation", de: "Sehnendrehung am umwickelten geraden Endstoß", inputs: &["lap_total_basis", "lap_total_reference", "lap_total_yield", "lap_total_plastic", "lap_total_demand", "lap_rotation_basis", "lap_rotation_source", "lap_rotation_length", "lap_rotation_wrap", "lap_rotation_bar", "lap_rotation_yield", "lap_rotation_concrete", "lap_rotation_confinement", "lap_rotation_bars"], eval: evaluators::retrofit::end_lap_total_rotation },
];

fn case_entry(e: &'static Entry) -> CaseEntry {
    CaseEntry { id: e.id, part: e.part, clause: e.clause, en: e.en, de: e.de, inputs: e.inputs, geometry: None }
}

fn to_results(e: &Entry, annex: AnnexChoice, case: &DesignCase, outcome: Outcome) -> Vec<CheckResult> {
    let subject = SubjectRef::new(&case.id, format!("cases[id={}]", case.id), LocalizedCopy::new(&case.label_en, &case.label_de));
    let clause = ClauseId::new(e.part, e.clause.split('.').next().unwrap_or(e.clause), e.clause);
    let base = |key: &str, en: String, de: String| CheckResult::assess(format!("en1998.{}.{key}.{}", e.id.to_ascii_lowercase(), case.id), e.part, clause.clone(), subject.clone(), LocalizedCopy::new(en, de)).annex(annex);
    match outcome {
        Err(reason) if matches!(e.id, "C98-56" | "C98-31" | "C98-32" | "C98-33" | "C98-34" | "C98-35") => vec![base("input", e.en.into(), e.de.into()).status(CheckStatus::UnverifiedBasis).explanation(semio_s_plugin_norm_compliance::reason_copy(e.id, &reason)).build()],
        Err(reason) => vec![base("input", e.en.into(), e.de.into()).not_applicable(semio_s_plugin_norm_compliance::reason_copy(e.id, &reason)).build()],
        Ok(rows) => rows
            .into_iter()
            .map(|row| {
                let builder = base(row.key, format!("{} – {}", e.en, row.en), format!("{} – {}", e.de, row.de))
                    .explanation(row.steps)
                    .remedies_attached_by("evaluate_case");
                let Some((kind, demand, capacity)) = row.values else {
                    return builder.evidence_only(row.status.unwrap_or(CheckStatus::UnverifiedBasis)).build();
                };
                let computed = Quantity::new(kind, demand);
                if row.status == Some(CheckStatus::Info) {
                    return builder.informative(computed).build();
                }
                if row.status == Some(CheckStatus::UnverifiedBasis) {
                    return builder.status(CheckStatus::UnverifiedBasis).build();
                }
                let builder = builder.utilization(computed, Quantity::new(kind, capacity));
                match row.status {
                    Some(status) => builder.status(status).build(),
                    None => builder.build(),
                }
            })
            .collect(),
    }
}

/// 📚️ The EN 1998 catalogue as a [`CaseCatalogue`].
pub struct En1998Cases;

impl CaseCatalogue for En1998Cases {
    fn entries() -> Vec<CaseEntry> {
        ENTRIES.iter().map(case_entry).collect()
    }

    fn vocabulary() -> &'static [InputSpec] {
        case_inputs::VOCABULARY
    }

    fn new_document_case(entry: &CaseEntry, id: &str) -> DesignCase {
        let mut case = design_case::seed::<Self>(entry, id);
        let unconfirmed = match entry.id {
            "C98-11" => Some("pipe_wave_basis"),
            "C98-15" | "C98-16" => Some("retrofit_basis"),
            "C98-17" => Some("jacket_splice_location"),
            "C98-18" => Some("frp_basis"),
            "C98-19" => Some("pipe_deformation_basis"),
            "C98-20" => Some("pipe_concrete_basis"),
            "C98-21" => Some("pipe_joint_basis"),
            "C98-22" => Some("pipe_fault_basis"),
            "C98-23" => Some("silo_pressure_basis"),
            "C98-24" => Some("conf_basis"),
            "C98-25" => Some("cyclic_frp_basis"),
            "C98-26" => Some("conf_demand_basis"),
            "C98-27" => Some("frp_splice_basis"),
            "C98-31" => Some("rect_splice_basis"),
            "C98-32" => Some("effective_frp_basis"),
            "C98-28" => Some("pipe_alignment_basis"),
            "C98-29" => Some("pipe_burial_basis"),
            "C98-30" => Some("silo_anchor_basis"),
            "C98-35" => Some("pipe_orientation_basis"),
            _ => None,
        };
        if let Some(key) = unconfirmed {
            case.values = case.values.with_text(key, "unconfirmed");
        }
        if entry.id == "C98-32" { case.values = design_case::CaseValues::default().with_text("effective_frp_basis", "unconfirmed"); }
        if entry.id == "C98-43" { case.values = design_case::CaseValues::default().with_text("pipe_seismic_support_scope", "unconfirmed"); }
        if entry.id == "C98-44" { case.values = design_case::CaseValues::default().with_text("pipe_seismic_analysis_scope", "unconfirmed"); }
        if entry.id == "C98-45" { case.values = design_case::CaseValues::default().with_text("pipe_differential_support", "unconfirmed"); }
        if entry.id == "C98-46" { case.values = design_case::CaseValues::default().with_text("above_ground_joint_scope", "unconfirmed"); }
        if entry.id == "C98-47" { case.values = design_case::CaseValues::default().with_text("pipe_lateral_force_scope", "unconfirmed"); }
        if entry.id == "C98-48" { case.values = design_case::CaseValues::default().with_text("pipe_orthogonal_method", "unconfirmed"); }
        if entry.id == "C98-49" { case.values = design_case::CaseValues::default().with_text("pipe_dynamic_model_scope", "unconfirmed"); }
        if entry.id == "C98-50" { case.values = design_case::CaseValues::default().with_text("pipe_operating_level_scope", "unconfirmed"); }
        if entry.id == "C98-51" { case.values = design_case::CaseValues::default().with_text("pipe_layout_scope", "unconfirmed"); }
        if entry.id == "C98-52" { case.values = design_case::CaseValues::default().with_text("pipe_system_class_scope", "unconfirmed"); }
        if entry.id == "C98-53" { case.values = design_case::CaseValues::default().with_text("buried_site_screening_scope", "unconfirmed"); }
        if entry.id == "C98-54" { case.values = design_case::CaseValues::default().with_text("fault_orientation_scope", "unconfirmed"); }
        if entry.id == "C98-55" { case.values = design_case::CaseValues::default().with_text("pipe_ground_wave_basis", "unconfirmed"); }
        if entry.id == "C98-57" { case.values = design_case::CaseValues::default().with_text("pipe_fault_shift_basis", "unconfirmed"); }
        if entry.id == "C98-58" { case.values = design_case::CaseValues::default().with_text("buried_limit_scope", "unconfirmed"); }
        if entry.id == "C98-59" { case.values = design_case::CaseValues::default().with_text("fault_design_scope", "unconfirmed"); }
        if entry.id == "C98-60" { case.values = design_case::CaseValues::default().with_text("buried_system_scope", "unconfirmed"); }
        if entry.id == "C98-61" { case.values = design_case::CaseValues::default().with_text("pipe_ultimate_risk_scope", "unconfirmed"); }
        if entry.id == "C98-62" { case.values = design_case::CaseValues::default().with_text("pipe_axial_transfer_basis", "unconfirmed"); }
        if entry.id == "C98-63" { case.values = design_case::CaseValues::default().with_text("pipe_transverse_transfer_basis", "unconfirmed"); }
        if entry.id == "C98-64" { case.values = design_case::CaseValues::default().with_text("pipe_harmonic_strain_basis", "unconfirmed"); }
        if entry.id == "C98-65" { case.values = design_case::CaseValues::default().with_text("frp_rotation_basis", "unconfirmed"); }
        if entry.id == "C98-66" { case.values = design_case::CaseValues::default().with_text("lap_total_basis", "unconfirmed"); }
        if entry.id == "C98-56" { case.values = design_case::CaseValues::default().with_text("cyclic_frp_basis", "unconfirmed"); }
        if entry.id == "C98-42" { case.values = design_case::CaseValues::default().with_text("tank_plate_membrane_basis", "unconfirmed"); }
        if entry.id == "C98-41" { case.values = design_case::CaseValues::default().with_text("tank_corner_anchorage", "unconfirmed"); }
        if entry.id == "C98-40" { case.values = design_case::CaseValues::default().with_text("tank_base_plate_basis", "unconfirmed"); }
        if entry.id == "C98-39" { case.values = design_case::CaseValues::default().with_text("tank_shell_quality", "unconfirmed"); }
        if entry.id == "C98-38" { case.values = design_case::CaseValues::default().with_text("tank_slosh_scope", "unconfirmed"); }
        if entry.id == "C98-37" { case.values = design_case::CaseValues::default().with_text("tank_bund_scope", "unconfirmed"); }
        if entry.id == "C98-36" { case.values = design_case::CaseValues::default().with_text("tank_uls_basis", "unconfirmed"); }
        if entry.id == "C98-34" { case.values = design_case::CaseValues::default().with_text("tank_attachment_basis", "unconfirmed"); }
        if entry.id == "C98-35" { case.values = design_case::CaseValues::default().with_text("pipe_orientation_basis", "unconfirmed"); }
        if entry.id == "C98-33" { case.values = design_case::CaseValues::default().with_text("lap_rotation_basis", "unconfirmed"); }
        if entry.id == "C98-31" { case.values = design_case::CaseValues::default().with_text("rect_splice_basis", "unconfirmed"); }
        if entry.id == "C98-28" {
            case.values = case.values.with_text("pipe_alignment_route", "unconfirmed").with_text("pipe_alignment_fittings", "unconfirmed");
        }
        if entry.id == "C98-29" { case.values = case.values.with_text("pipe_burial_friction", "unconfirmed"); }
        if entry.id == "C98-30" {
            case.values = case.values.with_text("silo_anchor_source", "");
            for key in ["silo_anchor_resistance", "silo_anchor_structure", "silo_anchor_foundation"] { case.values.numbers.remove(key); }
        }
        case
    }

    fn evaluate(entry: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        match ENTRIES.iter().find(|e| e.id == entry.id) {
            Some(e) => to_results(e, annex, case, (e.eval)(&Inputs(case))),
            None => Vec::new(),
        }
    }
}

/// 🧮 One design case through the shared bridge: input issues with remedies, then the catalogue results addressed to the case row with a sizing remedy on failure.
pub fn evaluate_design_case(case: &DesignCase, annex: AnnexChoice) -> Vec<CheckResult> {
    design_case::evaluate_case::<En1998Cases>(case, annex)
}

/// 🌱 The full-catalogue demo cases: one seeded case for every catalogue entry, so that every id is reachable from a document. See [`evaluate_design_case`].
pub fn catalogue_demo_cases() -> Vec<CaseRow> {
    En1998Cases::entries().iter().map(|entry| CaseRow::from(&design_case::seed::<En1998Cases>(entry, &format!("case-{}", entry.id.to_ascii_lowercase())))).collect()
}
