//! 🔗️ EN 1998 pier base mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➕️insert-pier-base/🦀️.rs"]
pub mod insert_pier_base;
#[path = "../➖️remove-pier-base/🦀️.rs"]
pub mod remove_pier_base;
#[path = "../✏️change-pier-base-bridge-id/🦀️.rs"]
pub mod change_pier_base_bridge_id;
#[path = "../✏️change-pier-base-pier-id/🦀️.rs"]
pub mod change_pier_base_pier_id;
#[path = "../📍️change-pier-base-radius-m/🦀️.rs"]
pub mod change_pier_base_radius_m;
#[path = "../📍️change-pier-base-soil-vs-m-s/🦀️.rs"]
pub mod change_pier_base_soil_vs_m_s;
#[path = "../📍️change-pier-base-soil-unit-weight-n-m3/🦀️.rs"]
pub mod change_pier_base_soil_unit_weight_n_m3;
#[path = "../📍️change-pier-base-poisson-ratio/🦀️.rs"]
pub mod change_pier_base_poisson_ratio;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the pier bases mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum PierBasesMutation {
    InsertPierBase(insert_pier_base::InsertPierBase),
    RemovePierBase(remove_pier_base::RemovePierBase),
    ChangePierBaseBridgeId(change_pier_base_bridge_id::ChangePierBaseBridgeId),
    ChangePierBasePierId(change_pier_base_pier_id::ChangePierBasePierId),
    ChangePierBaseRadiusM(change_pier_base_radius_m::ChangePierBaseRadiusM),
    ChangePierBaseSoilVsMS(change_pier_base_soil_vs_m_s::ChangePierBaseSoilVsMS),
    ChangePierBaseSoilUnitWeightNM3(change_pier_base_soil_unit_weight_n_m3::ChangePierBaseSoilUnitWeightNM3),
    ChangePierBasePoissonRatio(change_pier_base_poisson_ratio::ChangePierBasePoissonRatio),
}
