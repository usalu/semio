//! 🧬️ EN 1999 mutations — hierarchical aluminium-structure vocabulary.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

#[path = "🧭️edit-rules/🦀️.rs"]
mod edit_rules;
pub use crate::edit_rules::{resolve, resolve_edit, EDIT_RULES, ID_REMOVALS};

//#region 🔖️Mutations
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(untagged))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, grouped, order = KINDS)]
#[value(grouped, tag = "mutation")]
pub enum En1999Mutation {
    Inputs(semio_s_artifact_norm_en1999_mut_inputs::InputsMutation),
    MembersMore(semio_s_artifact_norm_en1999_mut_members_more::MembersMoreMutation),
    Members(semio_s_artifact_norm_en1999_mut_members::MembersMutation),
    Material(semio_s_artifact_norm_en1999_mut_material::MaterialMutation),
    Section(semio_s_artifact_norm_en1999_mut_section::SectionMutation),
    SectionElement(semio_s_artifact_norm_en1999_mut_section_element::SectionElementMutation),
    ElementStiffeners(semio_s_artifact_norm_en1999_mut_element_stiffeners::ElementStiffenersMutation),
    Member(semio_s_artifact_norm_en1999_mut_member::MemberMutation),
    MemberMore(semio_s_artifact_norm_en1999_mut_member_more::MemberMoreMutation),
    MemberWebDetails(semio_s_artifact_norm_en1999_mut_member_web_details::MemberWebDetailsMutation),
    MemberAction(semio_s_artifact_norm_en1999_mut_member_action::MemberActionMutation),
    MemberComponents(semio_s_artifact_norm_en1999_mut_member_components::MemberComponentsMutation),
    Connection(semio_s_artifact_norm_en1999_mut_connection::ConnectionMutation),
    ConnectionMore(semio_s_artifact_norm_en1999_mut_connection_more::ConnectionMoreMutation),
    ConnectionFasteners(semio_s_artifact_norm_en1999_mut_connection_fasteners::ConnectionFastenersMutation),
    ConnectionAction(semio_s_artifact_norm_en1999_mut_connection_action::ConnectionActionMutation),
    ConnectionComponents(semio_s_artifact_norm_en1999_mut_connection_components::ConnectionComponentsMutation),
    FireScenario(semio_s_artifact_norm_en1999_mut_fire_scenario::FireScenarioMutation),
    FatigueDetail(semio_s_artifact_norm_en1999_mut_fatigue_detail::FatigueDetailMutation),
    ColdFormed(semio_s_artifact_norm_en1999_mut_cold_formed::ColdFormedMutation),
    ColdFormedAction(semio_s_artifact_norm_en1999_mut_cold_formed_action::ColdFormedActionMutation),
    ColdFormedActions(semio_s_artifact_norm_en1999_mut_cold_formed_actions::ColdFormedActionsMutation),
    Shell(semio_s_artifact_norm_en1999_mut_shell::ShellMutation),
    ShellAction(semio_s_artifact_norm_en1999_mut_shell_action::ShellActionMutation),
    ShellActionComponents(semio_s_artifact_norm_en1999_mut_shell_action_components::ShellActionComponentsMutation),
    WeldRun(semio_s_artifact_norm_en1999_mut_weld_run::WeldRunMutation),
    WeldRunProcess(semio_s_artifact_norm_en1999_mut_weld_run_process::WeldRunProcessMutation),
    OutlineVertex(semio_s_artifact_norm_en1999_mut_outline_vertex::OutlineVertexMutation),
    Placement(semio_s_artifact_norm_en1999_mut_placement::PlacementMutation),
    DetailRows(semio_s_artifact_norm_en1999_mut_detail_rows::DetailRowsMutation),
    CollectionRows(semio_s_artifact_norm_en1999_mut_collection_rows::CollectionRowsMutation),
    RowsConnectionShell(semio_s_artifact_norm_en1999_mut_rows_connection_shell::RowsConnectionShellMutation),
    ScenarioRows(semio_s_artifact_norm_en1999_mut_scenario_rows::ScenarioRowsMutation),
    FatigueCategory(semio_s_artifact_norm_en1999_mut_fatigue_category::FatigueCategoryMutation),
    PatchLoad(semio_s_artifact_norm_en1999_mut_patch_load::PatchLoadMutation),
    PatchLoadLoad(semio_s_artifact_norm_en1999_mut_patch_load_load::PatchLoadLoadMutation),
    RingStiffener(semio_s_artifact_norm_en1999_mut_ring_stiffener::RingStiffenerMutation),
    RowsFatigueCategory(semio_s_artifact_norm_en1999_mut_rows_fatigue_category::RowsFatigueCategoryMutation),
    RowsPatchLoad(semio_s_artifact_norm_en1999_mut_rows_patch_load::RowsPatchLoadMutation),
    RowsRingStiffener(semio_s_artifact_norm_en1999_mut_rows_ring_stiffener::RowsRingStiffenerMutation),
    SheetProfiles(semio_s_artifact_norm_en1999_mut_sheet_profiles::SheetProfilesMutation),
    FireInsulations(semio_s_artifact_norm_en1999_mut_fire_insulations::FireInsulationsMutation),
    RowsMemberAction(semio_s_artifact_norm_en1999_mut_rows_member_action::RowsMemberActionMutation),
    RowsConnectionAction(semio_s_artifact_norm_en1999_mut_rows_connection_action::RowsConnectionActionMutation),
    RowsSectionElement(semio_s_artifact_norm_en1999_mut_rows_section_element::RowsSectionElementMutation),
    RowsSheetAction(semio_s_artifact_norm_en1999_mut_rows_sheet_action::RowsSheetActionMutation),
    RowsShellAction(semio_s_artifact_norm_en1999_mut_rows_shell_action::RowsShellActionMutation),
    TransverseStiffener(semio_s_artifact_norm_en1999_mut_transverse_stiffener::TransverseStiffenerMutation),
    RowsStiffener(semio_s_artifact_norm_en1999_mut_rows_stiffener::RowsStiffenerMutation),
}

