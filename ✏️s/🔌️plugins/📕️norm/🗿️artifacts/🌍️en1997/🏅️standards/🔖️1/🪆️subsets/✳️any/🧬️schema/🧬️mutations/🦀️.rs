//! 🧬️ En1997 closed semantic mutation vocabulary for the geotechnical project subject.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

//#region 🔖️Groups
#[path = "🧭️edit-rules/🦀️.rs"]
mod edit_rules;
pub use crate::edit_rules::{resolve_edit, EDIT_RULES, ID_REMOVALS};
//#endregion 🔖️Groups

//#region 🔖️Mutations
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(untagged))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, grouped, order = KINDS)]
#[value(grouped, tag = "mutation")]
pub enum En1997Mutation {
    Design(semio_s_artifact_norm_en1997_mut_design::DesignMutation),
    DesignMore(semio_s_artifact_norm_en1997_mut_design_more::DesignMoreMutation),
    Foundations(semio_s_artifact_norm_en1997_mut_foundations::FoundationsMutation),
    FoundationsMore(semio_s_artifact_norm_en1997_mut_foundations_more::FoundationsMoreMutation),
    Ground(semio_s_artifact_norm_en1997_mut_ground::GroundMutation),
    Rows(semio_s_artifact_norm_en1997_mut_rows::RowsMutation),
    Structures(semio_s_artifact_norm_en1997_mut_structures::StructuresMutation),
    InvestigationMore(semio_s_artifact_norm_en1997_mut_investigation_more::InvestigationMoreMutation),
    Investigation(semio_s_artifact_norm_en1997_mut_investigation::InvestigationMutation),
    Layer(semio_s_artifact_norm_en1997_mut_layer::LayerMutation),
    LayerInvestigation(semio_s_artifact_norm_en1997_mut_layer_investigation::LayerInvestigationMutation),
    Footing(semio_s_artifact_norm_en1997_mut_footing::FootingMutation),
    LoadCase(semio_s_artifact_norm_en1997_mut_load_case::LoadCaseMutation),
    Pile(semio_s_artifact_norm_en1997_mut_pile::PileMutation),
    PileLateral(semio_s_artifact_norm_en1997_mut_pile_lateral::PileLateralMutation),
    PileTension(semio_s_artifact_norm_en1997_mut_pile_tension::PileTensionMutation),
    Profile(semio_s_artifact_norm_en1997_mut_profile::ProfileMutation),
    Wall(semio_s_artifact_norm_en1997_mut_wall::WallMutation),
    WallReinforcement(semio_s_artifact_norm_en1997_mut_wall_reinforcement::WallReinforcementMutation),
    WallLoads(semio_s_artifact_norm_en1997_mut_wall_loads::WallLoadsMutation),
    Slope(semio_s_artifact_norm_en1997_mut_slope::SlopeMutation),
    Uplift(semio_s_artifact_norm_en1997_mut_uplift::UpliftMutation),
    Anchor(semio_s_artifact_norm_en1997_mut_anchor::AnchorMutation),
    AnchorProof(semio_s_artifact_norm_en1997_mut_anchor_proof::AnchorProofMutation),
    AnchorTest(semio_s_artifact_norm_en1997_mut_anchor_test::AnchorTestMutation),
    EmbeddedWall(semio_s_artifact_norm_en1997_mut_embedded_wall::EmbeddedWallMutation),
    EmbeddedWallPressure(semio_s_artifact_norm_en1997_mut_embedded_wall_pressure::EmbeddedWallPressureMutation),
    PileGroup(semio_s_artifact_norm_en1997_mut_pile_group::PileGroupMutation),
    PileGroupResistance(semio_s_artifact_norm_en1997_mut_pile_group_resistance::PileGroupResistanceMutation),
    LabTest(semio_s_artifact_norm_en1997_mut_lab_test::LabTestMutation),
    LabPoint(semio_s_artifact_norm_en1997_mut_lab_point::LabPointMutation),
    LayerWater(semio_s_artifact_norm_en1997_mut_layer_water::LayerWaterMutation),
    LayerWaterMore(semio_s_artifact_norm_en1997_mut_layer_water_more::LayerWaterMoreMutation),
    NestedRows(semio_s_artifact_norm_en1997_mut_nested_rows::NestedRowsMutation),
    NestedRowsMore(semio_s_artifact_norm_en1997_mut_nested_rows_more::NestedRowsMoreMutation),
    Placements(semio_s_artifact_norm_en1997_mut_placements::PlacementsMutation),
    DesignCases(semio_s_artifact_norm_en1997_mut_design_cases::DesignCasesMutation),
    PileDynamic(semio_s_artifact_norm_en1997_mut_pile_dynamic::PileDynamicMutation),
    LabTestConsolidation(semio_s_artifact_norm_en1997_mut_lab_test_consolidation::LabTestConsolidationMutation),
    GroundInvestigation(semio_s_artifact_norm_en1997_mut_ground_investigation::GroundInvestigationMutation),
    GroundReading(semio_s_artifact_norm_en1997_mut_ground_reading::GroundReadingMutation),
    CharacteristicBasis(semio_s_artifact_norm_en1997_mut_characteristic_basis::CharacteristicBasisMutation),
}

