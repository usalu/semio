//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-joint-ym/🦀️.rs"]
pub mod change_joint_y_m;
#[path = "../✏️change-joint-column-moment-rd-nm/🦀️.rs"]
pub mod change_joint_column_moment_rd_nm;
#[path = "../✏️change-joint-beam-moment-rd-nm/🦀️.rs"]
pub mod change_joint_beam_moment_rd_nm;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1998_mut_members_joints_rest::{insert_joint, remove_joint, insert_tie_beam, remove_tie_beam, insert_seismic_slope, remove_seismic_slope};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the members joints more mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum MembersJointsMoreMutation {
    ChangeJointYM(change_joint_y_m::ChangeJointYM),
    ChangeJointColumnMomentRdNm(change_joint_column_moment_rd_nm::ChangeJointColumnMomentRdNm),
    ChangeJointBeamMomentRdNm(change_joint_beam_moment_rd_nm::ChangeJointBeamMomentRdNm),
}
