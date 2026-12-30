//! 🧱️ EN 1998 masonry wall row mutation leaves: wall length, direction and storey.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-member-wall-length-m/🦀️.rs"]
pub mod change_member_wall_length_m;
#[path = "../✏️change-member-wall-direction-rad/🦀️.rs"]
pub mod change_member_wall_direction_rad;
#[path = "../✏️change-member-wall-storey-id/🦀️.rs"]
pub mod change_member_wall_storey_id;
#[path = "../✏️change-member-wall-start-xm/🦀️.rs"]
pub mod change_member_wall_start_x_m;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1998_mut_members_wall_rows_more::{change_member_wall_start_y_m, change_member_wall_poisson_ratio, change_member_effective_stiffness_ratio, change_member_effective_stiffness_basis};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the members wall rows mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum MembersWallRowsMutation {
    ChangeMemberWallStartXM(change_member_wall_start_x_m::ChangeMemberWallStartXM),
    ChangeMemberWallLengthM(change_member_wall_length_m::ChangeMemberWallLengthM),
    ChangeMemberWallDirectionRad(change_member_wall_direction_rad::ChangeMemberWallDirectionRad),
    ChangeMemberWallStoreyId(change_member_wall_storey_id::ChangeMemberWallStoreyId),
}