pub const KINDS: &[&str] = &[
    "change-annex",
    "change-geotechnical-category",
    "change-design-situation",
    "change-design-approach",
    "change-groundwater-level",
    "change-investigation-depth",
    "change-footing-width",
    "change-footing-embedment",
    "change-pile-length",
    "change-pile-count",
    "change-wall-base-width",
    "change-slope-angle",
    "change-layer-phi-prime",
    "change-layer-oedometric-modulus",
    "insert-layer",
    "remove-layer",
    "insert-footing",
    "remove-footing",
    "insert-pile",
    "remove-pile",
    "insert-retaining-wall",
    "remove-retaining-wall",
    "insert-slope",
    "remove-slope",
    "insert-uplift-case",
    "remove-uplift-case",
    "insert-anchor",
    "remove-anchor",
    "insert-embedded-wall",
    "remove-embedded-wall",
    "insert-pile-group",
    "remove-pile-group",
    "insert-lab-test",
    "remove-lab-test",
    "insert-layer-water",
    "remove-layer-water",
    "insert-characteristic-basis",
    "remove-characteristic-basis",
    "insert-ground-investigation",
    "remove-ground-investigation",
    "change-layer-soil-type",
    "change-layer-depth-top",
    "change-layer-depth-bottom",
    "change-layer-gamma",
    "change-layer-gamma-prime",
    "change-layer-cohesion-effective",
    "change-layer-cohesion-undrained",
    "change-layer-poisson-ratio",
    "change-layer-cpt-qc",
    "change-layer-spt-n",
    "change-footing-length",
    "change-footing-base-incl-deg",
    "change-footing-settlement-limit",
    "change-load-case-design-situation",
    "change-load-case-vertical-perm",
    "change-load-case-vertical-var",
    "change-load-case-horiz-permanent",
    "change-load-case-horiz-variable",
    "change-load-case-moment-permanent",
    "change-load-case-moment-variable",
    "change-pile-pile-type",
    "change-pile-diameter",
    "change-pile-alpha-s",
    "change-pile-unit-shaft-resistance",
    "change-pile-unit-base-resistance",
    "change-pile-compression-permanent",
    "change-pile-compression-variable",
    "change-pile-tension-permanent",
    "change-pile-tension-variable",
    "change-profile-shaft-resistance",
    "change-profile-base-resistance",
    "change-wall-height",
    "change-wall-embedment",
    "change-wall-stem-thickness",
    "change-wall-backfill-phi-deg",
    "change-wall-backfill-gamma",
    "change-wall-wall-friction-deg",
    "change-wall-earth-pressure-mode",
    "change-wall-wall-movement",
    "change-wall-ocr",
    "change-wall-concrete-gamma",
    "change-wall-surcharge",
    "change-wall-vertical-permanent",
    "change-wall-horizontal-permanent",
    "change-slope-height",
    "change-slope-length",
    "change-slope-governing-layer-id",
    "change-slope-circle-centre-x",
    "change-slope-circle-centre-z",
    "change-slope-circle-radius",
    "change-uplift-perm-stabilizing",
    "change-uplift-perm-destabilizing",
    "change-uplift-var-destabilizing",
    "change-uplift-pore-pressure",
    "change-uplift-total-stress",
    "change-anchor-wall-id",
    "change-anchor-tendon",
    "change-anchor-head-depth",
    "change-anchor-inclination-deg",
    "change-anchor-free-length",
    "change-anchor-fixed-length",
    "change-anchor-fixed-diameter",
    "change-anchor-bond-stress",
    "change-anchor-design-force",
    "change-anchor-tendon-yield-force",
    "change-anchor-min-free-length",
    "change-anchor-test-factor",
    "change-anchor-test-pull-out-res",
    "change-emb-wall-kind",
    "change-emb-wall-retained-height",
    "change-emb-wall-embedment",
    "change-emb-wall-prop-depth",
    "change-emb-wall-thickness",
    "change-emb-wall-backfill-gamma",
    "change-emb-wall-phi-deg",
    "change-emb-wall-delta-active-deg",
    "change-emb-wall-delta-passive-deg",
    "change-emb-wall-surcharge",
    "change-emb-wall-undr-strength",
    "change-pile-group-pile-id",
    "change-pile-group-rows",
    "change-pile-group-columns",
    "change-pile-group-spacing",
    "change-pile-group-cap-vertical",
    "change-pile-group-cap-moment-x",
    "change-pile-group-cap-moment-y",
    "change-pile-group-single-res",
    "change-pile-group-shaft-coh-sum",
    "change-pile-group-base-cohesion",
    "change-lab-test-layer-id",
    "change-lab-test-kind",
    "change-lab-test-void-ratio",
    "change-lab-test-preload-stress",
    "change-lab-test-drainage-height",
    "change-lab-test-consol-time",
    "change-lab-point-normal-stress",
    "change-lab-point-shear-stress",
    "change-water-layer-id",
    "change-water-piezometric-depth",
    "change-water-permeability",
    "change-water-head-difference",
    "change-water-flow-length",
    "change-structure-id",
    "insert-load-case",
    "remove-load-case",
    "insert-test-profile",
    "remove-test-profile",
    "insert-anchor-test",
    "remove-anchor-test",
    "insert-lab-point",
    "remove-lab-point",
    "insert-ground-investigation-reading",
    "remove-ground-investigation-reading",
    "change-placement-x",
    "change-placement-y",
    "change-placement-z",
    "change-placement-yaw",
    "insert-placement",
    "remove-placement",
    "insert-case",
    "remove-case",
    "change-case-number",
    "change-case-text",
    "change-case-label-en",
    "change-case-label-de",
    "change-case-entry-id",
    "change-slope-width",
    "change-pile-bending-stiffness-ei",
    "change-pile-horiz-bed-modulus",
    "change-pile-lateral-head-load",
    "change-wall-seismic-kh",
    "change-wall-seismic-kv",

    "change-pile-elastic-modulus",
    "change-pile-settling-thickness",
    "change-pile-neg-friction-beta",
    "change-pile-dynamic-test-count",
    "change-pile-dynamic-res-mean",
    "change-pile-dynamic-res-min",
    "change-pile-hammer-weight",
    "change-pile-drop-height",
    "change-pile-set-per-blow",
    "change-pile-elastic-compression",
    "change-pile-hammer-efficiency",
    "change-wall-reinforcement-spacing",
    "change-wall-reinforcement-width",
    "change-wall-rebar-friction",
    "change-lab-test-compression-index",
    "change-lab-test-swelling-index",
    "change-lab-test-stress-increment",
    "change-lab-test-sec-compr-index",
    "change-lab-test-design-life",
    "change-water-well-radius",
    "change-water-well-water-depth",
    "change-water-influence-radius",
    "change-water-well-capacity",
    "change-pile-concrete-class",
    "change-ground-investigation-position-x",
    "change-ground-investigation-position-y",
    "change-ground-investigation-level",
    "change-ground-investigation-depth",
    "change-ground-investigation-kind",
    "change-ground-reading-depth",
    "change-ground-reading-measurement",
    "change-characteristic-basis-layer-id",
    "change-characteristic-basis-parameter",
    "change-characteristic-basis-basis",
    "change-layer-cpt-nkt",
];
//#endregion 🔖️Mutations

