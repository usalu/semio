//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-pier-modulus-mpa/🦀️.rs"]
pub mod change_pier_modulus_mpa;
#[path = "../✏️change-pier-moment-rd-nm/🦀️.rs"]
pub mod change_pier_moment_rd_nm;
#[path = "../✏️change-pier-shear-rd-n/🦀️.rs"]
pub mod change_pier_shear_rd_n;
#[path = "../✏️change-pier-reinforcement-ratio/🦀️.rs"]
pub mod change_pier_reinforcement_ratio;
#[path = "../✏️change-pier-cover-m/🦀️.rs"]
pub mod change_pier_cover_m;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1998_mut_bridges_piers_rest::{change_pier_concrete_fck_mpa, change_pier_steel_fyk_mpa, change_pier_axial_load_n, insert_pier, remove_pier};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the bridges piers more mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum BridgesPiersMoreMutation {
    ChangePierModulusMpa(change_pier_modulus_mpa::ChangePierModulusMpa),
    ChangePierMomentRdNm(change_pier_moment_rd_nm::ChangePierMomentRdNm),
    ChangePierShearRdN(change_pier_shear_rd_n::ChangePierShearRdN),
    ChangePierReinforcementRatio(change_pier_reinforcement_ratio::ChangePierReinforcementRatio),
    ChangePierCoverM(change_pier_cover_m::ChangePierCoverM),
}
