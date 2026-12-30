//! 🔧️ En1999 artifact — OpText/OpBinary codecs for `En1999Mutation`.

//#region 📖️SemioGrammar
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");
pub const COMPONENT_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️.grammar.semio");
//#endregion 📖️SemioGrammar

use semio_s_artifact_norm_en1999_mut_cold_formed::ColdFormedMutation;
use semio_s_artifact_norm_en1999_mut_cold_formed_action::ColdFormedActionMutation;
use semio_s_artifact_norm_en1999_mut_cold_formed_actions::ColdFormedActionsMutation;
use semio_s_artifact_norm_en1999_mut_collection_rows::CollectionRowsMutation;
use semio_s_artifact_norm_en1999_mut_connection::ConnectionMutation;
use semio_s_artifact_norm_en1999_mut_connection_action::ConnectionActionMutation;
use semio_s_artifact_norm_en1999_mut_connection_components::ConnectionComponentsMutation;
use semio_s_artifact_norm_en1999_mut_connection_fasteners::ConnectionFastenersMutation;
use semio_s_artifact_norm_en1999_mut_connection_more::ConnectionMoreMutation;
use semio_s_artifact_norm_en1999_mut_detail_rows::DetailRowsMutation;
use semio_s_artifact_norm_en1999_mut_element_stiffeners::ElementStiffenersMutation;
use semio_s_artifact_norm_en1999_mut_fatigue_category::FatigueCategoryMutation;
use semio_s_artifact_norm_en1999_mut_fatigue_detail::FatigueDetailMutation;
use semio_s_artifact_norm_en1999_mut_fire_insulations::FireInsulationsMutation;
use semio_s_artifact_norm_en1999_mut_fire_scenario::FireScenarioMutation;
use semio_s_artifact_norm_en1999_mut_inputs::InputsMutation;
use semio_s_artifact_norm_en1999_mut_material::MaterialMutation;
use semio_s_artifact_norm_en1999_mut_member::MemberMutation;
use semio_s_artifact_norm_en1999_mut_member_action::MemberActionMutation;
use semio_s_artifact_norm_en1999_mut_member_components::MemberComponentsMutation;
use semio_s_artifact_norm_en1999_mut_member_more::MemberMoreMutation;
use semio_s_artifact_norm_en1999_mut_member_web_details::MemberWebDetailsMutation;
use semio_s_artifact_norm_en1999_mut_members::MembersMutation;
use semio_s_artifact_norm_en1999_mut_members_more::MembersMoreMutation;
use semio_s_artifact_norm_en1999_mut_outline_vertex::OutlineVertexMutation;
use semio_s_artifact_norm_en1999_mut_patch_load::PatchLoadMutation;
use semio_s_artifact_norm_en1999_mut_patch_load_load::PatchLoadLoadMutation;
use semio_s_artifact_norm_en1999_mut_placement::PlacementMutation;
use semio_s_artifact_norm_en1999_mut_ring_stiffener::RingStiffenerMutation;
use semio_s_artifact_norm_en1999_mut_rows_connection_action::RowsConnectionActionMutation;
use semio_s_artifact_norm_en1999_mut_rows_connection_shell::RowsConnectionShellMutation;
use semio_s_artifact_norm_en1999_mut_rows_fatigue_category::RowsFatigueCategoryMutation;
use semio_s_artifact_norm_en1999_mut_rows_member_action::RowsMemberActionMutation;
use semio_s_artifact_norm_en1999_mut_rows_patch_load::RowsPatchLoadMutation;
use semio_s_artifact_norm_en1999_mut_rows_ring_stiffener::RowsRingStiffenerMutation;
use semio_s_artifact_norm_en1999_mut_rows_section_element::RowsSectionElementMutation;
use semio_s_artifact_norm_en1999_mut_rows_sheet_action::RowsSheetActionMutation;
use semio_s_artifact_norm_en1999_mut_rows_shell_action::RowsShellActionMutation;
use semio_s_artifact_norm_en1999_mut_rows_stiffener::RowsStiffenerMutation;
use semio_s_artifact_norm_en1999_mut_scenario_rows::ScenarioRowsMutation;
use semio_s_artifact_norm_en1999_mut_section::SectionMutation;
use semio_s_artifact_norm_en1999_mut_section_element::SectionElementMutation;
use semio_s_artifact_norm_en1999_mut_sheet_profiles::SheetProfilesMutation;
use semio_s_artifact_norm_en1999_mut_shell::ShellMutation;
use semio_s_artifact_norm_en1999_mut_shell_action::ShellActionMutation;
use semio_s_artifact_norm_en1999_mut_shell_action_components::ShellActionComponentsMutation;
use semio_s_artifact_norm_en1999_mut_transverse_stiffener::TransverseStiffenerMutation;
use semio_s_artifact_norm_en1999_mut_weld_run::WeldRunMutation;
use semio_s_artifact_norm_en1999_mut_weld_run_process::WeldRunProcessMutation;
use semio_s_plugin_norm_compliance::{AnnexChoice, ReliabilityClass};
use crate::En1999Mutation;
use semio_s_artifact_norm_en1999_mut_inputs::{change_annex};
use semio_s_artifact_norm_en1999_mut_inputs::{change_reliability_class};
use semio_s_artifact_norm_en1999_mut_members::{change_bolt_count, change_material_designation, change_member_buckling_length, change_member_m_y_ed, change_member_n_ed, change_plate_thickness, change_weld_throat, insert_member, remove_member};
use semio_s_artifact_norm_en1999_mut_cold_formed::{change_sheet_material_id, change_sheet_span, change_sheet_thickness, change_sheet_welded, change_sheet_width};
use semio_s_artifact_norm_en1999_mut_cold_formed_action::{change_sheet_action_category, change_sheet_action_g_k_line, change_sheet_action_kind, change_sheet_action_n_k, change_sheet_action_q_k_line, change_sheet_action_source, change_sheet_action_v_y_k};
use semio_s_artifact_norm_en1999_mut_cold_formed_actions::{change_sheet_action_local_load_k, change_sheet_action_m_y_k, change_sheet_action_m_z_k, change_sheet_action_torsion_k, change_sheet_action_v_z_k};
use semio_s_artifact_norm_en1999_mut_connection::{change_conn_bolts_diameter, change_conn_bolts_edge_distance, change_conn_bolts_material, change_conn_bolts_pitch, change_conn_kind, change_conn_material_id, change_conn_member_id, change_conn_force_method};
use semio_s_artifact_norm_en1999_mut_connection_fasteners::{change_conn_bolts_gauge, change_conn_bolts_plate_thickness, change_conn_welds_beta_w, change_conn_welds_direction, change_conn_welds_filler_alloy, change_conn_welds_haz_extent, change_conn_welds_length};
use semio_s_artifact_norm_en1999_mut_connection_action::{change_conn_action_category, change_conn_action_g_k_line, change_conn_action_kind, change_conn_action_n_k, change_conn_action_q_k_line, change_conn_action_source, change_conn_action_v_y_k};
use semio_s_artifact_norm_en1999_mut_connection_components::{change_conn_action_local_load_k, change_conn_action_m_y_k, change_conn_action_m_z_k, change_conn_action_torsion_k, change_conn_action_v_z_k};
use semio_s_artifact_norm_en1999_mut_fatigue_detail::{change_fatigue_delta_sigma_c, change_fatigue_delta_sigma_ed, change_fatigue_detail_category, change_fatigue_m1, change_fatigue_m2, change_fatigue_member_id, change_fatigue_n_cycles};
use semio_s_artifact_norm_en1999_mut_fire_scenario::{change_fire_duration_s, change_fire_member_id, change_fire_theta_a};
use semio_s_artifact_norm_en1999_mut_material::{change_material_product_form};
use semio_s_artifact_norm_en1999_mut_member::{change_member_c1, change_member_length, change_member_ltb_length, change_member_material_id, change_member_restrained_ltb, change_member_section_id, change_member_support};
use semio_s_artifact_norm_en1999_mut_member_web_details::{change_member_bearing_length, change_member_transverse_weld, change_member_t_weld_offset};
use semio_s_artifact_norm_en1999_mut_member_action::{change_action_category, change_action_g_k_line, change_action_kind, change_action_q_k_line, change_action_source, change_action_v_y_k, change_action_v_z_k};
use semio_s_artifact_norm_en1999_mut_member_components::{change_action_local_load_k, change_action_m_z_k, change_action_torsion_k};
use semio_s_artifact_norm_en1999_mut_section::{change_section_flange_thickness, change_section_height, change_section_kind, change_section_outer_diameter, change_section_web_thickness, change_section_width};
use semio_s_artifact_norm_en1999_mut_section_element::{change_element_outstand, change_element_weld_direction, change_element_weld_position, change_element_weld_process, change_element_weld_t_junction, change_element_welded, change_element_width};
use semio_s_artifact_norm_en1999_mut_element_stiffeners::{change_element_stiffener_depth, change_element_stiffener_thk};
use semio_s_artifact_norm_en1999_mut_shell::{change_shell_fabrication_class, change_shell_length, change_shell_material_id, change_shell_radius, change_shell_thickness, change_shell_welded};
use semio_s_artifact_norm_en1999_mut_shell_action::{change_shell_action_category, change_shell_action_g_k_line, change_shell_action_kind, change_shell_action_n_k, change_shell_action_q_k_line, change_shell_action_source, change_shell_action_v_y_k};
use semio_s_artifact_norm_en1999_mut_shell_action_components::{change_shell_action_local_load_k, change_shell_action_m_y_k, change_shell_action_m_z_k, change_shell_action_torsion_k, change_shell_action_v_z_k};
use semio_s_artifact_norm_en1999_mut_outline_vertex::{change_vertex_element_id, change_vertex_ring, change_vertex_section_id, change_vertex_y, change_vertex_z};
use semio_s_artifact_norm_en1999_mut_placement::{change_placement_x, change_placement_y, change_placement_yaw, change_placement_z};
use semio_s_artifact_norm_en1999_mut_weld_run::{change_weld_run_element_id, change_weld_run_length, change_weld_run_member_id, change_weld_run_offset, change_weld_run_process, change_weld_run_start, change_weld_run_throat};
use semio_s_artifact_norm_en1999_mut_weld_run_process::{change_weld_run_direction, change_weld_run_haz_extent, change_weld_run_t_junction};
use semio_s_artifact_norm_en1999_mut_detail_rows::{insert_outline_vertex, insert_placement, insert_weld_run, remove_outline_vertex, remove_placement, remove_weld_run};
use semio_s_artifact_norm_en1999_mut_collection_rows::{insert_connection, insert_material, insert_section, insert_shell, remove_connection, remove_material, remove_section, remove_shell};
use semio_s_artifact_norm_en1999_mut_scenario_rows::{insert_cold_formed_sheet, insert_fatigue_detail, insert_fire_scenario, remove_cold_formed_sheet, remove_fatigue_detail, remove_fire_scenario};
use semio_s_artifact_norm_en1999_mut_connection::{change_conn_bolts_bolts_per_row};
use semio_s_artifact_norm_en1999_mut_member::{change_member_buckling_length_t, change_member_buckling_length_y};
use semio_s_artifact_norm_en1999_mut_fatigue_category::{change_category_detail_category, change_category_detail_type, change_category_element_id, change_category_location_x, change_category_m1, change_category_m2, change_category_member_id};
use semio_s_artifact_norm_en1999_mut_patch_load::{change_patch_bearing_length, change_patch_corner_radius, change_patch_position, change_patch_subject_id, change_patch_web_angle, change_patch_web_height, change_patch_x};
use semio_s_artifact_norm_en1999_mut_patch_load_load::{change_patch_load};
use semio_s_artifact_norm_en1999_mut_ring_stiffener::{change_ring_depth, change_ring_internal, change_ring_shell_id, change_ring_thickness, change_ring_x};
use semio_s_artifact_norm_en1999_mut_rows_fatigue_category::{insert_fatigue_category, remove_fatigue_category};
use semio_s_artifact_norm_en1999_mut_rows_patch_load::{insert_patch_load, remove_patch_load};
use semio_s_artifact_norm_en1999_mut_rows_ring_stiffener::{insert_ring_stiffener, remove_ring_stiffener};
use semio_s_artifact_norm_en1999_mut_sheet_profiles::{insert_sheet_profile, remove_sheet_profile};
use semio_s_artifact_norm_en1999_mut_fire_insulations::{insert_fire_insulation, remove_fire_insulation};
use semio_s_artifact_norm_en1999_mut_transverse_stiffener::{change_transverse_girder_id, change_transverse_position, change_transverse_sides, change_transverse_thickness, change_transverse_width, change_conn_load_eccentricity, change_conn_hole_stagger};
use semio_s_artifact_norm_en1999_mut_sheet_profiles::{change_sheet_profile_sheet_id, change_sheet_profile_pitch, change_sheet_profile_top_flange, change_sheet_profile_bottom_flange, change_sheet_profile_web_height};
use semio_s_artifact_norm_en1999_mut_fire_insulations::{change_fire_insulation_fire_id, change_fire_insulation_thickness, change_fire_insulation_conductivity, change_fire_insulation_specific_heat, change_fire_insulation_density};
use semio_s_artifact_norm_en1999_mut_rows_stiffener::{insert_transverse_stiffener, remove_transverse_stiffener};
use semio_s_artifact_norm_en1999_model::{TransverseStiffener, RingStiffener, PatchLoad, FatigueCategory, AluminiumConnection, AluminiumMaterial, AluminiumSection, AluminiumShell, ColdFormedSheet, FatigueDetail, FireScenario, Placement, SectionVertex, WeldRun, SupportCondition, AluminiumMember, SheetProfile, FireInsulation, PlateElement, MemberAction, ActionCategory, ActionKind, ActionSource, ConnectionKind, DetailType, FabricationClass, FastenerForceMethod, OutlineRing, PatchLoadPosition, ProductForm, SectionKind, StiffenerSides, WeldDirection, WeldProcess};
use semio_s_artifact_norm_en1999_mut_rows_member_action::{insert_member_action, remove_member_action};
use semio_s_artifact_norm_en1999_mut_rows_connection_action::{insert_connection_action, remove_connection_action};
use semio_s_artifact_norm_en1999_mut_rows_section_element::{insert_section_element, remove_section_element};
use semio_s_artifact_norm_en1999_mut_rows_sheet_action::{insert_sheet_action, remove_sheet_action};
use semio_s_artifact_norm_en1999_mut_rows_shell_action::{insert_shell_action, remove_shell_action};
use protocol::OpText;