//#region 🍃️FacetLeaves
/// 🍃️ The five handcrafted leaves of the `mutations` schema facet.
pub const MUTATION_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: semio_s_artifact_norm_en1997_mutations_typescript::LEAF, graphql: semio_s_artifact_norm_en1997_mutations_graphql::LEAF, json_schema: semio_s_artifact_norm_en1997_mutations_json_schema::LEAF, proto: semio_s_artifact_norm_en1997_mutations_proto::LEAF };
//#endregion 🍃️FacetLeaves

/// 🌉️ The production dispatch the independent oracle hosts and the vector tests drive: a mutation's diff, applied through the central applier.
pub mod mutation_bridge {
    use crate::En1997Mutation;
    use semio_s_artifact_norm_en1997_model::En1997Snapshot;

    /// 🎯️ Applies one mutation to `base` through production dispatch, returning the next snapshot and every raised diagnostic as `level:code`.
    pub fn apply_en1997_mutation(base: &En1997Snapshot, mutation: &En1997Mutation) -> Result<(En1997Snapshot, Vec<String>), String> {
        let raised = <En1997Mutation as protocol::ColdMutation<En1997Snapshot>>::diff(mutation, base);
        let messages = raised.messages().iter().map(|message| format!("{:?}:{}", message.level, message.code.0)).collect();
        let applied = protocol::apply_diff_cold(raised.diff(), base).map_err(|error| format!("{error:?}"))?;
        Ok((applied, messages))
    }

    /// ↩️ The inverse steps production dispatch computes for `mutation` against `base`.
    pub fn inverse_en1997_mutation(mutation: &En1997Mutation, base: &En1997Snapshot) -> Result<Vec<En1997Mutation>, semio_framework_value::ValueError> {
        <En1997Mutation as protocol::ColdMutation<En1997Snapshot>>::inverse(mutation, base)
    }
}
pub use crate::mutation_bridge::*;

#[cfg(test)]
#[path = "🧪️tests/🔬️kinds-catalog/🦀️.rs"]
mod kinds_catalog;
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[path = "../../🚪️io/📝️text/🧬️mutations/🦀️.rs"]
pub mod text;

#[path = "../../🚪️io/💾️binary/🧬️mutations/🦀️.rs"]
pub mod binary;
