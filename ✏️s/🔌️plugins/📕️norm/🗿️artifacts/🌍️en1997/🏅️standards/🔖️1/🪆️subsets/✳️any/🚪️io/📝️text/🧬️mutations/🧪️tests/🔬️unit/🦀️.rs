use crate::text::*;
use semio_s_artifact_norm_en1997_model::compliant_demo;

#[semio_framework_async_macros::async_test]
async fn op_text_round_trips_change_annex() {
    semio_os_store_test_support::assert_op_line_round_trip(&En1997Mutation::Design(DesignMutation::ChangeAnnex(change_annex::ChangeAnnex { new_annex: AnnexChoice::En })));
}

#[semio_framework_async_macros::async_test]
async fn op_text_round_trips_change_design_approach() {
    semio_os_store_test_support::assert_op_line_round_trip(&En1997Mutation::Design(DesignMutation::ChangeDesignApproach(change_design_approach::ChangeDesignApproach {
        new_design_approach: semio_s_artifact_norm_en1997_model::ApproachChoice::Da2,
    })));
}

#[semio_framework_async_macros::async_test]
async fn op_text_round_trips_change_footing_width() {
    semio_os_store_test_support::assert_op_line_round_trip(&En1997Mutation::Foundations(FoundationsMutation::ChangeFootingWidth(change_footing_width::ChangeFootingWidth {
        id: "f1".into(),
        new_width: 2.4,
    })));
}

/// ⚖️ Every variant — full-coverage `OpText` round trip over the closed vocabulary.
#[semio_framework_async_macros::async_test]
async fn every_variant_op_text_round_trips() {
    for mutation in every_mutation() {
        semio_os_store_test_support::assert_op_line_round_trip(&mutation);
    }
}

