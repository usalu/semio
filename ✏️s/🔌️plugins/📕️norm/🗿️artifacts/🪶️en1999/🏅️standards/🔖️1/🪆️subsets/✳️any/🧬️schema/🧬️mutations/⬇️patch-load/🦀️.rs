//! ⬇️ EN 1999 web patch load mutation leaves: subject id, position, x and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../⬇️change-patch-subject-id/🦀️.rs"]
pub mod change_patch_subject_id;
#[path = "../⬇️change-patch-position/🦀️.rs"]
pub mod change_patch_position;
#[path = "../⬇️change-patch-x/🦀️.rs"]
pub mod change_patch_x;
#[path = "../⬇️change-patch-bearing-length/🦀️.rs"]
pub mod change_patch_bearing_length;
#[path = "../⬇️change-patch-web-height/🦀️.rs"]
pub mod change_patch_web_height;
#[path = "../⬇️change-patch-web-angle/🦀️.rs"]
pub mod change_patch_web_angle;
#[path = "../⬇️change-patch-corner-radius/🦀️.rs"]
pub mod change_patch_corner_radius;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the patch load mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum PatchLoadMutation {
    ChangePatchSubjectId(change_patch_subject_id::ChangePatchSubjectId),
    ChangePatchPosition(change_patch_position::ChangePatchPosition),
    ChangePatchX(change_patch_x::ChangePatchX),
    ChangePatchBearingLength(change_patch_bearing_length::ChangePatchBearingLength),
    ChangePatchWebHeight(change_patch_web_height::ChangePatchWebHeight),
    ChangePatchWebAngle(change_patch_web_angle::ChangePatchWebAngle),
    ChangePatchCornerRadius(change_patch_corner_radius::ChangePatchCornerRadius),
}
