//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-building-col-moment-sum-nm/🦀️.rs"]
pub mod change_building_col_moment_sum_nm;
#[path = "../✏️change-building-beam-moment-sum-nm/🦀️.rs"]
pub mod change_building_beam_moment_sum_nm;
#[path = "../✏️change-building-storey-stiffness-ratio/🦀️.rs"]
pub mod change_building_storey_stiffness_ratio;
#[path = "../✏️change-building-storey-stiffness-basis/🦀️.rs"]
pub mod change_building_storey_stiffness_basis;
#[path = "../✏️change-building-analysis-method/🦀️.rs"]
pub mod change_building_analysis_method;
#[path = "../✏️change-building-structural-model/🦀️.rs"]
pub mod change_building_structural_model;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the buildings envelope more mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum BuildingsEnvelopeMoreMutation {
    ChangeBuildingStoreyStiffnessRatio(change_building_storey_stiffness_ratio::ChangeBuildingStoreyStiffnessRatio),
    ChangeBuildingStoreyStiffnessBasis(change_building_storey_stiffness_basis::ChangeBuildingStoreyStiffnessBasis),
    ChangeBuildingAnalysisMethod(change_building_analysis_method::ChangeBuildingAnalysisMethod),
    ChangeBuildingStructuralModel(change_building_structural_model::ChangeBuildingStructuralModel),
    ChangeBuildingColMomentSumNm(change_building_col_moment_sum_nm::ChangeBuildingColMomentSumNm),
    ChangeBuildingBeamMomentSumNm(change_building_beam_moment_sum_nm::ChangeBuildingBeamMomentSumNm),
}