fn typed_samples(demo: &semio_s_artifact_norm_en1997_model::En1997Snapshot) -> Vec<En1997Mutation> {
    let nested_footings = demo.footings.iter().find(|row| !row.load_cases.is_empty()).expect("demo row with nested rows");
    let nested_piles = demo.piles.iter().find(|row| !row.test_profiles.is_empty()).expect("demo row with nested rows");
    let nested_anchors = demo.anchors.iter().find(|row| !row.tests.is_empty()).expect("demo row with nested rows");
    let nested_lab_tests = demo.lab_tests.iter().find(|row| !row.points.is_empty()).expect("demo row with nested rows");
    vec![
        En1997Mutation::Layer(LayerMutation::ChangeLayerSoilType(change_layer_soil_type::ChangeLayerSoilType { id: demo.layers[0].id.clone(), new_soil_type: semio_s_artifact_norm_en1997_model::SoilType::Clay })),
        En1997Mutation::Layer(LayerMutation::ChangeLayerDepthTop(change_layer_depth_top::ChangeLayerDepthTop { id: demo.layers[0].id.clone(), new_depth_top: 1.5 })),
        En1997Mutation::Layer(LayerMutation::ChangeLayerDepthBottom(change_layer_depth_bottom::ChangeLayerDepthBottom { id: demo.layers[0].id.clone(), new_depth_bottom: 1.5 })),
        En1997Mutation::Layer(LayerMutation::ChangeLayerGamma(change_layer_gamma::ChangeLayerGamma { id: demo.layers[0].id.clone(), new_gamma: 1.5 })),
        En1997Mutation::Layer(LayerMutation::ChangeLayerGammaPrime(change_layer_gamma_prime::ChangeLayerGammaPrime { id: demo.layers[0].id.clone(), new_gamma_prime: 1.5 })),
        En1997Mutation::Layer(LayerMutation::ChangeLayerCohesionEffective(change_layer_cohesion_effective::ChangeLayerCohesionEffective { id: demo.layers[0].id.clone(), new_cohesion_effective: 1.5 })),
        En1997Mutation::Layer(LayerMutation::ChangeLayerCohesionUndrained(change_layer_cohesion_undrained::ChangeLayerCohesionUndrained { id: demo.layers[0].id.clone(), new_cohesion_undrained: 1.5 })),
        En1997Mutation::LayerInvestigation(LayerInvestigationMutation::ChangeLayerPoissonRatio(change_layer_poisson_ratio::ChangeLayerPoissonRatio { id: demo.layers[0].id.clone(), new_poisson_ratio: 1.5 })),
        En1997Mutation::LayerInvestigation(LayerInvestigationMutation::ChangeLayerCptQc(change_layer_cpt_qc::ChangeLayerCptQc { id: demo.layers[0].id.clone(), new_cpt_qc: 1.5 })),
        En1997Mutation::LayerInvestigation(LayerInvestigationMutation::ChangeLayerSptN(change_layer_spt_n::ChangeLayerSptN { id: demo.layers[0].id.clone(), new_spt_n: 1.5 })),
        En1997Mutation::Footing(FootingMutation::ChangeFootingLength(change_footing_length::ChangeFootingLength { id: demo.footings[0].id.clone(), new_length: 1.5 })),
        En1997Mutation::Footing(FootingMutation::ChangeFootingBaseInclDeg(change_footing_base_incl_deg::ChangeFootingBaseInclDeg { id: demo.footings[0].id.clone(), new_base_inclination_deg: 1.5 })),
        En1997Mutation::Footing(FootingMutation::ChangeFootingSettlementLimit(change_footing_settlement_limit::ChangeFootingSettlementLimit { id: demo.footings[0].id.clone(), new_settlement_limit: 1.5 })),
        En1997Mutation::LoadCase(LoadCaseMutation::ChangeLoadCaseDesignSituation(change_load_case_design_situation::ChangeLoadCaseDesignSituation { footing_id: nested_footings.id.clone(), id: nested_footings.load_cases[0].id.clone(), new_design_situation: semio_s_artifact_norm_en1997_model::SituationChoice::Transient })),
        En1997Mutation::LoadCase(LoadCaseMutation::ChangeLoadCaseVerticalPerm(change_load_case_vertical_perm::ChangeLoadCaseVerticalPerm { footing_id: nested_footings.id.clone(), id: nested_footings.load_cases[0].id.clone(), new_vertical_permanent: 1.5 })),
        En1997Mutation::LoadCase(LoadCaseMutation::ChangeVariableActionCategory(change_variable_action_category::ChangeVariableActionCategory { footing_id: nested_footings.id.clone(), load_case_id: nested_footings.load_cases[0].id.clone(), id: nested_footings.load_cases[0].variable_actions[0].id.clone(), new_category: semio_s_artifact_norm_en1997_model::VariableActionCategory::Snow })),
        En1997Mutation::LoadCase(LoadCaseMutation::ChangeVariableActionVertical(change_variable_action_vertical::ChangeVariableActionVertical { footing_id: nested_footings.id.clone(), load_case_id: nested_footings.load_cases[0].id.clone(), id: nested_footings.load_cases[0].variable_actions[0].id.clone(), new_vertical: 1.5 })),
        En1997Mutation::LoadCase(LoadCaseMutation::ChangeLoadCaseHorizPermanent(change_load_case_horiz_permanent::ChangeLoadCaseHorizPermanent { footing_id: nested_footings.id.clone(), id: nested_footings.load_cases[0].id.clone(), new_horizontal_permanent: 1.5 })),
        En1997Mutation::LoadCase(LoadCaseMutation::ChangeVariableActionHorizontal(change_variable_action_horizontal::ChangeVariableActionHorizontal { footing_id: nested_footings.id.clone(), load_case_id: nested_footings.load_cases[0].id.clone(), id: nested_footings.load_cases[0].variable_actions[0].id.clone(), new_horizontal: 1.5 })),
        En1997Mutation::LoadCase(LoadCaseMutation::ChangeLoadCaseMomentPermanent(change_load_case_moment_permanent::ChangeLoadCaseMomentPermanent { footing_id: nested_footings.id.clone(), id: nested_footings.load_cases[0].id.clone(), new_moment_permanent: 1.5 })),
        En1997Mutation::LoadCase(LoadCaseMutation::ChangeVariableActionMoment(change_variable_action_moment::ChangeVariableActionMoment { footing_id: nested_footings.id.clone(), load_case_id: nested_footings.load_cases[0].id.clone(), id: nested_footings.load_cases[0].variable_actions[0].id.clone(), new_moment: 1.5 })),
        En1997Mutation::LoadCase(LoadCaseMutation::ChangeLoadCasePrecautions(change_load_case_precautions::ChangeLoadCasePrecautions { footing_id: nested_footings.id.clone(), id: nested_footings.load_cases[0].id.clone(), reference: Some("drawing".into()), assessment: None, conclusion: Some(semio_s_artifact_norm_en1997_model::PrecautionConclusion::Adequate) })),
        En1997Mutation::Pile(PileMutation::ChangePilePileType(change_pile_pile_type::ChangePilePileType { id: demo.piles[0].id.clone(), new_pile_type: semio_s_artifact_norm_en1997_model::PileType::Driven })),
        En1997Mutation::Pile(PileMutation::ChangePileDiameter(change_pile_diameter::ChangePileDiameter { id: demo.piles[0].id.clone(), new_diameter: 1.5 })),
        En1997Mutation::Pile(PileMutation::ChangePileAlphaS(change_pile_alpha_s::ChangePileAlphaS { id: demo.piles[0].id.clone(), new_alpha_s: 1.5 })),
        En1997Mutation::Pile(PileMutation::ChangePileUnitShaftResistance(change_pile_unit_shaft_resistance::ChangePileUnitShaftResistance { id: demo.piles[0].id.clone(), new_unit_shaft_resistance: 1.5 })),
        En1997Mutation::Pile(PileMutation::ChangePileUnitBaseResistance(change_pile_unit_base_resistance::ChangePileUnitBaseResistance { id: demo.piles[0].id.clone(), new_unit_base_resistance: 1.5 })),
        En1997Mutation::PileLateral(PileLateralMutation::ChangePileCompressionPermanent(change_pile_compression_permanent::ChangePileCompressionPermanent { id: demo.piles[0].id.clone(), new_compression_permanent: 1.5 })),
        En1997Mutation::PileLateral(PileLateralMutation::ChangePileActionCategory(change_pile_action_category::ChangePileActionCategory { pile_id: demo.piles[0].id.clone(), id: demo.piles[0].variable_actions[0].id.clone(), new_category: semio_s_artifact_norm_en1997_model::VariableActionCategory::Snow })),
        En1997Mutation::PileLateral(PileLateralMutation::ChangePileActionCompression(change_pile_action_compression::ChangePileActionCompression { pile_id: demo.piles[0].id.clone(), id: demo.piles[0].variable_actions[0].id.clone(), new_compression: 1.5 })),
        En1997Mutation::PileTension(PileTensionMutation::ChangePileTensionPermanent(change_pile_tension_permanent::ChangePileTensionPermanent { id: demo.piles[0].id.clone(), new_tension_permanent: 1.5 })),
        En1997Mutation::PileTension(PileTensionMutation::ChangePileActionTension(change_pile_action_tension::ChangePileActionTension { pile_id: demo.piles[0].id.clone(), id: demo.piles[0].variable_actions[0].id.clone(), new_tension: 1.5 })),
        En1997Mutation::Profile(ProfileMutation::ChangeProfileShaftResistance(change_profile_shaft_resistance::ChangeProfileShaftResistance { pile_id: nested_piles.id.clone(), id: nested_piles.test_profiles[0].id.clone(), new_shaft_resistance: 1.5 })),
        En1997Mutation::Profile(ProfileMutation::ChangeProfileBaseResistance(change_profile_base_resistance::ChangeProfileBaseResistance { pile_id: nested_piles.id.clone(), id: nested_piles.test_profiles[0].id.clone(), new_base_resistance: 1.5 })),
        En1997Mutation::Wall(WallMutation::ChangeWallHeight(change_wall_height::ChangeWallHeight { id: demo.retaining_walls[0].id.clone(), new_height: 1.5 })),
        En1997Mutation::Wall(WallMutation::ChangeWallEmbedment(change_wall_embedment::ChangeWallEmbedment { id: demo.retaining_walls[0].id.clone(), new_embedment: 1.5 })),
        En1997Mutation::Wall(WallMutation::ChangeWallStemThickness(change_wall_stem_thickness::ChangeWallStemThickness { id: demo.retaining_walls[0].id.clone(), new_stem_thickness: 1.5 })),
        En1997Mutation::Wall(WallMutation::ChangeWallBackfillPhiDeg(change_wall_backfill_phi_deg::ChangeWallBackfillPhiDeg { id: demo.retaining_walls[0].id.clone(), new_backfill_phi_deg: 1.5 })),
        En1997Mutation::Wall(WallMutation::ChangeWallBackfillGamma(change_wall_backfill_gamma::ChangeWallBackfillGamma { id: demo.retaining_walls[0].id.clone(), new_backfill_gamma: 1.5 })),
        En1997Mutation::Wall(WallMutation::ChangeWallWallFrictionDeg(change_wall_wall_friction_deg::ChangeWallWallFrictionDeg { id: demo.retaining_walls[0].id.clone(), new_wall_friction_deg: 1.5 })),
        En1997Mutation::WallReinforcement(WallReinforcementMutation::ChangeWallEarthPressureMode(change_wall_earth_pressure_mode::ChangeWallEarthPressureMode { id: demo.retaining_walls[0].id.clone(), new_earth_pressure_mode: semio_s_artifact_norm_en1997_model::EarthPressureMode::AtRest })),
        En1997Mutation::WallLoads(WallLoadsMutation::ChangeWallWallMovement(change_wall_wall_movement::ChangeWallWallMovement { id: demo.retaining_walls[0].id.clone(), new_wall_movement: semio_s_artifact_norm_en1997_model::WallMovement::Rigid })),
        En1997Mutation::WallLoads(WallLoadsMutation::ChangeWallOcr(change_wall_ocr::ChangeWallOcr { id: demo.retaining_walls[0].id.clone(), new_ocr: 1.5 })),
        En1997Mutation::WallLoads(WallLoadsMutation::ChangeWallConcreteGamma(change_wall_concrete_gamma::ChangeWallConcreteGamma { id: demo.retaining_walls[0].id.clone(), new_concrete_gamma: 1.5 })),
        En1997Mutation::WallLoads(WallLoadsMutation::ChangeWallSurcharge(change_wall_surcharge::ChangeWallSurcharge { id: demo.retaining_walls[0].id.clone(), new_surcharge: 1.5 })),
        En1997Mutation::WallLoads(WallLoadsMutation::ChangeWallVerticalPermanent(change_wall_vertical_permanent::ChangeWallVerticalPermanent { id: demo.retaining_walls[0].id.clone(), new_vertical_permanent: 1.5 })),
        En1997Mutation::WallLoads(WallLoadsMutation::ChangeWallHorizontalPermanent(change_wall_horizontal_permanent::ChangeWallHorizontalPermanent { id: demo.retaining_walls[0].id.clone(), new_horizontal_permanent: 1.5 })),
        En1997Mutation::Slope(SlopeMutation::ChangeSlopeHeight(change_slope_height::ChangeSlopeHeight { id: demo.slopes[0].id.clone(), new_height: 1.5 })),
        En1997Mutation::Slope(SlopeMutation::ChangeSlopeLength(change_slope_length::ChangeSlopeLength { id: demo.slopes[0].id.clone(), new_length: 1.5 })),
        En1997Mutation::Slope(SlopeMutation::ChangeSlopeGoverningLayerId(change_slope_governing_layer_id::ChangeSlopeGoverningLayerId { id: demo.slopes[0].id.clone(), new_governing_layer_id: demo.layers[1].id.clone() })),
        En1997Mutation::Slope(SlopeMutation::ChangeSlopeCircleCentreX(change_slope_circle_centre_x::ChangeSlopeCircleCentreX { id: demo.slopes[0].id.clone(), new_circle_centre_x: 1.5 })),
        En1997Mutation::Slope(SlopeMutation::ChangeSlopeCircleCentreZ(change_slope_circle_centre_z::ChangeSlopeCircleCentreZ { id: demo.slopes[0].id.clone(), new_circle_centre_z: 1.5 })),
        En1997Mutation::Slope(SlopeMutation::ChangeSlopeCircleRadius(change_slope_circle_radius::ChangeSlopeCircleRadius { id: demo.slopes[0].id.clone(), new_circle_radius: 1.5 })),
        En1997Mutation::Uplift(UpliftMutation::ChangeUpliftPermStabilizing(change_uplift_perm_stabilizing::ChangeUpliftPermStabilizing { id: demo.uplift_cases[0].id.clone(), new_permanent_stabilizing: 1.5 })),
        En1997Mutation::Uplift(UpliftMutation::ChangeUpliftPermDestabilizing(change_uplift_perm_destabilizing::ChangeUpliftPermDestabilizing { id: demo.uplift_cases[0].id.clone(), new_permanent_destabilizing: 1.5 })),
        En1997Mutation::Uplift(UpliftMutation::ChangeUpliftActionCategory(change_uplift_action_category::ChangeUpliftActionCategory { uplift_case_id: demo.uplift_cases[0].id.clone(), id: demo.uplift_cases[0].variable_actions[0].id.clone(), new_category: semio_s_artifact_norm_en1997_model::VariableActionCategory::Snow })),
        En1997Mutation::Uplift(UpliftMutation::ChangeUpliftActionDestabilizing(change_uplift_action_destabilizing::ChangeUpliftActionDestabilizing { uplift_case_id: demo.uplift_cases[0].id.clone(), id: demo.uplift_cases[0].variable_actions[0].id.clone(), new_destabilizing: 1.5 })),
        En1997Mutation::Uplift(UpliftMutation::ChangeUpliftPorePressure(change_uplift_pore_pressure::ChangeUpliftPorePressure { id: demo.uplift_cases[0].id.clone(), new_pore_pressure: 1.5 })),
        En1997Mutation::Uplift(UpliftMutation::ChangeUpliftTotalStress(change_uplift_total_stress::ChangeUpliftTotalStress { id: demo.uplift_cases[0].id.clone(), new_total_stress: 1.5 })),
        En1997Mutation::Anchor(AnchorMutation::ChangeAnchorWallId(change_anchor_wall_id::ChangeAnchorWallId { id: demo.anchors[0].id.clone(), new_wall_id: demo.embedded_walls[1].id.clone() })),
        En1997Mutation::Anchor(AnchorMutation::ChangeAnchorTendon(change_anchor_tendon::ChangeAnchorTendon { id: demo.anchors[0].id.clone(), new_tendon: semio_s_artifact_norm_en1997_model::TendonType::Bar })),
        En1997Mutation::Anchor(AnchorMutation::ChangeAnchorHeadDepth(change_anchor_head_depth::ChangeAnchorHeadDepth { id: demo.anchors[0].id.clone(), new_head_depth: 1.5 })),
        En1997Mutation::Anchor(AnchorMutation::ChangeAnchorInclinationDeg(change_anchor_inclination_deg::ChangeAnchorInclinationDeg { id: demo.anchors[0].id.clone(), new_inclination_deg: 1.5 })),
        En1997Mutation::Anchor(AnchorMutation::ChangeAnchorFreeLength(change_anchor_free_length::ChangeAnchorFreeLength { id: demo.anchors[0].id.clone(), new_free_length: 1.5 })),
        En1997Mutation::Anchor(AnchorMutation::ChangeAnchorFixedLength(change_anchor_fixed_length::ChangeAnchorFixedLength { id: demo.anchors[0].id.clone(), new_fixed_length: 1.5 })),
        En1997Mutation::Anchor(AnchorMutation::ChangeAnchorFixedDiameter(change_anchor_fixed_diameter::ChangeAnchorFixedDiameter { id: demo.anchors[0].id.clone(), new_fixed_diameter: 1.5 })),
        En1997Mutation::AnchorProof(AnchorProofMutation::ChangeAnchorBondStress(change_anchor_bond_stress::ChangeAnchorBondStress { id: demo.anchors[0].id.clone(), new_bond_stress: 1.5 })),
        En1997Mutation::AnchorProof(AnchorProofMutation::ChangeAnchorDesignForce(change_anchor_design_force::ChangeAnchorDesignForce { id: demo.anchors[0].id.clone(), new_design_force: 1.5 })),
        En1997Mutation::AnchorProof(AnchorProofMutation::ChangeAnchorTendonYieldForce(change_anchor_tendon_yield_force::ChangeAnchorTendonYieldForce { id: demo.anchors[0].id.clone(), new_tendon_yield_force: 1.5 })),
        En1997Mutation::AnchorProof(AnchorProofMutation::ChangeAnchorMinFreeLength(change_anchor_min_free_length::ChangeAnchorMinFreeLength { id: demo.anchors[0].id.clone(), new_min_free_length: 1.5 })),
        En1997Mutation::AnchorProof(AnchorProofMutation::ChangeAnchorTestFactor(change_anchor_test_factor::ChangeAnchorTestFactor { id: demo.anchors[0].id.clone(), new_test_factor: 1.5 })),
        En1997Mutation::AnchorTest(AnchorTestMutation::ChangeAnchorTestPullOutRes(change_anchor_test_pull_out_res::ChangeAnchorTestPullOutRes { anchor_id: nested_anchors.id.clone(), id: nested_anchors.tests[0].id.clone(), new_pull_out_resistance: 1.5 })),
        En1997Mutation::EmbeddedWall(EmbeddedWallMutation::ChangeEmbWallKind(change_emb_wall_kind::ChangeEmbWallKind { id: demo.embedded_walls[0].id.clone(), new_kind: semio_s_artifact_norm_en1997_model::EmbeddedWallKind::Cantilever })),
        En1997Mutation::EmbeddedWall(EmbeddedWallMutation::ChangeEmbWallRetainedHeight(change_emb_wall_retained_height::ChangeEmbWallRetainedHeight { id: demo.embedded_walls[0].id.clone(), new_retained_height: 1.5 })),
        En1997Mutation::EmbeddedWall(EmbeddedWallMutation::ChangeEmbWallEmbedment(change_emb_wall_embedment::ChangeEmbWallEmbedment { id: demo.embedded_walls[0].id.clone(), new_embedment: 1.5 })),
        En1997Mutation::EmbeddedWall(EmbeddedWallMutation::ChangeEmbWallPropDepth(change_emb_wall_prop_depth::ChangeEmbWallPropDepth { id: demo.embedded_walls[0].id.clone(), new_prop_depth: 1.5 })),
        En1997Mutation::EmbeddedWall(EmbeddedWallMutation::ChangeEmbWallThickness(change_emb_wall_thickness::ChangeEmbWallThickness { id: demo.embedded_walls[0].id.clone(), new_thickness: 1.5 })),
        En1997Mutation::EmbeddedWall(EmbeddedWallMutation::ChangeEmbWallBackfillGamma(change_emb_wall_backfill_gamma::ChangeEmbWallBackfillGamma { id: demo.embedded_walls[0].id.clone(), new_backfill_gamma: 1.5 })),
        En1997Mutation::EmbeddedWall(EmbeddedWallMutation::ChangeEmbWallPhiDeg(change_emb_wall_phi_deg::ChangeEmbWallPhiDeg { id: demo.embedded_walls[0].id.clone(), new_phi_deg: 1.5 })),
        En1997Mutation::EmbeddedWallPressure(EmbeddedWallPressureMutation::ChangeEmbWallDeltaActiveDeg(change_emb_wall_delta_active_deg::ChangeEmbWallDeltaActiveDeg { id: demo.embedded_walls[0].id.clone(), new_delta_active_deg: 1.5 })),
        En1997Mutation::EmbeddedWallPressure(EmbeddedWallPressureMutation::ChangeEmbWallDeltaPassiveDeg(change_emb_wall_delta_passive_deg::ChangeEmbWallDeltaPassiveDeg { id: demo.embedded_walls[0].id.clone(), new_delta_passive_deg: 1.5 })),
        En1997Mutation::EmbeddedWallPressure(EmbeddedWallPressureMutation::ChangeEmbWallSurcharge(change_emb_wall_surcharge::ChangeEmbWallSurcharge { id: demo.embedded_walls[0].id.clone(), new_surcharge: 1.5 })),
        En1997Mutation::EmbeddedWallPressure(EmbeddedWallPressureMutation::ChangeEmbWallUndrStrength(change_emb_wall_undr_strength::ChangeEmbWallUndrStrength { id: demo.embedded_walls[0].id.clone(), new_undrained_strength: 1.5 })),
        En1997Mutation::PileGroup(PileGroupMutation::ChangePileGroupPileId(change_pile_group_pile_id::ChangePileGroupPileId { id: demo.pile_groups[0].id.clone(), new_pile_id: demo.piles[1].id.clone() })),
        En1997Mutation::PileGroup(PileGroupMutation::ChangePileGroupRows(change_pile_group_rows::ChangePileGroupRows { id: demo.pile_groups[0].id.clone(), new_rows: 3 })),
        En1997Mutation::PileGroup(PileGroupMutation::ChangePileGroupColumns(change_pile_group_columns::ChangePileGroupColumns { id: demo.pile_groups[0].id.clone(), new_columns: 3 })),
        En1997Mutation::PileGroup(PileGroupMutation::ChangePileGroupSpacing(change_pile_group_spacing::ChangePileGroupSpacing { id: demo.pile_groups[0].id.clone(), new_spacing: 1.5 })),
        En1997Mutation::PileGroup(PileGroupMutation::ChangePileGroupCapVertical(change_pile_group_cap_vertical::ChangePileGroupCapVertical { id: demo.pile_groups[0].id.clone(), new_cap_vertical: 1.5 })),
        En1997Mutation::PileGroup(PileGroupMutation::ChangePileGroupCapMomentX(change_pile_group_cap_moment_x::ChangePileGroupCapMomentX { id: demo.pile_groups[0].id.clone(), new_cap_moment_x: 1.5 })),
        En1997Mutation::PileGroup(PileGroupMutation::ChangePileGroupCapMomentY(change_pile_group_cap_moment_y::ChangePileGroupCapMomentY { id: demo.pile_groups[0].id.clone(), new_cap_moment_y: 1.5 })),
        En1997Mutation::PileGroupResistance(PileGroupResistanceMutation::ChangePileGroupSingleRes(change_pile_group_single_res::ChangePileGroupSingleRes { id: demo.pile_groups[0].id.clone(), new_single_resistance: 1.5 })),
        En1997Mutation::PileGroupResistance(PileGroupResistanceMutation::ChangePileGroupShaftCohSum(change_pile_group_shaft_coh_sum::ChangePileGroupShaftCohSum { id: demo.pile_groups[0].id.clone(), new_shaft_cohesion_sum: 1.5 })),
        En1997Mutation::PileGroupResistance(PileGroupResistanceMutation::ChangePileGroupBaseCohesion(change_pile_group_base_cohesion::ChangePileGroupBaseCohesion { id: demo.pile_groups[0].id.clone(), new_base_cohesion: 1.5 })),
        En1997Mutation::LabTest(LabTestMutation::ChangeLabTestLayerId(change_lab_test_layer_id::ChangeLabTestLayerId { id: demo.lab_tests[0].id.clone(), new_layer_id: demo.layers[1].id.clone() })),
        En1997Mutation::LabTest(LabTestMutation::ChangeLabTestKind(change_lab_test_kind::ChangeLabTestKind { id: demo.lab_tests[0].id.clone(), new_kind: semio_s_artifact_norm_en1997_model::LabTestKind::Triaxial })),
        En1997Mutation::LabTest(LabTestMutation::ChangeLabTestVoidRatio(change_lab_test_void_ratio::ChangeLabTestVoidRatio { id: demo.lab_tests[0].id.clone(), new_void_ratio: 1.5 })),
        En1997Mutation::LabTest(LabTestMutation::ChangeLabTestPreloadStress(change_lab_test_preload_stress::ChangeLabTestPreloadStress { id: demo.lab_tests[0].id.clone(), new_preload_stress: 1.5 })),
        En1997Mutation::LabTest(LabTestMutation::ChangeLabTestDrainageHeight(change_lab_test_drainage_height::ChangeLabTestDrainageHeight { id: demo.lab_tests[0].id.clone(), new_drainage_height: 1.5 })),
        En1997Mutation::LabTest(LabTestMutation::ChangeLabTestConsolTime(change_lab_test_consol_time::ChangeLabTestConsolTime { id: demo.lab_tests[0].id.clone(), new_consolidation_time: 1.5 })),
        En1997Mutation::LabPoint(LabPointMutation::ChangeLabPointNormalStress(change_lab_point_normal_stress::ChangeLabPointNormalStress { lab_test_id: nested_lab_tests.id.clone(), id: nested_lab_tests.points[0].id.clone(), new_normal_stress: 1.5 })),
        En1997Mutation::LabPoint(LabPointMutation::ChangeLabPointShearStress(change_lab_point_shear_stress::ChangeLabPointShearStress { lab_test_id: nested_lab_tests.id.clone(), id: nested_lab_tests.points[0].id.clone(), new_shear_stress: 1.5 })),
        En1997Mutation::LayerWater(LayerWaterMutation::ChangeWaterLayerId(change_water_layer_id::ChangeWaterLayerId { id: demo.layer_waters[0].id.clone(), new_layer_id: demo.layers[0].id.clone() })),
        En1997Mutation::LayerWater(LayerWaterMutation::ChangeWaterPiezometricDepth(change_water_piezometric_depth::ChangeWaterPiezometricDepth { id: demo.layer_waters[0].id.clone(), new_piezometric_depth: 1.5 })),
        En1997Mutation::LayerWater(LayerWaterMutation::ChangeWaterPermeability(change_water_permeability::ChangeWaterPermeability { id: demo.layer_waters[0].id.clone(), new_permeability: 1.5 })),
        En1997Mutation::LayerWater(LayerWaterMutation::ChangeWaterHeadDifference(change_water_head_difference::ChangeWaterHeadDifference { id: demo.layer_waters[0].id.clone(), new_head_difference: 1.5 })),
        En1997Mutation::LayerWaterMore(LayerWaterMoreMutation::ChangeWaterFlowLength(change_water_flow_length::ChangeWaterFlowLength { id: demo.layer_waters[0].id.clone(), new_flow_length: 1.5 })),
        En1997Mutation::DesignMore(DesignMoreMutation::ChangeStructureId(change_structure_id::ChangeStructureId { new_structure_id: "geo-demo-renamed".into() })),
        En1997Mutation::NestedRows(NestedRowsMutation::InsertLoadCase(insert_load_case::InsertLoadCase { footing_id: nested_footings.id.clone(), index: 0, load_case: { let mut row = nested_footings.load_cases[0].clone(); row.id = "new".into(); row } })),
        En1997Mutation::NestedRows(NestedRowsMutation::RemoveLoadCase(remove_load_case::RemoveLoadCase { footing_id: nested_footings.id.clone(), index: 0 })),
        En1997Mutation::NestedRows(NestedRowsMutation::InsertVariableAction(insert_variable_action::InsertVariableAction { footing_id: nested_footings.id.clone(), load_case_id: nested_footings.load_cases[0].id.clone(), index: 0, variable_action: { let mut row = nested_footings.load_cases[0].variable_actions[0].clone(); row.id = "new".into(); row } })),
        En1997Mutation::NestedRows(NestedRowsMutation::RemoveVariableAction(remove_variable_action::RemoveVariableAction { footing_id: nested_footings.id.clone(), load_case_id: nested_footings.load_cases[0].id.clone(), index: 0 })),
        En1997Mutation::NestedRows(NestedRowsMutation::InsertTestProfile(insert_test_profile::InsertTestProfile { pile_id: nested_piles.id.clone(), index: 0, test_profile: { let mut row = nested_piles.test_profiles[0].clone(); row.id = "new".into(); row } })),
        En1997Mutation::NestedRows(NestedRowsMutation::RemoveTestProfile(remove_test_profile::RemoveTestProfile { pile_id: nested_piles.id.clone(), index: 0 })),
        En1997Mutation::NestedRows(NestedRowsMutation::InsertPileAction(insert_pile_action::InsertPileAction { pile_id: demo.piles[0].id.clone(), index: 0, pile_action: { let mut row = demo.piles[0].variable_actions[0].clone(); row.id = "new".into(); row } })),
        En1997Mutation::NestedRows(NestedRowsMutation::RemovePileAction(remove_pile_action::RemovePileAction { pile_id: demo.piles[0].id.clone(), index: 0 })),
        En1997Mutation::NestedRows(NestedRowsMutation::InsertUpliftAction(insert_uplift_action::InsertUpliftAction { uplift_case_id: demo.uplift_cases[0].id.clone(), index: 0, uplift_action: { let mut row = demo.uplift_cases[0].variable_actions[0].clone(); row.id = "new".into(); row } })),
        En1997Mutation::NestedRows(NestedRowsMutation::RemoveUpliftAction(remove_uplift_action::RemoveUpliftAction { uplift_case_id: demo.uplift_cases[0].id.clone(), index: 0 })),
        En1997Mutation::NestedRowsMore(NestedRowsMoreMutation::InsertAnchorTest(insert_anchor_test::InsertAnchorTest { anchor_id: nested_anchors.id.clone(), index: 0, anchor_test: { let mut row = nested_anchors.tests[0].clone(); row.id = "new".into(); row } })),
        En1997Mutation::NestedRowsMore(NestedRowsMoreMutation::RemoveAnchorTest(remove_anchor_test::RemoveAnchorTest { anchor_id: nested_anchors.id.clone(), index: 0 })),
        En1997Mutation::NestedRowsMore(NestedRowsMoreMutation::InsertLabPoint(insert_lab_point::InsertLabPoint { lab_test_id: nested_lab_tests.id.clone(), index: 0, lab_point: { let mut row = nested_lab_tests.points[0].clone(); row.id = "new".into(); row } })),
        En1997Mutation::NestedRowsMore(NestedRowsMoreMutation::RemoveLabPoint(remove_lab_point::RemoveLabPoint { lab_test_id: nested_lab_tests.id.clone(), index: 0 })),
    ]
}