pub const KINDS: &[&str] = &[
    "change-annex",
    "change-reliability-class",
    "insert-member",
    "remove-member",
    "change-member-n-ed",
    "change-member-my-ed",
    "change-member-buckling-length",
    "change-material-designation",
    "change-plate-thickness",
    "change-weld-throat",
    "change-bolt-count",
    "change-material-product-form",
    "change-section-kind",
    "change-section-height",
    "change-section-width",
    "change-section-flange-thickness",
    "change-section-web-thickness",
    "change-section-outer-diameter",
    "change-element-width",
    "change-element-outstand",
    "change-element-welded",
    "change-element-weld-position",
    "change-element-weld-process",
    "change-element-weld-t-junction",
    "change-element-weld-direction",
    "change-element-stiffener-depth",
    "change-element-stiffener-thk",
    "change-member-section-id",
    "change-member-material-id",
    "change-member-length",
    "change-member-support",
    "change-member-ltb-length",
    "change-member-c1",
    "change-member-restrained-ltb",
    "change-member-bearing-length",
    "change-member-transverse-weld",
    "change-member-t-weld-offset",
    "change-action-kind",
    "change-action-category",
    "change-action-source",
    "change-action-gk-line",
    "change-action-qk-line",
    "change-action-vyk",
    "change-action-vzk",
    "change-action-mzk",
    "change-action-torsion-k",
    "change-action-local-load-k",
    "change-conn-member-id",
    "change-conn-material-id",
    "change-conn-kind",
    "change-conn-force-method",
    "change-conn-bolts-material",
    "change-conn-bolts-diameter",
    "change-conn-bolts-edge-distance",
    "change-conn-bolts-pitch",
    "change-conn-bolts-gauge",
    "change-conn-bolts-plate-thickness",
    "change-conn-welds-filler-alloy",
    "change-conn-welds-length",
    "change-conn-welds-beta-w",
    "change-conn-welds-direction",
    "change-conn-welds-haz-extent",
    "change-conn-action-kind",
    "change-conn-action-category",
    "change-conn-action-source",
    "change-conn-action-gk-line",
    "change-conn-action-qk-line",
    "change-conn-action-nk",
    "change-conn-action-vyk",
    "change-conn-action-vzk",
    "change-conn-action-myk",
    "change-conn-action-mzk",
    "change-conn-action-torsion-k",
    "change-conn-action-local-load-k",
    "change-fire-member-id",
    "change-fire-theta-a",
    "change-fire-duration-s",
    "change-fatigue-member-id",
    "change-fatigue-detail-category",
    "change-fatigue-delta-sigma-c",
    "change-fatigue-delta-sigma-ed",
    "change-fatigue-n-cycles",
    "change-fatigue-m1",
    "change-fatigue-m2",
    "change-sheet-material-id",
    "change-sheet-thickness",
    "change-sheet-width",
    "change-sheet-span",
    "change-sheet-welded",
    "change-sheet-action-kind",
    "change-sheet-action-category",
    "change-sheet-action-source",
    "change-sheet-action-gk-line",
    "change-sheet-action-qk-line",
    "change-sheet-action-nk",
    "change-sheet-action-vyk",
    "change-sheet-action-vzk",
    "change-sheet-action-myk",
    "change-sheet-action-mzk",
    "change-sheet-action-torsion-k",
    "change-sheet-action-local-load-k",
    "change-shell-material-id",
    "change-shell-radius",
    "change-shell-thickness",
    "change-shell-length",
    "change-shell-welded",
    "change-shell-fabrication-class",
    "change-shell-action-kind",
    "change-shell-action-category",
    "change-shell-action-source",
    "change-shell-action-gk-line",
    "change-shell-action-qk-line",
    "change-shell-action-nk",
    "change-shell-action-vyk",
    "change-shell-action-vzk",
    "change-shell-action-myk",
    "change-shell-action-mzk",
    "change-shell-action-torsion-k",
    "change-shell-action-local-load-k",
    "change-weld-run-member-id",
    "change-weld-run-element-id",
    "change-weld-run-start",
    "change-weld-run-length",
    "change-weld-run-offset",
    "change-weld-run-throat",
    "change-weld-run-process",
    "change-weld-run-t-junction",
    "change-weld-run-direction",
    "change-weld-run-haz-extent",
    "change-vertex-section-id",
    "change-vertex-ring",
    "change-vertex-element-id",
    "change-vertex-y",
    "change-vertex-z",
    "change-placement-x",
    "change-placement-y",
    "change-placement-z",
    "change-placement-yaw",
    "insert-weld-run",
    "remove-weld-run",
    "insert-outline-vertex",
    "remove-outline-vertex",
    "insert-placement",
    "remove-placement",
    "change-member-buckling-length-y",
    "change-member-buckling-length-t",
    "change-conn-bolts-bolts-per-row",
    "insert-material",
    "remove-material",
    "insert-section",
    "remove-section",
    "insert-connection",
    "remove-connection",
    "insert-fire-scenario",
    "remove-fire-scenario",
    "insert-fatigue-detail",
    "remove-fatigue-detail",
    "insert-cold-formed-sheet",
    "remove-cold-formed-sheet",
    "insert-shell",
    "remove-shell",
    "change-category-member-id",
    "change-category-element-id",
    "change-category-detail-category",
    "change-category-detail-type",
    "change-category-location-x",
    "change-category-m1",
    "change-category-m2",
    "change-patch-subject-id",
    "change-patch-position",
    "change-patch-x",
    "change-patch-bearing-length",
    "change-patch-web-height",
    "change-patch-web-angle",
    "change-patch-corner-radius",
    "change-patch-load",
    "change-ring-shell-id",
    "change-ring-x",
    "change-ring-depth",
    "change-ring-thickness",
    "change-ring-internal",
    "insert-fatigue-category",
    "remove-fatigue-category",
    "insert-patch-load",
    "remove-patch-load",
    "insert-ring-stiffener",
    "remove-ring-stiffener",
    "insert-sheet-profile",
    "remove-sheet-profile",
    "insert-fire-insulation",
    "remove-fire-insulation",
    "insert-member-action",
    "remove-member-action",
    "insert-connection-action",
    "remove-connection-action",
    "insert-section-element",
    "remove-section-element",
    "insert-sheet-action",
    "remove-sheet-action",
    "insert-shell-action",
    "remove-shell-action",
    "change-transverse-girder-id",
    "change-sheet-profile-sheet-id",
    "change-fire-insulation-fire-id",
    "change-transverse-position",
    "change-transverse-width",
    "change-transverse-thickness",
    "change-conn-load-eccentricity",
    "change-conn-hole-stagger",
    "change-sheet-profile-web-height",
    "change-sheet-profile-bottom-flange",
    "change-sheet-profile-top-flange",
    "change-sheet-profile-pitch",
    "change-fire-insulation-density",
    "change-fire-insulation-specific-heat",
    "change-fire-insulation-conductivity",
    "change-fire-insulation-thickness",
    "change-transverse-sides",
    "insert-transverse-stiffener",
    "remove-transverse-stiffener",
];
//#endregion 🔖️Mutations

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "🧪️tests/🔬️kinds-catalog/🦀️.rs"]
mod kinds_catalog;