#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslEnum)]
pub enum En1999MutationDsl {
    ChangeAnnex { new_annex: AnnexChoice },
    ChangeReliabilityClass { new_reliability_class: ReliabilityClass },
    InsertMember { index: u32, payload_json: String },
    RemoveMember { id: String },
    ChangeMemberNEd { member_id: String, action_id: String, new_n_k: f64 },
    ChangeMemberMYEd { member_id: String, action_id: String, new_m_y_k: f64 },
    ChangeMemberBucklingLength { member_id: String, axis: String, new_length: f64 },
    ChangeMaterialDesignation { material_id: String, new_designation: String },
    ChangePlateThickness { section_id: String, element_id: String, new_thickness: f64 },
    ChangeWeldThroat { connection_id: String, new_throat: f64 },
    ChangeBoltCount { connection_id: String, new_rows: u32, new_bolts_per_row: u32 },
    ChangeMaterialProductForm { material_id: String, new_product_form: ProductForm },
    ChangeSectionKind { section_id: String, new_kind: SectionKind },
    ChangeSectionHeight { section_id: String, new_height: f64 },
    ChangeSectionWidth { section_id: String, new_width: f64 },
    ChangeSectionFlangeThickness { section_id: String, new_flange_thickness: f64 },
    ChangeSectionWebThickness { section_id: String, new_web_thickness: f64 },
    ChangeSectionOuterDiameter { section_id: String, new_outer_diameter: f64 },
    ChangeElementWidth { section_id: String, element_id: String, new_width: f64 },
    ChangeElementOutstand { section_id: String, element_id: String, new_outstand: bool },
    ChangeElementWelded { section_id: String, element_id: String, new_welded: bool },
    ChangeElementWeldPosition { section_id: String, element_id: String, new_weld_position: f64 },
    ChangeElementWeldProcess { section_id: String, element_id: String, new_weld_process: WeldProcess },
    ChangeElementWeldTJunction { section_id: String, element_id: String, new_weld_t_junction: bool },
    ChangeElementWeldDirection { section_id: String, element_id: String, new_weld_direction: WeldDirection },
    ChangeElementStiffenerDepth { section_id: String, element_id: String, new_edge_stiffener_depth: f64 },
    ChangeElementStiffenerThk { section_id: String, element_id: String, new_edge_stiffener_thickness: f64 },
    ChangeMemberSectionId { member_id: String, new_section_id: String },
    ChangeMemberMaterialId { member_id: String, new_material_id: String },
    ChangeMemberLength { member_id: String, new_length: f64 },
    ChangeMemberSupport { member_id: String, new_support: SupportCondition },
    ChangeMemberLtbLength { member_id: String, new_ltb_length: f64 },
    ChangeMemberC1 { member_id: String, new_c1: f64 },
    ChangeMemberRestrainedLtb { member_id: String, new_restrained_ltb: bool },
    ChangeMemberBearingLength { member_id: String, new_bearing_length: f64 },
    ChangeMemberTransverseWeld { member_id: String, new_transverse_weld: bool },
    ChangeMemberTWeldOffset { member_id: String, new_transverse_weld_offset: f64 },
    ChangeActionKind { member_id: String, action_id: String, new_kind: ActionKind },
    ChangeActionCategory { member_id: String, action_id: String, new_category: ActionCategory },
    ChangeActionSource { member_id: String, action_id: String, new_source: ActionSource },
    ChangeActionGKLine { member_id: String, action_id: String, new_g_k_line: f64 },
    ChangeActionQKLine { member_id: String, action_id: String, new_q_k_line: f64 },
    ChangeActionVYK { member_id: String, action_id: String, new_v_y_k: f64 },
    ChangeActionVZK { member_id: String, action_id: String, new_v_z_k: f64 },
    ChangeActionMZK { member_id: String, action_id: String, new_m_z_k: f64 },
    ChangeActionTorsionK { member_id: String, action_id: String, new_torsion_k: f64 },
    ChangeActionLocalLoadK { member_id: String, action_id: String, new_local_load_k: f64 },
    ChangeConnMemberId { connection_id: String, new_member_id: String },
    ChangeConnMaterialId { connection_id: String, new_material_id: String },
    ChangeConnKind { connection_id: String, new_kind: ConnectionKind },
    ChangeConnForceMethod { connection_id: String, new_force_method: FastenerForceMethod },
    ChangeConnBoltsMaterial { connection_id: String, new_bolts_material: String },
    ChangeConnBoltsDiameter { connection_id: String, new_bolts_diameter: f64 },
    ChangeConnBoltsEdgeDistance { connection_id: String, new_bolts_edge_distance: f64 },
    ChangeConnBoltsPitch { connection_id: String, new_bolts_pitch: f64 },
    ChangeConnBoltsGauge { connection_id: String, new_bolts_gauge: f64 },
    ChangeConnBoltsPlateThickness { connection_id: String, new_bolts_plate_thickness: f64 },
    ChangeConnWeldsFillerAlloy { connection_id: String, new_welds_filler_alloy: String },
    ChangeConnWeldsLength { connection_id: String, new_welds_length: f64 },
    ChangeConnWeldsBetaW { connection_id: String, new_welds_beta_w: f64 },
    ChangeConnWeldsDirection { connection_id: String, new_welds_direction: WeldDirection },
    ChangeConnWeldsHazExtent { connection_id: String, new_welds_haz_extent: f64 },
    ChangeConnActionKind { connection_id: String, action_id: String, new_kind: ActionKind },
    ChangeConnActionCategory { connection_id: String, action_id: String, new_category: ActionCategory },
    ChangeConnActionSource { connection_id: String, action_id: String, new_source: ActionSource },
    ChangeConnActionGKLine { connection_id: String, action_id: String, new_g_k_line: f64 },
    ChangeConnActionQKLine { connection_id: String, action_id: String, new_q_k_line: f64 },
    ChangeConnActionNK { connection_id: String, action_id: String, new_n_k: f64 },
    ChangeConnActionVYK { connection_id: String, action_id: String, new_v_y_k: f64 },
    ChangeConnActionVZK { connection_id: String, action_id: String, new_v_z_k: f64 },
    ChangeConnActionMYK { connection_id: String, action_id: String, new_m_y_k: f64 },
    ChangeConnActionMZK { connection_id: String, action_id: String, new_m_z_k: f64 },
    ChangeConnActionTorsionK { connection_id: String, action_id: String, new_torsion_k: f64 },
    ChangeConnActionLocalLoadK { connection_id: String, action_id: String, new_local_load_k: f64 },
    ChangeFireMemberId { fire_scenario_id: String, new_member_id: String },
    ChangeFireThetaA { fire_scenario_id: String, new_theta_a: f64 },
    ChangeFireDurationS { fire_scenario_id: String, new_duration_s: f64 },
    ChangeFatigueMemberId { fatigue_detail_id: String, new_member_id: String },
    ChangeFatigueDetailCategory { fatigue_detail_id: String, new_detail_category: String },
    ChangeFatigueDeltaSigmaC { fatigue_detail_id: String, new_delta_sigma_c: f64 },
    ChangeFatigueDeltaSigmaEd { fatigue_detail_id: String, new_delta_sigma_ed: f64 },
    ChangeFatigueNCycles { fatigue_detail_id: String, new_n_cycles: f64 },
    ChangeFatigueM1 { fatigue_detail_id: String, new_m1: f64 },
    ChangeFatigueM2 { fatigue_detail_id: String, new_m2: f64 },
    ChangeSheetMaterialId { cold_formed_id: String, new_material_id: String },
    ChangeSheetThickness { cold_formed_id: String, new_thickness: f64 },
    ChangeSheetWidth { cold_formed_id: String, new_width: f64 },
    ChangeSheetSpan { cold_formed_id: String, new_span: f64 },
    ChangeSheetWelded { cold_formed_id: String, new_welded: bool },
    ChangeSheetActionKind { cold_formed_id: String, action_id: String, new_kind: ActionKind },
    ChangeSheetActionCategory { cold_formed_id: String, action_id: String, new_category: ActionCategory },
    ChangeSheetActionSource { cold_formed_id: String, action_id: String, new_source: ActionSource },
    ChangeSheetActionGKLine { cold_formed_id: String, action_id: String, new_g_k_line: f64 },
    ChangeSheetActionQKLine { cold_formed_id: String, action_id: String, new_q_k_line: f64 },
    ChangeSheetActionNK { cold_formed_id: String, action_id: String, new_n_k: f64 },
    ChangeSheetActionVYK { cold_formed_id: String, action_id: String, new_v_y_k: f64 },
    ChangeSheetActionVZK { cold_formed_id: String, action_id: String, new_v_z_k: f64 },
    ChangeSheetActionMYK { cold_formed_id: String, action_id: String, new_m_y_k: f64 },
    ChangeSheetActionMZK { cold_formed_id: String, action_id: String, new_m_z_k: f64 },
    ChangeSheetActionTorsionK { cold_formed_id: String, action_id: String, new_torsion_k: f64 },
    ChangeSheetActionLocalLoadK { cold_formed_id: String, action_id: String, new_local_load_k: f64 },
    ChangeShellMaterialId { shell_id: String, new_material_id: String },
    ChangeShellRadius { shell_id: String, new_radius: f64 },
    ChangeShellThickness { shell_id: String, new_thickness: f64 },
    ChangeShellLength { shell_id: String, new_length: f64 },
    ChangeShellWelded { shell_id: String, new_welded: bool },
    ChangeShellFabricationClass { shell_id: String, new_fabrication_class: FabricationClass },
    ChangeShellActionKind { shell_id: String, action_id: String, new_kind: ActionKind },
    ChangeShellActionCategory { shell_id: String, action_id: String, new_category: ActionCategory },
    ChangeShellActionSource { shell_id: String, action_id: String, new_source: ActionSource },
    ChangeShellActionGKLine { shell_id: String, action_id: String, new_g_k_line: f64 },
    ChangeShellActionQKLine { shell_id: String, action_id: String, new_q_k_line: f64 },
    ChangeShellActionNK { shell_id: String, action_id: String, new_n_k: f64 },
    ChangeShellActionVYK { shell_id: String, action_id: String, new_v_y_k: f64 },
    ChangeShellActionVZK { shell_id: String, action_id: String, new_v_z_k: f64 },
    ChangeShellActionMYK { shell_id: String, action_id: String, new_m_y_k: f64 },
    ChangeShellActionMZK { shell_id: String, action_id: String, new_m_z_k: f64 },
    ChangeShellActionTorsionK { shell_id: String, action_id: String, new_torsion_k: f64 },
    ChangeShellActionLocalLoadK { shell_id: String, action_id: String, new_local_load_k: f64 },
    ChangeWeldRunMemberId { weld_run_id: String, new_member_id: String },
    ChangeWeldRunElementId { weld_run_id: String, new_element_id: String },
    ChangeWeldRunStart { weld_run_id: String, new_start: f64 },
    ChangeWeldRunLength { weld_run_id: String, new_length: f64 },
    ChangeWeldRunOffset { weld_run_id: String, new_offset: f64 },
    ChangeWeldRunThroat { weld_run_id: String, new_throat: f64 },
    ChangeWeldRunProcess { weld_run_id: String, new_process: WeldProcess },
    ChangeWeldRunTJunction { weld_run_id: String, new_t_junction: bool },
    ChangeWeldRunDirection { weld_run_id: String, new_direction: WeldDirection },
    ChangeWeldRunHazExtent { weld_run_id: String, new_haz_extent: f64 },
    ChangeVertexSectionId { outline_vertex_id: String, new_section_id: String },
    ChangeVertexRing { outline_vertex_id: String, new_ring: OutlineRing },
    ChangeVertexElementId { outline_vertex_id: String, new_element_id: String },
    ChangeVertexY { outline_vertex_id: String, new_y: f64 },
    ChangeVertexZ { outline_vertex_id: String, new_z: f64 },
    ChangePlacementX { id: String, new_x: f64 },
    ChangePlacementY { id: String, new_y: f64 },
    ChangePlacementZ { id: String, new_z: f64 },
    ChangePlacementYaw { id: String, new_yaw: f64 },
    InsertWeldRun { index: u32, payload_json: String },
    RemoveWeldRun { id: String },
    InsertOutlineVertex { index: u32, payload_json: String },
    RemoveOutlineVertex { id: String },
    InsertPlacement { index: u32, payload_json: String },
    RemovePlacement { id: String },
    InsertMaterial { index: u32, payload_json: String },
    RemoveMaterial { id: String },
    InsertSection { index: u32, payload_json: String },
    RemoveSection { id: String },
    InsertConnection { index: u32, payload_json: String },
    RemoveConnection { id: String },
    InsertFireScenario { index: u32, payload_json: String },
    RemoveFireScenario { id: String },
    InsertFatigueDetail { index: u32, payload_json: String },
    RemoveFatigueDetail { id: String },
    InsertColdFormedSheet { index: u32, payload_json: String },
    RemoveColdFormedSheet { id: String },
    InsertShell { index: u32, payload_json: String },
    RemoveShell { id: String },
    ChangeMemberBucklingLengthY { member_id: String, new_buckling_length_y: f64 },
    ChangeMemberBucklingLengthT { member_id: String, new_buckling_length_t: f64 },
    ChangeConnBoltsBoltsPerRow { connection_id: String, new_bolts_bolts_per_row: u32 },
    ChangeCategoryMemberId { fatigue_category_id: String, new_member_id: String },
    ChangeCategoryElementId { fatigue_category_id: String, new_element_id: String },
    ChangeCategoryDetailCategory { fatigue_category_id: String, new_detail_category: String },
    ChangeCategoryDetailType { fatigue_category_id: String, new_detail_type: DetailType },
    ChangeCategoryLocationX { fatigue_category_id: String, new_location_x: f64 },
    ChangeCategoryM1 { fatigue_category_id: String, new_m1: f64 },
    ChangeCategoryM2 { fatigue_category_id: String, new_m2: f64 },
    ChangePatchSubjectId { patch_load_id: String, new_subject_id: String },
    ChangePatchPosition { patch_load_id: String, new_position: PatchLoadPosition },
    ChangePatchX { patch_load_id: String, new_x: f64 },
    ChangePatchBearingLength { patch_load_id: String, new_bearing_length: f64 },
    ChangePatchWebHeight { patch_load_id: String, new_web_height: f64 },
    ChangePatchWebAngle { patch_load_id: String, new_web_angle: f64 },
    ChangePatchCornerRadius { patch_load_id: String, new_corner_radius: f64 },
    ChangePatchLoad { patch_load_id: String, new_load: f64 },
    ChangeRingShellId { ring_stiffener_id: String, new_shell_id: String },
    ChangeRingX { ring_stiffener_id: String, new_x: f64 },
    ChangeRingDepth { ring_stiffener_id: String, new_depth: f64 },
    ChangeRingThickness { ring_stiffener_id: String, new_thickness: f64 },
    ChangeRingInternal { ring_stiffener_id: String, new_internal: bool },
    InsertFatigueCategory { index: u32, payload_json: String },
    RemoveFatigueCategory { id: String },
    InsertPatchLoad { index: u32, payload_json: String },
    RemovePatchLoad { id: String },
    InsertRingStiffener { index: u32, payload_json: String },
    RemoveRingStiffener { id: String },
    InsertSheetProfile { index: u32, payload_json: String },
    RemoveSheetProfile { id: String },
    InsertFireInsulation { index: u32, payload_json: String },
    RemoveFireInsulation { id: String },
    InsertMemberAction { member_id: String, index: u32, payload_json: String },
    RemoveMemberAction { member_id: String, id: String },
    InsertConnectionAction { connection_id: String, index: u32, payload_json: String },
    RemoveConnectionAction { connection_id: String, id: String },
    InsertSectionElement { section_id: String, index: u32, payload_json: String },
    RemoveSectionElement { section_id: String, id: String },
    InsertSheetAction { cold_formed_id: String, index: u32, payload_json: String },
    RemoveSheetAction { cold_formed_id: String, id: String },
    InsertShellAction { shell_id: String, index: u32, payload_json: String },
    RemoveShellAction { shell_id: String, id: String },
    ChangeTransverseGirderId { transverse_stiffener_id: String, new_girder_id: String },
    ChangeSheetProfileSheetId { sheet_profile_id: String, new_sheet_id: String },
    ChangeFireInsulationFireId { fire_insulation_id: String, new_fire_id: String },
    ChangeTransversePosition { transverse_stiffener_id: String, new_position: f64 },
    ChangeTransverseWidth { transverse_stiffener_id: String, new_width: f64 },
    ChangeTransverseThickness { transverse_stiffener_id: String, new_thickness: f64 },
    ChangeConnLoadEccentricity { aluminium_connection_id: String, new_load_eccentricity: f64 },
    ChangeConnHoleStagger { aluminium_connection_id: String, new_hole_stagger: f64 },
    ChangeSheetProfileWebHeight { sheet_profile_id: String, new_web_height: f64 },
    ChangeSheetProfileBottomFlange { sheet_profile_id: String, new_bottom_flange: f64 },
    ChangeSheetProfileTopFlange { sheet_profile_id: String, new_top_flange: f64 },
    ChangeSheetProfilePitch { sheet_profile_id: String, new_pitch: f64 },
    ChangeFireInsulationDensity { fire_insulation_id: String, new_density: f64 },
    ChangeFireInsulationSpecificHeat { fire_insulation_id: String, new_specific_heat: f64 },
    ChangeFireInsulationConductivity { fire_insulation_id: String, new_conductivity: f64 },
    ChangeFireInsulationThickness { fire_insulation_id: String, new_thickness: f64 },
    ChangeTransverseSides { transverse_stiffener_id: String, new_sides: StiffenerSides },
    InsertTransverseStiffener { index: u32, payload_json: String },
    RemoveTransverseStiffener { id: String },
}

impl OpText for En1999MutationDsl {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        for (keyword, spec_fn) in &variants {
            let probe = format!("{} ", keyword);
            if line == keyword.as_str() || line.starts_with(&probe) {
                let record = semio_framework_dsl_record::parse(line, &(spec_fn.ordinary)(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Inline })?;
                return <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record);
            }
        }
        Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue,(format!("unknown mutation line '{line}'")).to_string(),semio_framework_diagnostic::TextSpan::at(1,1)))
    }
    fn print_op(&self) -> String {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let spec_fn = variants.iter().find(|(k, _)| k == &keyword).map(|(_, s)| *s).expect("variant spec");
        semio_framework_dsl_record::print(&record, &(spec_fn.ordinary)(), semio_framework_dsl_record::JoinMode::Inline)
    }
}

fn json_of<T: pack::value::ToValue>(value: &T) -> String {
    semio_framework_pack_json::to_json_string(value)
}

fn from_json<T: pack::value::FromValue>(text: &str) -> T {
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mutation payload json")
}