/// 🎲️ The one document every demo case applies to.
fn demo_mutation_base() -> semio_s_artifact_norm_en1997_model::En1997Snapshot {
    let mut demo = compliant_demo();
    let mut wall = demo.embedded_walls[0].clone();
    wall.id = "ewall-E2".into();
    demo.embedded_walls.push(wall);
    let mut pile = demo.piles[0].clone();
    pile.id = "pile-P2".into();
    demo.piles.push(pile);
    demo
}

/// 🎲️ One mutation of every variant, in a valid state of [`demo_mutation_base`].
fn every_mutation() -> Vec<En1997Mutation> {
    let demo = demo_mutation_base();
    let layer = demo.layers[0].clone();
    let footing = demo.footings[0].clone();
    let pile = demo.piles[0].clone();
    let retaining_wall_row = demo.retaining_walls[0].clone();
    let slope_row = demo.slopes[0].clone();
    let uplift_case_row = demo.uplift_cases[0].clone();
    let anchor_row = demo.anchors[0].clone();
    let embedded_retaining_wall_row = demo.embedded_walls[0].clone();
    let pile_group_row = demo.pile_groups[0].clone();
    let lab_test_row = demo.lab_tests[0].clone();
    let layer_water_row = demo.layer_waters[0].clone();
    let case_row = demo.cases[0].clone();
    let mut all = vec![
        En1997Mutation::Design(DesignMutation::ChangeAnnex(change_annex::ChangeAnnex { new_annex: AnnexChoice::En })),
        En1997Mutation::DesignMore(DesignMoreMutation::ChangeGeotechnicalCategory(change_geotechnical_category::ChangeGeotechnicalCategory { new_geotechnical_category: 3 })),
        En1997Mutation::Design(DesignMutation::ChangeDesignSituation(change_design_situation::ChangeDesignSituation { new_design_situation: semio_s_artifact_norm_en1997_model::SituationChoice::Transient })),
        En1997Mutation::Design(DesignMutation::ChangeDesignApproach(change_design_approach::ChangeDesignApproach { new_design_approach: semio_s_artifact_norm_en1997_model::ApproachChoice::Da3 })),
        En1997Mutation::DesignMore(DesignMoreMutation::ChangeGroundwaterLevel(change_groundwater_level::ChangeGroundwaterLevel { new_groundwater_level: -2.0 })),
        En1997Mutation::DesignMore(DesignMoreMutation::ChangeInvestigationDepth(change_investigation_depth::ChangeInvestigationDepth { new_investigation_depth: 12.0 })),
        En1997Mutation::Foundations(FoundationsMutation::ChangeFootingWidth(change_footing_width::ChangeFootingWidth { id: demo.footings[0].id.clone(), new_width: 3.0 })),
        En1997Mutation::Foundations(FoundationsMutation::ChangeFootingEmbedment(change_footing_embedment::ChangeFootingEmbedment { id: demo.footings[0].id.clone(), new_embedment: 1.2 })),
        En1997Mutation::Foundations(FoundationsMutation::ChangePileLength(change_pile_length::ChangePileLength { id: demo.piles[0].id.clone(), new_length: 15.0 })),
        En1997Mutation::Foundations(FoundationsMutation::ChangePileCount(change_pile_count::ChangePileCount { id: demo.piles[0].id.clone(), new_count: 4 })),
        En1997Mutation::FoundationsMore(FoundationsMoreMutation::ChangeWallBaseWidth(change_wall_base_width::ChangeWallBaseWidth { id: demo.retaining_walls[0].id.clone(), new_base_width: 2.0 })),
        En1997Mutation::Ground(GroundMutation::ChangeSlopeAngle(change_slope_angle::ChangeSlopeAngle { id: demo.slopes[0].id.clone(), new_angle_deg: 28.0 })),
        En1997Mutation::Ground(GroundMutation::ChangeLayerPhiPrime(change_layer_phi_prime::ChangeLayerPhiPrime { id: demo.layers[0].id.clone(), new_phi_prime_deg: 33.0 })),
        En1997Mutation::Ground(GroundMutation::ChangeLayerOedometricModulus(change_layer_oedometric_modulus::ChangeLayerOedometricModulus {
            id: demo.layers[0].id.clone(),
            new_oedometric_modulus: 45e6,
        })),
        En1997Mutation::Ground(GroundMutation::InsertLayer(insert_layer::InsertLayer { index: 0, layer: { let mut row = layer.clone(); row.id = "layer-new".into(); row } })),
        En1997Mutation::Ground(GroundMutation::RemoveLayer(remove_layer::RemoveLayer { index: 0 })),
        En1997Mutation::FoundationsMore(FoundationsMoreMutation::InsertFooting(insert_footing::InsertFooting { index: 0, footing: { let mut row = footing.clone(); row.id = "footing-new".into(); row } })),
        En1997Mutation::FoundationsMore(FoundationsMoreMutation::RemoveFooting(remove_footing::RemoveFooting { index: 0 })),
        En1997Mutation::FoundationsMore(FoundationsMoreMutation::InsertPile(insert_pile::InsertPile { index: 0, pile: { let mut row = pile.clone(); row.id = "pile-new".into(); row } })),
        En1997Mutation::FoundationsMore(FoundationsMoreMutation::RemovePile(remove_pile::RemovePile { index: 0 })),
        En1997Mutation::Rows(RowsMutation::InsertRetainingWall(insert_retaining_wall::InsertRetainingWall { index: 0, retaining_wall: { let mut row = retaining_wall_row.clone(); row.id = "retaining-wall-new".into(); row } })),
        En1997Mutation::Rows(RowsMutation::RemoveRetainingWall(remove_retaining_wall::RemoveRetainingWall { index: 0 })),
        En1997Mutation::Rows(RowsMutation::InsertSlope(insert_slope::InsertSlope { index: 0, slope: { let mut row = slope_row.clone(); row.id = "slope-new".into(); row } })),
        En1997Mutation::Rows(RowsMutation::RemoveSlope(remove_slope::RemoveSlope { index: 0 })),
        En1997Mutation::Structures(StructuresMutation::InsertUpliftCase(insert_uplift_case::InsertUpliftCase { index: 0, uplift_case: { let mut row = uplift_case_row.clone(); row.id = "uplift-case-new".into(); row } })),
        En1997Mutation::Structures(StructuresMutation::RemoveUpliftCase(remove_uplift_case::RemoveUpliftCase { index: 0 })),
        En1997Mutation::Structures(StructuresMutation::InsertAnchor(insert_anchor::InsertAnchor { index: 0, anchor: { let mut row = anchor_row.clone(); row.id = "anchor-new".into(); row } })),
        En1997Mutation::Structures(StructuresMutation::RemoveAnchor(remove_anchor::RemoveAnchor { index: 0 })),
        En1997Mutation::Structures(StructuresMutation::InsertEmbeddedWall(insert_embedded_wall::InsertEmbeddedWall { index: 0, embedded_wall: { let mut row = embedded_retaining_wall_row.clone(); row.id = "embedded-wall-new".into(); row } })),
        En1997Mutation::Structures(StructuresMutation::RemoveEmbeddedWall(remove_embedded_wall::RemoveEmbeddedWall { index: 0 })),
        En1997Mutation::InvestigationMore(InvestigationMoreMutation::InsertPileGroup(insert_pile_group::InsertPileGroup { index: 0, pile_group: { let mut row = pile_group_row.clone(); row.id = "pile-group-new".into(); row } })),
        En1997Mutation::InvestigationMore(InvestigationMoreMutation::RemovePileGroup(remove_pile_group::RemovePileGroup { index: 0 })),
        En1997Mutation::Investigation(InvestigationMutation::InsertLabTest(insert_lab_test::InsertLabTest { index: 0, lab_test: { let mut row = lab_test_row.clone(); row.id = "lab-test-new".into(); row } })),
        En1997Mutation::Investigation(InvestigationMutation::RemoveLabTest(remove_lab_test::RemoveLabTest { index: 0 })),
        En1997Mutation::Investigation(InvestigationMutation::InsertLayerWater(insert_layer_water::InsertLayerWater { index: 0, layer_water: { let mut row = layer_water_row.clone(); row.id = "layer-water-new".into(); row } })),
        En1997Mutation::Investigation(InvestigationMutation::RemoveLayerWater(remove_layer_water::RemoveLayerWater { index: 0 })),
        En1997Mutation::DesignCases(DesignCasesMutation::InsertCase(insert_case::InsertCase { index: 0, case: { let mut row = case_row.clone(); row.id = "case-new".into(); row } })),
        En1997Mutation::DesignCases(DesignCasesMutation::RemoveCase(remove_case::RemoveCase { id: case_row.id.clone() })),
        En1997Mutation::DesignCases(DesignCasesMutation::ChangeCaseNumber(change_case_number::ChangeCaseNumber { case_id: case_row.id.clone(), key: "m_dst_g".into(), value: Some(500_000.0) })),
        En1997Mutation::DesignCases(DesignCasesMutation::ChangeCaseNumber(change_case_number::ChangeCaseNumber { case_id: case_row.id.clone(), key: "m_dst_q".into(), value: None })),
        En1997Mutation::DesignCases(DesignCasesMutation::ChangeCaseText(change_case_text::ChangeCaseText { case_id: case_row.id.clone(), key: "situation".into(), value: Some("bsT".into()) })),
        En1997Mutation::DesignCases(DesignCasesMutation::ChangeCaseLabelEn(change_case_label_en::ChangeCaseLabelEn { case_id: case_row.id.clone(), new_value: "Overturning".into() })),
        En1997Mutation::DesignCases(DesignCasesMutation::ChangeCaseLabelDe(change_case_label_de::ChangeCaseLabelDe { case_id: case_row.id.clone(), new_value: "Kippen".into() })),
        En1997Mutation::DesignCases(DesignCasesMutation::ChangeCaseEntryId(change_case_entry_id::ChangeCaseEntryId { case_id: case_row.id.clone(), new_value: "UPL-01".into() })),
    ];
    all.extend(typed_samples(&demo));
    all
}

#[test]
fn every_demo_case_resolves_its_ids_and_is_accepted() {
    let failures = semio_os_store_test_support::mutation_demo_case_failures(&demo_mutation_base(), every_mutation());
    assert!(failures.is_empty(), "{} demo case breach(es): {failures:#?}", failures.len());
}
