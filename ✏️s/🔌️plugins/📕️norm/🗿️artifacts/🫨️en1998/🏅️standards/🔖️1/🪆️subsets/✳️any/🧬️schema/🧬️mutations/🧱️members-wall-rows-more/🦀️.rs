//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-member-wall-start-ym/🦀️.rs"]
pub mod change_member_wall_start_y_m;
#[path = "../✏️change-member-wall-poisson-ratio/🦀️.rs"]
pub mod change_member_wall_poisson_ratio;
#[path = "../✏️change-member-effective-stiffness-ratio/🦀️.rs"]
pub mod change_member_effective_stiffness_ratio;
#[path = "../✏️change-member-effective-stiffness-basis/🦀️.rs"]
pub mod change_member_effective_stiffness_basis;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the members wall rows more mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum MembersWallRowsMoreMutation {
    ChangeMemberEffectiveStiffnessRatio(change_member_effective_stiffness_ratio::ChangeMemberEffectiveStiffnessRatio),
    ChangeMemberEffectiveStiffnessBasis(change_member_effective_stiffness_basis::ChangeMemberEffectiveStiffnessBasis),
    ChangeMemberWallPoissonRatio(change_member_wall_poisson_ratio::ChangeMemberWallPoissonRatio),
    ChangeMemberWallStartYM(change_member_wall_start_y_m::ChangeMemberWallStartYM),
}