#[cfg(test)]
#[path = "🧪️tests/🔬️diff-algebra/🦀️.rs"]
mod diff_algebra;

//#region 🍃️FacetLeaves
/// 🍃️ The five handcrafted leaves of the `mutations` schema facet.
pub const MUTATION_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: semio_s_artifact_norm_en1999_mutations_typescript::LEAF, graphql: semio_s_artifact_norm_en1999_mutations_graphql::LEAF, json_schema: semio_s_artifact_norm_en1999_mutations_json_schema::LEAF, proto: semio_s_artifact_norm_en1999_mutations_proto::LEAF };
//#endregion 🍃️FacetLeaves

/// 🌉️ The production dispatch the independent oracle hosts and the vector tests drive: a mutation's diff, applied through the central applier.
pub mod mutation_bridge {
    use crate::En1999Mutation;
    use semio_s_artifact_norm_en1999_model::En1999Snapshot;

    /// 🎯️ Applies one mutation to `base` through production dispatch, returning the next snapshot and every raised diagnostic as `level:code`.
    pub fn apply_en1999_mutation(base: &En1999Snapshot, mutation: &En1999Mutation) -> Result<(En1999Snapshot, Vec<String>), String> {
        let raised = <En1999Mutation as protocol::ColdMutation<En1999Snapshot>>::diff(mutation, base);
        let messages = raised.messages().iter().map(|message| format!("{:?}:{}", message.level, message.code.0)).collect();
        let applied = protocol::apply_diff_cold(raised.diff(), base).map_err(|error| format!("{error:?}"))?;
        Ok((applied, messages))
    }

    /// ↩️ The inverse steps production dispatch computes for `mutation` against `base`.
    pub fn inverse_en1999_mutation(mutation: &En1999Mutation, base: &En1999Snapshot) -> Result<Vec<En1999Mutation>, semio_framework_value::ValueError> {
        <En1999Mutation as protocol::ColdMutation<En1999Snapshot>>::inverse(mutation, base)
    }
}
pub use crate::mutation_bridge::*;

#[path = "../../🚪️io/📝️text/🧬️mutations/🦀️.rs"]
pub mod text;

#[path = "../../🚪️io/💾️binary/🧬️mutations/🦀️.rs"]
pub mod binary;
