//! 🔩️ EN 1998 members joints mutation leaves: column moment rd nm.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-joint-col-moment-rd-nm/🦀️.rs"]
pub mod change_joint_col_moment_rd_nm;
#[path = "../✏️change-joint-building-id/🦀️.rs"]
pub mod change_joint_building_id;
#[path = "../✏️change-joint-storey-id/🦀️.rs"]
pub mod change_joint_storey_id;
#[path = "../✏️change-joint-column-id/🦀️.rs"]
pub mod change_joint_column_id;
#[path = "../✏️change-joint-beam-id/🦀️.rs"]
pub mod change_joint_beam_id;
#[path = "../✏️change-joint-xm/🦀️.rs"]
pub mod change_joint_x_m;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1998_mut_members_joints_more::{change_joint_y_m, change_joint_column_moment_rd_nm, change_joint_beam_moment_rd_nm, insert_joint, remove_joint, insert_tie_beam, remove_tie_beam, insert_seismic_slope, remove_seismic_slope};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the members joints mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum MembersJointsMutation {
    ChangeJointBuildingId(change_joint_building_id::ChangeJointBuildingId),
    ChangeJointStoreyId(change_joint_storey_id::ChangeJointStoreyId),
    ChangeJointColumnId(change_joint_column_id::ChangeJointColumnId),
    ChangeJointBeamId(change_joint_beam_id::ChangeJointBeamId),
    ChangeJointXM(change_joint_x_m::ChangeJointXM),
    ChangeJointColMomentRdNm(change_joint_col_moment_rd_nm::ChangeJointColMomentRdNm),
}