pub fn en1999_mutation_to_dsl(mutation: &En1999Mutation) -> En1999MutationDsl {
    match mutation {
        En1999Mutation::Inputs(group) => match group {
            InputsMutation::ChangeAnnex(p) => En1999MutationDsl::ChangeAnnex { new_annex: p.new_annex },
            InputsMutation::ChangeReliabilityClass(p) => En1999MutationDsl::ChangeReliabilityClass { new_reliability_class: p.new_reliability_class },
        },
        En1999Mutation::MembersMore(group) => match group {
            MembersMoreMutation::InsertMember(p) => En1999MutationDsl::InsertMember { index: p.index, payload_json: json_of(&p.member) },
            MembersMoreMutation::RemoveMember(p) => En1999MutationDsl::RemoveMember { id: p.id.clone() },
            MembersMoreMutation::ChangeMemberNEd(p) => En1999MutationDsl::ChangeMemberNEd { member_id: p.member_id.clone(), action_id: p.action_id.clone(), new_n_k: p.new_n_k },
            MembersMoreMutation::ChangeMemberMYEd(p) => En1999MutationDsl::ChangeMemberMYEd { member_id: p.member_id.clone(), action_id: p.action_id.clone(), new_m_y_k: p.new_m_y_k },
            MembersMoreMutation::ChangePlateThickness(p) => En1999MutationDsl::ChangePlateThickness { section_id: p.section_id.clone(), element_id: p.element_id.clone(), new_thickness: p.new_thickness },
            MembersMoreMutation::ChangeWeldThroat(p) => En1999MutationDsl::ChangeWeldThroat { connection_id: p.connection_id.clone(), new_throat: p.new_throat },
        },
        En1999Mutation::Members(group) => match group {
            MembersMutation::ChangeMemberBucklingLength(p) => En1999MutationDsl::ChangeMemberBucklingLength { member_id: p.member_id.clone(), axis: p.axis.clone(), new_length: p.new_length },
            MembersMutation::ChangeMaterialDesignation(p) => En1999MutationDsl::ChangeMaterialDesignation { material_id: p.material_id.clone(), new_designation: p.new_designation.clone() },
            MembersMutation::ChangeBoltCount(p) => En1999MutationDsl::ChangeBoltCount { connection_id: p.connection_id.clone(), new_rows: p.new_rows, new_bolts_per_row: p.new_bolts_per_row },
        },
        En1999Mutation::Material(group) => match group {
            MaterialMutation::ChangeMaterialProductForm(p) => En1999MutationDsl::ChangeMaterialProductForm { material_id: p.material_id.clone(), new_product_form: p.new_product_form },
        },
        En1999Mutation::Section(group) => match group {
            SectionMutation::ChangeSectionKind(p) => En1999MutationDsl::ChangeSectionKind { section_id: p.section_id.clone(), new_kind: p.new_kind },
            SectionMutation::ChangeSectionHeight(p) => En1999MutationDsl::ChangeSectionHeight { section_id: p.section_id.clone(), new_height: p.new_height },
            SectionMutation::ChangeSectionWidth(p) => En1999MutationDsl::ChangeSectionWidth { section_id: p.section_id.clone(), new_width: p.new_width },
            SectionMutation::ChangeSectionFlangeThickness(p) => En1999MutationDsl::ChangeSectionFlangeThickness { section_id: p.section_id.clone(), new_flange_thickness: p.new_flange_thickness },
            SectionMutation::ChangeSectionWebThickness(p) => En1999MutationDsl::ChangeSectionWebThickness { section_id: p.section_id.clone(), new_web_thickness: p.new_web_thickness },
            SectionMutation::ChangeSectionOuterDiameter(p) => En1999MutationDsl::ChangeSectionOuterDiameter { section_id: p.section_id.clone(), new_outer_diameter: p.new_outer_diameter },
        },
        En1999Mutation::SectionElement(group) => match group {
            SectionElementMutation::ChangeElementWidth(p) => En1999MutationDsl::ChangeElementWidth { section_id: p.section_id.clone(), element_id: p.element_id.clone(), new_width: p.new_width },
            SectionElementMutation::ChangeElementOutstand(p) => En1999MutationDsl::ChangeElementOutstand { section_id: p.section_id.clone(), element_id: p.element_id.clone(), new_outstand: p.new_outstand },
            SectionElementMutation::ChangeElementWelded(p) => En1999MutationDsl::ChangeElementWelded { section_id: p.section_id.clone(), element_id: p.element_id.clone(), new_welded: p.new_welded },
            SectionElementMutation::ChangeElementWeldPosition(p) => En1999MutationDsl::ChangeElementWeldPosition { section_id: p.section_id.clone(), element_id: p.element_id.clone(), new_weld_position: p.new_weld_position },
            SectionElementMutation::ChangeElementWeldProcess(p) => En1999MutationDsl::ChangeElementWeldProcess { section_id: p.section_id.clone(), element_id: p.element_id.clone(), new_weld_process: p.new_weld_process },
            SectionElementMutation::ChangeElementWeldTJunction(p) => En1999MutationDsl::ChangeElementWeldTJunction { section_id: p.section_id.clone(), element_id: p.element_id.clone(), new_weld_t_junction: p.new_weld_t_junction },
            SectionElementMutation::ChangeElementWeldDirection(p) => En1999MutationDsl::ChangeElementWeldDirection { section_id: p.section_id.clone(), element_id: p.element_id.clone(), new_weld_direction: p.new_weld_direction },
        },
        En1999Mutation::ElementStiffeners(group) => match group {
            ElementStiffenersMutation::ChangeElementStiffenerDepth(p) => En1999MutationDsl::ChangeElementStiffenerDepth { section_id: p.section_id.clone(), element_id: p.element_id.clone(), new_edge_stiffener_depth: p.new_edge_stiffener_depth },
            ElementStiffenersMutation::ChangeElementStiffenerThk(p) => En1999MutationDsl::ChangeElementStiffenerThk { section_id: p.section_id.clone(), element_id: p.element_id.clone(), new_edge_stiffener_thickness: p.new_edge_stiffener_thickness },
        },
        En1999Mutation::Member(group) => match group {
            MemberMutation::ChangeMemberSectionId(p) => En1999MutationDsl::ChangeMemberSectionId { member_id: p.member_id.clone(), new_section_id: p.new_section_id.clone() },
            MemberMutation::ChangeMemberMaterialId(p) => En1999MutationDsl::ChangeMemberMaterialId { member_id: p.member_id.clone(), new_material_id: p.new_material_id.clone() },
            MemberMutation::ChangeMemberBucklingLengthY(p) => En1999MutationDsl::ChangeMemberBucklingLengthY { member_id: p.member_id.clone(), new_buckling_length_y: p.new_buckling_length_y },
            MemberMutation::ChangeMemberBucklingLengthT(p) => En1999MutationDsl::ChangeMemberBucklingLengthT { member_id: p.member_id.clone(), new_buckling_length_t: p.new_buckling_length_t },
        },
        En1999Mutation::MemberMore(group) => match group {
            MemberMoreMutation::ChangeMemberLength(p) => En1999MutationDsl::ChangeMemberLength { member_id: p.member_id.clone(), new_length: p.new_length },
            MemberMoreMutation::ChangeMemberSupport(p) => En1999MutationDsl::ChangeMemberSupport { member_id: p.member_id.clone(), new_support: p.new_support },
            MemberMoreMutation::ChangeMemberLtbLength(p) => En1999MutationDsl::ChangeMemberLtbLength { member_id: p.member_id.clone(), new_ltb_length: p.new_ltb_length },
            MemberMoreMutation::ChangeMemberC1(p) => En1999MutationDsl::ChangeMemberC1 { member_id: p.member_id.clone(), new_c1: p.new_c1 },
            MemberMoreMutation::ChangeMemberRestrainedLtb(p) => En1999MutationDsl::ChangeMemberRestrainedLtb { member_id: p.member_id.clone(), new_restrained_ltb: p.new_restrained_ltb },
        },
        En1999Mutation::MemberWebDetails(group) => match group {
            MemberWebDetailsMutation::ChangeMemberBearingLength(p) => En1999MutationDsl::ChangeMemberBearingLength { member_id: p.member_id.clone(), new_bearing_length: p.new_bearing_length },
            MemberWebDetailsMutation::ChangeMemberTransverseWeld(p) => En1999MutationDsl::ChangeMemberTransverseWeld { member_id: p.member_id.clone(), new_transverse_weld: p.new_transverse_weld },
            MemberWebDetailsMutation::ChangeMemberTWeldOffset(p) => En1999MutationDsl::ChangeMemberTWeldOffset { member_id: p.member_id.clone(), new_transverse_weld_offset: p.new_transverse_weld_offset },
        },
        En1999Mutation::MemberAction(group) => match group {
            MemberActionMutation::ChangeActionKind(p) => En1999MutationDsl::ChangeActionKind { member_id: p.member_id.clone(), action_id: p.action_id.clone(), new_kind: p.new_kind },
            MemberActionMutation::ChangeActionCategory(p) => En1999MutationDsl::ChangeActionCategory { member_id: p.member_id.clone(), action_id: p.action_id.clone(), new_category: p.new_category },
            MemberActionMutation::ChangeActionSource(p) => En1999MutationDsl::ChangeActionSource { member_id: p.member_id.clone(), action_id: p.action_id.clone(), new_source: p.new_source },
            MemberActionMutation::ChangeActionGKLine(p) => En1999MutationDsl::ChangeActionGKLine { member_id: p.member_id.clone(), action_id: p.action_id.clone(), new_g_k_line: p.new_g_k_line },
            MemberActionMutation::ChangeActionQKLine(p) => En1999MutationDsl::ChangeActionQKLine { member_id: p.member_id.clone(), action_id: p.action_id.clone(), new_q_k_line: p.new_q_k_line },
            MemberActionMutation::ChangeActionVYK(p) => En1999MutationDsl::ChangeActionVYK { member_id: p.member_id.clone(), action_id: p.action_id.clone(), new_v_y_k: p.new_v_y_k },
            MemberActionMutation::ChangeActionVZK(p) => En1999MutationDsl::ChangeActionVZK { member_id: p.member_id.clone(), action_id: p.action_id.clone(), new_v_z_k: p.new_v_z_k },
        },
        En1999Mutation::MemberComponents(group) => match group {
            MemberComponentsMutation::ChangeActionMZK(p) => En1999MutationDsl::ChangeActionMZK { member_id: p.member_id.clone(), action_id: p.action_id.clone(), new_m_z_k: p.new_m_z_k },
            MemberComponentsMutation::ChangeActionTorsionK(p) => En1999MutationDsl::ChangeActionTorsionK { member_id: p.member_id.clone(), action_id: p.action_id.clone(), new_torsion_k: p.new_torsion_k },
            MemberComponentsMutation::ChangeActionLocalLoadK(p) => En1999MutationDsl::ChangeActionLocalLoadK { member_id: p.member_id.clone(), action_id: p.action_id.clone(), new_local_load_k: p.new_local_load_k },
        },
        En1999Mutation::Connection(group) => match group {
            ConnectionMutation::ChangeConnMemberId(p) => En1999MutationDsl::ChangeConnMemberId { connection_id: p.connection_id.clone(), new_member_id: p.new_member_id.clone() },
            ConnectionMutation::ChangeConnMaterialId(p) => En1999MutationDsl::ChangeConnMaterialId { connection_id: p.connection_id.clone(), new_material_id: p.new_material_id.clone() },
            ConnectionMutation::ChangeConnKind(p) => En1999MutationDsl::ChangeConnKind { connection_id: p.connection_id.clone(), new_kind: p.new_kind },
            ConnectionMutation::ChangeConnForceMethod(p) => En1999MutationDsl::ChangeConnForceMethod { connection_id: p.connection_id.clone(), new_force_method: p.new_force_method },
            ConnectionMutation::ChangeConnBoltsBoltsPerRow(p) => En1999MutationDsl::ChangeConnBoltsBoltsPerRow { connection_id: p.connection_id.clone(), new_bolts_bolts_per_row: p.new_bolts_bolts_per_row },
        },
        En1999Mutation::ConnectionMore(group) => match group {
            ConnectionMoreMutation::ChangeConnBoltsMaterial(p) => En1999MutationDsl::ChangeConnBoltsMaterial { connection_id: p.connection_id.clone(), new_bolts_material: p.new_bolts_material.clone() },
            ConnectionMoreMutation::ChangeConnBoltsDiameter(p) => En1999MutationDsl::ChangeConnBoltsDiameter { connection_id: p.connection_id.clone(), new_bolts_diameter: p.new_bolts_diameter },
            ConnectionMoreMutation::ChangeConnBoltsEdgeDistance(p) => En1999MutationDsl::ChangeConnBoltsEdgeDistance { connection_id: p.connection_id.clone(), new_bolts_edge_distance: p.new_bolts_edge_distance },
            ConnectionMoreMutation::ChangeConnBoltsPitch(p) => En1999MutationDsl::ChangeConnBoltsPitch { connection_id: p.connection_id.clone(), new_bolts_pitch: p.new_bolts_pitch },
        },
        En1999Mutation::ConnectionFasteners(group) => match group {
            ConnectionFastenersMutation::ChangeConnBoltsGauge(p) => En1999MutationDsl::ChangeConnBoltsGauge { connection_id: p.connection_id.clone(), new_bolts_gauge: p.new_bolts_gauge },
            ConnectionFastenersMutation::ChangeConnBoltsPlateThickness(p) => En1999MutationDsl::ChangeConnBoltsPlateThickness { connection_id: p.connection_id.clone(), new_bolts_plate_thickness: p.new_bolts_plate_thickness },
            ConnectionFastenersMutation::ChangeConnWeldsFillerAlloy(p) => En1999MutationDsl::ChangeConnWeldsFillerAlloy { connection_id: p.connection_id.clone(), new_welds_filler_alloy: p.new_welds_filler_alloy.clone() },
            ConnectionFastenersMutation::ChangeConnWeldsLength(p) => En1999MutationDsl::ChangeConnWeldsLength { connection_id: p.connection_id.clone(), new_welds_length: p.new_welds_length },
            ConnectionFastenersMutation::ChangeConnWeldsBetaW(p) => En1999MutationDsl::ChangeConnWeldsBetaW { connection_id: p.connection_id.clone(), new_welds_beta_w: p.new_welds_beta_w },
            ConnectionFastenersMutation::ChangeConnWeldsDirection(p) => En1999MutationDsl::ChangeConnWeldsDirection { connection_id: p.connection_id.clone(), new_welds_direction: p.new_welds_direction },
            ConnectionFastenersMutation::ChangeConnWeldsHazExtent(p) => En1999MutationDsl::ChangeConnWeldsHazExtent { connection_id: p.connection_id.clone(), new_welds_haz_extent: p.new_welds_haz_extent },
        },
        En1999Mutation::ConnectionAction(group) => match group {
            ConnectionActionMutation::ChangeConnActionKind(p) => En1999MutationDsl::ChangeConnActionKind { connection_id: p.connection_id.clone(), action_id: p.action_id.clone(), new_kind: p.new_kind },
            ConnectionActionMutation::ChangeConnActionCategory(p) => En1999MutationDsl::ChangeConnActionCategory { connection_id: p.connection_id.clone(), action_id: p.action_id.clone(), new_category: p.new_category },
            ConnectionActionMutation::ChangeConnActionSource(p) => En1999MutationDsl::ChangeConnActionSource { connection_id: p.connection_id.clone(), action_id: p.action_id.clone(), new_source: p.new_source },
            ConnectionActionMutation::ChangeConnActionGKLine(p) => En1999MutationDsl::ChangeConnActionGKLine { connection_id: p.connection_id.clone(), action_id: p.action_id.clone(), new_g_k_line: p.new_g_k_line },
            ConnectionActionMutation::ChangeConnActionQKLine(p) => En1999MutationDsl::ChangeConnActionQKLine { connection_id: p.connection_id.clone(), action_id: p.action_id.clone(), new_q_k_line: p.new_q_k_line },
            ConnectionActionMutation::ChangeConnActionNK(p) => En1999MutationDsl::ChangeConnActionNK { connection_id: p.connection_id.clone(), action_id: p.action_id.clone(), new_n_k: p.new_n_k },
            ConnectionActionMutation::ChangeConnActionVYK(p) => En1999MutationDsl::ChangeConnActionVYK { connection_id: p.connection_id.clone(), action_id: p.action_id.clone(), new_v_y_k: p.new_v_y_k },
        },
        En1999Mutation::ConnectionComponents(group) => match group {
            ConnectionComponentsMutation::ChangeConnActionVZK(p) => En1999MutationDsl::ChangeConnActionVZK { connection_id: p.connection_id.clone(), action_id: p.action_id.clone(), new_v_z_k: p.new_v_z_k },
            ConnectionComponentsMutation::ChangeConnActionMYK(p) => En1999MutationDsl::ChangeConnActionMYK { connection_id: p.connection_id.clone(), action_id: p.action_id.clone(), new_m_y_k: p.new_m_y_k },
            ConnectionComponentsMutation::ChangeConnActionMZK(p) => En1999MutationDsl::ChangeConnActionMZK { connection_id: p.connection_id.clone(), action_id: p.action_id.clone(), new_m_z_k: p.new_m_z_k },
            ConnectionComponentsMutation::ChangeConnActionTorsionK(p) => En1999MutationDsl::ChangeConnActionTorsionK { connection_id: p.connection_id.clone(), action_id: p.action_id.clone(), new_torsion_k: p.new_torsion_k },
            ConnectionComponentsMutation::ChangeConnActionLocalLoadK(p) => En1999MutationDsl::ChangeConnActionLocalLoadK { connection_id: p.connection_id.clone(), action_id: p.action_id.clone(), new_local_load_k: p.new_local_load_k },
        },
        En1999Mutation::FireScenario(group) => match group {
            FireScenarioMutation::ChangeFireMemberId(p) => En1999MutationDsl::ChangeFireMemberId { fire_scenario_id: p.fire_scenario_id.clone(), new_member_id: p.new_member_id.clone() },
            FireScenarioMutation::ChangeFireThetaA(p) => En1999MutationDsl::ChangeFireThetaA { fire_scenario_id: p.fire_scenario_id.clone(), new_theta_a: p.new_theta_a },
            FireScenarioMutation::ChangeFireDurationS(p) => En1999MutationDsl::ChangeFireDurationS { fire_scenario_id: p.fire_scenario_id.clone(), new_duration_s: p.new_duration_s },
        },
        En1999Mutation::FatigueDetail(group) => match group {
            FatigueDetailMutation::ChangeFatigueMemberId(p) => En1999MutationDsl::ChangeFatigueMemberId { fatigue_detail_id: p.fatigue_detail_id.clone(), new_member_id: p.new_member_id.clone() },
            FatigueDetailMutation::ChangeFatigueDetailCategory(p) => En1999MutationDsl::ChangeFatigueDetailCategory { fatigue_detail_id: p.fatigue_detail_id.clone(), new_detail_category: p.new_detail_category.clone() },
            FatigueDetailMutation::ChangeFatigueDeltaSigmaC(p) => En1999MutationDsl::ChangeFatigueDeltaSigmaC { fatigue_detail_id: p.fatigue_detail_id.clone(), new_delta_sigma_c: p.new_delta_sigma_c },
            FatigueDetailMutation::ChangeFatigueDeltaSigmaEd(p) => En1999MutationDsl::ChangeFatigueDeltaSigmaEd { fatigue_detail_id: p.fatigue_detail_id.clone(), new_delta_sigma_ed: p.new_delta_sigma_ed },
            FatigueDetailMutation::ChangeFatigueNCycles(p) => En1999MutationDsl::ChangeFatigueNCycles { fatigue_detail_id: p.fatigue_detail_id.clone(), new_n_cycles: p.new_n_cycles },
            FatigueDetailMutation::ChangeFatigueM1(p) => En1999MutationDsl::ChangeFatigueM1 { fatigue_detail_id: p.fatigue_detail_id.clone(), new_m1: p.new_m1 },
            FatigueDetailMutation::ChangeFatigueM2(p) => En1999MutationDsl::ChangeFatigueM2 { fatigue_detail_id: p.fatigue_detail_id.clone(), new_m2: p.new_m2 },
        },
        En1999Mutation::ColdFormed(group) => match group {
            ColdFormedMutation::ChangeSheetMaterialId(p) => En1999MutationDsl::ChangeSheetMaterialId { cold_formed_id: p.cold_formed_id.clone(), new_material_id: p.new_material_id.clone() },
            ColdFormedMutation::ChangeSheetThickness(p) => En1999MutationDsl::ChangeSheetThickness { cold_formed_id: p.cold_formed_id.clone(), new_thickness: p.new_thickness },
            ColdFormedMutation::ChangeSheetWidth(p) => En1999MutationDsl::ChangeSheetWidth { cold_formed_id: p.cold_formed_id.clone(), new_width: p.new_width },
            ColdFormedMutation::ChangeSheetSpan(p) => En1999MutationDsl::ChangeSheetSpan { cold_formed_id: p.cold_formed_id.clone(), new_span: p.new_span },
            ColdFormedMutation::ChangeSheetWelded(p) => En1999MutationDsl::ChangeSheetWelded { cold_formed_id: p.cold_formed_id.clone(), new_welded: p.new_welded },
        },
        En1999Mutation::ColdFormedAction(group) => match group {
            ColdFormedActionMutation::ChangeSheetActionKind(p) => En1999MutationDsl::ChangeSheetActionKind { cold_formed_id: p.cold_formed_id.clone(), action_id: p.action_id.clone(), new_kind: p.new_kind },
            ColdFormedActionMutation::ChangeSheetActionCategory(p) => En1999MutationDsl::ChangeSheetActionCategory { cold_formed_id: p.cold_formed_id.clone(), action_id: p.action_id.clone(), new_category: p.new_category },
            ColdFormedActionMutation::ChangeSheetActionSource(p) => En1999MutationDsl::ChangeSheetActionSource { cold_formed_id: p.cold_formed_id.clone(), action_id: p.action_id.clone(), new_source: p.new_source },
            ColdFormedActionMutation::ChangeSheetActionGKLine(p) => En1999MutationDsl::ChangeSheetActionGKLine { cold_formed_id: p.cold_formed_id.clone(), action_id: p.action_id.clone(), new_g_k_line: p.new_g_k_line },
            ColdFormedActionMutation::ChangeSheetActionQKLine(p) => En1999MutationDsl::ChangeSheetActionQKLine { cold_formed_id: p.cold_formed_id.clone(), action_id: p.action_id.clone(), new_q_k_line: p.new_q_k_line },
            ColdFormedActionMutation::ChangeSheetActionNK(p) => En1999MutationDsl::ChangeSheetActionNK { cold_formed_id: p.cold_formed_id.clone(), action_id: p.action_id.clone(), new_n_k: p.new_n_k },
            ColdFormedActionMutation::ChangeSheetActionVYK(p) => En1999MutationDsl::ChangeSheetActionVYK { cold_formed_id: p.cold_formed_id.clone(), action_id: p.action_id.clone(), new_v_y_k: p.new_v_y_k },
        },
        En1999Mutation::ColdFormedActions(group) => match group {
            ColdFormedActionsMutation::ChangeSheetActionVZK(p) => En1999MutationDsl::ChangeSheetActionVZK { cold_formed_id: p.cold_formed_id.clone(), action_id: p.action_id.clone(), new_v_z_k: p.new_v_z_k },
            ColdFormedActionsMutation::ChangeSheetActionMYK(p) => En1999MutationDsl::ChangeSheetActionMYK { cold_formed_id: p.cold_formed_id.clone(), action_id: p.action_id.clone(), new_m_y_k: p.new_m_y_k },
            ColdFormedActionsMutation::ChangeSheetActionMZK(p) => En1999MutationDsl::ChangeSheetActionMZK { cold_formed_id: p.cold_formed_id.clone(), action_id: p.action_id.clone(), new_m_z_k: p.new_m_z_k },
            ColdFormedActionsMutation::ChangeSheetActionTorsionK(p) => En1999MutationDsl::ChangeSheetActionTorsionK { cold_formed_id: p.cold_formed_id.clone(), action_id: p.action_id.clone(), new_torsion_k: p.new_torsion_k },
            ColdFormedActionsMutation::ChangeSheetActionLocalLoadK(p) => En1999MutationDsl::ChangeSheetActionLocalLoadK { cold_formed_id: p.cold_formed_id.clone(), action_id: p.action_id.clone(), new_local_load_k: p.new_local_load_k },
        },
        En1999Mutation::Shell(group) => match group {
            ShellMutation::ChangeShellMaterialId(p) => En1999MutationDsl::ChangeShellMaterialId { shell_id: p.shell_id.clone(), new_material_id: p.new_material_id.clone() },
            ShellMutation::ChangeShellRadius(p) => En1999MutationDsl::ChangeShellRadius { shell_id: p.shell_id.clone(), new_radius: p.new_radius },
            ShellMutation::ChangeShellThickness(p) => En1999MutationDsl::ChangeShellThickness { shell_id: p.shell_id.clone(), new_thickness: p.new_thickness },
            ShellMutation::ChangeShellLength(p) => En1999MutationDsl::ChangeShellLength { shell_id: p.shell_id.clone(), new_length: p.new_length },
            ShellMutation::ChangeShellWelded(p) => En1999MutationDsl::ChangeShellWelded { shell_id: p.shell_id.clone(), new_welded: p.new_welded },
            ShellMutation::ChangeShellFabricationClass(p) => En1999MutationDsl::ChangeShellFabricationClass { shell_id: p.shell_id.clone(), new_fabrication_class: p.new_fabrication_class },
        },
        En1999Mutation::ShellAction(group) => match group {
            ShellActionMutation::ChangeShellActionKind(p) => En1999MutationDsl::ChangeShellActionKind { shell_id: p.shell_id.clone(), action_id: p.action_id.clone(), new_kind: p.new_kind },
            ShellActionMutation::ChangeShellActionCategory(p) => En1999MutationDsl::ChangeShellActionCategory { shell_id: p.shell_id.clone(), action_id: p.action_id.clone(), new_category: p.new_category },
            ShellActionMutation::ChangeShellActionSource(p) => En1999MutationDsl::ChangeShellActionSource { shell_id: p.shell_id.clone(), action_id: p.action_id.clone(), new_source: p.new_source },
            ShellActionMutation::ChangeShellActionGKLine(p) => En1999MutationDsl::ChangeShellActionGKLine { shell_id: p.shell_id.clone(), action_id: p.action_id.clone(), new_g_k_line: p.new_g_k_line },
            ShellActionMutation::ChangeShellActionQKLine(p) => En1999MutationDsl::ChangeShellActionQKLine { shell_id: p.shell_id.clone(), action_id: p.action_id.clone(), new_q_k_line: p.new_q_k_line },
            ShellActionMutation::ChangeShellActionNK(p) => En1999MutationDsl::ChangeShellActionNK { shell_id: p.shell_id.clone(), action_id: p.action_id.clone(), new_n_k: p.new_n_k },
            ShellActionMutation::ChangeShellActionVYK(p) => En1999MutationDsl::ChangeShellActionVYK { shell_id: p.shell_id.clone(), action_id: p.action_id.clone(), new_v_y_k: p.new_v_y_k },
        },
        En1999Mutation::ShellActionComponents(group) => match group {
            ShellActionComponentsMutation::ChangeShellActionVZK(p) => En1999MutationDsl::ChangeShellActionVZK { shell_id: p.shell_id.clone(), action_id: p.action_id.clone(), new_v_z_k: p.new_v_z_k },
            ShellActionComponentsMutation::ChangeShellActionMYK(p) => En1999MutationDsl::ChangeShellActionMYK { shell_id: p.shell_id.clone(), action_id: p.action_id.clone(), new_m_y_k: p.new_m_y_k },
            ShellActionComponentsMutation::ChangeShellActionMZK(p) => En1999MutationDsl::ChangeShellActionMZK { shell_id: p.shell_id.clone(), action_id: p.action_id.clone(), new_m_z_k: p.new_m_z_k },
            ShellActionComponentsMutation::ChangeShellActionTorsionK(p) => En1999MutationDsl::ChangeShellActionTorsionK { shell_id: p.shell_id.clone(), action_id: p.action_id.clone(), new_torsion_k: p.new_torsion_k },
            ShellActionComponentsMutation::ChangeShellActionLocalLoadK(p) => En1999MutationDsl::ChangeShellActionLocalLoadK { shell_id: p.shell_id.clone(), action_id: p.action_id.clone(), new_local_load_k: p.new_local_load_k },
        },
        En1999Mutation::WeldRun(group) => match group {
            WeldRunMutation::ChangeWeldRunMemberId(p) => En1999MutationDsl::ChangeWeldRunMemberId { weld_run_id: p.weld_run_id.clone(), new_member_id: p.new_member_id.clone() },
            WeldRunMutation::ChangeWeldRunElementId(p) => En1999MutationDsl::ChangeWeldRunElementId { weld_run_id: p.weld_run_id.clone(), new_element_id: p.new_element_id.clone() },
            WeldRunMutation::ChangeWeldRunStart(p) => En1999MutationDsl::ChangeWeldRunStart { weld_run_id: p.weld_run_id.clone(), new_start: p.new_start },
            WeldRunMutation::ChangeWeldRunLength(p) => En1999MutationDsl::ChangeWeldRunLength { weld_run_id: p.weld_run_id.clone(), new_length: p.new_length },
            WeldRunMutation::ChangeWeldRunOffset(p) => En1999MutationDsl::ChangeWeldRunOffset { weld_run_id: p.weld_run_id.clone(), new_offset: p.new_offset },
            WeldRunMutation::ChangeWeldRunThroat(p) => En1999MutationDsl::ChangeWeldRunThroat { weld_run_id: p.weld_run_id.clone(), new_throat: p.new_throat },
            WeldRunMutation::ChangeWeldRunProcess(p) => En1999MutationDsl::ChangeWeldRunProcess { weld_run_id: p.weld_run_id.clone(), new_process: p.new_process },
        },
        En1999Mutation::WeldRunProcess(group) => match group {
            WeldRunProcessMutation::ChangeWeldRunTJunction(p) => En1999MutationDsl::ChangeWeldRunTJunction { weld_run_id: p.weld_run_id.clone(), new_t_junction: p.new_t_junction },
            WeldRunProcessMutation::ChangeWeldRunDirection(p) => En1999MutationDsl::ChangeWeldRunDirection { weld_run_id: p.weld_run_id.clone(), new_direction: p.new_direction },
            WeldRunProcessMutation::ChangeWeldRunHazExtent(p) => En1999MutationDsl::ChangeWeldRunHazExtent { weld_run_id: p.weld_run_id.clone(), new_haz_extent: p.new_haz_extent },
        },
        En1999Mutation::OutlineVertex(group) => match group {
            OutlineVertexMutation::ChangeVertexSectionId(p) => En1999MutationDsl::ChangeVertexSectionId { outline_vertex_id: p.outline_vertex_id.clone(), new_section_id: p.new_section_id.clone() },
            OutlineVertexMutation::ChangeVertexRing(p) => En1999MutationDsl::ChangeVertexRing { outline_vertex_id: p.outline_vertex_id.clone(), new_ring: p.new_ring },
            OutlineVertexMutation::ChangeVertexElementId(p) => En1999MutationDsl::ChangeVertexElementId { outline_vertex_id: p.outline_vertex_id.clone(), new_element_id: p.new_element_id.clone() },
            OutlineVertexMutation::ChangeVertexY(p) => En1999MutationDsl::ChangeVertexY { outline_vertex_id: p.outline_vertex_id.clone(), new_y: p.new_y },
            OutlineVertexMutation::ChangeVertexZ(p) => En1999MutationDsl::ChangeVertexZ { outline_vertex_id: p.outline_vertex_id.clone(), new_z: p.new_z },
        },
        En1999Mutation::Placement(group) => match group {
            PlacementMutation::ChangePlacementX(p) => En1999MutationDsl::ChangePlacementX { id: p.id.clone(), new_x: p.new_x },
            PlacementMutation::ChangePlacementY(p) => En1999MutationDsl::ChangePlacementY { id: p.id.clone(), new_y: p.new_y },
            PlacementMutation::ChangePlacementZ(p) => En1999MutationDsl::ChangePlacementZ { id: p.id.clone(), new_z: p.new_z },
            PlacementMutation::ChangePlacementYaw(p) => En1999MutationDsl::ChangePlacementYaw { id: p.id.clone(), new_yaw: p.new_yaw },
        },
        En1999Mutation::DetailRows(group) => match group {
            DetailRowsMutation::InsertWeldRun(p) => En1999MutationDsl::InsertWeldRun { index: p.index, payload_json: json_of(&p.weld_run) },
            DetailRowsMutation::RemoveWeldRun(p) => En1999MutationDsl::RemoveWeldRun { id: p.id.clone() },
            DetailRowsMutation::InsertOutlineVertex(p) => En1999MutationDsl::InsertOutlineVertex { index: p.index, payload_json: json_of(&p.outline_vertex) },
            DetailRowsMutation::RemoveOutlineVertex(p) => En1999MutationDsl::RemoveOutlineVertex { id: p.id.clone() },
            DetailRowsMutation::InsertPlacement(p) => En1999MutationDsl::InsertPlacement { index: p.index, payload_json: json_of(&p.placement) },
            DetailRowsMutation::RemovePlacement(p) => En1999MutationDsl::RemovePlacement { id: p.id.clone() },
        },
        En1999Mutation::CollectionRows(group) => match group {
            CollectionRowsMutation::InsertMaterial(p) => En1999MutationDsl::InsertMaterial { index: p.index, payload_json: json_of(&p.material) },
            CollectionRowsMutation::RemoveMaterial(p) => En1999MutationDsl::RemoveMaterial { id: p.id.clone() },
            CollectionRowsMutation::InsertSection(p) => En1999MutationDsl::InsertSection { index: p.index, payload_json: json_of(&p.section) },
            CollectionRowsMutation::RemoveSection(p) => En1999MutationDsl::RemoveSection { id: p.id.clone() },
        },
        En1999Mutation::RowsConnectionShell(group) => match group {
            RowsConnectionShellMutation::InsertConnection(p) => En1999MutationDsl::InsertConnection { index: p.index, payload_json: json_of(&p.connection) },
            RowsConnectionShellMutation::RemoveConnection(p) => En1999MutationDsl::RemoveConnection { id: p.id.clone() },
            RowsConnectionShellMutation::InsertShell(p) => En1999MutationDsl::InsertShell { index: p.index, payload_json: json_of(&p.shell) },
            RowsConnectionShellMutation::RemoveShell(p) => En1999MutationDsl::RemoveShell { id: p.id.clone() },
        },
        En1999Mutation::ScenarioRows(group) => match group {
            ScenarioRowsMutation::InsertFireScenario(p) => En1999MutationDsl::InsertFireScenario { index: p.index, payload_json: json_of(&p.fire_scenario) },
            ScenarioRowsMutation::RemoveFireScenario(p) => En1999MutationDsl::RemoveFireScenario { id: p.id.clone() },
            ScenarioRowsMutation::InsertFatigueDetail(p) => En1999MutationDsl::InsertFatigueDetail { index: p.index, payload_json: json_of(&p.fatigue_detail) },
            ScenarioRowsMutation::RemoveFatigueDetail(p) => En1999MutationDsl::RemoveFatigueDetail { id: p.id.clone() },
            ScenarioRowsMutation::InsertColdFormedSheet(p) => En1999MutationDsl::InsertColdFormedSheet { index: p.index, payload_json: json_of(&p.cold_formed_sheet) },
            ScenarioRowsMutation::RemoveColdFormedSheet(p) => En1999MutationDsl::RemoveColdFormedSheet { id: p.id.clone() },
        },
        En1999Mutation::FatigueCategory(group) => match group {
            FatigueCategoryMutation::ChangeCategoryMemberId(p) => En1999MutationDsl::ChangeCategoryMemberId { fatigue_category_id: p.fatigue_category_id.clone(), new_member_id: p.new_member_id.clone() },
            FatigueCategoryMutation::ChangeCategoryElementId(p) => En1999MutationDsl::ChangeCategoryElementId { fatigue_category_id: p.fatigue_category_id.clone(), new_element_id: p.new_element_id.clone() },
            FatigueCategoryMutation::ChangeCategoryDetailCategory(p) => En1999MutationDsl::ChangeCategoryDetailCategory { fatigue_category_id: p.fatigue_category_id.clone(), new_detail_category: p.new_detail_category.clone() },
            FatigueCategoryMutation::ChangeCategoryDetailType(p) => En1999MutationDsl::ChangeCategoryDetailType { fatigue_category_id: p.fatigue_category_id.clone(), new_detail_type: p.new_detail_type },
            FatigueCategoryMutation::ChangeCategoryLocationX(p) => En1999MutationDsl::ChangeCategoryLocationX { fatigue_category_id: p.fatigue_category_id.clone(), new_location_x: p.new_location_x },
            FatigueCategoryMutation::ChangeCategoryM1(p) => En1999MutationDsl::ChangeCategoryM1 { fatigue_category_id: p.fatigue_category_id.clone(), new_m1: p.new_m1 },
            FatigueCategoryMutation::ChangeCategoryM2(p) => En1999MutationDsl::ChangeCategoryM2 { fatigue_category_id: p.fatigue_category_id.clone(), new_m2: p.new_m2 },
        },
        En1999Mutation::PatchLoad(group) => match group {
            PatchLoadMutation::ChangePatchSubjectId(p) => En1999MutationDsl::ChangePatchSubjectId { patch_load_id: p.patch_load_id.clone(), new_subject_id: p.new_subject_id.clone() },
            PatchLoadMutation::ChangePatchPosition(p) => En1999MutationDsl::ChangePatchPosition { patch_load_id: p.patch_load_id.clone(), new_position: p.new_position },
            PatchLoadMutation::ChangePatchX(p) => En1999MutationDsl::ChangePatchX { patch_load_id: p.patch_load_id.clone(), new_x: p.new_x },
            PatchLoadMutation::ChangePatchBearingLength(p) => En1999MutationDsl::ChangePatchBearingLength { patch_load_id: p.patch_load_id.clone(), new_bearing_length: p.new_bearing_length },
            PatchLoadMutation::ChangePatchWebHeight(p) => En1999MutationDsl::ChangePatchWebHeight { patch_load_id: p.patch_load_id.clone(), new_web_height: p.new_web_height },
            PatchLoadMutation::ChangePatchWebAngle(p) => En1999MutationDsl::ChangePatchWebAngle { patch_load_id: p.patch_load_id.clone(), new_web_angle: p.new_web_angle },
            PatchLoadMutation::ChangePatchCornerRadius(p) => En1999MutationDsl::ChangePatchCornerRadius { patch_load_id: p.patch_load_id.clone(), new_corner_radius: p.new_corner_radius },
        },
        En1999Mutation::PatchLoadLoad(group) => match group {
            PatchLoadLoadMutation::ChangePatchLoad(p) => En1999MutationDsl::ChangePatchLoad { patch_load_id: p.patch_load_id.clone(), new_load: p.new_load },
        },
        En1999Mutation::RingStiffener(group) => match group {
            RingStiffenerMutation::ChangeRingShellId(p) => En1999MutationDsl::ChangeRingShellId { ring_stiffener_id: p.ring_stiffener_id.clone(), new_shell_id: p.new_shell_id.clone() },
            RingStiffenerMutation::ChangeRingX(p) => En1999MutationDsl::ChangeRingX { ring_stiffener_id: p.ring_stiffener_id.clone(), new_x: p.new_x },
            RingStiffenerMutation::ChangeRingDepth(p) => En1999MutationDsl::ChangeRingDepth { ring_stiffener_id: p.ring_stiffener_id.clone(), new_depth: p.new_depth },
            RingStiffenerMutation::ChangeRingThickness(p) => En1999MutationDsl::ChangeRingThickness { ring_stiffener_id: p.ring_stiffener_id.clone(), new_thickness: p.new_thickness },
            RingStiffenerMutation::ChangeRingInternal(p) => En1999MutationDsl::ChangeRingInternal { ring_stiffener_id: p.ring_stiffener_id.clone(), new_internal: p.new_internal },
        },
        En1999Mutation::RowsFatigueCategory(group) => match group {
            RowsFatigueCategoryMutation::InsertFatigueCategory(p) => En1999MutationDsl::InsertFatigueCategory { index: p.index, payload_json: json_of(&p.fatigue_category) },
            RowsFatigueCategoryMutation::RemoveFatigueCategory(p) => En1999MutationDsl::RemoveFatigueCategory { id: p.id.clone() },
        },
        En1999Mutation::RowsPatchLoad(group) => match group {
            RowsPatchLoadMutation::InsertPatchLoad(p) => En1999MutationDsl::InsertPatchLoad { index: p.index, payload_json: json_of(&p.patch_load) },
            RowsPatchLoadMutation::RemovePatchLoad(p) => En1999MutationDsl::RemovePatchLoad { id: p.id.clone() },
        },
        En1999Mutation::RowsRingStiffener(group) => match group {
            RowsRingStiffenerMutation::InsertRingStiffener(p) => En1999MutationDsl::InsertRingStiffener { index: p.index, payload_json: json_of(&p.ring_stiffener) },
            RowsRingStiffenerMutation::RemoveRingStiffener(p) => En1999MutationDsl::RemoveRingStiffener { id: p.id.clone() },
        },
        En1999Mutation::SheetProfiles(group) => match group {
            SheetProfilesMutation::InsertSheetProfile(p) => En1999MutationDsl::InsertSheetProfile { index: p.index, payload_json: json_of(&p.sheet_profile) },
            SheetProfilesMutation::RemoveSheetProfile(p) => En1999MutationDsl::RemoveSheetProfile { id: p.id.clone() },
            SheetProfilesMutation::ChangeSheetProfileSheetId(p) => En1999MutationDsl::ChangeSheetProfileSheetId { sheet_profile_id: p.sheet_profile_id.clone(), new_sheet_id: p.new_sheet_id.clone() },
            SheetProfilesMutation::ChangeSheetProfileWebHeight(p) => En1999MutationDsl::ChangeSheetProfileWebHeight { sheet_profile_id: p.sheet_profile_id.clone(), new_web_height: p.new_web_height },
            SheetProfilesMutation::ChangeSheetProfileBottomFlange(p) => En1999MutationDsl::ChangeSheetProfileBottomFlange { sheet_profile_id: p.sheet_profile_id.clone(), new_bottom_flange: p.new_bottom_flange },
            SheetProfilesMutation::ChangeSheetProfileTopFlange(p) => En1999MutationDsl::ChangeSheetProfileTopFlange { sheet_profile_id: p.sheet_profile_id.clone(), new_top_flange: p.new_top_flange },
            SheetProfilesMutation::ChangeSheetProfilePitch(p) => En1999MutationDsl::ChangeSheetProfilePitch { sheet_profile_id: p.sheet_profile_id.clone(), new_pitch: p.new_pitch },
        },
        En1999Mutation::FireInsulations(group) => match group {
            FireInsulationsMutation::InsertFireInsulation(p) => En1999MutationDsl::InsertFireInsulation { index: p.index, payload_json: json_of(&p.fire_insulation) },
            FireInsulationsMutation::RemoveFireInsulation(p) => En1999MutationDsl::RemoveFireInsulation { id: p.id.clone() },
            FireInsulationsMutation::ChangeFireInsulationFireId(p) => En1999MutationDsl::ChangeFireInsulationFireId { fire_insulation_id: p.fire_insulation_id.clone(), new_fire_id: p.new_fire_id.clone() },
            FireInsulationsMutation::ChangeFireInsulationDensity(p) => En1999MutationDsl::ChangeFireInsulationDensity { fire_insulation_id: p.fire_insulation_id.clone(), new_density: p.new_density },
            FireInsulationsMutation::ChangeFireInsulationSpecificHeat(p) => En1999MutationDsl::ChangeFireInsulationSpecificHeat { fire_insulation_id: p.fire_insulation_id.clone(), new_specific_heat: p.new_specific_heat },
            FireInsulationsMutation::ChangeFireInsulationConductivity(p) => En1999MutationDsl::ChangeFireInsulationConductivity { fire_insulation_id: p.fire_insulation_id.clone(), new_conductivity: p.new_conductivity },
            FireInsulationsMutation::ChangeFireInsulationThickness(p) => En1999MutationDsl::ChangeFireInsulationThickness { fire_insulation_id: p.fire_insulation_id.clone(), new_thickness: p.new_thickness },
        },
        En1999Mutation::RowsMemberAction(group) => match group {
            RowsMemberActionMutation::InsertMemberAction(p) => En1999MutationDsl::InsertMemberAction { member_id: p.member_id.clone(), index: p.index, payload_json: json_of(&p.action) },
            RowsMemberActionMutation::RemoveMemberAction(p) => En1999MutationDsl::RemoveMemberAction { member_id: p.member_id.clone(), id: p.id.clone() },
        },
        En1999Mutation::RowsConnectionAction(group) => match group {
            RowsConnectionActionMutation::InsertConnectionAction(p) => En1999MutationDsl::InsertConnectionAction { connection_id: p.connection_id.clone(), index: p.index, payload_json: json_of(&p.action) },
            RowsConnectionActionMutation::RemoveConnectionAction(p) => En1999MutationDsl::RemoveConnectionAction { connection_id: p.connection_id.clone(), id: p.id.clone() },
        },
        En1999Mutation::RowsSectionElement(group) => match group {
            RowsSectionElementMutation::InsertSectionElement(p) => En1999MutationDsl::InsertSectionElement { section_id: p.section_id.clone(), index: p.index, payload_json: json_of(&p.element) },
            RowsSectionElementMutation::RemoveSectionElement(p) => En1999MutationDsl::RemoveSectionElement { section_id: p.section_id.clone(), id: p.id.clone() },
        },
        En1999Mutation::RowsSheetAction(group) => match group {
            RowsSheetActionMutation::InsertSheetAction(p) => En1999MutationDsl::InsertSheetAction { cold_formed_id: p.cold_formed_id.clone(), index: p.index, payload_json: json_of(&p.action) },
            RowsSheetActionMutation::RemoveSheetAction(p) => En1999MutationDsl::RemoveSheetAction { cold_formed_id: p.cold_formed_id.clone(), id: p.id.clone() },
        },
        En1999Mutation::RowsShellAction(group) => match group {
            RowsShellActionMutation::InsertShellAction(p) => En1999MutationDsl::InsertShellAction { shell_id: p.shell_id.clone(), index: p.index, payload_json: json_of(&p.action) },
            RowsShellActionMutation::RemoveShellAction(p) => En1999MutationDsl::RemoveShellAction { shell_id: p.shell_id.clone(), id: p.id.clone() },
        },
        En1999Mutation::TransverseStiffener(group) => match group {
            TransverseStiffenerMutation::ChangeTransverseGirderId(p) => En1999MutationDsl::ChangeTransverseGirderId { transverse_stiffener_id: p.transverse_stiffener_id.clone(), new_girder_id: p.new_girder_id.clone() },
            TransverseStiffenerMutation::ChangeTransversePosition(p) => En1999MutationDsl::ChangeTransversePosition { transverse_stiffener_id: p.transverse_stiffener_id.clone(), new_position: p.new_position },
            TransverseStiffenerMutation::ChangeTransverseWidth(p) => En1999MutationDsl::ChangeTransverseWidth { transverse_stiffener_id: p.transverse_stiffener_id.clone(), new_width: p.new_width },
            TransverseStiffenerMutation::ChangeTransverseThickness(p) => En1999MutationDsl::ChangeTransverseThickness { transverse_stiffener_id: p.transverse_stiffener_id.clone(), new_thickness: p.new_thickness },
            TransverseStiffenerMutation::ChangeConnLoadEccentricity(p) => En1999MutationDsl::ChangeConnLoadEccentricity { aluminium_connection_id: p.aluminium_connection_id.clone(), new_load_eccentricity: p.new_load_eccentricity },
            TransverseStiffenerMutation::ChangeConnHoleStagger(p) => En1999MutationDsl::ChangeConnHoleStagger { aluminium_connection_id: p.aluminium_connection_id.clone(), new_hole_stagger: p.new_hole_stagger },
            TransverseStiffenerMutation::ChangeTransverseSides(p) => En1999MutationDsl::ChangeTransverseSides { transverse_stiffener_id: p.transverse_stiffener_id.clone(), new_sides: p.new_sides },
        },
        En1999Mutation::RowsStiffener(group) => match group {
            RowsStiffenerMutation::InsertTransverseStiffener(p) => En1999MutationDsl::InsertTransverseStiffener { index: p.index, payload_json: json_of(&p.transverse_stiffener) },
            RowsStiffenerMutation::RemoveTransverseStiffener(p) => En1999MutationDsl::RemoveTransverseStiffener { id: p.id.clone() },
        },
    }
}

pub fn en1999_mutation_from_dsl(mutation: En1999MutationDsl) -> En1999Mutation {
    match mutation {
        En1999MutationDsl::ChangeAnnex { new_annex } => En1999Mutation::Inputs(InputsMutation::ChangeAnnex(change_annex::ChangeAnnex { new_annex })),
        En1999MutationDsl::ChangeReliabilityClass { new_reliability_class } => En1999Mutation::Inputs(InputsMutation::ChangeReliabilityClass(change_reliability_class::ChangeReliabilityClass { new_reliability_class })),
        En1999MutationDsl::InsertMember { index, payload_json } => En1999Mutation::MembersMore(MembersMoreMutation::InsertMember(insert_member::InsertMember { index, member: from_json::<AluminiumMember>(&payload_json) })),
        En1999MutationDsl::RemoveMember { id } => En1999Mutation::MembersMore(MembersMoreMutation::RemoveMember(remove_member::RemoveMember { id })),
        En1999MutationDsl::ChangeMemberNEd { member_id, action_id, new_n_k } => En1999Mutation::MembersMore(MembersMoreMutation::ChangeMemberNEd(change_member_n_ed::ChangeMemberNEd { member_id, action_id, new_n_k })),
        En1999MutationDsl::ChangeMemberMYEd { member_id, action_id, new_m_y_k } => En1999Mutation::MembersMore(MembersMoreMutation::ChangeMemberMYEd(change_member_m_y_ed::ChangeMemberMYEd { member_id, action_id, new_m_y_k })),
        En1999MutationDsl::ChangeMemberBucklingLength { member_id, axis, new_length } => En1999Mutation::Members(MembersMutation::ChangeMemberBucklingLength(change_member_buckling_length::ChangeMemberBucklingLength { member_id, axis, new_length })),
        En1999MutationDsl::ChangeMaterialDesignation { material_id, new_designation } => En1999Mutation::Members(MembersMutation::ChangeMaterialDesignation(change_material_designation::ChangeMaterialDesignation { material_id, new_designation })),
        En1999MutationDsl::ChangePlateThickness { section_id, element_id, new_thickness } => En1999Mutation::MembersMore(MembersMoreMutation::ChangePlateThickness(change_plate_thickness::ChangePlateThickness { section_id, element_id, new_thickness })),
        En1999MutationDsl::ChangeWeldThroat { connection_id, new_throat } => En1999Mutation::MembersMore(MembersMoreMutation::ChangeWeldThroat(change_weld_throat::ChangeWeldThroat { connection_id, new_throat })),
        En1999MutationDsl::ChangeBoltCount { connection_id, new_rows, new_bolts_per_row } => En1999Mutation::Members(MembersMutation::ChangeBoltCount(change_bolt_count::ChangeBoltCount { connection_id, new_rows, new_bolts_per_row })),
        En1999MutationDsl::ChangeMaterialProductForm { material_id, new_product_form } => En1999Mutation::Material(MaterialMutation::ChangeMaterialProductForm(change_material_product_form::ChangeMaterialProductForm { material_id, new_product_form })),
        En1999MutationDsl::ChangeSectionKind { section_id, new_kind } => En1999Mutation::Section(SectionMutation::ChangeSectionKind(change_section_kind::ChangeSectionKind { section_id, new_kind })),
        En1999MutationDsl::ChangeSectionHeight { section_id, new_height } => En1999Mutation::Section(SectionMutation::ChangeSectionHeight(change_section_height::ChangeSectionHeight { section_id, new_height })),
        En1999MutationDsl::ChangeSectionWidth { section_id, new_width } => En1999Mutation::Section(SectionMutation::ChangeSectionWidth(change_section_width::ChangeSectionWidth { section_id, new_width })),
        En1999MutationDsl::ChangeSectionFlangeThickness { section_id, new_flange_thickness } => En1999Mutation::Section(SectionMutation::ChangeSectionFlangeThickness(change_section_flange_thickness::ChangeSectionFlangeThickness { section_id, new_flange_thickness })),
        En1999MutationDsl::ChangeSectionWebThickness { section_id, new_web_thickness } => En1999Mutation::Section(SectionMutation::ChangeSectionWebThickness(change_section_web_thickness::ChangeSectionWebThickness { section_id, new_web_thickness })),
        En1999MutationDsl::ChangeSectionOuterDiameter { section_id, new_outer_diameter } => En1999Mutation::Section(SectionMutation::ChangeSectionOuterDiameter(change_section_outer_diameter::ChangeSectionOuterDiameter { section_id, new_outer_diameter })),
        En1999MutationDsl::ChangeElementWidth { section_id, element_id, new_width } => En1999Mutation::SectionElement(SectionElementMutation::ChangeElementWidth(change_element_width::ChangeElementWidth { section_id, element_id, new_width })),
        En1999MutationDsl::ChangeElementOutstand { section_id, element_id, new_outstand } => En1999Mutation::SectionElement(SectionElementMutation::ChangeElementOutstand(change_element_outstand::ChangeElementOutstand { section_id, element_id, new_outstand })),
        En1999MutationDsl::ChangeElementWelded { section_id, element_id, new_welded } => En1999Mutation::SectionElement(SectionElementMutation::ChangeElementWelded(change_element_welded::ChangeElementWelded { section_id, element_id, new_welded })),
        En1999MutationDsl::ChangeElementWeldPosition { section_id, element_id, new_weld_position } => En1999Mutation::SectionElement(SectionElementMutation::ChangeElementWeldPosition(change_element_weld_position::ChangeElementWeldPosition { section_id, element_id, new_weld_position })),
        En1999MutationDsl::ChangeElementWeldProcess { section_id, element_id, new_weld_process } => En1999Mutation::SectionElement(SectionElementMutation::ChangeElementWeldProcess(change_element_weld_process::ChangeElementWeldProcess { section_id, element_id, new_weld_process })),
        En1999MutationDsl::ChangeElementWeldTJunction { section_id, element_id, new_weld_t_junction } => En1999Mutation::SectionElement(SectionElementMutation::ChangeElementWeldTJunction(change_element_weld_t_junction::ChangeElementWeldTJunction { section_id, element_id, new_weld_t_junction })),
        En1999MutationDsl::ChangeElementWeldDirection { section_id, element_id, new_weld_direction } => En1999Mutation::SectionElement(SectionElementMutation::ChangeElementWeldDirection(change_element_weld_direction::ChangeElementWeldDirection { section_id, element_id, new_weld_direction })),
        En1999MutationDsl::ChangeElementStiffenerDepth { section_id, element_id, new_edge_stiffener_depth } => En1999Mutation::ElementStiffeners(ElementStiffenersMutation::ChangeElementStiffenerDepth(change_element_stiffener_depth::ChangeElementStiffenerDepth { section_id, element_id, new_edge_stiffener_depth })),
        En1999MutationDsl::ChangeElementStiffenerThk { section_id, element_id, new_edge_stiffener_thickness } => En1999Mutation::ElementStiffeners(ElementStiffenersMutation::ChangeElementStiffenerThk(change_element_stiffener_thk::ChangeElementStiffenerThk { section_id, element_id, new_edge_stiffener_thickness })),
        En1999MutationDsl::ChangeMemberSectionId { member_id, new_section_id } => En1999Mutation::Member(MemberMutation::ChangeMemberSectionId(change_member_section_id::ChangeMemberSectionId { member_id, new_section_id })),
        En1999MutationDsl::ChangeMemberMaterialId { member_id, new_material_id } => En1999Mutation::Member(MemberMutation::ChangeMemberMaterialId(change_member_material_id::ChangeMemberMaterialId { member_id, new_material_id })),
        En1999MutationDsl::ChangeMemberLength { member_id, new_length } => En1999Mutation::MemberMore(MemberMoreMutation::ChangeMemberLength(change_member_length::ChangeMemberLength { member_id, new_length })),
        En1999MutationDsl::ChangeMemberSupport { member_id, new_support } => En1999Mutation::MemberMore(MemberMoreMutation::ChangeMemberSupport(change_member_support::ChangeMemberSupport { member_id, new_support })),
        En1999MutationDsl::ChangeMemberLtbLength { member_id, new_ltb_length } => En1999Mutation::MemberMore(MemberMoreMutation::ChangeMemberLtbLength(change_member_ltb_length::ChangeMemberLtbLength { member_id, new_ltb_length })),
        En1999MutationDsl::ChangeMemberC1 { member_id, new_c1 } => En1999Mutation::MemberMore(MemberMoreMutation::ChangeMemberC1(change_member_c1::ChangeMemberC1 { member_id, new_c1 })),
        En1999MutationDsl::ChangeMemberRestrainedLtb { member_id, new_restrained_ltb } => En1999Mutation::MemberMore(MemberMoreMutation::ChangeMemberRestrainedLtb(change_member_restrained_ltb::ChangeMemberRestrainedLtb { member_id, new_restrained_ltb })),
        En1999MutationDsl::ChangeMemberBearingLength { member_id, new_bearing_length } => En1999Mutation::MemberWebDetails(MemberWebDetailsMutation::ChangeMemberBearingLength(change_member_bearing_length::ChangeMemberBearingLength { member_id, new_bearing_length })),
        En1999MutationDsl::ChangeMemberTransverseWeld { member_id, new_transverse_weld } => En1999Mutation::MemberWebDetails(MemberWebDetailsMutation::ChangeMemberTransverseWeld(change_member_transverse_weld::ChangeMemberTransverseWeld { member_id, new_transverse_weld })),
        En1999MutationDsl::ChangeMemberTWeldOffset { member_id, new_transverse_weld_offset } => En1999Mutation::MemberWebDetails(MemberWebDetailsMutation::ChangeMemberTWeldOffset(change_member_t_weld_offset::ChangeMemberTWeldOffset { member_id, new_transverse_weld_offset })),
        En1999MutationDsl::ChangeActionKind { member_id, action_id, new_kind } => En1999Mutation::MemberAction(MemberActionMutation::ChangeActionKind(change_action_kind::ChangeActionKind { member_id, action_id, new_kind })),
        En1999MutationDsl::ChangeActionCategory { member_id, action_id, new_category } => En1999Mutation::MemberAction(MemberActionMutation::ChangeActionCategory(change_action_category::ChangeActionCategory { member_id, action_id, new_category })),
        En1999MutationDsl::ChangeActionSource { member_id, action_id, new_source } => En1999Mutation::MemberAction(MemberActionMutation::ChangeActionSource(change_action_source::ChangeActionSource { member_id, action_id, new_source })),
        En1999MutationDsl::ChangeActionGKLine { member_id, action_id, new_g_k_line } => En1999Mutation::MemberAction(MemberActionMutation::ChangeActionGKLine(change_action_g_k_line::ChangeActionGKLine { member_id, action_id, new_g_k_line })),
        En1999MutationDsl::ChangeActionQKLine { member_id, action_id, new_q_k_line } => En1999Mutation::MemberAction(MemberActionMutation::ChangeActionQKLine(change_action_q_k_line::ChangeActionQKLine { member_id, action_id, new_q_k_line })),
        En1999MutationDsl::ChangeActionVYK { member_id, action_id, new_v_y_k } => En1999Mutation::MemberAction(MemberActionMutation::ChangeActionVYK(change_action_v_y_k::ChangeActionVYK { member_id, action_id, new_v_y_k })),
        En1999MutationDsl::ChangeActionVZK { member_id, action_id, new_v_z_k } => En1999Mutation::MemberAction(MemberActionMutation::ChangeActionVZK(change_action_v_z_k::ChangeActionVZK { member_id, action_id, new_v_z_k })),
        En1999MutationDsl::ChangeActionMZK { member_id, action_id, new_m_z_k } => En1999Mutation::MemberComponents(MemberComponentsMutation::ChangeActionMZK(change_action_m_z_k::ChangeActionMZK { member_id, action_id, new_m_z_k })),
        En1999MutationDsl::ChangeActionTorsionK { member_id, action_id, new_torsion_k } => En1999Mutation::MemberComponents(MemberComponentsMutation::ChangeActionTorsionK(change_action_torsion_k::ChangeActionTorsionK { member_id, action_id, new_torsion_k })),
        En1999MutationDsl::ChangeActionLocalLoadK { member_id, action_id, new_local_load_k } => En1999Mutation::MemberComponents(MemberComponentsMutation::ChangeActionLocalLoadK(change_action_local_load_k::ChangeActionLocalLoadK { member_id, action_id, new_local_load_k })),
        En1999MutationDsl::ChangeConnMemberId { connection_id, new_member_id } => En1999Mutation::Connection(ConnectionMutation::ChangeConnMemberId(change_conn_member_id::ChangeConnMemberId { connection_id, new_member_id })),
        En1999MutationDsl::ChangeConnMaterialId { connection_id, new_material_id } => En1999Mutation::Connection(ConnectionMutation::ChangeConnMaterialId(change_conn_material_id::ChangeConnMaterialId { connection_id, new_material_id })),
        En1999MutationDsl::ChangeConnKind { connection_id, new_kind } => En1999Mutation::Connection(ConnectionMutation::ChangeConnKind(change_conn_kind::ChangeConnKind { connection_id, new_kind })),
        En1999MutationDsl::ChangeConnForceMethod { connection_id, new_force_method } => En1999Mutation::Connection(ConnectionMutation::ChangeConnForceMethod(change_conn_force_method::ChangeConnForceMethod { connection_id, new_force_method })),
        En1999MutationDsl::ChangeConnBoltsMaterial { connection_id, new_bolts_material } => En1999Mutation::ConnectionMore(ConnectionMoreMutation::ChangeConnBoltsMaterial(change_conn_bolts_material::ChangeConnBoltsMaterial { connection_id, new_bolts_material })),
        En1999MutationDsl::ChangeConnBoltsDiameter { connection_id, new_bolts_diameter } => En1999Mutation::ConnectionMore(ConnectionMoreMutation::ChangeConnBoltsDiameter(change_conn_bolts_diameter::ChangeConnBoltsDiameter { connection_id, new_bolts_diameter })),
        En1999MutationDsl::ChangeConnBoltsEdgeDistance { connection_id, new_bolts_edge_distance } => En1999Mutation::ConnectionMore(ConnectionMoreMutation::ChangeConnBoltsEdgeDistance(change_conn_bolts_edge_distance::ChangeConnBoltsEdgeDistance { connection_id, new_bolts_edge_distance })),
        En1999MutationDsl::ChangeConnBoltsPitch { connection_id, new_bolts_pitch } => En1999Mutation::ConnectionMore(ConnectionMoreMutation::ChangeConnBoltsPitch(change_conn_bolts_pitch::ChangeConnBoltsPitch { connection_id, new_bolts_pitch })),
        En1999MutationDsl::ChangeConnBoltsGauge { connection_id, new_bolts_gauge } => En1999Mutation::ConnectionFasteners(ConnectionFastenersMutation::ChangeConnBoltsGauge(change_conn_bolts_gauge::ChangeConnBoltsGauge { connection_id, new_bolts_gauge })),
        En1999MutationDsl::ChangeConnBoltsPlateThickness { connection_id, new_bolts_plate_thickness } => En1999Mutation::ConnectionFasteners(ConnectionFastenersMutation::ChangeConnBoltsPlateThickness(change_conn_bolts_plate_thickness::ChangeConnBoltsPlateThickness { connection_id, new_bolts_plate_thickness })),
        En1999MutationDsl::ChangeConnWeldsFillerAlloy { connection_id, new_welds_filler_alloy } => En1999Mutation::ConnectionFasteners(ConnectionFastenersMutation::ChangeConnWeldsFillerAlloy(change_conn_welds_filler_alloy::ChangeConnWeldsFillerAlloy { connection_id, new_welds_filler_alloy })),
        En1999MutationDsl::ChangeConnWeldsLength { connection_id, new_welds_length } => En1999Mutation::ConnectionFasteners(ConnectionFastenersMutation::ChangeConnWeldsLength(change_conn_welds_length::ChangeConnWeldsLength { connection_id, new_welds_length })),
        En1999MutationDsl::ChangeConnWeldsBetaW { connection_id, new_welds_beta_w } => En1999Mutation::ConnectionFasteners(ConnectionFastenersMutation::ChangeConnWeldsBetaW(change_conn_welds_beta_w::ChangeConnWeldsBetaW { connection_id, new_welds_beta_w })),
        En1999MutationDsl::ChangeConnWeldsDirection { connection_id, new_welds_direction } => En1999Mutation::ConnectionFasteners(ConnectionFastenersMutation::ChangeConnWeldsDirection(change_conn_welds_direction::ChangeConnWeldsDirection { connection_id, new_welds_direction })),
        En1999MutationDsl::ChangeConnWeldsHazExtent { connection_id, new_welds_haz_extent } => En1999Mutation::ConnectionFasteners(ConnectionFastenersMutation::ChangeConnWeldsHazExtent(change_conn_welds_haz_extent::ChangeConnWeldsHazExtent { connection_id, new_welds_haz_extent })),
        En1999MutationDsl::ChangeConnActionKind { connection_id, action_id, new_kind } => En1999Mutation::ConnectionAction(ConnectionActionMutation::ChangeConnActionKind(change_conn_action_kind::ChangeConnActionKind { connection_id, action_id, new_kind })),
        En1999MutationDsl::ChangeConnActionCategory { connection_id, action_id, new_category } => En1999Mutation::ConnectionAction(ConnectionActionMutation::ChangeConnActionCategory(change_conn_action_category::ChangeConnActionCategory { connection_id, action_id, new_category })),
        En1999MutationDsl::ChangeConnActionSource { connection_id, action_id, new_source } => En1999Mutation::ConnectionAction(ConnectionActionMutation::ChangeConnActionSource(change_conn_action_source::ChangeConnActionSource { connection_id, action_id, new_source })),
        En1999MutationDsl::ChangeConnActionGKLine { connection_id, action_id, new_g_k_line } => En1999Mutation::ConnectionAction(ConnectionActionMutation::ChangeConnActionGKLine(change_conn_action_g_k_line::ChangeConnActionGKLine { connection_id, action_id, new_g_k_line })),
        En1999MutationDsl::ChangeConnActionQKLine { connection_id, action_id, new_q_k_line } => En1999Mutation::ConnectionAction(ConnectionActionMutation::ChangeConnActionQKLine(change_conn_action_q_k_line::ChangeConnActionQKLine { connection_id, action_id, new_q_k_line })),
        En1999MutationDsl::ChangeConnActionNK { connection_id, action_id, new_n_k } => En1999Mutation::ConnectionAction(ConnectionActionMutation::ChangeConnActionNK(change_conn_action_n_k::ChangeConnActionNK { connection_id, action_id, new_n_k })),
        En1999MutationDsl::ChangeConnActionVYK { connection_id, action_id, new_v_y_k } => En1999Mutation::ConnectionAction(ConnectionActionMutation::ChangeConnActionVYK(change_conn_action_v_y_k::ChangeConnActionVYK { connection_id, action_id, new_v_y_k })),
        En1999MutationDsl::ChangeConnActionVZK { connection_id, action_id, new_v_z_k } => En1999Mutation::ConnectionComponents(ConnectionComponentsMutation::ChangeConnActionVZK(change_conn_action_v_z_k::ChangeConnActionVZK { connection_id, action_id, new_v_z_k })),
        En1999MutationDsl::ChangeConnActionMYK { connection_id, action_id, new_m_y_k } => En1999Mutation::ConnectionComponents(ConnectionComponentsMutation::ChangeConnActionMYK(change_conn_action_m_y_k::ChangeConnActionMYK { connection_id, action_id, new_m_y_k })),
        En1999MutationDsl::ChangeConnActionMZK { connection_id, action_id, new_m_z_k } => En1999Mutation::ConnectionComponents(ConnectionComponentsMutation::ChangeConnActionMZK(change_conn_action_m_z_k::ChangeConnActionMZK { connection_id, action_id, new_m_z_k })),
        En1999MutationDsl::ChangeConnActionTorsionK { connection_id, action_id, new_torsion_k } => En1999Mutation::ConnectionComponents(ConnectionComponentsMutation::ChangeConnActionTorsionK(change_conn_action_torsion_k::ChangeConnActionTorsionK { connection_id, action_id, new_torsion_k })),
        En1999MutationDsl::ChangeConnActionLocalLoadK { connection_id, action_id, new_local_load_k } => En1999Mutation::ConnectionComponents(ConnectionComponentsMutation::ChangeConnActionLocalLoadK(change_conn_action_local_load_k::ChangeConnActionLocalLoadK { connection_id, action_id, new_local_load_k })),
        En1999MutationDsl::ChangeFireMemberId { fire_scenario_id, new_member_id } => En1999Mutation::FireScenario(FireScenarioMutation::ChangeFireMemberId(change_fire_member_id::ChangeFireMemberId { fire_scenario_id, new_member_id })),
        En1999MutationDsl::ChangeFireThetaA { fire_scenario_id, new_theta_a } => En1999Mutation::FireScenario(FireScenarioMutation::ChangeFireThetaA(change_fire_theta_a::ChangeFireThetaA { fire_scenario_id, new_theta_a })),
        En1999MutationDsl::ChangeFireDurationS { fire_scenario_id, new_duration_s } => En1999Mutation::FireScenario(FireScenarioMutation::ChangeFireDurationS(change_fire_duration_s::ChangeFireDurationS { fire_scenario_id, new_duration_s })),
        En1999MutationDsl::ChangeFatigueMemberId { fatigue_detail_id, new_member_id } => En1999Mutation::FatigueDetail(FatigueDetailMutation::ChangeFatigueMemberId(change_fatigue_member_id::ChangeFatigueMemberId { fatigue_detail_id, new_member_id })),
        En1999MutationDsl::ChangeFatigueDetailCategory { fatigue_detail_id, new_detail_category } => En1999Mutation::FatigueDetail(FatigueDetailMutation::ChangeFatigueDetailCategory(change_fatigue_detail_category::ChangeFatigueDetailCategory { fatigue_detail_id, new_detail_category })),
        En1999MutationDsl::ChangeFatigueDeltaSigmaC { fatigue_detail_id, new_delta_sigma_c } => En1999Mutation::FatigueDetail(FatigueDetailMutation::ChangeFatigueDeltaSigmaC(change_fatigue_delta_sigma_c::ChangeFatigueDeltaSigmaC { fatigue_detail_id, new_delta_sigma_c })),
        En1999MutationDsl::ChangeFatigueDeltaSigmaEd { fatigue_detail_id, new_delta_sigma_ed } => En1999Mutation::FatigueDetail(FatigueDetailMutation::ChangeFatigueDeltaSigmaEd(change_fatigue_delta_sigma_ed::ChangeFatigueDeltaSigmaEd { fatigue_detail_id, new_delta_sigma_ed })),
        En1999MutationDsl::ChangeFatigueNCycles { fatigue_detail_id, new_n_cycles } => En1999Mutation::FatigueDetail(FatigueDetailMutation::ChangeFatigueNCycles(change_fatigue_n_cycles::ChangeFatigueNCycles { fatigue_detail_id, new_n_cycles })),
        En1999MutationDsl::ChangeFatigueM1 { fatigue_detail_id, new_m1 } => En1999Mutation::FatigueDetail(FatigueDetailMutation::ChangeFatigueM1(change_fatigue_m1::ChangeFatigueM1 { fatigue_detail_id, new_m1 })),
        En1999MutationDsl::ChangeFatigueM2 { fatigue_detail_id, new_m2 } => En1999Mutation::FatigueDetail(FatigueDetailMutation::ChangeFatigueM2(change_fatigue_m2::ChangeFatigueM2 { fatigue_detail_id, new_m2 })),
        En1999MutationDsl::ChangeSheetMaterialId { cold_formed_id, new_material_id } => En1999Mutation::ColdFormed(ColdFormedMutation::ChangeSheetMaterialId(change_sheet_material_id::ChangeSheetMaterialId { cold_formed_id, new_material_id })),
        En1999MutationDsl::ChangeSheetThickness { cold_formed_id, new_thickness } => En1999Mutation::ColdFormed(ColdFormedMutation::ChangeSheetThickness(change_sheet_thickness::ChangeSheetThickness { cold_formed_id, new_thickness })),
        En1999MutationDsl::ChangeSheetWidth { cold_formed_id, new_width } => En1999Mutation::ColdFormed(ColdFormedMutation::ChangeSheetWidth(change_sheet_width::ChangeSheetWidth { cold_formed_id, new_width })),
        En1999MutationDsl::ChangeSheetSpan { cold_formed_id, new_span } => En1999Mutation::ColdFormed(ColdFormedMutation::ChangeSheetSpan(change_sheet_span::ChangeSheetSpan { cold_formed_id, new_span })),
        En1999MutationDsl::ChangeSheetWelded { cold_formed_id, new_welded } => En1999Mutation::ColdFormed(ColdFormedMutation::ChangeSheetWelded(change_sheet_welded::ChangeSheetWelded { cold_formed_id, new_welded })),
        En1999MutationDsl::ChangeSheetActionKind { cold_formed_id, action_id, new_kind } => En1999Mutation::ColdFormedAction(ColdFormedActionMutation::ChangeSheetActionKind(change_sheet_action_kind::ChangeSheetActionKind { cold_formed_id, action_id, new_kind })),
        En1999MutationDsl::ChangeSheetActionCategory { cold_formed_id, action_id, new_category } => En1999Mutation::ColdFormedAction(ColdFormedActionMutation::ChangeSheetActionCategory(change_sheet_action_category::ChangeSheetActionCategory { cold_formed_id, action_id, new_category })),
        En1999MutationDsl::ChangeSheetActionSource { cold_formed_id, action_id, new_source } => En1999Mutation::ColdFormedAction(ColdFormedActionMutation::ChangeSheetActionSource(change_sheet_action_source::ChangeSheetActionSource { cold_formed_id, action_id, new_source })),
        En1999MutationDsl::ChangeSheetActionGKLine { cold_formed_id, action_id, new_g_k_line } => En1999Mutation::ColdFormedAction(ColdFormedActionMutation::ChangeSheetActionGKLine(change_sheet_action_g_k_line::ChangeSheetActionGKLine { cold_formed_id, action_id, new_g_k_line })),
        En1999MutationDsl::ChangeSheetActionQKLine { cold_formed_id, action_id, new_q_k_line } => En1999Mutation::ColdFormedAction(ColdFormedActionMutation::ChangeSheetActionQKLine(change_sheet_action_q_k_line::ChangeSheetActionQKLine { cold_formed_id, action_id, new_q_k_line })),
        En1999MutationDsl::ChangeSheetActionNK { cold_formed_id, action_id, new_n_k } => En1999Mutation::ColdFormedAction(ColdFormedActionMutation::ChangeSheetActionNK(change_sheet_action_n_k::ChangeSheetActionNK { cold_formed_id, action_id, new_n_k })),
        En1999MutationDsl::ChangeSheetActionVYK { cold_formed_id, action_id, new_v_y_k } => En1999Mutation::ColdFormedAction(ColdFormedActionMutation::ChangeSheetActionVYK(change_sheet_action_v_y_k::ChangeSheetActionVYK { cold_formed_id, action_id, new_v_y_k })),
        En1999MutationDsl::ChangeSheetActionVZK { cold_formed_id, action_id, new_v_z_k } => En1999Mutation::ColdFormedActions(ColdFormedActionsMutation::ChangeSheetActionVZK(change_sheet_action_v_z_k::ChangeSheetActionVZK { cold_formed_id, action_id, new_v_z_k })),
        En1999MutationDsl::ChangeSheetActionMYK { cold_formed_id, action_id, new_m_y_k } => En1999Mutation::ColdFormedActions(ColdFormedActionsMutation::ChangeSheetActionMYK(change_sheet_action_m_y_k::ChangeSheetActionMYK { cold_formed_id, action_id, new_m_y_k })),
        En1999MutationDsl::ChangeSheetActionMZK { cold_formed_id, action_id, new_m_z_k } => En1999Mutation::ColdFormedActions(ColdFormedActionsMutation::ChangeSheetActionMZK(change_sheet_action_m_z_k::ChangeSheetActionMZK { cold_formed_id, action_id, new_m_z_k })),
        En1999MutationDsl::ChangeSheetActionTorsionK { cold_formed_id, action_id, new_torsion_k } => En1999Mutation::ColdFormedActions(ColdFormedActionsMutation::ChangeSheetActionTorsionK(change_sheet_action_torsion_k::ChangeSheetActionTorsionK { cold_formed_id, action_id, new_torsion_k })),
        En1999MutationDsl::ChangeSheetActionLocalLoadK { cold_formed_id, action_id, new_local_load_k } => En1999Mutation::ColdFormedActions(ColdFormedActionsMutation::ChangeSheetActionLocalLoadK(change_sheet_action_local_load_k::ChangeSheetActionLocalLoadK { cold_formed_id, action_id, new_local_load_k })),
        En1999MutationDsl::ChangeShellMaterialId { shell_id, new_material_id } => En1999Mutation::Shell(ShellMutation::ChangeShellMaterialId(change_shell_material_id::ChangeShellMaterialId { shell_id, new_material_id })),
        En1999MutationDsl::ChangeShellRadius { shell_id, new_radius } => En1999Mutation::Shell(ShellMutation::ChangeShellRadius(change_shell_radius::ChangeShellRadius { shell_id, new_radius })),
        En1999MutationDsl::ChangeShellThickness { shell_id, new_thickness } => En1999Mutation::Shell(ShellMutation::ChangeShellThickness(change_shell_thickness::ChangeShellThickness { shell_id, new_thickness })),
        En1999MutationDsl::ChangeShellLength { shell_id, new_length } => En1999Mutation::Shell(ShellMutation::ChangeShellLength(change_shell_length::ChangeShellLength { shell_id, new_length })),
        En1999MutationDsl::ChangeShellWelded { shell_id, new_welded } => En1999Mutation::Shell(ShellMutation::ChangeShellWelded(change_shell_welded::ChangeShellWelded { shell_id, new_welded })),
        En1999MutationDsl::ChangeShellFabricationClass { shell_id, new_fabrication_class } => En1999Mutation::Shell(ShellMutation::ChangeShellFabricationClass(change_shell_fabrication_class::ChangeShellFabricationClass { shell_id, new_fabrication_class })),
        En1999MutationDsl::ChangeShellActionKind { shell_id, action_id, new_kind } => En1999Mutation::ShellAction(ShellActionMutation::ChangeShellActionKind(change_shell_action_kind::ChangeShellActionKind { shell_id, action_id, new_kind })),
        En1999MutationDsl::ChangeShellActionCategory { shell_id, action_id, new_category } => En1999Mutation::ShellAction(ShellActionMutation::ChangeShellActionCategory(change_shell_action_category::ChangeShellActionCategory { shell_id, action_id, new_category })),
        En1999MutationDsl::ChangeShellActionSource { shell_id, action_id, new_source } => En1999Mutation::ShellAction(ShellActionMutation::ChangeShellActionSource(change_shell_action_source::ChangeShellActionSource { shell_id, action_id, new_source })),
        En1999MutationDsl::ChangeShellActionGKLine { shell_id, action_id, new_g_k_line } => En1999Mutation::ShellAction(ShellActionMutation::ChangeShellActionGKLine(change_shell_action_g_k_line::ChangeShellActionGKLine { shell_id, action_id, new_g_k_line })),
        En1999MutationDsl::ChangeShellActionQKLine { shell_id, action_id, new_q_k_line } => En1999Mutation::ShellAction(ShellActionMutation::ChangeShellActionQKLine(change_shell_action_q_k_line::ChangeShellActionQKLine { shell_id, action_id, new_q_k_line })),
        En1999MutationDsl::ChangeShellActionNK { shell_id, action_id, new_n_k } => En1999Mutation::ShellAction(ShellActionMutation::ChangeShellActionNK(change_shell_action_n_k::ChangeShellActionNK { shell_id, action_id, new_n_k })),
        En1999MutationDsl::ChangeShellActionVYK { shell_id, action_id, new_v_y_k } => En1999Mutation::ShellAction(ShellActionMutation::ChangeShellActionVYK(change_shell_action_v_y_k::ChangeShellActionVYK { shell_id, action_id, new_v_y_k })),
        En1999MutationDsl::ChangeShellActionVZK { shell_id, action_id, new_v_z_k } => En1999Mutation::ShellActionComponents(ShellActionComponentsMutation::ChangeShellActionVZK(change_shell_action_v_z_k::ChangeShellActionVZK { shell_id, action_id, new_v_z_k })),
        En1999MutationDsl::ChangeShellActionMYK { shell_id, action_id, new_m_y_k } => En1999Mutation::ShellActionComponents(ShellActionComponentsMutation::ChangeShellActionMYK(change_shell_action_m_y_k::ChangeShellActionMYK { shell_id, action_id, new_m_y_k })),
        En1999MutationDsl::ChangeShellActionMZK { shell_id, action_id, new_m_z_k } => En1999Mutation::ShellActionComponents(ShellActionComponentsMutation::ChangeShellActionMZK(change_shell_action_m_z_k::ChangeShellActionMZK { shell_id, action_id, new_m_z_k })),
        En1999MutationDsl::ChangeShellActionTorsionK { shell_id, action_id, new_torsion_k } => En1999Mutation::ShellActionComponents(ShellActionComponentsMutation::ChangeShellActionTorsionK(change_shell_action_torsion_k::ChangeShellActionTorsionK { shell_id, action_id, new_torsion_k })),
        En1999MutationDsl::ChangeShellActionLocalLoadK { shell_id, action_id, new_local_load_k } => En1999Mutation::ShellActionComponents(ShellActionComponentsMutation::ChangeShellActionLocalLoadK(change_shell_action_local_load_k::ChangeShellActionLocalLoadK { shell_id, action_id, new_local_load_k })),
        En1999MutationDsl::ChangeWeldRunMemberId { weld_run_id, new_member_id } => En1999Mutation::WeldRun(WeldRunMutation::ChangeWeldRunMemberId(change_weld_run_member_id::ChangeWeldRunMemberId { weld_run_id, new_member_id })),
        En1999MutationDsl::ChangeWeldRunElementId { weld_run_id, new_element_id } => En1999Mutation::WeldRun(WeldRunMutation::ChangeWeldRunElementId(change_weld_run_element_id::ChangeWeldRunElementId { weld_run_id, new_element_id })),
        En1999MutationDsl::ChangeWeldRunStart { weld_run_id, new_start } => En1999Mutation::WeldRun(WeldRunMutation::ChangeWeldRunStart(change_weld_run_start::ChangeWeldRunStart { weld_run_id, new_start })),
        En1999MutationDsl::ChangeWeldRunLength { weld_run_id, new_length } => En1999Mutation::WeldRun(WeldRunMutation::ChangeWeldRunLength(change_weld_run_length::ChangeWeldRunLength { weld_run_id, new_length })),
        En1999MutationDsl::ChangeWeldRunOffset { weld_run_id, new_offset } => En1999Mutation::WeldRun(WeldRunMutation::ChangeWeldRunOffset(change_weld_run_offset::ChangeWeldRunOffset { weld_run_id, new_offset })),
        En1999MutationDsl::ChangeWeldRunThroat { weld_run_id, new_throat } => En1999Mutation::WeldRun(WeldRunMutation::ChangeWeldRunThroat(change_weld_run_throat::ChangeWeldRunThroat { weld_run_id, new_throat })),
        En1999MutationDsl::ChangeWeldRunProcess { weld_run_id, new_process } => En1999Mutation::WeldRun(WeldRunMutation::ChangeWeldRunProcess(change_weld_run_process::ChangeWeldRunProcess { weld_run_id, new_process })),
        En1999MutationDsl::ChangeWeldRunTJunction { weld_run_id, new_t_junction } => En1999Mutation::WeldRunProcess(WeldRunProcessMutation::ChangeWeldRunTJunction(change_weld_run_t_junction::ChangeWeldRunTJunction { weld_run_id, new_t_junction })),
        En1999MutationDsl::ChangeWeldRunDirection { weld_run_id, new_direction } => En1999Mutation::WeldRunProcess(WeldRunProcessMutation::ChangeWeldRunDirection(change_weld_run_direction::ChangeWeldRunDirection { weld_run_id, new_direction })),
        En1999MutationDsl::ChangeWeldRunHazExtent { weld_run_id, new_haz_extent } => En1999Mutation::WeldRunProcess(WeldRunProcessMutation::ChangeWeldRunHazExtent(change_weld_run_haz_extent::ChangeWeldRunHazExtent { weld_run_id, new_haz_extent })),
        En1999MutationDsl::ChangeVertexSectionId { outline_vertex_id, new_section_id } => En1999Mutation::OutlineVertex(OutlineVertexMutation::ChangeVertexSectionId(change_vertex_section_id::ChangeVertexSectionId { outline_vertex_id, new_section_id })),
        En1999MutationDsl::ChangeVertexRing { outline_vertex_id, new_ring } => En1999Mutation::OutlineVertex(OutlineVertexMutation::ChangeVertexRing(change_vertex_ring::ChangeVertexRing { outline_vertex_id, new_ring })),
        En1999MutationDsl::ChangeVertexElementId { outline_vertex_id, new_element_id } => En1999Mutation::OutlineVertex(OutlineVertexMutation::ChangeVertexElementId(change_vertex_element_id::ChangeVertexElementId { outline_vertex_id, new_element_id })),
        En1999MutationDsl::ChangeVertexY { outline_vertex_id, new_y } => En1999Mutation::OutlineVertex(OutlineVertexMutation::ChangeVertexY(change_vertex_y::ChangeVertexY { outline_vertex_id, new_y })),
        En1999MutationDsl::ChangeVertexZ { outline_vertex_id, new_z } => En1999Mutation::OutlineVertex(OutlineVertexMutation::ChangeVertexZ(change_vertex_z::ChangeVertexZ { outline_vertex_id, new_z })),
        En1999MutationDsl::ChangePlacementX { id, new_x } => En1999Mutation::Placement(PlacementMutation::ChangePlacementX(change_placement_x::ChangePlacementX { id, new_x })),
        En1999MutationDsl::ChangePlacementY { id, new_y } => En1999Mutation::Placement(PlacementMutation::ChangePlacementY(change_placement_y::ChangePlacementY { id, new_y })),
        En1999MutationDsl::ChangePlacementZ { id, new_z } => En1999Mutation::Placement(PlacementMutation::ChangePlacementZ(change_placement_z::ChangePlacementZ { id, new_z })),
        En1999MutationDsl::ChangePlacementYaw { id, new_yaw } => En1999Mutation::Placement(PlacementMutation::ChangePlacementYaw(change_placement_yaw::ChangePlacementYaw { id, new_yaw })),
        En1999MutationDsl::InsertWeldRun { index, payload_json } => En1999Mutation::DetailRows(DetailRowsMutation::InsertWeldRun(insert_weld_run::InsertWeldRun { index, weld_run: from_json::<WeldRun>(&payload_json) })),
        En1999MutationDsl::RemoveWeldRun { id } => En1999Mutation::DetailRows(DetailRowsMutation::RemoveWeldRun(remove_weld_run::RemoveWeldRun { id })),
        En1999MutationDsl::InsertOutlineVertex { index, payload_json } => En1999Mutation::DetailRows(DetailRowsMutation::InsertOutlineVertex(insert_outline_vertex::InsertOutlineVertex { index, outline_vertex: from_json::<SectionVertex>(&payload_json) })),
        En1999MutationDsl::RemoveOutlineVertex { id } => En1999Mutation::DetailRows(DetailRowsMutation::RemoveOutlineVertex(remove_outline_vertex::RemoveOutlineVertex { id })),
        En1999MutationDsl::InsertPlacement { index, payload_json } => En1999Mutation::DetailRows(DetailRowsMutation::InsertPlacement(insert_placement::InsertPlacement { index, placement: from_json::<Placement>(&payload_json) })),
        En1999MutationDsl::RemovePlacement { id } => En1999Mutation::DetailRows(DetailRowsMutation::RemovePlacement(remove_placement::RemovePlacement { id })),
        En1999MutationDsl::InsertMaterial { index, payload_json } => En1999Mutation::CollectionRows(CollectionRowsMutation::InsertMaterial(insert_material::InsertMaterial { index, material: from_json::<AluminiumMaterial>(&payload_json) })),
        En1999MutationDsl::RemoveMaterial { id } => En1999Mutation::CollectionRows(CollectionRowsMutation::RemoveMaterial(remove_material::RemoveMaterial { id })),
        En1999MutationDsl::InsertSection { index, payload_json } => En1999Mutation::CollectionRows(CollectionRowsMutation::InsertSection(insert_section::InsertSection { index, section: from_json::<AluminiumSection>(&payload_json) })),
        En1999MutationDsl::RemoveSection { id } => En1999Mutation::CollectionRows(CollectionRowsMutation::RemoveSection(remove_section::RemoveSection { id })),
        En1999MutationDsl::InsertConnection { index, payload_json } => En1999Mutation::RowsConnectionShell(RowsConnectionShellMutation::InsertConnection(insert_connection::InsertConnection { index, connection: from_json::<AluminiumConnection>(&payload_json) })),
        En1999MutationDsl::RemoveConnection { id } => En1999Mutation::RowsConnectionShell(RowsConnectionShellMutation::RemoveConnection(remove_connection::RemoveConnection { id })),
        En1999MutationDsl::InsertFireScenario { index, payload_json } => En1999Mutation::ScenarioRows(ScenarioRowsMutation::InsertFireScenario(insert_fire_scenario::InsertFireScenario { index, fire_scenario: from_json::<FireScenario>(&payload_json) })),
        En1999MutationDsl::RemoveFireScenario { id } => En1999Mutation::ScenarioRows(ScenarioRowsMutation::RemoveFireScenario(remove_fire_scenario::RemoveFireScenario { id })),
        En1999MutationDsl::InsertFatigueDetail { index, payload_json } => En1999Mutation::ScenarioRows(ScenarioRowsMutation::InsertFatigueDetail(insert_fatigue_detail::InsertFatigueDetail { index, fatigue_detail: from_json::<FatigueDetail>(&payload_json) })),
        En1999MutationDsl::RemoveFatigueDetail { id } => En1999Mutation::ScenarioRows(ScenarioRowsMutation::RemoveFatigueDetail(remove_fatigue_detail::RemoveFatigueDetail { id })),
        En1999MutationDsl::InsertColdFormedSheet { index, payload_json } => En1999Mutation::ScenarioRows(ScenarioRowsMutation::InsertColdFormedSheet(insert_cold_formed_sheet::InsertColdFormedSheet { index, cold_formed_sheet: from_json::<ColdFormedSheet>(&payload_json) })),
        En1999MutationDsl::RemoveColdFormedSheet { id } => En1999Mutation::ScenarioRows(ScenarioRowsMutation::RemoveColdFormedSheet(remove_cold_formed_sheet::RemoveColdFormedSheet { id })),
        En1999MutationDsl::InsertShell { index, payload_json } => En1999Mutation::RowsConnectionShell(RowsConnectionShellMutation::InsertShell(insert_shell::InsertShell { index, shell: from_json::<AluminiumShell>(&payload_json) })),
        En1999MutationDsl::RemoveShell { id } => En1999Mutation::RowsConnectionShell(RowsConnectionShellMutation::RemoveShell(remove_shell::RemoveShell { id })),
        En1999MutationDsl::ChangeMemberBucklingLengthY { member_id, new_buckling_length_y } => En1999Mutation::Member(MemberMutation::ChangeMemberBucklingLengthY(change_member_buckling_length_y::ChangeMemberBucklingLengthY { member_id, new_buckling_length_y })),
        En1999MutationDsl::ChangeMemberBucklingLengthT { member_id, new_buckling_length_t } => En1999Mutation::Member(MemberMutation::ChangeMemberBucklingLengthT(change_member_buckling_length_t::ChangeMemberBucklingLengthT { member_id, new_buckling_length_t })),
        En1999MutationDsl::ChangeConnBoltsBoltsPerRow { connection_id, new_bolts_bolts_per_row } => En1999Mutation::Connection(ConnectionMutation::ChangeConnBoltsBoltsPerRow(change_conn_bolts_bolts_per_row::ChangeConnBoltsBoltsPerRow { connection_id, new_bolts_bolts_per_row })),
        En1999MutationDsl::ChangeCategoryMemberId { fatigue_category_id, new_member_id } => En1999Mutation::FatigueCategory(FatigueCategoryMutation::ChangeCategoryMemberId(change_category_member_id::ChangeCategoryMemberId { fatigue_category_id, new_member_id })),
        En1999MutationDsl::ChangeCategoryElementId { fatigue_category_id, new_element_id } => En1999Mutation::FatigueCategory(FatigueCategoryMutation::ChangeCategoryElementId(change_category_element_id::ChangeCategoryElementId { fatigue_category_id, new_element_id })),
        En1999MutationDsl::ChangeCategoryDetailCategory { fatigue_category_id, new_detail_category } => En1999Mutation::FatigueCategory(FatigueCategoryMutation::ChangeCategoryDetailCategory(change_category_detail_category::ChangeCategoryDetailCategory { fatigue_category_id, new_detail_category })),
        En1999MutationDsl::ChangeCategoryDetailType { fatigue_category_id, new_detail_type } => En1999Mutation::FatigueCategory(FatigueCategoryMutation::ChangeCategoryDetailType(change_category_detail_type::ChangeCategoryDetailType { fatigue_category_id, new_detail_type })),
        En1999MutationDsl::ChangeCategoryLocationX { fatigue_category_id, new_location_x } => En1999Mutation::FatigueCategory(FatigueCategoryMutation::ChangeCategoryLocationX(change_category_location_x::ChangeCategoryLocationX { fatigue_category_id, new_location_x })),
        En1999MutationDsl::ChangeCategoryM1 { fatigue_category_id, new_m1 } => En1999Mutation::FatigueCategory(FatigueCategoryMutation::ChangeCategoryM1(change_category_m1::ChangeCategoryM1 { fatigue_category_id, new_m1 })),
        En1999MutationDsl::ChangeCategoryM2 { fatigue_category_id, new_m2 } => En1999Mutation::FatigueCategory(FatigueCategoryMutation::ChangeCategoryM2(change_category_m2::ChangeCategoryM2 { fatigue_category_id, new_m2 })),
        En1999MutationDsl::ChangePatchSubjectId { patch_load_id, new_subject_id } => En1999Mutation::PatchLoad(PatchLoadMutation::ChangePatchSubjectId(change_patch_subject_id::ChangePatchSubjectId { patch_load_id, new_subject_id })),
        En1999MutationDsl::ChangePatchPosition { patch_load_id, new_position } => En1999Mutation::PatchLoad(PatchLoadMutation::ChangePatchPosition(change_patch_position::ChangePatchPosition { patch_load_id, new_position })),
        En1999MutationDsl::ChangePatchX { patch_load_id, new_x } => En1999Mutation::PatchLoad(PatchLoadMutation::ChangePatchX(change_patch_x::ChangePatchX { patch_load_id, new_x })),
        En1999MutationDsl::ChangePatchBearingLength { patch_load_id, new_bearing_length } => En1999Mutation::PatchLoad(PatchLoadMutation::ChangePatchBearingLength(change_patch_bearing_length::ChangePatchBearingLength { patch_load_id, new_bearing_length })),
        En1999MutationDsl::ChangePatchWebHeight { patch_load_id, new_web_height } => En1999Mutation::PatchLoad(PatchLoadMutation::ChangePatchWebHeight(change_patch_web_height::ChangePatchWebHeight { patch_load_id, new_web_height })),
        En1999MutationDsl::ChangePatchWebAngle { patch_load_id, new_web_angle } => En1999Mutation::PatchLoad(PatchLoadMutation::ChangePatchWebAngle(change_patch_web_angle::ChangePatchWebAngle { patch_load_id, new_web_angle })),
        En1999MutationDsl::ChangePatchCornerRadius { patch_load_id, new_corner_radius } => En1999Mutation::PatchLoad(PatchLoadMutation::ChangePatchCornerRadius(change_patch_corner_radius::ChangePatchCornerRadius { patch_load_id, new_corner_radius })),
        En1999MutationDsl::ChangePatchLoad { patch_load_id, new_load } => En1999Mutation::PatchLoadLoad(PatchLoadLoadMutation::ChangePatchLoad(change_patch_load::ChangePatchLoad { patch_load_id, new_load })),
        En1999MutationDsl::ChangeRingShellId { ring_stiffener_id, new_shell_id } => En1999Mutation::RingStiffener(RingStiffenerMutation::ChangeRingShellId(change_ring_shell_id::ChangeRingShellId { ring_stiffener_id, new_shell_id })),
        En1999MutationDsl::ChangeRingX { ring_stiffener_id, new_x } => En1999Mutation::RingStiffener(RingStiffenerMutation::ChangeRingX(change_ring_x::ChangeRingX { ring_stiffener_id, new_x })),
        En1999MutationDsl::ChangeRingDepth { ring_stiffener_id, new_depth } => En1999Mutation::RingStiffener(RingStiffenerMutation::ChangeRingDepth(change_ring_depth::ChangeRingDepth { ring_stiffener_id, new_depth })),
        En1999MutationDsl::ChangeRingThickness { ring_stiffener_id, new_thickness } => En1999Mutation::RingStiffener(RingStiffenerMutation::ChangeRingThickness(change_ring_thickness::ChangeRingThickness { ring_stiffener_id, new_thickness })),
        En1999MutationDsl::ChangeRingInternal { ring_stiffener_id, new_internal } => En1999Mutation::RingStiffener(RingStiffenerMutation::ChangeRingInternal(change_ring_internal::ChangeRingInternal { ring_stiffener_id, new_internal })),
        En1999MutationDsl::InsertFatigueCategory { index, payload_json } => En1999Mutation::RowsFatigueCategory(RowsFatigueCategoryMutation::InsertFatigueCategory(insert_fatigue_category::InsertFatigueCategory { index, fatigue_category: from_json::<FatigueCategory>(&payload_json) })),
        En1999MutationDsl::RemoveFatigueCategory { id } => En1999Mutation::RowsFatigueCategory(RowsFatigueCategoryMutation::RemoveFatigueCategory(remove_fatigue_category::RemoveFatigueCategory { id })),
        En1999MutationDsl::InsertPatchLoad { index, payload_json } => En1999Mutation::RowsPatchLoad(RowsPatchLoadMutation::InsertPatchLoad(insert_patch_load::InsertPatchLoad { index, patch_load: from_json::<PatchLoad>(&payload_json) })),
        En1999MutationDsl::RemovePatchLoad { id } => En1999Mutation::RowsPatchLoad(RowsPatchLoadMutation::RemovePatchLoad(remove_patch_load::RemovePatchLoad { id })),
        En1999MutationDsl::InsertRingStiffener { index, payload_json } => En1999Mutation::RowsRingStiffener(RowsRingStiffenerMutation::InsertRingStiffener(insert_ring_stiffener::InsertRingStiffener { index, ring_stiffener: from_json::<RingStiffener>(&payload_json) })),
        En1999MutationDsl::RemoveRingStiffener { id } => En1999Mutation::RowsRingStiffener(RowsRingStiffenerMutation::RemoveRingStiffener(remove_ring_stiffener::RemoveRingStiffener { id })),
        En1999MutationDsl::InsertSheetProfile { index, payload_json } => En1999Mutation::SheetProfiles(SheetProfilesMutation::InsertSheetProfile(insert_sheet_profile::InsertSheetProfile { index, sheet_profile: from_json::<SheetProfile>(&payload_json) })),
        En1999MutationDsl::RemoveSheetProfile { id } => En1999Mutation::SheetProfiles(SheetProfilesMutation::RemoveSheetProfile(remove_sheet_profile::RemoveSheetProfile { id })),
        En1999MutationDsl::InsertFireInsulation { index, payload_json } => En1999Mutation::FireInsulations(FireInsulationsMutation::InsertFireInsulation(insert_fire_insulation::InsertFireInsulation { index, fire_insulation: from_json::<FireInsulation>(&payload_json) })),
        En1999MutationDsl::RemoveFireInsulation { id } => En1999Mutation::FireInsulations(FireInsulationsMutation::RemoveFireInsulation(remove_fire_insulation::RemoveFireInsulation { id })),
        En1999MutationDsl::InsertMemberAction { member_id, index, payload_json } => En1999Mutation::RowsMemberAction(RowsMemberActionMutation::InsertMemberAction(insert_member_action::InsertMemberAction { member_id, index, action: from_json::<MemberAction>(&payload_json) })),
        En1999MutationDsl::RemoveMemberAction { member_id, id } => En1999Mutation::RowsMemberAction(RowsMemberActionMutation::RemoveMemberAction(remove_member_action::RemoveMemberAction { member_id, id })),
        En1999MutationDsl::InsertConnectionAction { connection_id, index, payload_json } => En1999Mutation::RowsConnectionAction(RowsConnectionActionMutation::InsertConnectionAction(insert_connection_action::InsertConnectionAction { connection_id, index, action: from_json::<MemberAction>(&payload_json) })),
        En1999MutationDsl::RemoveConnectionAction { connection_id, id } => En1999Mutation::RowsConnectionAction(RowsConnectionActionMutation::RemoveConnectionAction(remove_connection_action::RemoveConnectionAction { connection_id, id })),
        En1999MutationDsl::InsertSectionElement { section_id, index, payload_json } => En1999Mutation::RowsSectionElement(RowsSectionElementMutation::InsertSectionElement(insert_section_element::InsertSectionElement { section_id, index, element: from_json::<PlateElement>(&payload_json) })),
        En1999MutationDsl::RemoveSectionElement { section_id, id } => En1999Mutation::RowsSectionElement(RowsSectionElementMutation::RemoveSectionElement(remove_section_element::RemoveSectionElement { section_id, id })),
        En1999MutationDsl::InsertSheetAction { cold_formed_id, index, payload_json } => En1999Mutation::RowsSheetAction(RowsSheetActionMutation::InsertSheetAction(insert_sheet_action::InsertSheetAction { cold_formed_id, index, action: from_json::<MemberAction>(&payload_json) })),
        En1999MutationDsl::RemoveSheetAction { cold_formed_id, id } => En1999Mutation::RowsSheetAction(RowsSheetActionMutation::RemoveSheetAction(remove_sheet_action::RemoveSheetAction { cold_formed_id, id })),
        En1999MutationDsl::InsertShellAction { shell_id, index, payload_json } => En1999Mutation::RowsShellAction(RowsShellActionMutation::InsertShellAction(insert_shell_action::InsertShellAction { shell_id, index, action: from_json::<MemberAction>(&payload_json) })),
        En1999MutationDsl::RemoveShellAction { shell_id, id } => En1999Mutation::RowsShellAction(RowsShellActionMutation::RemoveShellAction(remove_shell_action::RemoveShellAction { shell_id, id })),
        En1999MutationDsl::ChangeTransverseGirderId { transverse_stiffener_id, new_girder_id } => En1999Mutation::TransverseStiffener(TransverseStiffenerMutation::ChangeTransverseGirderId(change_transverse_girder_id::ChangeTransverseGirderId { transverse_stiffener_id, new_girder_id })),
        En1999MutationDsl::ChangeSheetProfileSheetId { sheet_profile_id, new_sheet_id } => En1999Mutation::SheetProfiles(SheetProfilesMutation::ChangeSheetProfileSheetId(change_sheet_profile_sheet_id::ChangeSheetProfileSheetId { sheet_profile_id, new_sheet_id })),
        En1999MutationDsl::ChangeFireInsulationFireId { fire_insulation_id, new_fire_id } => En1999Mutation::FireInsulations(FireInsulationsMutation::ChangeFireInsulationFireId(change_fire_insulation_fire_id::ChangeFireInsulationFireId { fire_insulation_id, new_fire_id })),
        En1999MutationDsl::ChangeTransversePosition { transverse_stiffener_id, new_position } => En1999Mutation::TransverseStiffener(TransverseStiffenerMutation::ChangeTransversePosition(change_transverse_position::ChangeTransversePosition { transverse_stiffener_id, new_position })),
        En1999MutationDsl::ChangeTransverseWidth { transverse_stiffener_id, new_width } => En1999Mutation::TransverseStiffener(TransverseStiffenerMutation::ChangeTransverseWidth(change_transverse_width::ChangeTransverseWidth { transverse_stiffener_id, new_width })),
        En1999MutationDsl::ChangeTransverseThickness { transverse_stiffener_id, new_thickness } => En1999Mutation::TransverseStiffener(TransverseStiffenerMutation::ChangeTransverseThickness(change_transverse_thickness::ChangeTransverseThickness { transverse_stiffener_id, new_thickness })),
        En1999MutationDsl::ChangeConnLoadEccentricity { aluminium_connection_id, new_load_eccentricity } => En1999Mutation::TransverseStiffener(TransverseStiffenerMutation::ChangeConnLoadEccentricity(change_conn_load_eccentricity::ChangeConnLoadEccentricity { aluminium_connection_id, new_load_eccentricity })),
        En1999MutationDsl::ChangeConnHoleStagger { aluminium_connection_id, new_hole_stagger } => En1999Mutation::TransverseStiffener(TransverseStiffenerMutation::ChangeConnHoleStagger(change_conn_hole_stagger::ChangeConnHoleStagger { aluminium_connection_id, new_hole_stagger })),
        En1999MutationDsl::ChangeSheetProfileWebHeight { sheet_profile_id, new_web_height } => En1999Mutation::SheetProfiles(SheetProfilesMutation::ChangeSheetProfileWebHeight(change_sheet_profile_web_height::ChangeSheetProfileWebHeight { sheet_profile_id, new_web_height })),
        En1999MutationDsl::ChangeSheetProfileBottomFlange { sheet_profile_id, new_bottom_flange } => En1999Mutation::SheetProfiles(SheetProfilesMutation::ChangeSheetProfileBottomFlange(change_sheet_profile_bottom_flange::ChangeSheetProfileBottomFlange { sheet_profile_id, new_bottom_flange })),
        En1999MutationDsl::ChangeSheetProfileTopFlange { sheet_profile_id, new_top_flange } => En1999Mutation::SheetProfiles(SheetProfilesMutation::ChangeSheetProfileTopFlange(change_sheet_profile_top_flange::ChangeSheetProfileTopFlange { sheet_profile_id, new_top_flange })),
        En1999MutationDsl::ChangeSheetProfilePitch { sheet_profile_id, new_pitch } => En1999Mutation::SheetProfiles(SheetProfilesMutation::ChangeSheetProfilePitch(change_sheet_profile_pitch::ChangeSheetProfilePitch { sheet_profile_id, new_pitch })),
        En1999MutationDsl::ChangeFireInsulationDensity { fire_insulation_id, new_density } => En1999Mutation::FireInsulations(FireInsulationsMutation::ChangeFireInsulationDensity(change_fire_insulation_density::ChangeFireInsulationDensity { fire_insulation_id, new_density })),
        En1999MutationDsl::ChangeFireInsulationSpecificHeat { fire_insulation_id, new_specific_heat } => En1999Mutation::FireInsulations(FireInsulationsMutation::ChangeFireInsulationSpecificHeat(change_fire_insulation_specific_heat::ChangeFireInsulationSpecificHeat { fire_insulation_id, new_specific_heat })),
        En1999MutationDsl::ChangeFireInsulationConductivity { fire_insulation_id, new_conductivity } => En1999Mutation::FireInsulations(FireInsulationsMutation::ChangeFireInsulationConductivity(change_fire_insulation_conductivity::ChangeFireInsulationConductivity { fire_insulation_id, new_conductivity })),
        En1999MutationDsl::ChangeFireInsulationThickness { fire_insulation_id, new_thickness } => En1999Mutation::FireInsulations(FireInsulationsMutation::ChangeFireInsulationThickness(change_fire_insulation_thickness::ChangeFireInsulationThickness { fire_insulation_id, new_thickness })),
        En1999MutationDsl::ChangeTransverseSides { transverse_stiffener_id, new_sides } => En1999Mutation::TransverseStiffener(TransverseStiffenerMutation::ChangeTransverseSides(change_transverse_sides::ChangeTransverseSides { transverse_stiffener_id, new_sides })),
        En1999MutationDsl::InsertTransverseStiffener { index, payload_json } => En1999Mutation::RowsStiffener(RowsStiffenerMutation::InsertTransverseStiffener(insert_transverse_stiffener::InsertTransverseStiffener { index, transverse_stiffener: from_json::<TransverseStiffener>(&payload_json) })),
        En1999MutationDsl::RemoveTransverseStiffener { id } => En1999Mutation::RowsStiffener(RowsStiffenerMutation::RemoveTransverseStiffener(remove_transverse_stiffener::RemoveTransverseStiffener { id })),
    }
}

impl OpText for En1999Mutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        Ok(en1999_mutation_from_dsl(<En1999MutationDsl as OpText>::parse_op(line)?))
    }
    fn print_op(&self) -> String {
        <En1999MutationDsl as OpText>::print_op(&en1999_mutation_to_dsl(self))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[allow(unused_imports)]
mod mutations_codec {
use crate::text::*;
use crate::*;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;
use semio_s_artifact_norm_en1999_mut_inputs::change_annex;
use semio_s_artifact_norm_en1999_mut_inputs::change_reliability_class;
use semio_s_artifact_norm_en1999_mut_members::insert_member;
use semio_s_artifact_norm_en1999_mut_members::remove_member;
use semio_s_artifact_norm_en1999_mut_members::change_member_n_ed;
use semio_s_artifact_norm_en1999_mut_members::change_member_m_y_ed;
use semio_s_artifact_norm_en1999_mut_members::change_member_buckling_length;
use semio_s_artifact_norm_en1999_mut_members::change_material_designation;
use semio_s_artifact_norm_en1999_mut_members::change_plate_thickness;
use semio_s_artifact_norm_en1999_mut_members::change_weld_throat;
use semio_s_artifact_norm_en1999_mut_members::change_bolt_count;

pub fn decode_en1999_mutation_json(text: &str) -> Result<En1999Mutation, String> {
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())
}
}
pub use crate::text::mutations_codec::*;

/// 📜️ Describes the artifact mutation dialect.
pub const MUTATION_GRAMMAR_SEMIO: &str = include_str!("📖️mutations.grammar.semio");
/// 🧭️ Identifies the artifact mutation grammar.
pub const MUTATION_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️mutations.grammar.semio");
